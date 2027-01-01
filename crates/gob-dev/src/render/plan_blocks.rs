//! Generated plan blocks in design pages (work-truth.md 2.3, slice W5b): a page holds
//! `<!-- gen:plan NAME -->` and `<!-- /gen:plan -->`, and the text between them is the table of
//! `grimble docs plan NAME`. The rest of the page stays hand-written, so it carries no marker.
// frob:ticket 01MB94STEKHW92XV9WKRNA6DT2

use std::path::Path;

use crate::files::GenFile;

/// Directory whose pages are scanned, relative to the repository root.
const DIR: &str = "docs/design";
/// Closing marker of a block.
pub const END: &str = "<!-- /gen:plan -->";
const OPEN: &str = "<!-- gen:plan ";

/// Why the plan blocks could not be spliced.
#[derive(Debug, thiserror::Error)]
pub enum PlanBlocksError {
    /// A page could not be read.
    #[error("read {0}: {1}")]
    Io(String, std::io::Error),
    /// A marker is malformed or unclosed.
    #[error("{0}: {1}")]
    Markers(String, String),
    /// The plan table could not be derived.
    #[error("{0}: plan `{1}`: {2}")]
    Plan(String, String, String),
}

/// True when `text` is a hand-written page that holds a plan block.
pub fn has_block(text: &str) -> bool {
    find_open(text).is_some()
}

/// Offset of the first marker that starts a line; a marker quoted in prose is not a block.
fn find_open(text: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(i) = text[from..].find(OPEN) {
        let at = from + i;
        if at == 0 || text.as_bytes()[at - 1] == b'\n' {
            return Some(at);
        }
        from = at + OPEN.len();
    }
    None
}

/// `doc` with every plan block body replaced by `table(name)`.
///
/// # Errors
/// A marker without its close or a name, or a failing `table`.
pub fn splice(
    path: &str,
    doc: &str,
    table: &dyn Fn(&str) -> Result<Vec<String>, String>,
) -> Result<String, PlanBlocksError> {
    let mut out = String::with_capacity(doc.len());
    let mut rest = doc;
    while let Some(at) = find_open(rest) {
        let after = &rest[at + OPEN.len()..];
        let bad = |m: &str| PlanBlocksError::Markers(path.to_owned(), m.to_owned());
        let close = after
            .find(" -->")
            .ok_or_else(|| bad("unterminated gen:plan marker"))?;
        let name = after[..close].trim();
        if name.is_empty() || name.contains(char::is_whitespace) {
            return Err(bad("gen:plan needs exactly one plan name"));
        }
        let body = at + OPEN.len() + close + " -->".len();
        let end = rest[body..]
            .find(END)
            .ok_or_else(|| bad("gen:plan block has no <!-- /gen:plan -->"))?
            + body;
        let rows =
            table(name).map_err(|e| PlanBlocksError::Plan(path.to_owned(), name.to_owned(), e))?;
        out.push_str(&rest[..body]);
        out.push('\n');
        out.push_str(&rows.join("\n"));
        out.push('\n');
        rest = &rest[end..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Every page under `docs/design` with a plan block, spliced against the plans under `root`.
///
/// # Errors
/// [`PlanBlocksError`] for an unreadable page, bad markers or an unknown plan.
// frob:ticket 01MB94STEKHW92XV9WKRNA6DT2
pub fn generate(root: &Path) -> Result<Vec<GenFile>, PlanBlocksError> {
    let mut files = Vec::new();
    for rel in pages(root) {
        let Ok(doc) = std::fs::read_to_string(root.join(&rel)) else {
            continue;
        };
        if has_block(&doc) {
            files.push(render_page(root, rel, &doc)?);
        }
    }
    Ok(files)
}

/// `doc` with its plan blocks spliced, as the generated file at `rel`.
// frob:ticket 01MB94STEKHW92XV9WKRNA6DT2
fn render_page(root: &Path, rel: String, doc: &str) -> Result<GenFile, PlanBlocksError> {
    let table = |name: &str| {
        grimble::docs_plan::plan_table(root, name)
            .map(|(_, t)| t)
            .map_err(|e| e.to_string())
    };
    tracing::debug!(path = %rel, "splicing plan blocks");
    Ok(GenFile {
        content: splice(&rel, doc, &table)?,
        path: rel,
    })
}

/// The markdown pages below `docs/design`, sorted, as forward-slash paths relative to `root`.
// frob:ticket 01MB94STEKHW92XV9WKRNA6DT2
fn pages(root: &Path) -> Vec<String> {
    let config = gob_walk::WalkConfig {
        size_cap: u64::MAX,
        ignore_files: false,
        ..gob_walk::WalkConfig::default()
    };
    let Ok(found) = gob_walk::walk_paths(&root.join(DIR), &config) else {
        return Vec::new();
    };
    found
        .files
        .iter()
        .map(|f| Path::new(DIR).join(&f.path))
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .map(|p| gob_path::forward_slashes(&p))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // frob:ticket 01MB94STEKHW92XV9WKRNA6DT2
    // frob:tests crates/gob-dev/src/render/plan_blocks.rs::splice
    fn splice_fills_only_the_block_and_is_stable() {
        let doc = format!("# T\n\n<!-- gen:plan p -->\nold\n{END}\n\ntail\n");
        let t = |n: &str| Ok(vec![format!("| {n} |")]);
        let once = splice("x.md", &doc, &t).expect("splice");
        assert!(once.contains("-->\n| p |\n<!-- /gen:plan"), "{once}");
        assert!(!once.contains("old") && once.ends_with("\ntail\n"));
        assert_eq!(splice("x.md", &once, &t).expect("again"), once);
        assert!(splice("x.md", "<!-- gen:plan p -->\n", &t).is_err());
        assert!(splice("x.md", &doc, &|_| Err("no".into())).is_err());
    }
}
