//! Argument-flow facts for a call through a function-typed parameter (option A of
//! required-findings-review.md section 1d, ticket 01MA45A9AK7Y48T6X7KBT9JMYR).
//!
//! Two views of Rust source feed the decision of a parameter by its callers across files:
//!
//! - [`LiteralFunctions::param_site`] names the function and the parameter position a call through
//!   `f` belongs to (the function must be a free function, an inherent method or a nested function,
//!   defined once in its file, with plain attributes only);
//! - [`name_uses`] lists every spelling of a function name in one file: each is a call with the
//!   verdict of each argument (a closure literal, or a path no local value roots), an import that
//!   renames nothing, a definition, or anything else, which blocks the decision. The caller binds
//!   the arguments of each call to the parameter and combines the files.
//!
//! Every spelling that is not understood blocks: a value reference, a macro token tree, a rename,
//! a field of that name, a file that does not parse.

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use crate::fn_literals::{
    call_of, has_plain_attributes, in_plain_scope, is_literal_or_path, literal_functions,
    names_something_else, param_name,
};
use crate::tree_text::text;

/// How far a Rust function is visible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FnVisibility {
    /// No visibility modifier.
    Private,
    /// `pub(crate)`, `pub(super)`, `pub(self)`, `pub(in ..)`: callers are in the same crate.
    Restricted,
    /// Plain `pub`: callers may be in any crate that can reach the item.
    Public,
}

/// A function whose parameters a caller analysis may judge.
#[derive(Clone, Debug)]
pub struct FnSig {
    /// The function's name.
    pub name: String,
    /// How far it is visible.
    pub visibility: FnVisibility,
    /// Whether it takes `self`.
    pub has_self: bool,
    /// The names of its parameters other than `self`, empty for a pattern.
    pub params: Vec<String>,
}

/// The parameter a call through a name belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamSite {
    /// The function's name.
    pub function: String,
    /// How far it is visible.
    pub visibility: FnVisibility,
    /// Whether it takes `self`.
    pub has_self: bool,
    /// The number of parameters including `self`.
    pub total: usize,
    /// The parameter's position among those other than `self`.
    pub index: usize,
}

/// What one argument of a call is, for checking a declared callback bound at its creation site
/// (callback-bounds.md).
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgShape {
    /// A closure literal (or `&` of one) written over these 1-based lines, ends included.
    Closure {
        /// The first line of the closure.
        first: usize,
        /// The last line of the closure.
        last: usize,
    },
    /// A bare name rooted in no local value: a fn item, defined in the file or imported.
    Item(String),
    /// Anything else (a local bound to a closure, a forwarded parameter, a path, a computed
    /// value): its body is not read here.
    Other,
}

/// One call spelling the name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallUse {
    /// A method call (`x.f(..)`): the receiver is not among the arguments.
    pub method: bool,
    /// For each argument, whether it is a closure literal or a path no local value roots.
    pub args: Vec<bool>,
    /// For each argument, what it is.
    pub shapes: Vec<ArgShape>,
    /// For each argument, the parameter of the enclosing function it forwards (a plain name or
    /// `&name` of a judged function's own parameter), so a caller analysis may follow it one more
    /// hop. `None` for anything else.
    // frob:ticket 01MA5A6GTQ8MVW4ZAF24K3ZWR1
    pub forwards: Vec<Option<ParamSite>>,
    /// The 1-based line of the call.
    pub line: usize,
}

/// Every spelling of one name in one file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameUses {
    /// Some spelling is neither a call, a plain import nor a definition.
    pub blocked: bool,
    /// The calls.
    pub calls: Vec<CallUse>,
}

/// The signatures of the functions of `root` a caller analysis may judge, by 1-based line span.
// frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
pub(crate) fn fn_sigs(src: &str, root: Node<'_>) -> Vec<((usize, usize), FnSig)> {
    let mut fns: Vec<Node<'_>> = Vec::new();
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if n.kind() == "function_item" {
            fns.push(n);
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
    }
    let name_of = |f: &Node<'_>| f.child_by_field_name("name").map(|n| text(src, n));
    let mut out = Vec::new();
    for f in &fns {
        let Some(name) = name_of(f) else { continue };
        if fns.iter().filter(|g| name_of(g) == Some(name)).count() != 1 {
            continue;
        }
        let Some(visibility) = judged_visibility(src, *f) else {
            continue;
        };
        let Some(params) = f.child_by_field_name("parameters") else {
            continue;
        };
        let mut has_self = false;
        let mut names = Vec::new();
        let mut c = params.walk();
        for p in params.named_children(&mut c) {
            match p.kind() {
                "self_parameter" => has_self = true,
                "parameter" => names.push(
                    p.child_by_field_name("pattern")
                        .and_then(|n| param_name(src, n))
                        .unwrap_or_default()
                        .to_owned(),
                ),
                // a variadic or anything else: not judged
                "line_comment" | "block_comment" => {}
                _ => names.push(String::new()),
            }
        }
        out.push((
            (f.start_position().row + 1, f.end_position().row + 1),
            FnSig {
                name: name.to_owned(),
                visibility,
                has_self,
                params: names,
            },
        ));
    }
    out
}

