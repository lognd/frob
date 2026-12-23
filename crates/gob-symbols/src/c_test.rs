//! C and C++ test detection: which functions are tests, and by which framework.
//!
//! The C family has no test attribute. A test is a macro invocation that expands to a function
//! (`TEST(Suite, Name) { .. }`, `TEST_CASE("name") { .. }`), a plain function by a framework's
//! naming convention (Unity `void test_x(void)`), or a function registered in a table (cmocka
//! `cmocka_unit_test(f)`). The grammar does not see through the macro, so [`c_test_scan`] reads the
//! file lexically (comments, strings and preprocessor lines skipped) and reports each declaration
//! with its offsets; [`c_test`] then answers for one [`SymbolRecord`].
//!
//! | Framework | Declarations read |
//! | --- | --- |
//! | `GoogleTest` | `TEST`, `TEST_F`, `TEST_P`, `TYPED_TEST`, `TYPED_TEST_P` |
//! | Catch2, doctest | `TEST_CASE`, `TEST_CASE_METHOD`, `TEMPLATE_TEST_CASE*`, `SCENARIO*`, `TEST_CASE_FIXTURE`, `TEST_CASE_TEMPLATE` |
//! | Boost.Test | `BOOST_AUTO_TEST_CASE`, `BOOST_FIXTURE_TEST_CASE`, `BOOST_AUTO_TEST_CASE_TEMPLATE`, `BOOST_DATA_TEST_CASE` |
//! | Unity | `void test*(..)` in a file that includes `unity.h`; `TEST(group, name)` with `unity_fixture.h` |
//! | `CppUTest` | `TEST(group, name)` with a `CppUTest/` include |
//! | cmocka | a function named in `cmocka_unit_test*(name, ..)` or `unit_test*(name)` |
//!
//! A macro that reads as a test declaration (`TEST` in an all-caps name, followed by arguments and a
//! `{` body) but is in no table above is reported in [`CTestScan::unknown`], never silently ignored:
//! a consumer treats it as Unresolved. Suite and registration macros that are known not to declare
//! a test (`BOOST_AUTO_TEST_SUITE`, `TEST_GROUP`, `INSTANTIATE_TEST_SUITE_P`, ..) are skipped.
//!
//! `CMake`'s `CTest` is read by [`cmake_tests`]: `add_test(NAME n COMMAND ..)`, `add_test(n cmd ..)`
//! and the `*_discover_tests(target)` helpers of `GoogleTest`, Catch2 and doctest.

// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ

use crate::model::{SymbolKind, SymbolRecord};
use crate::{is_c_path, is_cpp_path};

/// The test framework a C or C++ test belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CTestFramework {
    /// `GoogleTest` (`gtest/gtest.h`).
    GoogleTest,
    /// Catch2 (`catch2/..`, `catch.hpp`).
    Catch2,
    /// doctest (`doctest/doctest.h`).
    Doctest,
    /// Boost.Test (`boost/test/..`).
    Boost,
    /// Unity (`unity.h`, `unity_fixture.h`).
    Unity,
    /// `CppUTest` (`CppUTest/..`).
    CppUTest,
    /// cmocka (`cmocka.h`).
    Cmocka,
}

/// One test declaration found by [`c_test_scan`].
#[allow(clippy::struct_excessive_bools)] // independent facts about one declaration
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CTestCase {
    /// The declaring macro (`TEST_F`), or `void` for a test written as a plain function.
    pub macro_name: String,
    /// The test's name: `Suite.Name` for gtest-style macros, the first string argument (or first
    /// argument) otherwise, the function name for a plain function.
    pub name: String,
    /// The framework, from the file's includes first and the macro second.
    pub framework: CTestFramework,
    /// Byte offset of the macro (or of `void`) that starts the declaration.
    pub start: usize,
    /// Byte offset just past the `)` closing the macro arguments; `start` for a plain function.
    pub header_end: usize,
    /// Byte offset of the `{` opening the body.
    pub body_start: usize,
    /// The test is disabled (`DISABLED_` prefix, a `[.]` or `[!hide]` tag, `skip`, `disabled`).
    pub skipped: bool,
    /// The test is expected to fail (`[!shouldfail]`, `[!mayfail]`, `should_fail`, `expected_failures`).
    pub expected_failure: bool,
    /// The body may call helpers of a fixture class declared elsewhere (`TEST_F`, `TEST_CASE_METHOD`).
    pub fixture: bool,
    /// A plain function (Unity, cmocka) rather than a macro invocation.
    pub function: bool,
}

