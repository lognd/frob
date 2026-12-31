//! Error and panic facts for C and C++ units (D121, grmb-r2-faults.md).
//!
//! What a function can raise or return as an error, read from the body of every function the
//! [`crate::CAdapter`] folds. The mapping is deliberately conservative: C and C++ have no declared
//! error type, so no body is ever Exact. Every unit gets Bounds whose `hi` is open and whose `lo`
//! holds only what the body provably signals:
//!
//! - C++ `throw T(..)` (also `throw T{..}`, `throw ns::T(..)`) outside a `try` with a handler is a
//!   `lo` member named `T`. A throw inside a `try` that has a handler may be caught, so it only
//!   widens `hi`; a bare `throw;`, a throw of a non-constructor expression and a rethrow in a
//!   handler widen `hi` with a reason and name nothing.
//! - `errno = EIO;` and `return -EIO;` / `return EIO;` name the member `errno::EIO` (`lo`). A
//!   dynamic `errno = x;` or a `return -1;` / `return NULL;` signals an error that has no name: a
//!   reason, and `hi` stays open.
//! - `abort`, `exit`, `_Exit`, `quick_exit`, `assert`, `std::terminate` and `__builtin_trap` are
//!   panics: the ambient defect class, recorded as a `panic:` reason and never an error-set member.
//!   A throw inside a `noexcept` function is `std::terminate`, so it is a panic reason too.
//! - A `noexcept` function is a claim of the empty error set, never a proof (D121): its facts are
//!   Unknown, carrying `cpp:noexcept:claim`, for an outcome-map claim to resolve conditionally.
//! - A call is a callee that may raise: a unique same-file free function contributes its own `hi`
//!   members, anything else (a library call, a member call, a function pointer, an overload set) and
//!   every `new` widens `hi` with a reason.
//!
//! `hi` is always open because operators, constructors and destructors can throw and are not
//! resolved; an unknown construct is never read as "cannot fail".

// frob:ticket 01MAF11PZD3P7Z6PZSGBCRJHT5

use std::collections::{BTreeSet, HashMap, HashSet};

use gob_ir::Answer;
use gob_ir::error_flow::{ErrorFacts, ErrorSet};
use gob_languages::{ParseLimits, ParsedTree};
use tree_sitter::Node;

use crate::adapter::{Adapter, ConcreteTree, FileInput, FoldError, Folded};
use crate::c::CAdapter;
use crate::fold::{children, line_of, text_of};
use crate::model::SymbolKind;
use crate::python::UnitErrorFacts;
use crate::symref::Symref;

/// Functions that end the process or trap: panics, never error-set members.
const PANICS: &[&str] = &[
    "abort",
    "exit",
    "_Exit",
    "quick_exit",
    "assert",
    "terminate",
    "__builtin_trap",
    "__builtin_unreachable",
];

/// One thing a body does that matters for its error facts.
enum Site {
    /// `throw T(..)`: the type when it names one, and whether a handler may catch it.
    Throw {
        ty: Option<String>,
        guarded: bool,
        in_catch: bool,
        line: u32,
    },
    /// `errno = EXXX;` or a `return [-]EXXX;`.
    Errno(String),
    /// A signal of failure with no nameable member (`errno = x;`, `return -1;`).
    Unnamed(String, u32),
    /// A call to `name`; `local` when it can resolve to a free function of the file.
    Call {
        name: String,
        local: bool,
        line: u32,
    },
    /// A panic call.
    Panic(String),
    /// A `new` expression.
    New(u32),
}

struct Body {
    symref: Symref,
    name: String,
    free: bool,
    noexcept: bool,
    sites: Vec<Site>,
}

