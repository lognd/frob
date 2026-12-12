//! Python names a function rebinds locally (ticket 01M9NGEGJNYGC5K5WEP65CWY7V).
//!
//! `def a(os): return os.system("x")` calls a method on its argument, not the `os` module, and no
//! call-graph text can tell: both spell `os.system`. [`python_shadows`] lists, per function or
//! lambda, the names it binds as a parameter, or by assigning a lambda or a literal (a value that
//! can never be the module again). The caller asks [`PythonShadows::shadows`] whether a callee's
//! root name is one of them at a line. A name assigned any other value is not listed: it may
//! alias the module, so a use through it stays a use.

// frob:ticket 01M9NGEGJNYGC5K5WEP65CWY7V

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use crate::lexscope::{Span, Table};

/// The names Python functions of one file shadow, by line range.
#[derive(Debug, Default)]
pub struct PythonShadows {
    table: Table<()>,
}

impl PythonShadows {
    /// True when `name` is bound locally, by a parameter or a literal assignment, in a function
    /// that spans the one-based `line`.
    // frob:ticket 01M9NGEGJNYGC5K5WEP65CWY7V
    #[must_use]
    pub fn shadows(&self, name: &str, line: u32) -> bool {
        let at = line as usize;
        !self.table.visible(name, at, at).is_empty()
    }
}

/// The locally shadowed names of Python `source`; empty when it does not parse.
// frob:ticket 01M9NGEGJNYGC5K5WEP65CWY7V
#[must_use]
pub fn python_shadows(source: &str) -> PythonShadows {
    let ParseResult::Parsed(tree) = parse(Language::Python, source, &ParseLimits::default()) else {
        return PythonShadows::default();
    };
    let mut out = PythonShadows::default();
    walk(&tree.text, tree.root(), None, &mut out.table);
    out
}

fn text<'a>(src: &'a str, n: Node<'_>) -> &'a str {
    &src[n.start_byte()..n.end_byte()]
}

fn span_of(n: Node<'_>) -> Span {
    let start = n.start_position().row + 1;
    let end = n.end_position().row + 1;
    Span::new(start, end, start)
}

fn walk(src: &str, n: Node<'_>, scope: Option<Span>, table: &mut Table<()>) {
    let mut scope = scope;
    if matches!(n.kind(), "function_definition" | "lambda") {
        let sp = span_of(n);
        scope = Some(sp);
        if let Some(params) = n.child_by_field_name("parameters") {
            let mut c = params.walk();
            for p in params.named_children(&mut c) {
                if let Some(name) = param_name(src, p) {
                    table.declare(&name, sp, ());
                }
            }
        }
    } else if n.kind() == "assignment"
        && let (Some(sp), Some(left), Some(right)) = (
            scope,
            n.child_by_field_name("left"),
            n.child_by_field_name("right"),
        )
        && left.kind() == "identifier"
        && never_a_module(right)
    {
        table.declare(text(src, left), sp, ());
    }
    let mut c = n.walk();
    for child in n.named_children(&mut c) {
        walk(src, child, scope, table);
    }
}

/// The name a parameter node binds.
fn param_name(src: &str, p: Node<'_>) -> Option<String> {
    match p.kind() {
        "identifier" => Some(text(src, p).to_owned()),
        "default_parameter" | "typed_default_parameter" => p
            .child_by_field_name("name")
            .filter(|n| n.kind() == "identifier")
            .map(|n| text(src, n).to_owned()),
        "typed_parameter" | "list_splat_pattern" | "dictionary_splat_pattern" => {
            let mut c = p.walk();
            p.named_children(&mut c)
                .find(|n| n.kind() == "identifier")
                .map(|n| text(src, n).to_owned())
        }
        _ => None,
    }
}

/// True for a value that can never be a module or a callable of the capability vocabulary.
fn never_a_module(v: Node<'_>) -> bool {
    matches!(
        v.kind(),
        "lambda"
            | "string"
            | "integer"
            | "float"
            | "true"
            | "false"
            | "none"
            | "list"
            | "dictionary"
            | "tuple"
            | "set"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9NGEGJNYGC5K5WEP65CWY7V
    // frob:tests crates/gob-symbols/src/pyshadow.rs::python_shadows
    #[test]
    fn parameters_and_literal_locals_shadow_only_inside_their_function() {
        let src = "import os\ndef a(os, *requests, socket=1):\n    return os.system('x')\ndef b():\n    open = lambda p: p\n    return open('x')\ndef c():\n    os.system('y')\n";
        let s = python_shadows(src);
        assert!(s.shadows("os", 3));
        assert!(s.shadows("requests", 3));
        assert!(s.shadows("socket", 3));
        assert!(s.shadows("open", 6));
        assert!(!s.shadows("os", 8));
        assert!(!s.shadows("open", 3));
    }

    // frob:ticket 01M9NGEGJNYGC5K5WEP65CWY7V
    // frob:tests crates/gob-symbols/src/pyshadow.rs::PythonShadows.shadows
    #[test]
    fn a_local_that_may_alias_the_module_is_not_a_shadow() {
        let src = "def a():\n    os = __import__('os')\n    os.system('x')\n";
        assert!(!python_shadows(src).shadows("os", 3));
    }
}