/// The visibility of a free function, an inherent method or a nested function with plain
/// attributes only; `None` for a trait item, an attributed or any other function.
// frob:ticket 01MA4EWRTV2GTTP7PZETJVKM2E
fn judged_visibility(src: &str, f: Node<'_>) -> Option<FnVisibility> {
    (has_plain_attributes(src, f) && in_plain_scope(f)).then(|| declared_visibility(src, f))
}

/// The visibility a function declares: private without a modifier, public for `pub`, else
/// restricted.
// frob:ticket 01MA4EWRTV2GTTP7PZETJVKM2E
fn declared_visibility(src: &str, f: Node<'_>) -> FnVisibility {
    let mut c = f.walk();
    f.children(&mut c)
        .find(|k| k.kind() == "visibility_modifier")
        .map_or(FnVisibility::Private, |m| {
            if text(src, m).trim() == "pub" {
                FnVisibility::Public
            } else {
                FnVisibility::Restricted
            }
        })
}

impl crate::fn_literals::LiteralFunctions {
    /// The function and parameter position a call through `name` on 1-based `line` belongs to:
    /// exactly one function scope holding the line binds `name`, as a plain parameter that is
    /// never reassigned from another name or bound by a pattern, and the function is judged
    /// (see [`FnSig`]). `None` otherwise.
    // frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
    #[must_use]
    pub fn param_site(&self, name: &str, line: usize) -> Option<ParamSite> {
        let mut hit = None;
        for (from, to, b) in self.scopes_binding(name, line) {
            let s = &b[name];
            if s.opaque || !s.aliases.is_empty() || !s.param || hit.is_some() {
                return None;
            }
            hit = Some((from, to));
        }
        let span = hit?;
        let sig = self
            .sigs()
            .iter()
            .find(|(s, _)| *s == span)
            .map(|(_, g)| g)?;
        let index = sig.params.iter().position(|p| p == name)?;
        Some(ParamSite {
            function: sig.name.clone(),
            visibility: sig.visibility,
            has_self: sig.has_self,
            total: sig.params.len() + usize::from(sig.has_self),
            index,
        })
    }
}

/// The parameter `param` of the function `function` defined in Rust `source`, when the function is
/// judged (see [`FnSig`]) and `param` is one of its plain parameter names.
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
#[must_use]
pub fn param_site_of(source: &str, function: &str, param: &str) -> Option<ParamSite> {
    let file = literal_functions("rust", source);
    let sig = file
        .sigs()
        .iter()
        .map(|(_, g)| g)
        .find(|g| g.name == function)?;
    let index = sig.params.iter().position(|p| p == param)?;
    Some(ParamSite {
        function: sig.name.clone(),
        visibility: sig.visibility,
        has_self: sig.has_self,
        total: sig.params.len() + usize::from(sig.has_self),
        index,
    })
}

/// Every spelling of `name` in Rust `source`; `None` when the file does not parse (fail closed).
// frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
#[must_use]
pub fn name_uses(source: &str, name: &str) -> Option<NameUses> {
    let ParseResult::Parsed(tree) = parse(Language::Rust, source, &ParseLimits::default()) else {
        return None;
    };
    let file = literal_functions("rust", source);
    let mut out = NameUses::default();
    scan_spellings(&tree.text, tree.root(), name, &file, &mut out);
    Some(out)
}

/// Files every spelling of `name` under `root` (of `src`) under the right heading of `out`. A
/// macro whose arguments are plain expressions is read as the tuple of them.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn scan_spellings(
    src: &str,
    root: Node<'_>,
    name: &str,
    file: &crate::fn_literals::LiteralFunctions,
    out: &mut NameUses,
) {
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if n.kind() == "macro_invocation" && expression_macro(src, n) {
            scan_macro_args(src, n, name, file, out);
            continue;
        }
        if matches!(n.kind(), "identifier" | "field_identifier") && text(src, n) == name {
            classify(src, n, file, out);
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
    }
}

