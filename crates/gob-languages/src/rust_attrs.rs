//! Rust attributes read from the parse tree: path, arguments and the item each one guards.
//!
//! Consumers that used to look at the text of the line above an item (`#[allow(..)]`, `#[test]`,
//! `#[doc(hidden)]`) ask here instead, so an attribute split over several lines, written with
//! odd spacing or wrapped in `cfg_attr` is read the same as a one-line one, and a `#[...]` that
//! sits inside a string or comment is not an attribute at all.

// frob:ticket 01M9A2G2XYHTFZ2SBJXEV82Z3G

use std::ops::Range;

use crate::ParsedTree;

/// One Rust attribute (`#[path(args)]`, `#[path = value]` or `#[path]`).
///
/// A `cfg_attr(cond, a, b(x))` attribute yields itself plus one entry per attribute it applies
/// (`a`, `b(x)`) with the same `range`, `item_start` and `inner`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustAttribute {
    /// Byte range of the whole `#[...]` or `#![...]`.
    pub range: Range<usize>,
    /// True for an inner attribute (`#![...]`).
    pub inner: bool,
    /// The attribute path with whitespace removed (`clippy::allow` is not one; `tokio::test` is).
    pub path: String,
    /// The comma-separated entries of the argument list that have no `=` and no nested list,
    /// whitespace removed (`clippy::a` of `allow(clippy::a, reason = "x")`); empty without arguments.
    pub args: Vec<String>,
    /// True when the attribute has a `= value` part (`#[doc = ".."]`).
    pub has_value: bool,
    /// Byte offset where the item this outer attribute guards starts (the first following
    /// sibling that is not an attribute or comment); `None` for inner attributes and at the end of a body.
    pub item_start: Option<usize>,
}

fn text_of<'t>(node: tree_sitter::Node<'_>, text: &'t str) -> &'t str {
    text.get(node.byte_range()).unwrap_or_default()
}

fn squeeze(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// One comma-separated entry of an attribute's argument list.
struct Entry {
    /// The leading path, whitespace removed.
    path: String,
    /// True for `path = value`.
    keyed: bool,
    /// The plain entries of a nested `path(..)` list.
    nested: Option<Vec<String>>,
}

/// The entries of one `token_tree` (`( .. )`), in order.
fn entries(tree: tree_sitter::Node<'_>, text: &str) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut cur = Entry {
        path: String::new(),
        keyed: false,
        nested: None,
    };
    let mut cursor = tree.walk();
    let children: Vec<_> = tree.children(&mut cursor).collect();
    let count = children.len();
    for (i, child) in children.into_iter().enumerate() {
        let kind = child.kind();
        if (i == 0 && kind == "(") || (i + 1 == count && kind == ")") {
            continue;
        }
        match kind {
            "," => {
                if !cur.path.is_empty() {
                    out.push(std::mem::replace(
                        &mut cur,
                        Entry {
                            path: String::new(),
                            keyed: false,
                            nested: None,
                        },
                    ));
                }
            }
            "line_comment" | "block_comment" => {}
            "=" => cur.keyed = true,
            "token_tree" => cur.nested = Some(plain(&entries(child, text))),
            _ if cur.keyed => {}
            _ => cur.path.push_str(&squeeze(text_of(child, text))),
        }
    }
    if !cur.path.is_empty() {
        out.push(cur);
    }
    out
}

/// The paths of the entries that are neither `k = v` nor `name(..)`.
fn plain(entries: &[Entry]) -> Vec<String> {
    entries
        .iter()
        .filter(|e| !e.keyed && e.nested.is_none())
        .map(|e| e.path.clone())
        .collect()
}

fn read_attribute(
    item: tree_sitter::Node<'_>,
    text: &str,
    item_start: Option<usize>,
    out: &mut Vec<RustAttribute>,
) {
    let inner = item.kind() == "inner_attribute_item";
    let mut cursor = item.walk();
    let Some(attr) = item.children(&mut cursor).find(|c| c.kind() == "attribute") else {
        return;
    };
    let mut path = String::new();
    let mut has_value = false;
    let mut list = Vec::new();
    let mut c2 = attr.walk();
    for child in attr.children(&mut c2) {
        match child.kind() {
            "token_tree" => list = entries(child, text),
            "line_comment" | "block_comment" => {}
            "=" => has_value = true,
            _ if has_value => {}
            _ => path.push_str(&squeeze(text_of(child, text))),
        }
    }
    let range = item.byte_range();
    let mut push = |path: String, args: Vec<String>, has_value: bool| {
        out.push(RustAttribute {
            range: range.clone(),
            inner,
            path,
            args,
            has_value,
            item_start,
        });
    };
    let is_cfg_attr = path == "cfg_attr";
    push(path, plain(&list), has_value);
    if is_cfg_attr {
        // The first entry is the condition; the rest are the attributes it applies.
        for e in list.into_iter().skip(1) {
            push(e.path, e.nested.unwrap_or_default(), e.keyed);
        }
    }
}

