//! Helpers every tree-sitter walker shares: a node's source text, the call-callee test, a subtree
//! search, and the `PathUse` a `go`, `java` or `c` use-scan emits.

// frob:ticket 01M9GMWAB8Q4AWF5SKMV28WAW4

use tree_sitter::Node;

use crate::canon::PathUse;

// frob:ticket 01M9GMWAB8Q4AWF5SKMV28WAW4
/// The source text of `n` in `src`.
pub(crate) fn text<'t>(src: &'t str, n: Node<'_>) -> &'t str {
    &src[n.start_byte()..n.end_byte()]
}

// frob:ticket 01M9GMWAB8Q4AWF5SKMV28WAW4
/// A node's source text with all whitespace removed (a dotted name split over lines).
pub(crate) fn compact(src: &str, n: Node<'_>) -> String {
    text(src, n).split_whitespace().collect()
}

// frob:ticket 01M9GMWAB8Q4AWF5SKMV28WAW4
/// True when `n` is the `function` of a `call_expression` (the callee, not an argument).
pub(crate) fn is_call_function(n: Node<'_>) -> bool {
    n.parent().is_some_and(|p| {
        p.kind() == "call_expression" && p.child_by_field_name("function") == Some(n)
    })
}

// frob:ticket 01M9GMWAB8Q4AWF5SKMV28WAW4
/// True when `hit` holds for `scope` or any node under it.
pub(crate) fn any_node(scope: Node<'_>, mut hit: impl FnMut(Node<'_>) -> bool) -> bool {
    let mut stack = vec![scope];
    while let Some(n) = stack.pop() {
        if hit(n) {
            return true;
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
    }
    false
}

// frob:ticket 01M9GMWAB8Q4AWF5SKMV28WAW4
/// The one-based line of `at`, saturating.
pub(crate) fn line_of(at: Node<'_>) -> u32 {
    u32::try_from(at.start_position().row + 1).unwrap_or(u32::MAX)
}

// frob:ticket 01M9GMWAB8Q4AWF5SKMV28WAW4
/// The ordinary `PathUse` of a type- or package-member reference at `at`: not external-rooted, `dynamic`
/// exactly when `maybe`.
pub(crate) fn path_use(
    at: Node<'_>,
    spelled: String,
    path: String,
    call: bool,
    maybe: bool,
    wildcards: Vec<String>,
) -> PathUse {
    PathUse {
        offset: at.start_byte(),
        line: line_of(at),
        spelled,
        path,
        call,
        dynamic: maybe,
        external_root: false,
        computed: false,
        wildcards,
        maybe,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use gob_languages::{Language, ParseLimits, ParseResult, parse};

    // frob:ticket 01M9GMWAB8Q4AWF5SKMV28WAW4
    // frob:tests crates/gob-symbols/src/tree_text.rs::text
    // frob:tests crates/gob-symbols/src/tree_text.rs::compact
    // frob:tests crates/gob-symbols/src/tree_text.rs::any_node
    #[test]
    fn text_slices_the_node_and_compact_drops_whitespace() {
        let src = "package p\nvar a = x .\n  y\n";
        let ParseResult::Parsed(tree) = parse(Language::Go, src, &ParseLimits::default()) else {
            panic!("go source parses");
        };
        let root = tree.root();
        assert_eq!(text(&tree.text, root), src);
        assert!(any_node(root, |n| {
            n.kind() == "selector_expression"
                && text(src, n) == "x .\n  y"
                && compact(src, n) == "x.y"
        }));
        assert!(!any_node(root, |n| n.kind() == "call_expression"));
    }
}
