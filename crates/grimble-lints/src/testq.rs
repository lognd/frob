//! Test-quality sites: `TESTQ001` to `TESTQ003` (lint catalogue row K20).
//!
//! [`scan`] finds, in the tests of one Rust, Python, TypeScript/JavaScript or C# file, a test with no assertion
//! (`TESTQ001`), a sleep, wall-clock read or unseeded random source in a test body (`TESTQ002`)
//! and control flow in a test body (`TESTQ003`, off by default: [`Kind::default_enabled`]).
//! TypeScript, JavaScript (jest, vitest, mocha, node:test) and `C#` (`xUnit`, `NUnit`, `MSTest`)
//! have vocabulary for all three kinds. Timers, clock reads and random sources are reported
//! unless the test (or, for scripts, a hook in the file) pins them: fake timers, a set system
//! time, a stubbed `Math.random`, a seeded `new Random(seed)`. Network calls such as `fetch` are
//! not TESTQ002 hits: the rule covers sleeps, clocks and random sources only.
//!
//! `TESTQ001` follows same-file helpers and is three-valued: a helper whose body is out of sight
//! (imported from a support module, a `mod x;` file, a mixin base) yields a site with
//! [`Certainty::Unknown`], which the consumer reports as Unresolved rather than as a hit. A
//! language without test roles reports every kind unresolved. Mapping a site to a severity belongs
//! to the rule that consumes it.
//!
//! Test discovery runs through the universal model (`gob_symbols::model_of_source_at`): a tree
//! function is a test candidate only when the model has a function, method or anonymous function
//! unit over it. Attribute and decorator vocabulary, helper resolution and the assertion and
//! nondeterminism roles stay on tree-sitter (see docs/design/grimble/lint-classification.md).

// frob:ticket 01M4D957J2HZ655A1H8DJ4K8YD
// frob:ticket 01M5HJNEBY5YBCJB06D5ZSH4H5
// frob:ticket 01M5K9QNQFYJNXZSSG2X91FJBQ
// frob:ticket 01M6VRR46TR8D8C4TG0GYNK2NK

mod assert;
mod ctx;
mod lang;
mod model;
mod nondet;
mod nondet_c;
mod nondet_cs;
mod nondet_script;

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use gob_text::TextRange;
use tree_sitter::Node;

use crate::res::Certainty;
use crate::syntax::{children, text};
use ctx::Ctx;
use lang::Lang;

pub use crate::res::ScanError;

/// Rust attribute names that make a function a test.
const RUST_TEST_ATTRS: &[&str] = &[
    "test",
    "rstest",
    "test_case",
    "wasm_bindgen_test",
    "quickcheck",
];

/// Python base classes that do not hide helpers from a test class.
const CLOSED_BASES: &[&str] = &[
    "TestCase",
    "IsolatedAsyncioTestCase",
    "TransactionTestCase",
    "SimpleTestCase",
    "object",
];

/// Which test-quality shape a site is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// `TESTQ001`: a test that asserts nothing, directly or through a helper.
    NoAssertion,
    /// `TESTQ002`: a sleep, wall-clock read or unseeded random source in a test.
    Nondeterminism,
    /// `TESTQ003`: `if`, a loop or `match` in a test body.
    ControlFlow,
}

impl Kind {
    /// The rule id this kind belongs to.
    pub fn rule_id(self) -> &'static str {
        match self {
            Self::NoAssertion => "TESTQ001",
            Self::Nondeterminism => "TESTQ002",
            Self::ControlFlow => "TESTQ003",
        }
    }

    /// Whether the rule runs unless a project turns it on; control flow in tests is a taste call.
    pub fn default_enabled(self) -> bool {
        !matches!(self, Self::ControlFlow)
    }
}

/// One test-quality site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// The shape found.
    pub kind: Kind,
    /// The test name, call or construct, as byte offsets in the scanned text.
    pub range: TextRange,
    /// 1-based line where the site starts.
    pub line: usize,
    /// Whether the syntax alone decides it; an Unknown site is Unresolved, never a hit.
    pub certainty: Certainty,
    /// What was found: the test name, the call path, or the construct kind.
    pub detail: String,
}