/// Macros whose arguments are comma-separated expressions, so `m!(a, b)` reads as `(a, b)`.
const EXPRESSION_MACROS: &[&str] = &[
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "format",
    "print",
    "println",
    "eprint",
    "eprintln",
    "write",
    "writeln",
    "panic",
    "vec",
];

/// Whether `m` invokes one of [`EXPRESSION_MACROS`] by its plain name.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn expression_macro(src: &str, m: Node<'_>) -> bool {
    m.child_by_field_name("macro")
        .filter(|k| k.kind() == "identifier")
        .is_some_and(|k| EXPRESSION_MACROS.contains(&text(src, k)))
}

/// Files the spellings of `name` inside the arguments of expression macro `m`: the argument text
/// is parsed as a tuple placed on the same lines, so every line number stays the real one. An
/// argument list that does not parse that way (`vec![x; n]`, a named format argument) blocks.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn scan_macro_args(
    src: &str,
    m: Node<'_>,
    name: &str,
    file: &crate::fn_literals::LiteralFunctions,
    out: &mut NameUses,
) {
    let mut c = m.walk();
    let Some(tokens) = m.children(&mut c).find(|k| k.kind() == "token_tree") else {
        return;
    };
    let whole = text(src, tokens);
    if !whole.contains(name) {
        return;
    }
    let inner = whole
        .get(1..whole.len().saturating_sub(1))
        .unwrap_or_default();
    let synthetic = format!(
        "{}fn __m() {{ let _ = ({inner}); }}",
        "\n".repeat(tokens.start_position().row)
    );
    match parse(Language::Rust, &synthetic, &ParseLimits::default()) {
        ParseResult::Parsed(tree) if !tree.root().has_error() => {
            scan_spellings(&tree.text, tree.root(), name, file, out);
        }
        _ => out.blocked = true,
    }
}

/// Files one spelling of the name under the right heading of `out`.
fn classify(
    src: &str,
    n: Node<'_>,
    file: &crate::fn_literals::LiteralFunctions,
    out: &mut NameUses,
) {
    if let Some(p) = n.parent()
        && matches!(p.kind(), "function_item" | "function_signature_item")
        && p.child_by_field_name("name") == Some(n)
    {
        return;
    }
    if names_something_else(src, n, file) {
        return;
    }
    match import_of(n) {
        Some(true) => return,
        Some(false) => {
            out.blocked = true;
            return;
        }
        None => {}
    }
    let Some((args, method)) = call_of(n) else {
        out.blocked = true;
        return;
    };
    let mut c = args.walk();
    let nodes: Vec<Node<'_>> = args
        .named_children(&mut c)
        .filter(|k| !matches!(k.kind(), "line_comment" | "block_comment"))
        .collect();
    let given = nodes
        .iter()
        .map(|a| is_literal_or_path(src, *a, file))
        .collect();
    let shapes = nodes.iter().map(|a| shape_of(src, *a, file)).collect();
    let forwards = nodes.iter().map(|a| forward_of(src, *a, file)).collect();
    out.calls.push(CallUse {
        method,
        args: given,
        shapes,
        forwards,
        line: n.start_position().row + 1,
    });
}

/// The parameter of the enclosing judged function that argument `a` is (`f` or `&f`), if any.
// frob:ticket 01MA5A6GTQ8MVW4ZAF24K3ZWR1
fn forward_of(
    src: &str,
    a: Node<'_>,
    file: &crate::fn_literals::LiteralFunctions,
) -> Option<ParamSite> {
    match a.kind() {
        "reference_expression" => forward_of(src, a.child_by_field_name("value")?, file),
        "identifier" => file.param_site(text(src, a), a.start_position().row + 1),
        _ => None,
    }
}

/// What argument `a` is: a closure literal with its lines, a bare fn-item name, or other.
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
fn shape_of(src: &str, a: Node<'_>, file: &crate::fn_literals::LiteralFunctions) -> ArgShape {
    match a.kind() {
        "closure_expression" => ArgShape::Closure {
            first: a.start_position().row + 1,
            last: a.end_position().row + 1,
        },
        "reference_expression" => a
            .child_by_field_name("value")
            .map_or(ArgShape::Other, |v| shape_of(src, v, file)),
        "identifier" => {
            let name = text(src, a);
            let line = a.start_position().row + 1;
            if file.scopes_binding(name, line).next().is_none() {
                ArgShape::Item(name.to_owned())
            } else {
                ArgShape::Other
            }
        }
        _ => ArgShape::Other,
    }
}

