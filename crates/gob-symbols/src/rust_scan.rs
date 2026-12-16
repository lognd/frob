//! Rust test-item spans and macro invocations, as byte ranges, for rules that must not walk a
//! syntax tree themselves.

// frob:ticket 01M9Y82HJXHJ3ZJ3ETFSFQE2EZ
use std::ops::Range;

use gob_languages::{Language, ParseLimits, ParseResult, is_rust_test_attr_text, parse};

/// One macro invocation in a Rust file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacroCall {
    /// Byte offset where the written macro path starts (the key `path_uses` reports).
    pub name_offset: usize,
    /// The macro path as written, without the `!`.
    pub written: String,
    /// 1-based line of the invocation.
    pub line: usize,
    /// 1-based column of the invocation.
    pub col: usize,
    /// Byte range of the whole invocation.
    pub span: Range<usize>,
}

/// Byte spans of Rust items under a test attribute (`#[test]`, `#[cfg(test)]`, ...), and every
/// macro invocation. `None` when the file does not parse, so a caller fails closed: with no spans
/// known, nothing is exempted.
pub fn rust_test_spans_and_macros(source: &str) -> Option<(Vec<Range<usize>>, Vec<MacroCall>)> {
    let ParseResult::Parsed(tree) = parse(Language::Rust, source, &ParseLimits::default()) else {
        tracing::debug!("rust_scan: file did not parse, no spans");
        return None;
    };
    let mut tests = Vec::new();
    let mut calls = Vec::new();
    walk(tree.root(), source, &mut tests, &mut calls);
    Some((tests, calls))
}

fn walk(
    node: tree_sitter::Node<'_>,
    text: &str,
    tests: &mut Vec<Range<usize>>,
    calls: &mut Vec<MacroCall>,
) {
    let mut test_next = false;
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        match child.kind() {
            "attribute_item" => {
                if is_rust_test_attr_text(&text[child.byte_range()]) {
                    test_next = true;
                }
                continue;
            }
            "line_comment" | "block_comment" => continue,
            _ => {}
        }
        if std::mem::take(&mut test_next) {
            tests.push(child.byte_range());
        }
        if child.kind() == "macro_invocation"
            && let Some(m) = child.child_by_field_name("macro")
        {
            let pos = child.start_position();
            calls.push(MacroCall {
                name_offset: m.start_byte(),
                written: text[m.byte_range()].to_owned(),
                line: pos.row + 1,
                col: pos.column + 1,
                span: child.byte_range(),
            });
        }
        walk(child, text, tests, calls);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-symbols/src/rust_scan.rs::rust_test_spans_and_macros
    #[test]
    fn test_fn_and_cfg_test_mod_are_spans_and_plain_fn_is_not() {
        let src = "#[test]\nfn a() { println!(); }\n#[cfg(test)]\nmod m { fn b() {} }\nfn c() { print!(); }\n";
        let (tests, calls) = rust_test_spans_and_macros(src).unwrap();
        assert_eq!(tests.len(), 2);
        assert!(src[tests[0].clone()].starts_with("fn a"));
        assert!(src[tests[1].clone()].starts_with("mod m"));
        assert_eq!(calls.len(), 2);
        assert!(tests[0].contains(&calls[0].span.start));
        assert!(!tests.iter().any(|t| t.contains(&calls[1].span.start)));
    }
}