/// A construct that reads as a test declaration but is not in the vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CTestUnknown {
    /// The macro name as written.
    pub macro_name: String,
    /// Byte offset of the macro.
    pub start: usize,
}

/// Everything [`c_test_scan`] found in one file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CTestScan {
    /// Test declarations in source order.
    pub cases: Vec<CTestCase>,
    /// Test-looking constructs the vocabulary does not place; a consumer reports them Unresolved.
    pub unknown: Vec<CTestUnknown>,
}

/// A C or C++ test read from a symbol: its id (`Suite.Name`) and framework.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CTest {
    /// The runner's name for the test (the `--gtest_filter` form for `GoogleTest`).
    pub id: String,
    /// The framework.
    pub framework: CTestFramework,
}

/// Macros that declare a test by (suite, name) argument pair.
const PAIR_MACROS: &[&str] = &["TEST", "TEST_F", "TEST_P", "TYPED_TEST", "TYPED_TEST_P"];

/// Macros that declare a Catch2 or doctest case.
const CASE_MACROS: &[&str] = &[
    "TEST_CASE",
    "TEST_CASE_METHOD",
    "TEST_CASE_FIXTURE",
    "TEST_CASE_TEMPLATE",
    "TEMPLATE_TEST_CASE",
    "TEMPLATE_TEST_CASE_SIG",
    "TEMPLATE_TEST_CASE_METHOD",
    "TEMPLATE_TEST_CASE_METHOD_SIG",
    "TEMPLATE_PRODUCT_TEST_CASE",
    "TEMPLATE_LIST_TEST_CASE",
    "SCENARIO",
    "SCENARIO_METHOD",
];

/// Macros that declare a Boost.Test case.
const BOOST_MACROS: &[&str] = &[
    "BOOST_AUTO_TEST_CASE",
    "BOOST_FIXTURE_TEST_CASE",
    "BOOST_AUTO_TEST_CASE_TEMPLATE",
    "BOOST_DATA_TEST_CASE",
    "BOOST_DATA_TEST_CASE_F",
];

/// Macros whose first argument is a fixture, so the body reaches helpers declared elsewhere.
const FIXTURE_MACROS: &[&str] = &[
    "TEST_F",
    "TEST_P",
    "TYPED_TEST",
    "TYPED_TEST_P",
    "TEST_CASE_METHOD",
    "TEST_CASE_FIXTURE",
    "TEMPLATE_TEST_CASE_METHOD",
    "TEMPLATE_TEST_CASE_METHOD_SIG",
    "SCENARIO_METHOD",
    "BOOST_FIXTURE_TEST_CASE",
    "BOOST_DATA_TEST_CASE_F",
];

/// Test-named macros that open a suite, a group or a registration, never a test.
const STRUCTURAL_MACROS: &[&str] = &[
    "BOOST_AUTO_TEST_SUITE",
    "BOOST_FIXTURE_TEST_SUITE",
    "BOOST_AUTO_TEST_SUITE_END",
    "BOOST_GLOBAL_FIXTURE",
    "BOOST_AUTO_TEST_CASE_EXPECTED_FAILURES",
    "TEST_SUITE",
    "TEST_SUITE_BEGIN",
    "TEST_SUITE_END",
    "TEST_GROUP",
    "TEST_GROUP_RUNNER",
    "TEST_SETUP",
    "TEST_TEAR_DOWN",
    "TEST_CASE_TEMPLATE_DEFINE",
    "TEST_CASE_TEMPLATE_INVOKE",
    "TEST_CASE_TEMPLATE_APPLY",
    "TEST_CASE_TEMPLATE_INSTANTIATE",
    "TYPED_TEST_SUITE",
    "TYPED_TEST_SUITE_P",
    "TYPED_TEST_CASE",
    "INSTANTIATE_TEST_SUITE_P",
    "INSTANTIATE_TEST_CASE_P",
    "INSTANTIATE_TYPED_TEST_SUITE_P",
    "REGISTER_TYPED_TEST_SUITE_P",
    "REGISTER_TYPED_TEST_CASE_P",
];