/// Parses `text` as C (`cpp` false) or C++ and returns the error facts of every function unit.
///
/// # Errors
///
/// Returns a [`FoldError`] when the source cannot be folded.
// frob:ticket 01MAF11PZD3P7Z6PZSGBCRJHT5
pub fn c_error_facts(
    cpp: bool,
    text: &str,
    input: &FileInput<'_>,
) -> Result<Vec<UnitErrorFacts>, FoldError> {
    let adapter = if cpp { CAdapter::cpp() } else { CAdapter::c() };
    let tree = adapter.parse(text, &ParseLimits::default());
    let ConcreteTree::Parsed(t) = &tree else {
        tracing::debug!(path = input.path, "c error facts: no parse");
        return Ok(Vec::new());
    };
    let folded = adapter.fold(&tree, input)?;
    let mut bodies = function_bodies(t, &folded, cpp);
    bodies.sort_by_key(|b| b.symref.to_string());
    Ok(unit_facts(&bodies, if cpp { "cpp" } else { "c" }))
}

/// Every function definition of the parsed tree that the fold also named, as a body.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn function_bodies(t: &ParsedTree, folded: &Folded, cpp: bool) -> Vec<Body> {
    let spans: HashMap<(usize, usize), (&Symref, SymbolKind)> = folded
        .file
        .symbols
        .iter()
        .filter(|s| matches!(s.kind, SymbolKind::Function | SymbolKind::Method))
        .map(|s| {
            let r = s.span.to_usize_range();
            ((r.start, r.end), (&s.symref, s.kind))
        })
        .collect();
    let mut bodies = Vec::new();
    let mut stack = vec![t.root()];
    while let Some(n) = stack.pop() {
        if n.kind() == "function_definition"
            && let Some((symref, kind)) = spans.get(&(n.start_byte(), n.end_byte()))
        {
            bodies.push(read_body(&t.text, n, (*symref).clone(), *kind, cpp));
        }
        stack.extend(children(n).into_iter().rev());
    }
    bodies
}

/// The error facts of each body; overloaded names are an unknown with a reason.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn unit_facts(bodies: &[Body], prefix: &'static str) -> Vec<UnitErrorFacts> {
    let flow = Flow::new(bodies, prefix);
    bodies
        .iter()
        .enumerate()
        .map(|(i, b)| {
            // Overloads fold to `f` and `f[dupN]`, and the bare name reaches only the first: no body speaks for the name, so it is a gap.
            let base = |x: &Body| {
                x.symref
                    .to_string()
                    .split("[dup")
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            };
            let overloaded = bodies.iter().filter(|o| base(o) == base(b)).count() > 1;
            let facts = if overloaded {
                ErrorFacts {
                    errors: Answer::Unknown,
                    reasons: vec![format!("{prefix}:overloaded:{}", b.name)],
                    assumed: Vec::new(),
                }
            } else {
                flow.facts_of(i)
            };
            UnitErrorFacts {
                symref: b.symref.clone(),
                facts,
            }
        })
        .collect()
}

/// The sites of one function definition.
fn read_body(text: &str, f: Node<'_>, symref: Symref, kind: SymbolKind, cpp: bool) -> Body {
    let name = symref
        .to_string()
        .rsplit("::")
        .next()
        .unwrap_or_default()
        .to_owned();
    let noexcept = cpp
        && f.child_by_field_name("declarator")
            .is_some_and(|d| has_noexcept(d));
    let mut sites = Vec::new();
    if let Some(body) = f.child_by_field_name("body") {
        walk(text, body, cpp, &mut sites);
    }
    Body {
        symref,
        name,
        free: kind == SymbolKind::Function,
        noexcept,
        sites,
    }
}

/// True when the declarator carries `noexcept` or `throw()`.
fn has_noexcept(d: Node<'_>) -> bool {
    let mut stack = vec![d];
    while let Some(n) = stack.pop() {
        match n.kind() {
            "noexcept" | "throw_specifier" => return true,
            // A nested function type (a function-pointer parameter) says nothing about this unit.
            "parameter_list" | "compound_statement" => {}
            _ => stack.extend(children(n)),
        }
    }
    false
}

/// Context of a node inside the body: under a `try` with a handler, inside a handler.
#[derive(Clone, Copy)]
struct Cx {
    guarded: bool,
    in_catch: bool,
}

