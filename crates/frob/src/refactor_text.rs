//! The text-keyed pin readers of `frob refactor impact`: held ticket scopes (row 8), `.grmb` `owns`, accepts and grants
//! (rows 6 and 7) and doc links (row 12), each over the owner's loader (docs/design/shared/refactoring.md section 3).

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP

use std::path::Path;

use frob_ledger::Ledger;
use frob_ledger::index::ListFilter;
use frob_ledger::model::Category;
use gob_walk::FileEntry;
use grimble_model::ast::{ClauseKind, Item};

use crate::refactor_pins::{MANUAL, Pin, REWRITE, line_at};
use crate::refactor_target::Target;

/// The categories whose scope is still live: queued and being worked.
const OPEN: [Category; 2] = [Category::Todo, Category::InProgress];

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Row 8: open tickets whose scope globs cover the target.
///
/// # Errors
///
/// The ledger's failure text when the ticket view cannot be read.
pub fn scope_pins(ledger: &Ledger, target: &Target) -> Result<Vec<Pin>, String> {
    let mut out = Vec::new();
    for category in OPEN {
        let filter = ListFilter {
            category: Some(category),
            ..ListFilter::default()
        };
        let ids: Vec<_> = ledger
            .list(&filter)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|s| s.id)
            .collect();
        for view in ledger.show_many(&ids).map_err(|e| e.to_string())?.values() {
            let handle = &view.summary.handle;
            for glob in view
                .ticket
                .front
                .scope
                .iter()
                .filter(|g| target.hits_glob(g))
            {
                out.push(
                    Pin::new(8, "ticket-scope", "tickets", &format!("{handle} {glob}"), REWRITE, "the ticket's frozen scope covers the old path; widen it to the new path before editing there")
                        .run(&format!("frob lease widen {handle} --from-diff")),
                );
            }
        }
    }
    Ok(out)
}

/// Whether `path` ends in `.ext`, ignoring case.
fn has_ext(path: &str, ext: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// The quoted strings of `text`, in order.
fn quoted(text: &str) -> impl Iterator<Item = &str> {
    text.split('"').skip(1).step_by(2)
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Pins a `.grmb` clause holds: an `owns` glob covering the target, or an accept or grant string naming it.
fn clause_pins(
    file: &str,
    text: &str,
    kind: &ClauseKind,
    span: (usize, usize),
    target: &Target,
) -> Vec<Pin> {
    let slice = text.get(span.0..span.1).unwrap_or_default();
    let line = line_at(text, span.0);
    match kind {
        ClauseKind::Owns(sel) if target.hits_glob(sel.text.trim_matches('"')) => vec![
            Pin::new(6, "owns", file, sel.text.trim_matches('"'), MANUAL, "after the move the new path must match exactly one `owns` glob; widening one is a reviewed decision, never an automatic edit")
                .at(line)
                .run("grimble check"),
        ],
        ClauseKind::Exception(_) if quoted(slice).any(|q| target.hits_key(q)) => vec![
            Pin::new(7, "accept", file, slice.lines().next().unwrap_or_default().trim(), REWRITE, "edit the `at \"path::symbol\"` string to the new address; the accept's approval is judged again at the new site")
                .at(line),
        ],
        ClauseKind::May(_) if quoted(slice).any(|q| target.hits_key(q) || target.hits_glob(q)) => vec![
            Pin::new(7, "grant", file, slice.lines().next().unwrap_or_default().trim(), MANUAL, "a grant naming the path is never edited automatically: widening needs a reviewed decision")
                .at(line),
        ],
        _ => Vec::new(),
    }
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// The pins of every item of a parsed `.grmb` file, namespaces included.
fn item_pins(file: &str, text: &str, items: &[Item], target: &Target) -> Vec<Pin> {
    let mut out = Vec::new();
    for item in items {
        match item {
            Item::Namespace(ns) => out.extend(item_pins(file, text, &ns.items, target)),
            Item::Entity(e) => {
                for c in &e.clauses {
                    out.extend(clause_pins(
                        file,
                        text,
                        &c.kind,
                        (c.span.start, c.span.end),
                        target,
                    ));
                }
            }
            Item::Exception(top) => {
                let kind = ClauseKind::Exception(top.exception.clone());
                out.extend(clause_pins(
                    file,
                    text,
                    &kind,
                    (top.span.start, top.span.end),
                    target,
                ));
            }
            _ => {}
        }
    }
    out
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Rows 6 and 7: `owns` globs, accepts and grants of every `.grmb` file in `files`.
pub fn grmb_pins(root: &Path, files: &[FileEntry], target: &Target) -> Vec<Pin> {
    let mut out = Vec::new();
    for entry in files.iter().filter(|f| has_ext(&f.path, "grmb")) {
        let Ok(bytes) = std::fs::read(root.join(&entry.path)) else {
            continue;
        };
        let parsed = grimble_model::parse_file(&entry.path, &bytes);
        out.extend(item_pins(&entry.path, &parsed.text, &parsed.items, target));
    }
    out
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Row 12: markdown links, `frob:doc` targets and citations of a moved `.md` page, found with the same rewriter `frob doc remap` uses.
pub fn doc_link_pins(root: &Path, files: &[FileEntry], target: &Target) -> Vec<Pin> {
    if target.is_symref || target.is_dir || !has_ext(&target.path, "md") {
        return Vec::new();
    }
    let probe = format!(
        "[moved]\n\"{}\" = \"{}.moved.md\"\n",
        target.path,
        target.path.trim_end_matches(".md")
    );
    let Ok(map) = frob_doc::MovedMap::parse(&probe) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in files
        .iter()
        .filter(|f| frob_doc::in_scope(&f.path) && f.path != target.path)
    {
        let Ok(old) = std::fs::read_to_string(root.join(&entry.path)) else {
            continue;
        };
        let Ok(Some(new)) = frob_doc::remap_text(&entry.path, &old, &map) else {
            continue;
        };
        for (n, (a, b)) in old.lines().zip(new.lines()).enumerate() {
            if a != b {
                out.push(
                    Pin::new(12, "doc-link", &entry.path, a.trim(), REWRITE, "add a row to docs/MOVED.toml for the old page, then `frob doc remap` rewrites the link")
                        .at(u32::try_from(n + 1).unwrap_or(u32::MAX))
                        .run("frob doc remap --dry-run"),
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/refactor_text.rs::quoted
    #[test]
    fn quoted_yields_the_strings_between_quotes() {
        let all: Vec<&str> = quoted(r#"accept X at "a/b.rs::f" because="why";"#).collect();
        assert_eq!(all, ["a/b.rs::f", "why"]);
    }
}