/// Names whose first argument is the test function of a cmocka registration.
const CMOCKA_REGISTER: &[&str] = &[
    "cmocka_unit_test",
    "cmocka_unit_test_setup",
    "cmocka_unit_test_teardown",
    "cmocka_unit_test_setup_teardown",
    "cmocka_unit_test_prestate",
    "cmocka_unit_test_prestate_setup_teardown",
    "unit_test",
    "unit_test_setup",
    "unit_test_teardown",
    "unit_test_setup_teardown",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Ident,
    Punct(u8),
    Str,
    Other,
}

#[derive(Clone, Copy)]
struct Tok {
    kind: Kind,
    start: usize,
    end: usize,
}

/// The lexed form of one file: tokens (no comments, no preprocessor lines) and the include lines.
struct Lexed {
    toks: Vec<Tok>,
    includes: Vec<String>,
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

/// Index just past the raw string whose opening `"` is at `quote`, or past the whole text.
fn raw_string_end(b: &[u8], quote: usize) -> usize {
    let open = b[quote + 1..]
        .iter()
        .take(17)
        .position(|c| *c == b'(')
        .map(|p| quote + 1 + p);
    let Some(open) = open else { return quote + 1 };
    let mut close = b[quote + 1..open].to_vec();
    close.insert(0, b')');
    close.push(b'"');
    b[open..]
        .windows(close.len())
        .position(|w| w == close.as_slice())
        .map_or(b.len(), |p| open + p + close.len())
}

/// Index just past the quoted literal opening at `i` (`"` or `'`).
fn quoted_end(bytes: &[u8], at: usize) -> usize {
    let quote = bytes[at];
    let mut pos = at + 1;
    while pos < bytes.len() {
        match bytes[pos] {
            b'\\' => pos += 2,
            c if c == quote => return pos + 1,
            b'\n' => return pos,
            _ => pos += 1,
        }
    }
    bytes.len()
}

/// Index just past the preprocessor directive starting at `i` (its logical line).
fn directive_end(b: &[u8], i: usize) -> usize {
    let mut j = i;
    while j < b.len() {
        if b[j] == b'\n' {
            if j > i && b[j - 1] == b'\\' {
                j += 1;
                continue;
            }
            return j;
        }
        j += 1;
    }
    b.len()
}

fn lex(text: &str) -> Lexed {
    let b = text.as_bytes();
    let mut toks = Vec::new();
    let mut includes = Vec::new();
    let (mut i, mut line_start) = (0usize, true);
    while i < b.len() {
        let c = b[i];
        match c {
            b'\n' => {
                line_start = true;
                i += 1;
            }
            c if c.is_ascii_whitespace() => i += 1,
            b'#' if line_start => {
                let end = directive_end(b, i);
                let line = text[i..end].to_ascii_lowercase();
                if line
                    .trim_start_matches('#')
                    .trim_start()
                    .starts_with("include")
                {
                    includes.push(line);
                }
                i = end;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i = text[i + 2..].find("*/").map_or(b.len(), |p| i + 2 + p + 2);
            }
            b'"' => {
                let raw = toks.last().is_some_and(|t: &Tok| {
                    t.kind == Kind::Ident && t.end == i && text[t.start..t.end].ends_with('R')
                });
                let end = if raw {
                    raw_string_end(b, i)
                } else {
                    quoted_end(b, i)
                };
                toks.push(Tok {
                    kind: Kind::Str,
                    start: i,
                    end,
                });
                line_start = false;
                i = end;
            }
            b'\'' => {
                let end = quoted_end(b, i);
                toks.push(Tok {
                    kind: Kind::Other,
                    start: i,
                    end,
                });
                line_start = false;
                i = end;
            }
            c if c.is_ascii_digit() => {
                let start = i;
                while i < b.len()
                    && (is_ident_byte(b[i])
                        || b[i] == b'.'
                        || (b[i] == b'\'' && b.get(i + 1).is_some_and(|n| is_ident_byte(*n))))
                {
                    i += 1;
                }
                toks.push(Tok {
                    kind: Kind::Other,
                    start,
                    end: i,
                });
                line_start = false;
            }
            c if is_ident_byte(c) => {
                let start = i;
                while i < b.len() && is_ident_byte(b[i]) {
                    i += 1;
                }
                toks.push(Tok {
                    kind: Kind::Ident,
                    start,
                    end: i,
                });
                line_start = false;
            }
            c => {
                toks.push(Tok {
                    kind: Kind::Punct(c),
                    start: i,
                    end: i + 1,
                });
                line_start = false;
                i += 1;
            }
        }
    }
    Lexed { toks, includes }
}

/// Index of the token closing the `(` at `open`, or `None` when it never closes.
fn matching_paren(toks: &[Tok], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (k, t) in toks.iter().enumerate().skip(open) {
        match t.kind {
            Kind::Punct(b'(') => depth += 1,
            Kind::Punct(b')') => {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}

/// The top-level comma-separated arguments between `open` and `close`, as trimmed source text.
fn args_between<'a>(text: &'a str, toks: &[Tok], open: usize, close: usize) -> Vec<&'a str> {
    let (mut out, mut depth) = (Vec::new(), 0usize);
    let mut from = toks[open].end;
    for t in &toks[open + 1..close] {
        match t.kind {
            Kind::Punct(b'(' | b'{' | b'[') => depth += 1,
            Kind::Punct(b')' | b'}' | b']') => depth = depth.saturating_sub(1),
            Kind::Punct(b',') if depth == 0 => {
                out.push(text[from..t.start].trim());
                from = t.end;
            }
            _ => {}
        }
    }
    let last = text[from..toks[close].start].trim();
    if !last.is_empty() || !out.is_empty() {
        out.push(last);
    }
    out
}

/// The contents of a string literal written as `arg`, prefix and quotes dropped.
fn string_contents(arg: &str) -> Option<&str> {
    let open = arg.find('"')?;
    let close = arg.rfind('"')?;
    (close > open).then(|| &arg[open + 1..close])
}

/// True when `previous` tokens make the identifier at `k` a member or scoped name (`x.TEST`, `a::TEST`).
fn is_member(toks: &[Tok], k: usize) -> bool {
    let Some(p) = k.checked_sub(1).map(|p| toks[p]) else {
        return false;
    };
    match p.kind {
        Kind::Punct(b'.') => true,
        Kind::Punct(b'>') => {
            k >= 2 && toks[k - 2].kind == Kind::Punct(b'-') && toks[k - 2].end == p.start
        }
        Kind::Punct(b':') => {
            k >= 2 && toks[k - 2].kind == Kind::Punct(b':') && toks[k - 2].end == p.start
        }
        _ => false,
    }
}

fn has_include(lexed: &Lexed, needles: &[&str]) -> bool {
    lexed
        .includes
        .iter()
        .any(|l| needles.iter().any(|n| l.contains(n)))
}

/// The framework of a macro declaration, includes first.
fn framework_of(lexed: &Lexed, macro_name: &str) -> CTestFramework {
    if BOOST_MACROS.contains(&macro_name) {
        return CTestFramework::Boost;
    }
    if CASE_MACROS.contains(&macro_name) {
        return if has_include(lexed, &["doctest"]) {
            CTestFramework::Doctest
        } else {
            CTestFramework::Catch2
        };
    }
    if has_include(lexed, &["unity_fixture"]) {
        CTestFramework::Unity
    } else if has_include(lexed, &["cpputest/"]) {
        CTestFramework::CppUTest
    } else {
        CTestFramework::GoogleTest
    }
}

/// The name a macro's arguments give the test.
fn case_name(macro_name: &str, args: &[&str]) -> String {
    if PAIR_MACROS.contains(&macro_name) {
        return args
            .iter()
            .take(2)
            .map(|a| a.trim())
            .collect::<Vec<_>>()
            .join(".");
    }
    args.iter()
        .find_map(|a| string_contents(a))
        .or_else(|| args.first().copied())
        .unwrap_or_default()
        .to_owned()
}

/// True when the macro arguments mark the test disabled or expected to fail.
fn arg_marks(macro_name: &str, args: &[&str]) -> (bool, bool) {
    let joined = args.join(",");
    let lower = joined.to_ascii_lowercase();
    let skipped = (PAIR_MACROS.contains(&macro_name)
        && args.iter().any(|a| a.starts_with("DISABLED_")))
        || joined.contains("[.]")
        || joined.contains("[!hide]")
        || joined.contains("[.")
        || lower.contains("skip(")
        || lower.contains("disabled(")
        || lower.contains("::skip")
        || lower.contains("::disabled");
    let expected_failure = lower.contains("shouldfail")
        || lower.contains("mayfail")
        || lower.contains("should_fail")
        || lower.contains("may_fail")
        || lower.contains("expected_failures");
    (skipped, expected_failure)
}

/// True for an all-caps macro name that mentions `TEST` (the shape of a framework declaration macro).
fn looks_like_test_macro(name: &str) -> bool {
    name.contains("TEST")
        && name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// Names registered with cmocka in `toks`.
fn cmocka_registered<'a>(text: &'a str, toks: &[Tok]) -> Vec<&'a str> {
    let mut out = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        if t.kind == Kind::Ident
            && CMOCKA_REGISTER.contains(&&text[t.start..t.end])
            && toks.get(k + 1).is_some_and(|p| p.kind == Kind::Punct(b'('))
            && let Some(n) = toks.get(k + 2)
            && n.kind == Kind::Ident
        {
            out.push(&text[n.start..n.end]);
        }
    }
    out
}

