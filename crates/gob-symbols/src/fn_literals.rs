//! Names a file binds only to function literals (ticket 01MA0FFNWXTWX4HR2Q4D11N3R9).
//!
//! A call through a local value (`f()` where `f` is a parameter, a `let` or a closure parameter)
//! has no target in the call graph (`GapReason::LocalValue`). When the value is a closure, lambda
//! or arrow function written in the same file, its body is analysed where it is written, so the
//! call adds nothing unknown. The same holds for an alias of a name that is not a local value
//! (`let f = std::fs::remove_file;`, `w = os.system`, `o = open`): the import resolution and the
//! function-value edges already follow it. [`literal_function_names`] lists the names for which
//! that holds for every binding of the name in the file: each binding is a `let` / assignment /
//! declarator whose value is a function literal, or a name or path whose root is itself such a
//! name or no local value at all. A name also bound by a parameter, a pattern, a loop variable or
//! an assignment of any other value is not listed, so a call through it stays unknown. The test is
//! by name over the whole file: shadowing can only drop a name from the list, never add one.
//! Languages other than Rust, Python and the TypeScript family list nothing.

// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9

use std::collections::{BTreeMap, BTreeSet};

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use crate::tree_text::text;

/// What the bindings of one name seen so far hold.
#[derive(Default)]
struct Seen {
    /// Some binding is a parameter, a pattern or a value that is neither a literal nor an alias.
    opaque: bool,
    /// The root names of the paths some binding aliases (`g` of `let f = g;`, `std` of
    /// `let f = std::fs::remove_file;`).
    aliases: BTreeSet<String>,
}

/// The bindings of every name of the file.
type Bindings = BTreeMap<String, Seen>;

/// What a binding's value is.
enum Value {
    /// A closure, lambda or arrow function: its body is in the file.
    Literal,
    /// A name or path, by its root name: decided when the root is not itself a local value.
    Alias(String),
    /// Anything else.
    Opaque,
}

/// The value node kinds of a language: function literals and name or path expressions.
struct Kinds {
    literal: &'static [&'static str],
    alias: &'static [&'static str],
}

const RUST: Kinds = Kinds {
    literal: &["closure_expression"],
    alias: &["identifier", "scoped_identifier"],
};
const PYTHON: Kinds = Kinds {
    literal: &["lambda"],
    alias: &["identifier", "attribute"],
};
const SCRIPT: Kinds = Kinds {
    literal: &["arrow_function", "function_expression", "function"],
    alias: &["identifier", "member_expression"],
};

/// The names `source` binds only to function literals, or to aliases of names that are not local
/// values (an item, an import, a builtin); empty when the language is not read or the file does
/// not parse.
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
#[must_use]
pub fn literal_function_names(language: &str, source: &str) -> BTreeSet<String> {
    let Some(lang) = parser_language(language) else {
        return BTreeSet::new();
    };
    let ParseResult::Parsed(tree) = parse(lang, source, &ParseLimits::default()) else {
        return BTreeSet::new();
    };
    let mut seen = Bindings::new();
    let mut stack = vec![tree.root()];
    while let Some(n) = stack.pop() {
        bindings_at(lang, &tree.text, n, &mut seen);
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
    }
    seen.keys()
        .filter(|name| decided(&seen, name, &mut BTreeSet::new()))
        .cloned()
        .collect()
}

/// Whether every binding of `name` is a literal or an alias of a decided name; a name with no
/// binding in the file is decided (an item, an import, a builtin). A cycle is not decided.
fn decided<'a>(seen: &'a Bindings, name: &'a str, visiting: &mut BTreeSet<&'a str>) -> bool {
    let Some(s) = seen.get(name) else {
        return true;
    };
    if s.opaque || !visiting.insert(name) {
        return false;
    }
    let all = s
        .aliases
        .iter()
        .all(|root| decided(seen, root.as_str(), visiting));
    visiting.remove(name);
    all
}