/// The result of one scan: the sites, and the rules that could not be decided.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// Sites in source order.
    pub sites: Vec<Site>,
    /// Kinds the language has no test roles for: Unresolved, never clean.
    pub unresolved: Vec<Kind>,
}

/// True when `language` has the test roles the TESTQ rules need.
pub fn has_test_roles(language: Language) -> bool {
    Lang::from_testq(language).is_some()
}

/// One test function found in the file.
struct Test<'t> {
    func: Node<'t>,
    /// The node a finding points at, and its display name.
    name_node: Node<'t>,
    name: String,
    /// Attribute or decorator text, for exemptions.
    marks: String,
    skipped: bool,
    /// Rust `should_panic` or a `Result` return: the test fails by other means.
    exempt: bool,
    /// A Python test class with bases that may hide helper methods.
    class_open: bool,
}

fn attr_name(item: &str) -> String {
    let inner = item
        .trim()
        .trim_start_matches("#[")
        .trim_end_matches(']')
        .trim();
    let head = inner
        .split(|c: char| c == '(' || c == '=' || c.is_whitespace())
        .next()
        .unwrap_or_default();
    head.rsplit("::").next().unwrap_or_default().to_owned()
}

fn rust_test<'t>(cx: &Ctx<'t>, f: Node<'t>) -> Option<Test<'t>> {
    let mut attrs = Vec::new();
    let mut prev = f.prev_sibling();
    while let Some(p) = prev {
        match p.kind() {
            "attribute_item" => attrs.push(text(p, cx.src).to_owned()),
            "line_comment" | "block_comment" => {}
            _ => break,
        }
        prev = p.prev_sibling();
    }
    let names: Vec<String> = attrs.iter().map(|a| attr_name(a)).collect();
    if !names.iter().any(|n| RUST_TEST_ATTRS.contains(&n.as_str())) {
        return None;
    }
    let returns_result = f
        .child_by_field_name("return_type")
        .is_some_and(|r| text(r, cx.src).contains("Result"));
    let name_node = f.child_by_field_name("name").unwrap_or(f);
    Some(Test {
        func: f,
        name_node,
        name: text(name_node, cx.src).to_owned(),
        marks: attrs.join("\n"),
        skipped: names.iter().any(|n| n == "ignore"),
        exempt: returns_result || names.iter().any(|n| n == "should_panic"),
        class_open: false,
    })
}

fn py_test<'t>(cx: &Ctx<'t>, f: Node<'t>) -> Option<Test<'t>> {
    let name = text(f.child_by_field_name("name")?, cx.src);
    let outer = match f.parent() {
        Some(p) if p.kind() == "decorated_definition" => p,
        _ => f,
    };
    let marks: Vec<String> = children(outer)
        .into_iter()
        .filter(|c| c.kind() == "decorator")
        .map(|c| text(c, cx.src).to_owned())
        .collect();
    let class_open = match outer.parent() {
        Some(block) if block.kind() == "block" => {
            let class = block.parent().filter(|c| c.kind() == "class_definition")?;
            let bases: Vec<&str> = class
                .child_by_field_name("superclasses")
                .map(|s| {
                    children(s)
                        .into_iter()
                        .filter(Node::is_named)
                        .map(|b| text(b, cx.src))
                        .collect()
                })
                .unwrap_or_default();
            let cname = text(class.child_by_field_name("name")?, cx.src);
            let is_case = bases.iter().any(|b| b.contains("TestCase"));
            if !(cname.starts_with("Test") || is_case) || !name.starts_with("test") {
                return None;
            }
            bases
                .iter()
                .any(|b| !CLOSED_BASES.contains(&b.rsplit('.').next().unwrap_or_default()))
        }
        Some(m) if m.kind() == "module" => {
            if !name.starts_with("test") {
                return None;
            }
            false
        }
        _ => return None,
    };
    let skipped = marks.iter().any(|m| {
        let head = m
            .trim_start_matches('@')
            .split('(')
            .next()
            .unwrap_or_default();
        head.trim().rsplit('.').next() == Some("skip")
    });
    let name_node = f.child_by_field_name("name")?;
    Some(Test {
        func: f,
        name_node,
        name: name.to_owned(),
        marks: marks.join("\n"),
        skipped,
        exempt: false,
        class_open,
    })
}