/// The attributes one `attribute_item` or `inner_attribute_item` node of a parsed Rust file spells.
///
/// Like [`rust_attributes`] for a caller that already walks the tree and holds the node; `text` is
/// the source the node was parsed from. `item_start` is `None`.
// frob:ticket 01M67XMFG8F77JHFRM7ST6HAEZ
pub fn rust_attributes_of(item: tree_sitter::Node<'_>, text: &str) -> Vec<RustAttribute> {
    let mut out = Vec::new();
    read_attribute(item, text, None, &mut out);
    out
}

/// Every attribute of the parsed Rust `tree`, in source order.
pub fn rust_attributes(tree: &ParsedTree) -> Vec<RustAttribute> {
    let text: &str = &tree.text;
    let mut out = Vec::new();
    let mut stack = vec![tree.root()];
    while let Some(node) = stack.pop() {
        let mut cursor = node.walk();
        let kids: Vec<_> = node.children(&mut cursor).collect();
        for (i, kid) in kids.iter().enumerate() {
            match kid.kind() {
                "attribute_item" => {
                    let next = kids[i + 1..].iter().find(|k| {
                        !matches!(
                            k.kind(),
                            "attribute_item" | "line_comment" | "block_comment"
                        )
                    });
                    read_attribute(
                        *kid,
                        text,
                        next.map(tree_sitter::Node::start_byte),
                        &mut out,
                    );
                }
                "inner_attribute_item" => read_attribute(*kid, text, None, &mut out),
                _ => {}
            }
        }
        stack.extend(kids);
    }
    out.sort_by_key(|a| a.range.start);
    out
}

/// The one definition of a Rust test attribute: a path ending in `test`, `rstest` or `test_case`
/// (`#[test]`, `#[tokio::test]`, `#[rstest]`), or `#[cfg(test)]`. `#[ignore]` is not a test
/// attribute on its own, so an ignored test stays a test through its `#[test]`.
// frob:ticket 01M9XB2863HCWJNWZBCAJWVT6H
pub fn is_rust_test_attribute(path: &str, args: &[String]) -> bool {
    let last = path.rsplit("::").next().unwrap_or_default();
    matches!(last, "test" | "rstest" | "test_case") || (path == "cfg" && args == ["test"])
}

/// [`is_rust_test_attribute`] for one parsed outer attribute.
pub fn is_rust_test_attr(attr: &RustAttribute) -> bool {
    !attr.inner && is_rust_test_attribute(&attr.path, &attr.args)
}

/// [`is_rust_test_attribute`] for the text of one outer attribute node (`#[tokio::test(flavor = "x")]`),
/// for callers that walk the tree themselves.
pub fn is_rust_test_attr_text(text: &str) -> bool {
    let body = squeeze(text);
    let Some(inner) = body.strip_prefix("#[").and_then(|b| b.strip_suffix(']')) else {
        return false;
    };
    match inner.split_once('(') {
        Some((path, rest)) => {
            let args: Vec<String> = rest
                .strip_suffix(')')
                .map(str::to_owned)
                .into_iter()
                .collect();
            is_rust_test_attribute(path, &args)
        }
        None => is_rust_test_attribute(inner, &[]),
    }
}

#[cfg(all(test, feature = "rust"))]
mod tests {
    use super::*;
    use crate::{Language, ParseLimits, ParseResult, parse};

    fn attrs(text: &str) -> Vec<RustAttribute> {
        let ParseResult::Parsed(tree) = parse(Language::Rust, text, &ParseLimits::default()) else {
            panic!("rust parses");
        };
        rust_attributes(&tree)
    }

