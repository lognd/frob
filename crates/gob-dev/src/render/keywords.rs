//! The reserved-word list of `docs/design/grimble/LANGUAGE.md` section 3.1, spliced from `KEYWORDS`.
//!
//! The section 3.1 table carries hand-written prose per row (meaning, status, litmus, rationale)
//! that the keyword table does not hold, so only the word list between the markers is generated;
//! the rest of the page stays hand-written.
// frob:ticket 01M9X5TBWHBR8991E27444GXNY

use std::path::Path;

use crate::files::GenFile;

/// Repo-relative path of the page that holds the markers.
pub const PATH: &str = "docs/design/grimble/LANGUAGE.md";
/// Opening marker of the generated block.
pub const START: &str = "<!-- gen:keywords:start -->";
/// Closing marker of the generated block.
pub const END: &str = "<!-- gen:keywords:end -->";

/// Why the keyword list could not be spliced.
#[derive(Debug, thiserror::Error)]
pub enum KeywordsError {
    /// The page could not be read.
    #[error("read {PATH}: {0}")]
    Io(#[from] std::io::Error),
    /// The markers are missing or out of order.
    #[error("{PATH} lacks a `{START}` ... `{END}` pair")]
    Markers,
}

/// True for the one hand-written page this generator splices into (it carries no generated marker).
pub fn is_spliced_path(path: &str) -> bool {
    path == PATH
}

/// The generated block body for `words`: one sorted, backticked, comma-separated paragraph.
pub fn render(words: &[&str]) -> String {
    let mut sorted: Vec<&str> = words.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let list: Vec<String> = sorted.iter().map(|w| format!("`{w}`")).collect();
    format!(
        "Reserved words ({} in `KEYWORDS`, generated; edit `keywords.rs`, not this list): {}.\n",
        sorted.len(),
        list.join(", ")
    )
}

/// `doc` with the text between the markers replaced by the block for `words`.
///
/// # Errors
/// [`KeywordsError::Markers`] when the pair is missing.
pub fn splice(doc: &str, words: &[&str]) -> Result<String, KeywordsError> {
    let start = doc.find(START).ok_or(KeywordsError::Markers)? + START.len();
    let end = doc[start..].find(END).ok_or(KeywordsError::Markers)? + start;
    Ok(format!(
        "{}\n{}{}",
        &doc[..start],
        render(words),
        &doc[end..]
    ))
}

/// The spliced page, read from below `root`.
///
/// # Errors
/// [`KeywordsError`] when the page is unreadable or lacks the markers.
pub fn generate(root: &Path, words: &[&str]) -> Result<Vec<GenFile>, KeywordsError> {
    let doc = std::fs::read_to_string(root.join(PATH))?;
    tracing::debug!(path = PATH, words = words.len(), "splicing keyword list");
    Ok(vec![GenFile {
        path: PATH.to_owned(),
        content: splice(&doc, words)?,
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // frob:ticket 01M9X5TBWHBR8991E27444GXNY
    // frob:tests crates/gob-dev/src/render/keywords.rs::splice
    fn splice_replaces_only_the_marked_block_and_is_stable() {
        let doc = format!("# T\n\n{START}\nold\n{END}\n\ntail\n");
        let once = splice(&doc, &["b", "a"]).expect("splice");
        assert!(once.contains("`a`, `b`."), "{once}");
        assert!(!once.contains("old") && once.ends_with("\ntail\n"));
        assert_eq!(splice(&once, &["b", "a"]).expect("again"), once);
        assert!(splice("# T\n", &["a"]).is_err());
    }
}