/// Every test declaration of the C or C++ source `text`, and every test-looking construct it cannot place.
///
/// Comments, string literals and preprocessor lines are skipped, so a test macro named in a
/// comment or a string is not a declaration. A declaration needs the `MACRO(args) {` shape.
// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
pub fn c_test_scan(text: &str) -> CTestScan {
    let lexed = lex(text);
    let toks = &lexed.toks;
    let unity = has_include(&lexed, &["unity.h", "unity_fixture.h", "unity_internals.h"]);
    let registered = if has_include(&lexed, &["cmocka.h"]) {
        cmocka_registered(text, toks)
    } else {
        Vec::new()
    };
    let mut scan = CTestScan::default();
    for (k, t) in toks.iter().enumerate() {
        if t.kind != Kind::Ident || is_member(toks, k) {
            continue;
        }
        let name = &text[t.start..t.end];
        // A plain function: `void name(..) {` for Unity by convention, cmocka by registration.
        if name == "void"
            && let (Some(f), Some(open)) = (toks.get(k + 1), toks.get(k + 2))
            && f.kind == Kind::Ident
            && open.kind == Kind::Punct(b'(')
            && let Some(close) = matching_paren(toks, k + 2)
            && toks
                .get(close + 1)
                .is_some_and(|b| b.kind == Kind::Punct(b'{'))
        {
            let fname = &text[f.start..f.end];
            let unity_test = unity && fname.len() >= 4 && fname[..4].eq_ignore_ascii_case("test");
            let cmocka_test = registered.contains(&fname);
            if unity_test || cmocka_test {
                scan.cases.push(CTestCase {
                    macro_name: "void".to_owned(),
                    name: fname.to_owned(),
                    framework: if cmocka_test {
                        CTestFramework::Cmocka
                    } else {
                        CTestFramework::Unity
                    },
                    start: t.start,
                    header_end: t.start,
                    body_start: toks[close + 1].start,
                    skipped: false,
                    expected_failure: false,
                    fixture: false,
                    function: true,
                });
            }
            continue;
        }
        let known = PAIR_MACROS.contains(&name)
            || CASE_MACROS.contains(&name)
            || BOOST_MACROS.contains(&name);
        if !known && !looks_like_test_macro(name) {
            continue;
        }
        if !toks.get(k + 1).is_some_and(|p| p.kind == Kind::Punct(b'(')) {
            continue;
        }
        let Some(close) = matching_paren(toks, k + 1) else {
            continue;
        };
        let Some(body) = toks.get(close + 1).filter(|b| b.kind == Kind::Punct(b'{')) else {
            continue;
        };
        if STRUCTURAL_MACROS.contains(&name) {
            continue;
        }
        let args = args_between(text, toks, k + 1, close);
        if !known || args.iter().all(|a| a.is_empty()) {
            scan.unknown.push(CTestUnknown {
                macro_name: name.to_owned(),
                start: t.start,
            });
            continue;
        }
        let (skipped, expected_failure) = arg_marks(name, &args);
        scan.cases.push(CTestCase {
            macro_name: name.to_owned(),
            name: case_name(name, &args),
            framework: framework_of(&lexed, name),
            start: t.start,
            header_end: toks[close].end,
            body_start: body.start,
            skipped,
            expected_failure,
            fixture: FIXTURE_MACROS.contains(&name),
            function: false,
        });
    }
    tracing::debug!(
        cases = scan.cases.len(),
        unknown = scan.unknown.len(),
        "c test scan"
    );
    scan
}