    // frob:tests crates/gob-languages/src/rust_attrs.rs::rust_attributes
    #[test]
    fn a_multi_line_attribute_is_one_attribute_with_its_ids() {
        let text = "#[allow(\n    clippy::a,\n    clippy::b,\n    reason = \"x\"\n)]\nfn f() {}\n";
        let a = attrs(text);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].path, "allow");
        assert_eq!(a[0].args, ["clippy::a", "clippy::b"]);
        assert_eq!(a[0].item_start, text.find("fn f"));
    }

    // frob:tests crates/gob-languages/src/rust_attrs.rs::rust_attributes
    #[test]
    fn a_comment_inside_an_attribute_is_not_part_of_it() {
        let a = attrs("#[allow( // why\n    clippy::a /* x */,\n)]\nfn f() {}\n");
        assert_eq!(a[0].args, ["clippy::a"]);
    }

    // frob:tests crates/gob-languages/src/rust_attrs.rs::rust_attributes
    #[test]
    fn cfg_attr_yields_the_attributes_it_applies() {
        let a = attrs("#[cfg_attr(feature = \"x\", allow(dead_code), test)]\nfn f() {}\n");
        let paths: Vec<_> = a.iter().map(|a| a.path.as_str()).collect();
        assert_eq!(paths, ["cfg_attr", "allow", "test"]);
        assert_eq!(a[1].args, ["dead_code"]);
    }

    // frob:tests crates/gob-languages/src/rust_attrs.rs::rust_attributes
    #[test]
    fn attribute_lookalikes_in_strings_and_comments_are_not_attributes() {
        let a = attrs(
            "// #[test]\nconst S: &str = \"#[allow(x)]\";\n/* #[doc(hidden)] */\nfn f() {}\n",
        );
        assert!(a.is_empty(), "{a:?}");
    }

    // frob:tests crates/gob-languages/src/rust_attrs.rs::rust_attributes
    #[test]
    fn value_attributes_and_inner_attributes_are_read() {
        let a = attrs(
            "#![allow(missing_docs)]\n#[doc = \"d\"]\n/// c\nfn f() {}\n#[tokio :: test]\nasync fn g() {}\n",
        );
        assert!(a[0].inner && a[0].item_start.is_none());
        assert!(a[1].has_value && a[1].path == "doc");
        assert_eq!(a[2].path, "tokio::test");
    }

    // frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
    // frob:tests crates/gob-languages/src/rust_attrs.rs::rust_attributes_of
    #[test]
    fn one_attribute_node_reads_as_its_attribute_without_an_item_start() {
        let text = "#[allow(clippy::a)]\nfn f() {}\n";
        let ParseResult::Parsed(tree) = parse(Language::Rust, text, &ParseLimits::default()) else {
            panic!("rust parses");
        };
        let root = tree.root();
        let mut cursor = root.walk();
        let node = root
            .children(&mut cursor)
            .find(|n| n.kind() == "attribute_item")
            .expect("an attribute node");
        let a = rust_attributes_of(node, text);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].path, "allow");
        assert_eq!(a[0].args, ["clippy::a"]);
        assert!(a[0].item_start.is_none());
    }

    // frob:ticket 01M9XB2863HCWJNWZBCAJWVT6H
    // frob:tests crates/gob-languages/src/rust_attrs.rs::is_rust_test_attribute
    #[test]
    fn every_test_attribute_form_is_one_definition() {
        let text = "#[test]\nfn a() {}\n#[tokio::test(\n flavor = \"x\"\n)]\nasync fn b() {}\n#[rstest]\nfn c() {}\n#[cfg(test)]\nmod m {}\n#[test]\n#[ignore]\nfn d() {}\n#[ignore]\nfn e() {}\n#[derive(Debug)]\nstruct S;\n#[cfg(unix)]\nfn f() {}\n";
        let found: Vec<&str> = attrs(text)
            .iter()
            .filter(|a| is_rust_test_attr(a))
            .filter_map(|a| a.item_start)
            .map(|s| text[s..].lines().next().unwrap())
            .collect();
        assert_eq!(
            found,
            [
                "fn a() {}",
                "async fn b() {}",
                "fn c() {}",
                "mod m {}",
                "fn d() {}"
            ]
        );
        for t in [
            "#[test]",
            "#[tokio::test(flavor = \"x\")]",
            "#[rstest]",
            "#[cfg(test)]",
        ] {
            assert!(is_rust_test_attr_text(t), "{t}");
        }
        for n in ["#[ignore]", "#[cfg(unix)]", "#[derive(Debug)]", "#[tests]"] {
            assert!(!is_rust_test_attr_text(n), "{n}");
        }
    }
}
