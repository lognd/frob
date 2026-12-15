//! A text-preserving index of the public fns of one Rust file: name, signature as written and the
//! first doc-comment line, read from the same tree-sitter parse the Rust adapter uses.

// frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use serde::Serialize;
use tree_sitter::Node;

use crate::tree_text::text;

/// One public fn of a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IndexedFn {
    /// Module and impl-type path inside the file (`inner::Type`), empty at file top level.
    pub container: String,
    /// The fn name.
    pub name: String,
    /// The signature as written (`pub fn name(args) -> Ret`), whitespace collapsed.
    pub signature: String,
    /// The first line of the doc comment; empty when there is none.
    pub doc: String,
    /// One-based line of the fn.
    pub line: u32,
}

// frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74
/// The public (`pub`, not `pub(...)`) fns of Rust source `src`, in source order; fns in a `tests`
/// module are left out. Unparseable source yields no entries.
pub fn fn_index(src: &str) -> Vec<IndexedFn> {
    let ParseResult::Parsed(tree) = parse(Language::Rust, src, &ParseLimits::default()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    collect(&tree.text, tree.root(), &mut Vec::new(), &mut out);
    out
}

// frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74
fn collect(src: &str, scope: Node<'_>, path: &mut Vec<String>, out: &mut Vec<IndexedFn>) {
    let mut c = scope.walk();
    for n in scope.named_children(&mut c) {
        match n.kind() {
            "function_item" => {
                if let Some(f) = entry(src, n, path) {
                    out.push(f);
                }
            }
            "mod_item" | "impl_item" => {
                let label = if n.kind() == "mod_item" {
                    n.child_by_field_name("name")
                } else {
                    n.child_by_field_name("type")
                };
                let Some(label) = label else { continue };
                let name = text(src, label).to_owned();
                if n.kind() == "mod_item" && name == "tests" {
                    continue;
                }
                let Some(body) = n.child_by_field_name("body") else {
                    continue;
                };
                path.push(name);
                collect(src, body, path, out);
                path.pop();
            }
            _ => {}
        }
    }
}

// frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74
fn entry(src: &str, n: Node<'_>, path: &[String]) -> Option<IndexedFn> {
    let mut c = n.walk();
    let vis = n
        .children(&mut c)
        .find(|k| k.kind() == "visibility_modifier")?;
    if text(src, vis).trim() != "pub" {
        return None;
    }
    let name = text(src, n.child_by_field_name("name")?).to_owned();
    let end = n
        .child_by_field_name("body")
        .map_or(n.end_byte(), |b| b.start_byte());
    let signature = src[vis.start_byte()..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    Some(IndexedFn {
        container: path.join("::"),
        name,
        signature,
        doc: first_doc_line(src, n),
        line: crate::tree_text::line_of(n),
    })
}

// frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74
/// The first line of the `///` block directly above `n` (attributes and plain comments between are skipped).
fn first_doc_line(src: &str, n: Node<'_>) -> String {
    let mut first = String::new();
    let mut at = n.prev_named_sibling();
    while let Some(p) = at {
        let t = text(src, p);
        match p.kind() {
            "attribute_item" => {}
            "line_comment" if t.starts_with("///") => {
                t.trim_start_matches('/').trim().clone_into(&mut first);
            }
            "line_comment" if t.starts_with("//") => {}
            _ => break,
        }
        at = p.prev_named_sibling();
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9XPQFJ42Q8JKYPZDJ1ETG74
    // frob:tests crates/gob-symbols/src/fn_index.rs::fn_index
    #[test]
    fn public_fns_keep_their_signature_text_and_first_doc_line() {
        let src = "/// Adds.\n/// More.\n// frob:ticket X\n#[must_use]\npub fn add(a: u8,\n    b: u8) -> u8 { a + b }\nfn hidden() {}\npub(crate) fn crate_only() {}\nmod inner {\n /// Deep.\n pub fn deep() {} }\nstruct T;\nimpl T { pub fn m(&self) {} }\n#[cfg(test)] mod tests { pub fn t() {} }\n";
        let got = fn_index(src);
        let names: Vec<_> = got
            .iter()
            .map(|f| (f.container.as_str(), f.name.as_str()))
            .collect();
        assert_eq!(names, [("", "add"), ("inner", "deep"), ("T", "m")]);
        assert_eq!(got[0].signature, "pub fn add(a: u8, b: u8) -> u8");
        assert_eq!(got[0].doc, "Adds.");
        assert_eq!(got[1].doc, "Deep.");
        assert_eq!(got[2].doc, "");
    }
}