/// The parser for an adapter language tag this module reads.
fn parser_language(language: &str) -> Option<Language> {
    Some(match language {
        "rust" => Language::Rust,
        "python" => Language::Python,
        "typescript" => Language::TypeScript,
        "tsx" => Language::Tsx,
        "javascript" => Language::JavaScript,
        "jsx" => Language::Jsx,
        _ => return None,
    })
}

/// Records the bindings node `n` introduces, by language.
fn bindings_at(lang: Language, src: &str, n: Node<'_>, seen: &mut Bindings) {
    match lang {
        Language::Rust => rust_bindings(src, n, seen),
        Language::Python => python_bindings(src, n, seen),
        _ => script_bindings(src, n, seen),
    }
}

/// Records one binding of `name` to `value`.
fn bind(seen: &mut Bindings, name: &str, value: Value) {
    let e = seen.entry(name.to_owned()).or_default();
    match value {
        Value::Literal => {}
        Value::Alias(root) => {
            e.aliases.insert(root);
        }
        Value::Opaque => e.opaque = true,
    }
}

/// Records every identifier under `n` as an opaque binding (a parameter or a pattern).
fn bind_all_opaque(src: &str, n: Node<'_>, seen: &mut Bindings) {
    let mut stack = vec![n];
    while let Some(x) = stack.pop() {
        if x.kind() == "identifier" {
            bind(seen, text(src, x), Value::Opaque);
        }
        let mut c = x.walk();
        stack.extend(x.children(&mut c));
    }
}

/// What `value` is under the language's `kinds`; a path's root is its leftmost identifier.
fn classify(src: &str, value: Option<Node<'_>>, kinds: &Kinds) -> Value {
    let Some(v) = value else {
        return Value::Opaque;
    };
    if kinds.literal.contains(&v.kind()) {
        return Value::Literal;
    }
    if !kinds.alias.contains(&v.kind()) {
        return Value::Opaque;
    }
    let mut root = v;
    while root.kind() != "identifier" {
        match root.named_child(0) {
            Some(c) => root = c,
            // `crate::x`, `self.f`: rooted in no local value
            None => return Value::Alias(String::new()),
        }
    }
    Value::Alias(text(src, root).to_owned())
}

/// A binding of `target` to `value`: a single identifier is classified, a pattern is opaque.
fn bind_target(
    src: &str,
    target: Node<'_>,
    value: Option<Node<'_>>,
    kinds: &Kinds,
    seen: &mut Bindings,
) {
    if target.kind() == "identifier" {
        bind(seen, text(src, target), classify(src, value, kinds));
    } else {
        bind_all_opaque(src, target, seen);
    }
}

/// Rust: `let f = |..| ..;` is literal and `let f = g;` an alias; parameters, closure parameters,
/// patterns of `for` / `if let` / `match`, and any other value are opaque.
fn rust_bindings(src: &str, n: Node<'_>, seen: &mut Bindings) {
    match n.kind() {
        "let_declaration" => {
            if let Some(p) = n.child_by_field_name("pattern") {
                bind_target(src, p, n.child_by_field_name("value"), &RUST, seen);
            }
        }
        "assignment_expression" => {
            if let Some(l) = n.child_by_field_name("left") {
                bind_target(src, l, n.child_by_field_name("right"), &RUST, seen);
            }
        }
        "closure_parameters" => bind_all_opaque(src, n, seen),
        _ => {
            if let Some(p) = n.child_by_field_name("pattern") {
                bind_all_opaque(src, p, seen);
            }
        }
    }
}