fn walk(text: &str, body: Node<'_>, cpp: bool, out: &mut Vec<Site>) {
    let mut stack = vec![(
        body,
        Cx {
            guarded: false,
            in_catch: false,
        },
    )];
    while let Some((n, cx)) = stack.pop() {
        match n.kind() {
            // A lambda or nested definition is its own unit of control flow.
            "lambda_expression" | "function_definition" => continue,
            "throw_statement" | "throw_expression" if cpp => {
                out.push(Site::Throw {
                    ty: n.named_child(0).and_then(|e| thrown_type(text, e)),
                    guarded: cx.guarded,
                    in_catch: cx.in_catch,
                    line: line_of(n),
                });
            }
            "call_expression" => call_site(text, n, out),
            "new_expression" if cpp => out.push(Site::New(line_of(n))),
            "assignment_expression" => {
                if let Some(site) = errno_assignment(text, n) {
                    out.push(site);
                }
            }
            "return_statement" => {
                if let Some(site) = n.named_child(0).and_then(|e| return_code(text, e)) {
                    out.push(site);
                }
            }
            _ => {}
        }
        let handlers = matches!(n.kind(), "try_statement" | "function_try_block")
            && children(n).iter().any(|c| c.kind() == "catch_clause");
        for c in children(n).into_iter().rev() {
            let next = match c.kind() {
                "catch_clause" => Cx {
                    in_catch: true,
                    ..cx
                },
                "compound_statement" if handlers => Cx {
                    guarded: true,
                    ..cx
                },
                _ => cx,
            };
            stack.push((c, next));
        }
    }
}

/// The type a `throw` expression constructs, when it is a constructor call or brace initializer.
fn thrown_type(text: &str, e: Node<'_>) -> Option<String> {
    let ty = match e.kind() {
        "call_expression" => {
            let f = e.child_by_field_name("function")?;
            match f.kind() {
                "identifier" | "qualified_identifier" => text_of(text, f),
                "template_function" => text_of(text, f.child_by_field_name("name")?),
                _ => return None,
            }
        }
        "compound_literal_expression" => text_of(text, e.child_by_field_name("type")?),
        _ => return None,
    };
    let ty = ty.trim().trim_start_matches("::");
    (!ty.is_empty()).then(|| ty.to_owned())
}

fn call_site(text: &str, n: Node<'_>, out: &mut Vec<Site>) {
    let Some(f) = n.child_by_field_name("function") else {
        return;
    };
    let line = line_of(n);
    let (path, member) = match f.kind() {
        "identifier" | "qualified_identifier" => (text_of(text, f).trim().to_owned(), false),
        "template_function" => (
            f.child_by_field_name("name")
                .map(|x| text_of(text, x).trim().to_owned())
                .unwrap_or_default(),
            false,
        ),
        _ => (String::new(), true),
    };
    let simple = path.rsplit("::").next().unwrap_or_default();
    let std_or_bare = !path.contains("::") || path.starts_with("std::") || path.starts_with("::");
    if std_or_bare && PANICS.contains(&simple) {
        out.push(Site::Panic(simple.to_owned()));
        return;
    }
    out.push(Site::Call {
        local: !member && !path.contains("::") && f.kind() == "identifier",
        name: if member { "<member>".to_owned() } else { path },
        line,
    });
}

/// `errno = EXXX` names a member, `errno = <expr>` an unnamed failure.
// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
fn errno_assignment(text: &str, n: Node<'_>) -> Option<Site> {
    let left = n.child_by_field_name("left")?;
    if left.kind() != "identifier" || text_of(text, left) != "errno" {
        return None;
    }
    Some(errno_value(text, n, n.child_by_field_name("right")?))
}

/// The failure an `errno = <right>` assignment `n` records: a named member or an unnamed one.
// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
fn errno_value(text: &str, n: Node<'_>, right: Node<'_>) -> Site {
    if right.kind() == "identifier" && is_errno_name(text_of(text, right)) {
        return Site::Errno(text_of(text, right).to_owned());
    }
    Site::Unnamed("errno-dynamic".to_owned(), line_of(n))
}