/// Call roots that declare a JS/TS test.
const JS_TEST_ROOTS: &[&str] = &["it", "test", "specify", "xit", "xtest", "xspecify"];

/// Call roots that group JS/TS tests; an `x` prefix on any of them marks the suite skipped.
const JS_SUITE_ROOTS: &[&str] = &["describe", "suite", "context"];

/// Modifiers that keep a call a test declaration (`it.only`, `test.concurrent.each(..)(..)`).
const JS_MODIFIERS: &[&str] = &[
    "only",
    "skip",
    "todo",
    "concurrent",
    "each",
    "fails",
    "failing",
    "sequential",
    "serial",
];

/// The root name and modifiers of a call chain such as `it.skip.each([..])`.
fn js_chain(cx: &Ctx<'_>, mut n: Node<'_>) -> Option<(String, Vec<String>)> {
    let mut mods = Vec::new();
    loop {
        match n.kind() {
            "call_expression" => n = n.child_by_field_name("function")?,
            "member_expression" => {
                mods.push(text(n.child_by_field_name("property")?, cx.src).to_owned());
                n = n.child_by_field_name("object")?;
            }
            "identifier" => return Some((text(n, cx.src).to_owned(), mods)),
            _ => return None,
        }
    }
}

/// True when a suite call (`describe.skip(..)` or an x-prefixed root) skips its tests.
fn js_suite_skips(cx: &Ctx<'_>, call: Node<'_>) -> bool {
    js_chain(cx, call).is_some_and(|(root, mods)| {
        let base = root.strip_prefix('x');
        let prefixed = base.is_some_and(|b| JS_SUITE_ROOTS.contains(&b));
        prefixed
            || (JS_SUITE_ROOTS.contains(&root.as_str())
                && mods.iter().any(|m| m == "skip" || m == "todo"))
    })
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
fn js_test<'t>(cx: &Ctx<'t>, call: Node<'t>) -> Option<Test<'t>> {
    let (root, mods) = js_chain(cx, call.child_by_field_name("function")?)?;
    if !JS_TEST_ROOTS.contains(&root.as_str())
        || !mods.iter().all(|m| JS_MODIFIERS.contains(&m.as_str()))
    {
        return None;
    }
    let args = children(call.child_by_field_name("arguments")?);
    let func = js_callback(&args)?;
    let name_node = js_title(&args).unwrap_or(call);
    let skipped = root.starts_with('x')
        || mods.iter().any(|m| m == "skip" || m == "todo")
        || in_skipped_suite(cx, call);
    Some(Test {
        func,
        name_node,
        name: text(name_node, cx.src)
            .trim_matches(['"', '\'', '`'])
            .to_owned(),
        marks: String::new(),
        skipped,
        exempt: false,
        class_open: false,
    })
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The test body: the last named argument when it is a function.
fn js_callback<'t>(args: &[Node<'t>]) -> Option<Node<'t>> {
    args.iter()
        .rev()
        .find(|a| a.is_named())
        .filter(|a| {
            matches!(
                a.kind(),
                "arrow_function" | "function_expression" | "function"
            )
        })
        .copied()
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The first string argument, which titles the test.
fn js_title<'t>(args: &[Node<'t>]) -> Option<Node<'t>> {
    args.iter()
        .find(|a| a.kind() == "string" || a.kind() == "template_string")
        .copied()
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// True when an enclosing suite call skips its tests.
fn in_skipped_suite(cx: &Ctx<'_>, call: Node<'_>) -> bool {
    let mut up = call.parent();
    while let Some(p) = up {
        if p.kind() == "call_expression" && js_suite_skips(cx, p) {
            return true;
        }
        up = p.parent();
    }
    false
}

/// C# attributes that make a method a test.
const CS_TEST_ATTRS: &[&str] = &[
    "Test",
    "TestCase",
    "TestCaseSource",
    "Theory",
    "Fact",
    "TestMethod",
    "DataTestMethod",
    "Property",
];

/// The attribute names (`Fact`, `Ignore`, without `Attribute` or a namespace) on `n`.
fn cs_attrs(cx: &Ctx<'_>, n: Node<'_>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for list in children(n)
        .into_iter()
        .filter(|c| c.kind() == "attribute_list")
    {
        for a in children(list)
            .into_iter()
            .filter(|c| c.kind() == "attribute")
        {
            let full = text(a, cx.src).to_owned();
            let head = full.split('(').next().unwrap_or_default().trim();
            let head = head.rsplit('.').next().unwrap_or_default();
            let head = head.strip_suffix("Attribute").unwrap_or(head);
            out.push((head.to_owned(), full));
        }
    }
    out
}

