//! What a product's tutorial tests read from the repository: the registries and the pinned digest.
// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use std::collections::BTreeSet;
use std::path::Path;

use crate::{Cli, Known};

/// Non-empty, non-comment lines of `docs/tutorial/planned-words.txt` (the shrink-only hand list).
///
/// # Errors
/// The file cannot be read.
pub fn planned_words(root: &Path) -> Result<BTreeSet<String>, String> {
    let path = root.join("docs/tutorial/planned-words.txt");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("{}: {e}", gob_path::Shown::of(&path)))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect())
}

/// The registries of `product` read from `cli` and the repository at `root`.
///
/// `words` is the product vocabulary (reserved and planning words); empty when it has none.
///
/// # Errors
/// The rule directory or the planned-words file cannot be read.
pub fn known_from_repo(
    cli: &Cli,
    product: &str,
    root: &Path,
    words: BTreeSet<String>,
) -> Result<Known, String> {
    let dir = root.join("docs/reference/rules");
    let rules = std::fs::read_dir(&dir)
        .map_err(|e| format!("{}: {e}", gob_path::Shown::of(&dir)))?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name();
            gob_path::exact_text(&name)?
                .strip_suffix(".md")
                .map(str::to_owned)
        })
        .collect();
    Ok(Known {
        product: product.to_owned(),
        verbs: cli.verb_flags(),
        rules,
        words,
        planned: planned_words(root)?,
    })
}