/// True when `text` declares a C or C++ test or a test-looking construct, so a file is a test file
/// by content and not by path alone.
// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
pub fn is_c_test_text(text: &str) -> bool {
    let s = c_test_scan(text);
    !s.cases.is_empty() || !s.unknown.is_empty()
}

/// The test `rec` is, read from the file `text`; `None` for a non-test or a symbol that is not a free function.
// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
pub fn c_test(rec: &SymbolRecord, text: &str) -> Option<CTest> {
    let path = rec.symref.path();
    if rec.kind != SymbolKind::Function || !(is_c_path(path) || is_cpp_path(path)) {
        return None;
    }
    c_test_in_span(rec, text)
}

/// The test case of `text` that starts inside the span of `rec`.
// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
fn c_test_in_span(rec: &SymbolRecord, text: &str) -> Option<CTest> {
    let (from, to) = (
        usize::try_from(u32::from(rec.span.start())).ok()?,
        usize::try_from(u32::from(rec.span.end())).ok()?,
    );
    c_test_scan(text)
        .cases
        .into_iter()
        .find(|c| c.start >= from && c.start < to)
        .map(|c| CTest {
            id: c.name,
            framework: c.framework,
        })
}

/// True when `rec` is a C or C++ test; see [`c_test`].
// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
pub fn is_c_test_fn(rec: &SymbolRecord, text: &str) -> bool {
    c_test(rec, text).is_some()
}