fn cs_test<'t>(cx: &Ctx<'t>, m: Node<'t>) -> Option<Test<'t>> {
    let attrs = cs_attrs(cx, m);
    if !attrs
        .iter()
        .any(|(n, _)| CS_TEST_ATTRS.contains(&n.as_str()))
    {
        return None;
    }
    let class =
        std::iter::successors(m.parent(), Node::parent).find(|p| p.kind() == "class_declaration");
    let class_attrs = class.map(|c| cs_attrs(cx, c)).unwrap_or_default();
    let ignored = |a: &[(String, String)]| a.iter().any(|(n, _)| n == "Ignore" || n == "Explicit");
    let skip_arg = attrs
        .iter()
        .any(|(n, full)| matches!(n.as_str(), "Fact" | "Theory") && full.contains("Skip"));
    let exempt = attrs
        .iter()
        .any(|(n, full)| n == "ExpectedException" || full.contains("ExpectedResult"));
    let class_open = class.is_some_and(|c| {
        let partial = children(c)
            .iter()
            .any(|k| k.kind() == "modifier" && text(*k, cx.src) == "partial");
        let bases = children(c).into_iter().find(|k| k.kind() == "base_list");
        let inherits = bases.is_some_and(|b| {
            children(b).into_iter().filter(Node::is_named).any(|t| {
                let t = text(t, cx.src).rsplit('.').next().unwrap_or_default();
                let mut ch = t.chars();
                let iface = ch.next() == Some('I') && ch.next().is_some_and(char::is_uppercase);
                !iface && t != "object"
            })
        });
        partial || inherits
    });
    let name_node = m.child_by_field_name("name")?;
    Some(Test {
        func: m,
        name_node,
        name: text(name_node, cx.src).to_owned(),
        marks: attrs
            .iter()
            .map(|(_, f)| f.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        skipped: ignored(&attrs) || ignored(&class_attrs) || skip_arg,
        exempt,
        class_open,
    })
}

// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
/// The C or C++ test the function `f` is: a macro header rewritten to `void f()` at the start of
/// `f`, or a plain function a framework convention (Unity `test_*`) or registration (cmocka) names.
fn c_test<'t>(cx: &Ctx<'t>, f: Node<'t>) -> Option<Test<'t>> {
    let body = f.child_by_field_name("body")?;
    let declared = ctx::c_declared_name(f, cx.src);
    let case = cx.c_cases.iter().find(|c| {
        if c.function {
            f.start_byte() <= c.start
                && c.start < body.start_byte()
                && declared.as_deref() == Some(c.name.as_str())
        } else {
            c.start == f.start_byte()
        }
    })?;
    let name_node = if case.function {
        f.child_by_field_name("declarator").unwrap_or(f)
    } else {
        f.child_by_field_name("type").unwrap_or(f)
    };
    Some(Test {
        func: f,
        name_node,
        name: case.name.clone(),
        marks: String::new(),
        skipped: case.skipped,
        exempt: case.expected_failure,
        class_open: case.fixture,
    })
}

// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
/// `text` with each macro test header (`TEST_F(Suite, Name)`) rewritten to `void f()`, padded with
/// spaces to the same length so every offset and line number is unchanged, and so the grammar and
/// the model see a function. Returns the headers it could not rewrite (shorter than `void f()`, or
/// split by a line break in their first bytes).
fn c_rewrite(text: &str, cases: &[gob_symbols::CTestCase]) -> (String, Vec<usize>) {
    const HEAD: &[u8; 8] = b"void f()";
    let mut bytes = text.as_bytes().to_vec();
    let mut left = Vec::new();
    for c in cases.iter().filter(|c| !c.function) {
        let (from, to) = (c.start, c.header_end);
        if to - from < HEAD.len() || bytes[from..from + HEAD.len()].contains(&b'\n') {
            left.push(c.start);
            continue;
        }
        for b in &mut bytes[from..to] {
            if *b != b'\n' && *b != b'\r' {
                *b = b' ';
            }
        }
        bytes[from..from + HEAD.len()].copy_from_slice(HEAD);
    }
    match String::from_utf8(bytes) {
        Ok(s) => (s, left),
        Err(_) => (text.to_owned(), cases.iter().map(|c| c.start).collect()),
    }
}

fn discover<'t>(cx: &Ctx<'t>, n: Node<'t>, out: &mut Vec<Test<'t>>) {
    let found = match (cx.lang, n.kind()) {
        (Lang::Rust, "function_item") => rust_test(cx, n),
        (Lang::Python, "function_definition") => py_test(cx, n),
        (Lang::Script, "call_expression") => js_test(cx, n),
        (Lang::CSharp, "method_declaration") => cs_test(cx, n),
        (Lang::C, "function_definition") => c_test(cx, n),
        _ => None,
    };
    out.extend(found);
    for c in children(n) {
        discover(cx, c, out);
    }
}