/// Python: `f = lambda ..: ..` is literal and `f = os.system` an alias; parameters, loop and
/// `with` targets and any other value are opaque.
fn python_bindings(src: &str, n: Node<'_>, seen: &mut Bindings) {
    match n.kind() {
        "assignment" => {
            if let Some(l) = n.child_by_field_name("left") {
                bind_target(src, l, n.child_by_field_name("right"), &PYTHON, seen);
            }
        }
        "named_expression" => {
            if let Some(l) = n.child_by_field_name("name") {
                bind_target(src, l, n.child_by_field_name("value"), &PYTHON, seen);
            }
        }
        "parameters" | "lambda_parameters" | "as_pattern_target" => bind_all_opaque(src, n, seen),
        "for_statement" | "for_in_clause" => {
            if let Some(l) = n.child_by_field_name("left") {
                bind_all_opaque(src, l, seen);
            }
        }
        _ => {}
    }
}

/// TypeScript and JavaScript: `const f = () => ..` or `= function ..` is literal and `= g` an
/// alias; parameters, catch and loop variables and any other value are opaque.
fn script_bindings(src: &str, n: Node<'_>, seen: &mut Bindings) {
    match n.kind() {
        "variable_declarator" => {
            if let Some(name) = n.child_by_field_name("name") {
                bind_target(src, name, n.child_by_field_name("value"), &SCRIPT, seen);
            }
        }
        "assignment_expression" => {
            if let Some(l) = n.child_by_field_name("left") {
                bind_target(src, l, n.child_by_field_name("right"), &SCRIPT, seen);
            }
        }
        "formal_parameters" => bind_all_opaque(src, n, seen),
        "arrow_function" | "catch_clause" => {
            if let Some(p) = n.child_by_field_name("parameter") {
                bind_all_opaque(src, p, seen);
            }
        }
        "for_in_statement" => {
            if let Some(l) = n.child_by_field_name("left") {
                bind_all_opaque(src, l, seen);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(lang: &str, src: &str) -> Vec<String> {
        literal_function_names(lang, src).into_iter().collect()
    }

    #[test]
    fn a_rust_closure_binding_is_literal_and_a_parameter_is_not() {
        let src = "fn a(g: fn()) { let f = |x: u8| x + 1; f(1); g(); }\n";
        assert_eq!(names("rust", src), ["f"]);
    }

    #[test]
    fn a_rust_name_also_bound_otherwise_is_not_literal() {
        let src = "fn a(f: fn()) { f(); }\nfn b() { let f = || 1; f(); }\nfn c(h: fn()) { let k = h; k(); }\n";
        assert!(names("rust", src).is_empty(), "{:?}", names("rust", src));
    }

    #[test]
    fn rust_closure_parameters_and_patterns_are_not_literal() {
        let src = "fn a() { let g = |f: fn()| f(); for h in v { h(); } }\n";
        assert_eq!(names("rust", src), ["g"]);
    }

    #[test]
    fn a_python_lambda_is_literal_and_a_parameter_is_not() {
        let src = "def a(g):\n    f = lambda: 1\n    f()\n    g()\n";
        assert_eq!(names("python", src), ["f"]);
        let src = "def a(f):\n    f()\ndef b():\n    f = lambda: 1\n";
        assert!(names("python", src).is_empty());
    }

    #[test]
    fn a_typescript_arrow_is_literal_and_a_parameter_is_not() {
        let src = "function a(g) { const f = () => 1; f(); g(); }\n";
        assert_eq!(names("typescript", src), ["f"]);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn an_alias_of_an_item_is_decided_and_an_alias_of_a_parameter_is_not() {
        let src = "fn a(h: fn()) {\n    let f = std::fs::remove_file;\n    let g = helper;\n    let k = h;\n    let m = g;\n}\n";
        assert_eq!(names("rust", src), ["f", "g", "m"]);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn a_python_alias_of_an_import_or_builtin_is_decided_and_of_a_parameter_is_not() {
        let src = "import os\ndef a(c, p):\n    w = os.system\n    o = open\n    q = p.run\n";
        assert_eq!(names("python", src), ["o", "w"]);
    }

    #[test]
    fn an_unread_language_lists_nothing() {
        assert!(
            names(
                "csharp",
                "class A { void M() { Action f = () => {}; f(); } }"
            )
            .is_empty()
        );
    }
}