/// The 1-based line span of the one function named `name` in Rust `source`, whatever its
/// visibility; `None` when the file does not parse or defines no such function or several.
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
#[must_use]
pub fn function_span(source: &str, name: &str) -> Option<(usize, usize)> {
    let ParseResult::Parsed(tree) = parse(Language::Rust, source, &ParseLimits::default()) else {
        return None;
    };
    let mut found = None;
    let mut stack = vec![tree.root()];
    while let Some(n) = stack.pop() {
        if n.kind() == "function_item"
            && n.child_by_field_name("name").map(|k| text(&tree.text, k)) == Some(name)
        {
            if found.is_some() {
                return None;
            }
            found = Some((n.start_position().row + 1, n.end_position().row + 1));
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
    }
    found
}

/// `Some(true)` when `n` is the last segment of a plain `use` path (no rename, no visibility
/// modifier), `Some(false)` when it is in a `use` and is not, `None` outside any `use`.
fn import_of(n: Node<'_>) -> Option<bool> {
    let mut cur = n;
    let mut last_segment = true;
    loop {
        let p = cur.parent()?;
        match p.kind() {
            "use_declaration" => {
                let mut c = p.walk();
                let plain = !p
                    .children(&mut c)
                    .any(|k| k.kind() == "visibility_modifier");
                return Some(plain && last_segment);
            }
            "use_as_clause" => return Some(false),
            "scoped_identifier" | "scoped_use_list" => {
                // only the `name` of a path ends it; the `path` is a module
                if p.child_by_field_name("name") != Some(cur)
                    && p.child_by_field_name("list") != Some(cur)
                {
                    last_segment = false;
                }
            }
            "use_list" | "use_wildcard" => {}
            _ => return None,
        }
        cur = p;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(src: &str, name: &str, line: usize) -> Option<ParamSite> {
        literal_functions("rust", src).param_site(name, line)
    }

    // frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
    #[test]
    fn a_parameter_site_names_the_function_and_position() {
        let src = "pub(crate) fn run(a: u8, f: fn()) {\n    f();\n}\n";
        let s = site(src, "f", 2).expect("site");
        assert_eq!(
            (s.function.as_str(), s.index, s.total, s.has_self),
            ("run", 1, 2, false)
        );
        assert_eq!(s.visibility, FnVisibility::Restricted);
    }

    // frob:ticket 01MA4EWRTV2GTTP7PZETJVKM2E
    #[test]
    fn a_method_parameter_site_counts_self() {
        let m = "struct S;\nimpl S {\n    pub fn each(&self, f: fn()) {\n        f();\n    }\n}\n";
        let s = site(m, "f", 4).expect("method");
        assert_eq!((s.index, s.total, s.has_self), (0, 2, true));
        assert_eq!(s.visibility, FnVisibility::Public);
    }

    // frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
    #[test]
    fn a_parameter_site_is_refused_for_unjudged_functions() {
        let attr = "#[cfg(test)]\nfn run(f: fn()) {\n    f();\n}\n";
        assert!(site(attr, "f", 3).is_none(), "attributed");
        let twice = "fn run(f: fn()) {\n    f();\n}\nmod m { fn run(g: fn()) { g(); } }\n";
        assert!(site(twice, "f", 2).is_none(), "defined twice");
        let tr = "struct S;\ntrait T { fn run(&self, f: fn()); }\nimpl T for S {\n    fn run(&self, f: fn()) {\n        f();\n    }\n}\n";
        assert!(site(tr, "f", 5).is_none(), "trait impl");
        let re = "fn run(mut f: fn(), g: fn()) {\n    f = g;\n    f();\n}\n";
        assert!(site(re, "f", 3).is_none(), "reassigned from a name");
        let pat = "fn run((f, h): (fn(), u8)) {\n    f();\n}\n";
        assert!(site(pat, "f", 2).is_none(), "a pattern");
        let cl = "fn run(f: fn()) {\n    let g = |f: fn()| {\n        f();\n    };\n}\n";
        assert!(
            site(cl, "f", 3).is_none(),
            "shadowed by a closure parameter"
        );
    }

    fn uses(src: &str) -> NameUses {
        name_uses(src, "run").expect("parses")
    }

    // frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
    #[test]
    fn calls_import_and_definition_are_understood() {
        let src = "use crate::m::run;\nuse crate::n::{self, run as other};\nfn run(f: fn()) {}\nfn a(g: fn()) {\n    run(|| ());\n    m::run(helper);\n    s.run(g);\n    run::<u8>(&|| ());\n}\n";
        let u = uses(src);
        assert!(u.blocked, "a rename is blocked");
        let src = src.replace("use crate::n::{self, run as other};\n", "");
        let u = uses(&src);
        assert!(!u.blocked, "{u:?}");
        let shape: Vec<(bool, Vec<bool>)> =
            u.calls.iter().map(|c| (c.method, c.args.clone())).collect();
        assert_eq!(shape.len(), 4);
        assert!(shape.contains(&(false, vec![true])));
        assert!(
            shape.contains(&(true, vec![false])),
            "a forwarded parameter"
        );
    }

    // frob:ticket 01MA5A6GTQ8MVW4ZAF24K3ZWR1
    #[test]
    fn a_forwarded_parameter_names_the_forwarding_function_parameter() {
        let src = "fn go(n: u8, g: fn()) {\n    run(g);\n    run(&g);\n    let h = g;\n    run(h);\n    run(|| ());\n}\n";
        let u = uses(src);
        let fwd: Vec<Option<(String, usize)>> = u
            .calls
            .iter()
            .map(|c| {
                c.forwards[0]
                    .as_ref()
                    .map(|s| (s.function.clone(), s.index))
            })
            .collect();
        let go = Some(("go".to_owned(), 1));
        assert_eq!(fwd.iter().filter(|f| **f == go).count(), 2, "{fwd:?}");
        assert_eq!(fwd.iter().filter(|f| f.is_none()).count(), 2, "{fwd:?}");
        let shadow = "fn go(g: fn()) {\n    let g = make();\n    run(g);\n}\n";
        assert!(uses(shadow).calls[0].forwards[0].is_none(), "rebound name");
    }

    // frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
    #[test]
    fn every_other_spelling_blocks() {
        for body in [
            "let p = run;",
            "table(&[run]);",
            "go!(run);",
            "x.map(run);",
            "let o = s.run;",
            "pub use m::run;",
        ] {
            let src = format!("fn a() {{ {body} }}\n");
            assert!(uses(&src).blocked, "{body}");
        }
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    #[test]
    fn a_name_that_cannot_be_the_function_does_not_block() {
        for body in [
            "let run = 1; use_it(run);",
            "match x { Some(run) => use_it(run), None => {} }",
            "let s = S { run: 1 };",
            "run::go();",
        ] {
            let src = format!("fn a() {{ {body} }}\nmod run;\nstruct S {{ run: u8 }}\n");
            let u = uses(&src);
            assert!(!u.blocked, "{body}");
            assert!(u.calls.is_empty(), "{body}");
        }
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    #[test]
    fn a_pattern_path_binds_nothing() {
        let src = "fn run(f: fn()) {\n    f();\n}\nfn go(o: Option<u8>) {\n    match o { Some(v) => v, None => 0 };\n    run(Operator::hole);\n    run(Some);\n}\n";
        let u = uses(src);
        assert!(!u.blocked);
        assert!(u.calls.iter().all(|c| c.args == [true]), "{:?}", u.calls);
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    #[test]
    fn a_call_inside_an_expression_macro_is_seen() {
        let src = "fn run(f: fn()) {\n    f();\n}\nfn go() {\n    assert!(run(|| ()).is_none(), \"x {}\", run(|| ()));\n}\n";
        let u = uses(src);
        assert!(!u.blocked);
        assert_eq!(u.calls.len(), 2, "{:?}", u.calls);
        assert!(u.calls.iter().all(|c| c.args == [true]), "{:?}", u.calls);
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    #[test]
    fn an_unparseable_macro_argument_list_blocks() {
        let src = "fn run(f: fn()) {\n    f();\n}\nfn go() {\n    let _ = vec![run(|| ()); 3];\n}\n";
        assert!(uses(src).blocked);
    }
}

#[cfg(test)]
mod callback_shape_tests {
    use super::*;

    // frob:ticket 01MA47BVQD5JWEAD49N429W1R8
    // frob:tests crates/gob-symbols/src/arg_flow.rs::function_span
    #[test]
    fn a_function_span_covers_its_body_lines() {
        let src = "fn a() {}\nfn writer() {\n    one();\n}\nfn b() {}\n";
        assert_eq!(function_span(src, "writer"), Some((2, 4)));
        assert_eq!(function_span(src, "missing"), None);
    }

    // frob:ticket 01MA47BVQD5JWEAD49N429W1R8
    // frob:tests crates/gob-symbols/src/arg_flow.rs::param_site_of
    #[test]
    fn a_param_site_names_the_parameter_position() {
        let src = "pub fn run(n: u8, f: fn()) {\n    f();\n}\n";
        let site = param_site_of(src, "run", "f").unwrap();
        assert_eq!(site.index, 1);
        assert!(param_site_of(src, "run", "g").is_none());
        assert!(param_site_of(src, "nope", "f").is_none());
    }
}