/// The outermost control-flow constructs of `n`, not descending into nested functions.
fn control_flow<'t>(lang: Lang, n: Node<'t>, out: &mut Vec<Node<'t>>) {
    let kinds: &[&str] = match lang {
        Lang::Rust => &[
            "if_expression",
            "for_expression",
            "while_expression",
            "loop_expression",
            "match_expression",
        ],
        Lang::Python => &[
            "if_statement",
            "for_statement",
            "while_statement",
            "match_statement",
        ],
        Lang::Script => &[
            "if_statement",
            "for_statement",
            "for_in_statement",
            "while_statement",
            "do_statement",
            "switch_statement",
            "ternary_expression",
            "try_statement",
        ],
        Lang::C => &[
            "if_statement",
            "for_statement",
            "for_range_loop",
            "while_statement",
            "do_statement",
            "switch_statement",
            "conditional_expression",
            "try_statement",
        ],
        Lang::CSharp => &[
            "if_statement",
            "for_statement",
            "foreach_statement",
            "while_statement",
            "do_statement",
            "switch_statement",
            "switch_expression",
            "conditional_expression",
            "try_statement",
        ],
    };
    if kinds.contains(&n.kind()) {
        out.push(n);
        return;
    }
    if matches!(
        n.kind(),
        "function_item"
            | "function_definition"
            | "function_declaration"
            | "function_expression"
            | "function"
            | "generator_function"
            | "generator_function_declaration"
            | "arrow_function"
            | "method_definition"
            | "local_function_statement"
            | "lambda_expression"
            | "anonymous_method_expression"
    ) {
        return;
    }
    for c in children(n) {
        control_flow(lang, c, out);
    }
}

// frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
/// Every test-quality site of `text` parsed as `language`, in source order.
///
/// A language without test roles yields no sites and lists every kind as unresolved. Python
/// module-level `test*` functions count as tests; use [`gob_symbols::is_test_path`] to decide whether to scan
/// a file at all.
///
/// # Errors
///
/// [`ScanError`] when the file does not parse.
#[allow(clippy::too_many_lines)] // one pass: discover, judge, report
pub fn scan(language: Language, text: &str) -> Result<Report, ScanError> {
    let Some(lang) = Lang::from_testq(language) else {
        tracing::debug!(language = language.name(), "test roles missing: unresolved");
        return Ok(Report {
            sites: Vec::new(),
            unresolved: vec![Kind::NoAssertion, Kind::Nondeterminism, Kind::ControlFlow],
        });
    };
    // frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
    // C and C++ tests are macro invocations the grammar cannot read: scan lexically, then show the
    // grammar and the model a function of the same length in place of each macro header.
    let (c_cases, mut unplaced) = if lang == Lang::C {
        let found = gob_symbols::c_test_scan(text);
        let unknown = found
            .unknown
            .iter()
            .map(|u| (u.start, u.macro_name.len(), u.macro_name.clone()))
            .collect::<Vec<_>>();
        (found.cases, unknown)
    } else {
        (Vec::new(), Vec::new())
    };
    let (source, unwritten) = if lang == Lang::C {
        c_rewrite(text, &c_cases)
    } else {
        (text.to_owned(), Vec::new())
    };
    let text = source.as_str();
    let tree = match parse(language, text, &ParseLimits::default()) {
        ParseResult::Parsed(tree) => tree,
        ParseResult::Unresolved(u) => return Err(ScanError::Parse(u.reason.to_string())),
    };
    let root = tree.root();
    let mut cx = Ctx::build(lang, root, text);
    cx.c_cases = c_cases;
    let spans = model::function_spans(language, text)?;
    let mut tests = Vec::new();
    discover(&cx, root, &mut tests);
    tests.retain(|t| {
        let kept = model::covers(&spans, t.func.start_byte(), t.func.end_byte());
        if !kept {
            tracing::trace!(test = %t.name, "testq: tree test has no model function unit");
        }
        kept
    });

    // A declaration no test was built for (a header too short to rewrite, a function the model does
    // not cover) is not a pass: it is reported Unknown below.
    for c in cx.c_cases.iter().filter(|c| {
        !tests
            .iter()
            .any(|t| t.func.start_byte() <= c.start && c.start < t.func.end_byte())
    }) {
        unplaced.push((c.start, c.macro_name.len(), c.macro_name.clone()));
    }
    unplaced.extend(unwritten.iter().map(|s| (*s, 1, String::new())));
    let mut sites = Vec::new();
    let mut push = |kind, node: Node<'_>, certainty, detail: String| {
        sites.push(Site {
            kind,
            range: tree.node_range(&node),
            line: node.start_position().row + 1,
            certainty,
            detail,
        });
    };
    for t in tests.iter().filter(|t| !t.skipped) {
        let (name_node, name) = (t.name_node, t.name.clone());
        if !t.exempt {
            let verdict = assert::Resolver::new(&cx, t.class_open).function(t.func, 0);
            match verdict {
                assert::Verdict::No => {
                    push(
                        Kind::NoAssertion,
                        name_node,
                        Certainty::Certain,
                        name.clone(),
                    );
                }
                assert::Verdict::Unknown => {
                    push(
                        Kind::NoAssertion,
                        name_node,
                        Certainty::Unknown,
                        name.clone(),
                    );
                }
                assert::Verdict::Asserts => {}
            }
        }
        for h in nondet::find(&cx, t.func, &t.marks, root) {
            push(Kind::Nondeterminism, h.node, Certainty::Certain, h.detail);
        }
        if let Some(body) = t.func.child_by_field_name("body") {
            let mut flow = Vec::new();
            control_flow(lang, body, &mut flow);
            for n in flow {
                push(
                    Kind::ControlFlow,
                    n,
                    Certainty::Certain,
                    n.kind().to_owned(),
                );
            }
        }
    }
    for (start, len, name) in unplaced {
        let end = (start + len).min(text.len());
        let Some(node) = root.descendant_for_byte_range(start, end) else {
            continue;
        };
        for kind in [Kind::NoAssertion, Kind::Nondeterminism] {
            push(kind, node, Certainty::Unknown, name.clone());
        }
    }
    sites.sort_by_key(|s| (s.range.start(), s.kind));
    sites.dedup();
    tracing::debug!(
        language = language.name(),
        tests = tests.len(),
        sites = sites.len(),
        "testq sites scanned"
    );
    // Every language with test roles has vocabulary for all three kinds.
    let unresolved = Vec::new();
    Ok(Report { sites, unresolved })
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn every_adapter_language_scans_without_error() {
        for language in Language::ALL {
            scan(language, "x = 1\n").unwrap_or_else(|e| panic!("{}: {e}", language.name()));
        }
    }

    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn rust_test_is_found_through_the_model() {
        let r = scan(Language::Rust, "#[test]\nfn t() { let x = 1; }\n").expect("parses");
        assert_eq!(r.sites.len(), 1);
        assert_eq!(r.sites[0].kind, Kind::NoAssertion);
    }

    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn decorated_python_test_is_found_through_the_model() {
        let r = scan(Language::Python, "@d\ndef test_a():\n    x = 1\n").expect("parses");
        assert_eq!(r.sites.len(), 1);
        assert_eq!(r.sites[0].kind, Kind::NoAssertion);
    }

    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn script_test_is_found_through_the_model() {
        let r = scan(Language::TypeScript, "it('a', () => { const x = 1; });\n").expect("parses");
        assert_eq!(r.sites.len(), 1);
        assert_eq!(r.sites[0].kind, Kind::NoAssertion);
    }

    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn csharp_test_is_found_through_the_model() {
        let src = "class T { [Fact] public void A() { var x = 1; } }\n";
        let r = scan(Language::CSharp, src).expect("parses");
        assert_eq!(r.sites.len(), 1);
        assert_eq!(r.sites[0].kind, Kind::NoAssertion);
    }

    // frob:ticket 01M9Y82GHYDJY4A7PKB921RYPN
    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn an_aliased_std_assert_macro_counts() {
        let aliased = "use std::assert_eq as same;\n#[test]\nfn t() { same!(1, 1); }\n";
        let r = scan(Language::Rust, aliased).expect("parses");
        assert!(
            r.sites.iter().all(|s| s.kind != Kind::NoAssertion),
            "{:?}",
            r.sites
        );
    }

    // frob:ticket 01M9Y82GHYDJY4A7PKB921RYPN
    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn an_unplaced_macro_name_stays_as_written() {
        let unknown = "#[test]\nfn t() { same!(1, 1); }\n";
        let r = scan(Language::Rust, unknown).expect("parses");
        assert_eq!(r.sites.len(), 1);
        assert_eq!(r.sites[0].kind, Kind::NoAssertion);
    }

    fn c_sites(language: Language, src: &str, kind: Kind) -> Vec<Site> {
        let r = scan(language, src).expect("parses");
        r.sites.into_iter().filter(|s| s.kind == kind).collect()
    }

    // frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn gtest_without_an_assertion_is_a_certain_hit() {
        let src = "#include <gtest/gtest.h>\nTEST(Suite, Empty) { int x = 1; }\n";
        for language in [Language::Cpp, Language::C] {
            let sites = c_sites(language, src, Kind::NoAssertion);
            assert_eq!(sites.len(), 1, "{language:?}: {sites:?}");
            assert_eq!(sites[0].certainty, Certainty::Certain);
        }
    }

    // frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn gtest_catch2_doctest_and_boost_assertions_are_clean() {
        let src = "#include <gtest/gtest.h>\n\
            TEST(A, B) { EXPECT_EQ(1, 1); }\n\
            TEST_CASE(\"c\") { REQUIRE(1 == 1); }\n\
            BOOST_AUTO_TEST_CASE(d) { BOOST_CHECK(true); }\n";
        let sites = c_sites(Language::Cpp, src, Kind::NoAssertion);
        assert!(sites.is_empty(), "{sites:?}");
    }

    // frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn unity_functions_are_read_as_tests() {
        let unity = "#include \"unity.h\"\nvoid test_a(void) { int x = 1; }\nvoid test_b(void) { TEST_ASSERT_EQUAL(1, 1); }\n";
        let sites = c_sites(Language::C, unity, Kind::NoAssertion);
        assert_eq!(sites.len(), 1, "{sites:?}");
    }

    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn cmocka_functions_are_read_as_tests() {
        let cmocka = "#include <cmocka.h>\nstatic void t(void **s) { assert_int_equal(1, 1); }\nint main(void) { const struct CMUnitTest ts[] = { cmocka_unit_test(t) }; return 0; }\n";
        let sites = c_sites(Language::C, cmocka, Kind::NoAssertion);
        assert!(sites.is_empty(), "{sites:?}");
    }

    // frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn an_unknown_test_macro_is_unknown_never_clean() {
        let src = "#include <gtest/gtest.h>\nMY_FANCY_TEST(Suite, Name) { int x = 1; }\n";
        let r = scan(Language::Cpp, src).expect("parses");
        assert!(!r.sites.is_empty(), "silent pass");
        assert!(
            r.sites.iter().all(|s| s.certainty == Certainty::Unknown),
            "{:?}",
            r.sites
        );
    }

    // frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
    // frob:tests crates/grimble-lints/src/testq.rs::scan
    #[test]
    fn a_c_test_with_a_sleep_is_a_nondeterminism_hit() {
        let src = "#include <gtest/gtest.h>\nTEST(A, B) { sleep(2); EXPECT_TRUE(true); }\n";
        let sites = c_sites(Language::Cpp, src, Kind::Nondeterminism);
        assert_eq!(sites.len(), 1, "{sites:?}");
    }
}