/// True when `path` looks like a C or C++ test file by location or name.
///
/// A source or header under `tests`, `test`, `unittest(s)`, `unit_tests` or `unit-tests`, or named
/// `test_*`, `*_test`, `*_tests`, `*_unittest`, `*Test`, `*Tests`, `*.test` or `*.spec`. Only a hint
/// for callers with no file text; [`is_c_test_text`] is the authority.
// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
pub fn is_c_test_file(path: &str) -> bool {
    if !(is_c_path(path) || is_cpp_path(path)) {
        return false;
    }
    let norm = path.replace('\\', "/");
    let mut parts: Vec<&str> = norm.split('/').collect();
    let base = parts.pop().unwrap_or_default();
    let stem = base.rsplit_once('.').map_or(base, |(s, _)| s);
    let lower = stem.to_ascii_lowercase();
    parts.iter().any(|d| {
        matches!(
            d.to_ascii_lowercase().as_str(),
            "tests" | "test" | "unittest" | "unittests" | "unit_tests" | "unit-tests"
        )
    }) || lower.starts_with("test_")
        || lower.ends_with("_test")
        || lower.ends_with("_tests")
        || lower.ends_with("_unittest")
        || stem_ext_is(&lower, "test")
        || stem_ext_is(&lower, "spec")
        || stem.ends_with("Test")
        || stem.ends_with("Tests")
}