/// `return EXXX;` / `return -EXXX;` names a member; `return -1;` / `return NULL;` does not.
fn return_code(text: &str, e: Node<'_>) -> Option<Site> {
    let (inner, negated) = match e.kind() {
        "unary_expression" if text_of(text, e).starts_with('-') => {
            (e.child_by_field_name("argument")?, true)
        }
        _ => (e, false),
    };
    match inner.kind() {
        "identifier" if is_errno_name(text_of(text, inner)) => {
            Some(Site::Errno(text_of(text, inner).to_owned()))
        }
        "number_literal"
            if (negated && text_of(text, inner).trim() == "1")
                || text_of(text, inner).trim() == "-1" =>
        {
            Some(Site::Unnamed("return:-1".to_owned(), line_of(e)))
        }
        "null" | "nullptr" => Some(Site::Unnamed("return:null".to_owned(), line_of(e))),
        "identifier" if text_of(text, inner) == "NULL" => {
            Some(Site::Unnamed("return:null".to_owned(), line_of(e)))
        }
        _ => None,
    }
}

/// `EIO`, `ENOENT`, `EAGAIN`: `E` then upper-case letters and digits, at least two characters.
fn is_errno_name(s: &str) -> bool {
    s.len() >= 3
        && s.starts_with('E')
        && s.chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && s.chars().nth(1).is_some_and(|c| c.is_ascii_uppercase())
}

/// Folds the sites of a file's functions into [`ErrorFacts`], following same-file callees.
struct Flow<'b> {
    bodies: &'b [Body],
    prefix: &'static str,
    /// Free functions by name; a name defined twice is ambiguous and absent.
    free: HashMap<&'b str, usize>,
    memo: std::cell::RefCell<HashMap<usize, ErrorFacts>>,
    visiting: std::cell::RefCell<HashSet<usize>>,
}

impl<'b> Flow<'b> {
    fn new(bodies: &'b [Body], prefix: &'static str) -> Self {
        let mut free: HashMap<&str, usize> = HashMap::new();
        let mut dup = HashSet::new();
        for (i, b) in bodies.iter().enumerate().filter(|(_, b)| b.free) {
            if free.insert(b.name.as_str(), i).is_some() {
                dup.insert(b.name.as_str());
            }
        }
        free.retain(|k, _| !dup.contains(k));
        Self {
            bodies,
            prefix,
            free,
            memo: std::cell::RefCell::default(),
            visiting: std::cell::RefCell::default(),
        }
    }

    // frob:ticket 01MAF11PZD3P7Z6PZSGBCRJHT5
    fn facts_of(&self, i: usize) -> ErrorFacts {
        if let Some(f) = self.memo.borrow().get(&i) {
            return f.clone();
        }
        let facts = self.compute(i);
        self.memo.borrow_mut().insert(i, facts.clone());
        facts
    }

