//! `DOC007`: a document under `docs/` that no link chain from a root page reaches.

// frob:ticket 01M67VEKBESFK2C23JMXV82RW9

use std::path::Path;

use frob_doc::{Page, Unparsed, orphans};
use gob_rules::{Finding, RuleDecl as _, Severity};
use gob_text::{FileInterner, Span};

use crate::rules::doc007::Doc007;
use crate::todo::range;
use crate::unity::checked_paths;
use crate::util::{def_id, finding_def};

/// Why the rule is a heuristic, quoted in every finding so a waiver can answer it.
// frob:ticket 01M9P49ETMKNPDCXME9KHM5DDC
const HEURISTIC: &str = "orphans are found by following markdown links from the root pages; \
    when a tool or a non-markdown reference is the page's only entry, defer it with \
    an HTML comment on the page that reads `frob:defer DOC007 because=\"<reason>\" ticket=<ticket id>`";

/// True for a tracked markdown path.
fn is_markdown(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|e| e == "md")
}

/// DOC007 over every tracked markdown page: `docs/` pages unreachable from a root page.
// frob:ticket 01M99N5PVZ226DBD09KT3WJ7Q8
// frob:ticket 01M9P49CH0CGSB9RZYD1H47B6B
pub(crate) fn doc007(root: &Path, files: &mut FileInterner) -> Vec<Finding> {
    let loaded: Vec<(String, String)> = checked_paths(root)
        .into_iter()
        .filter(|p| is_markdown(p))
        .filter_map(|p| match gob_symbols::read_manifest_under(root, &p) {
            Ok(text) => Some((p, text)),
            Err(why) => {
                tracing::debug!(path = %p, %why, "page not readable; skipped");
                None
            }
        })
        .collect();
    let pages: Vec<Page<'_>> = loaded
        .iter()
        .map(|(path, text)| Page { path, text })
        .collect();
    findings_of(orphans(&pages), files)
}

/// The DOC007 findings of an orphan scan; a page that did not parse is one Unresolved finding,
/// because its links are unknown and the scan answered nothing.
// frob:ticket 01M99N5PVZ226DBD09KT3WJ7Q8
pub(crate) fn findings_of(
    scan: Result<Vec<String>, Unparsed>,
    files: &mut FileInterner,
) -> Vec<Finding> {
    let found = match scan {
        Ok(found) => found,
        Err(why) => {
            tracing::warn!(%why, "DOC007 cannot judge: unresolved");
            let Unparsed(path) = why;
            let at = Span::new(files.intern(&path), range(0, 0));
            let message = format!(
                "DOC007 could not read the links of `{path}` (its markdown did not parse), so no orphan check ran; every docs page is unchecked, not clean"
            );
            return vec![Finding::new(
                def_id(Doc007::DEF),
                Severity::Unresolved,
                Some(at),
                message,
                &format!("{path}:unparsed"),
            )];
        }
    };
    found
        .into_iter()
        .map(|path| {
            tracing::info!(%path, "DOC007 finding");
            let at = Span::new(files.intern(&path), range(0, 0));
            let message = format!(
                "no page links to this document from the docs index or a root page ({HEURISTIC})"
            );
            finding_def(Doc007::DEF, Some(at), message, &path)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M99N5PVZ226DBD09KT3WJ7Q8
    // frob:tests crates/frob-obligations/src/doc_orphan.rs::findings_of
    #[test]
    fn a_page_that_does_not_parse_is_one_unresolved_finding_not_clean() {
        let mut files = FileInterner::new();
        let out = findings_of(Err(Unparsed("docs/a.md".to_owned())), &mut files);
        assert_eq!(out.len(), 1, "{out:?}");
        assert_eq!(out[0].severity, Severity::Unresolved);
        assert!(out[0].message.contains("docs/a.md"));
    }
}