/// One `CTest` registration read from a `CMake` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmakeTest {
    /// The test name for `add_test`; the target for a `*_discover_tests` helper.
    pub name: String,
    /// True for a `gtest_discover_tests`, `catch_discover_tests` or `doctest_discover_tests` call,
    /// which registers every test of the target at build time rather than one named test.
    pub discovered: bool,
}

/// True when `path` is a `CMake` file that registers `CTest` tests by name (`CMakeLists.txt`, `*.cmake`).
// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
pub fn is_cmake_path(path: &str) -> bool {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    base.eq_ignore_ascii_case("CMakeLists.txt")
        || std::path::Path::new(base)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("cmake"))
}

/// The `CTest` registrations of the `CMake` source `text`.
///
/// Reads `add_test(NAME n ..)`, the legacy `add_test(n command ..)` and the
/// `gtest_discover_tests`, `catch_discover_tests` and `doctest_discover_tests` helpers. A name that
/// is a variable reference (`${name}`) is kept as written: the registration exists, its name is not
/// known statically, and the caller must treat it as such.
// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
pub fn cmake_tests(text: &str) -> Vec<CmakeTest> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        let lower = line.to_ascii_lowercase();
        let (call, discovered) = if lower.starts_with("add_test") {
            ("add_test", false)
        } else if let Some(h) = ["gtest", "catch", "doctest"]
            .into_iter()
            .map(|p| format!("{p}_discover_tests"))
            .find(|h| lower.starts_with(h.as_str()))
        {
            (
                if h.starts_with("gtest") {
                    "gtest_discover_tests"
                } else if h.starts_with("catch") {
                    "catch_discover_tests"
                } else {
                    "doctest_discover_tests"
                },
                true,
            )
        } else {
            continue;
        };
        let rest = line[call.len()..].trim_start();
        let Some(inner) = rest.strip_prefix('(') else {
            continue;
        };
        let inner = inner.split(')').next().unwrap_or_default();
        let words: Vec<&str> = inner.split_whitespace().collect();
        let name = if discovered {
            words.first().copied()
        } else if words
            .first()
            .is_some_and(|w| w.eq_ignore_ascii_case("NAME"))
        {
            words.get(1).copied()
        } else {
            words.first().copied()
        };
        if let Some(name) = name {
            out.push(CmakeTest {
                name: name.trim_matches('"').to_owned(),
                discovered,
            });
        }
    }
    out
}

/// True when `stem` has a dotted tail equal to `tail` (`a.test`).
fn stem_ext_is(stem: &str, tail: &str) -> bool {
    stem.rsplit_once('.').is_some_and(|(_, t)| t == tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
    // frob:tests crates/gob-symbols/src/c_test.rs::c_test_scan
    #[test]
    fn a_macro_in_a_comment_or_string_is_not_a_declaration() {
        let s = c_test_scan(
            "// TEST(A, B) { }\nconst char* s = \"TEST(A, B) {\";\n/* TEST_CASE(\"x\") { } */\n",
        );
        assert!(s.cases.is_empty() && s.unknown.is_empty(), "{s:?}");
    }

    // frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
    // frob:tests crates/gob-symbols/src/c_test.rs::c_test_scan
    #[test]
    fn a_member_call_is_not_a_declaration() {
        let s = c_test_scan("void f() { if (x.TEST(1)) { } }\n");
        assert!(s.cases.is_empty() && s.unknown.is_empty(), "{s:?}");
    }
}