    fn compute(&self, i: usize) -> ErrorFacts {
        let p = self.prefix;
        let b = &self.bodies[i];
        let mut reasons: Vec<String> = Vec::new();
        if b.noexcept {
            for s in &b.sites {
                match s {
                    Site::Throw { line, .. } => {
                        reasons.push(format!("{p}:panic:terminate:noexcept-throw@{line}"));
                    }
                    Site::Panic(name) => reasons.push(format!("{p}:panic:{name}")),
                    _ => {}
                }
            }
            reasons.push(format!("{p}:noexcept:claim"));
            return ErrorFacts {
                errors: Answer::Unknown,
                reasons,
                assumed: Vec::new(),
            };
        }
        let mut lo = BTreeSet::new();
        let mut hi = BTreeSet::new();
        self.visiting.borrow_mut().insert(i);
        for s in &b.sites {
            match s {
                Site::Throw {
                    ty: Some(ty),
                    guarded: false,
                    in_catch: false,
                    ..
                } => {
                    lo.insert(ty.clone());
                    hi.insert(ty.clone());
                    reasons.push(format!("{p}:throw:{ty}"));
                }
                Site::Throw {
                    ty,
                    guarded,
                    in_catch,
                    line,
                } => {
                    let what = ty.as_deref().unwrap_or("untyped");
                    if let Some(t) = ty {
                        hi.insert(t.clone());
                    }
                    let why = if *in_catch {
                        "rethrow"
                    } else if *guarded {
                        "may-be-caught"
                    } else {
                        "untyped"
                    };
                    reasons.push(format!("{p}:throw:{what}@{line}:{why}"));
                }
                Site::Errno(name) => {
                    let m = format!("errno::{name}");
                    lo.insert(m.clone());
                    hi.insert(m);
                    reasons.push(format!("{p}:errno:{name}"));
                }
                Site::Unnamed(what, line) => reasons.push(format!("{p}:code:{what}@{line}")),
                Site::Panic(name) => reasons.push(format!("{p}:panic:{name}")),
                Site::New(line) => reasons.push(format!("{p}:new:may-throw@{line}")),
                Site::Call { name, local, line } => {
                    let target = (*local)
                        .then(|| self.free.get(name.as_str()).copied())
                        .flatten()
                        .filter(|o| !self.visiting.borrow().contains(o));
                    match target {
                        Some(o) => {
                            let callee = self.facts_of(o);
                            if let Some(set) = callee.errors.hi() {
                                hi.extend(set.members.iter().cloned());
                            }
                            reasons.push(format!("{p}:callee:{name}@{line}"));
                        }
                        None => reasons.push(format!("{p}:unresolved-call:{name}@{line}")),
                    }
                }
            }
        }
        self.visiting.borrow_mut().remove(&i);
        reasons.push(format!("{p}:implicit-errors:unresolved"));
        ErrorFacts {
            errors: Answer::Bounds {
                lo: ErrorSet {
                    members: lo,
                    open: false,
                },
                hi: ErrorSet {
                    members: hi,
                    open: true,
                },
            },
            reasons,
            assumed: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(cpp: bool, path: &str, src: &str) -> Vec<UnitErrorFacts> {
        let input = FileInput {
            path,
            digest: "d",
            size: u32::try_from(src.len()).expect("small"),
        };
        c_error_facts(cpp, src, &input).expect("facts")
    }

    fn of<'f>(all: &'f [UnitErrorFacts], unit: &str) -> &'f ErrorFacts {
        &all.iter()
            .find(|u| u.symref.to_string().ends_with(&format!("::{unit}")))
            .unwrap_or_else(|| panic!("{unit} in {all:?}"))
            .facts
    }

    fn lo(f: &ErrorFacts) -> Vec<String> {
        f.errors
            .lo()
            .map(|s| s.members.iter().cloned().collect())
            .unwrap_or_default()
    }

    // frob:tests crates/gob-symbols/src/c_errors.rs::c_error_facts
    #[test]
    fn a_throwing_cpp_function_carries_a_raise_fact_and_is_never_exact() {
        let all = facts(
            true,
            "a.cpp",
            "int pay(int n) {\n  if (n < 0) throw PaymentDeclined(\"x\");\n  return n;\n}\nint quiet(int n) { return n; }\n",
        );
        let f = of(&all, "pay");
        assert_eq!(lo(f), ["PaymentDeclined"]);
        assert!(f.errors.hi().is_some_and(|h| h.open), "{f:?}");
        assert!(f.reasons.iter().any(|r| r == "cpp:throw:PaymentDeclined"));
        assert!(!f.errors.is_exact());
        assert!(lo(of(&all, "quiet")).is_empty());
    }

    // frob:tests crates/gob-symbols/src/c_errors.rs::c_error_facts
    #[test]
    fn a_throw_under_a_handler_a_rethrow_and_an_untyped_throw_are_not_definite() {
        let all = facts(
            true,
            "a.cpp",
            "void a() { try { throw E1(); } catch (const E1&) {} }\nvoid b() { try { f(); } catch (...) { throw; } }\nvoid c(int e) { throw e; }\n",
        );
        assert!(lo(of(&all, "a")).is_empty());
        assert!(
            of(&all, "a")
                .reasons
                .iter()
                .any(|r| r.contains("may-be-caught"))
        );
        assert!(lo(of(&all, "b")).is_empty());
        assert!(of(&all, "b").reasons.iter().any(|r| r.contains("rethrow")));
        assert!(lo(of(&all, "c")).is_empty());
        assert!(of(&all, "c").reasons.iter().any(|r| r.contains("untyped")));
    }

    // frob:tests crates/gob-symbols/src/c_errors.rs::c_error_facts
    #[test]
    fn noexcept_is_a_claim_so_its_facts_are_unknown_and_a_throw_is_a_terminate_panic() {
        let all = facts(
            true,
            "a.cpp",
            "void safe() noexcept { throw E1(); }\nvoid plain() noexcept { }\n",
        );
        let f = of(&all, "safe");
        assert_eq!(f.errors, Answer::Unknown);
        assert!(
            f.reasons
                .iter()
                .any(|r| r.starts_with("cpp:panic:terminate"))
        );
        assert!(f.reasons.iter().any(|r| r == "cpp:noexcept:claim"));
        assert_eq!(of(&all, "plain").errors, Answer::Unknown);
    }

    // frob:tests crates/gob-symbols/src/c_errors.rs::c_error_facts
    #[test]
    fn c_errno_and_return_codes_name_members_and_unnamed_codes_stay_open() {
        let all = facts(
            false,
            "a.c",
            "int open_it(const char *p) {\n  if (!p) { errno = EINVAL; return -1; }\n  if (bad(p)) return -ENOENT;\n  return 0;\n}\nchar *find(void) { return NULL; }\nvoid dyn(int e) { errno = e; }\n",
        );
        let f = of(&all, "open_it");
        assert_eq!(lo(f), ["errno::EINVAL", "errno::ENOENT"]);
        assert!(f.reasons.iter().any(|r| r == "c:errno:EINVAL"));
        assert!(f.reasons.iter().any(|r| r.starts_with("c:code:return:-1")));
        assert!(lo(of(&all, "find")).is_empty());
        assert!(
            of(&all, "find")
                .reasons
                .iter()
                .any(|r| r.starts_with("c:code:return:null"))
        );
        assert!(
            of(&all, "dyn")
                .reasons
                .iter()
                .any(|r| r.contains("errno-dynamic"))
        );
        assert!(!of(&all, "open_it").errors.is_exact());
    }

    // frob:tests crates/gob-symbols/src/c_errors.rs::c_error_facts
    #[test]
    fn abort_exit_assert_and_terminate_are_panics_never_error_members() {
        let all = facts(
            true,
            "a.cpp",
            "void a() { abort(); }\nvoid b() { std::terminate(); }\nvoid c(int x) { assert(x); exit(2); }\nvoid d() { widget.exit(); }\n",
        );
        for (u, r) in [
            ("a", "cpp:panic:abort"),
            ("b", "cpp:panic:terminate"),
            ("c", "cpp:panic:exit"),
        ] {
            assert!(
                of(&all, u).reasons.iter().any(|x| x == r),
                "{u}: {:?}",
                of(&all, u)
            );
            assert!(lo(of(&all, u)).is_empty());
        }
        // A member call named like a panic is an ordinary unresolved call.
        assert!(!of(&all, "d").reasons.iter().any(|x| x.contains("panic")));
    }

    // frob:tests crates/gob-symbols/src/c_errors.rs::c_error_facts
    #[test]
    fn a_same_file_callee_widens_hi_with_its_throws_and_a_library_call_is_unresolved() {
        let all = facts(
            true,
            "a.cpp",
            "void inner() { throw Oops(); }\nvoid outer() { inner(); }\nvoid ext() { lib::go(); p->q(); }\n",
        );
        let o = of(&all, "outer");
        assert!(lo(o).is_empty());
        assert!(o.errors.hi().is_some_and(|h| h.members.contains("Oops")));
        let e = of(&all, "ext");
        assert!(
            e.reasons
                .iter()
                .any(|r| r.starts_with("cpp:unresolved-call:lib::go"))
        );
        assert!(
            e.reasons
                .iter()
                .any(|r| r.starts_with("cpp:unresolved-call:<member>"))
        );
    }

    // frob:tests crates/gob-symbols/src/c_errors.rs::c_error_facts
    #[test]
    fn overloads_share_a_symref_so_each_is_unknown() {
        let all = facts(
            true,
            "a.cpp",
            "void f(int) { throw E(); }\nvoid f(long) {}\n",
        );
        assert_eq!(all.len(), 2);
        assert!(all.iter().all(|u| u.facts.errors == Answer::Unknown));
        assert!(all[0].facts.reasons[0].starts_with("cpp:overloaded:f"));
    }
}
