//! What a product's tutorial tests read from the repository: the registries and the pinned digest.
// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use std::collections::BTreeSet;
use std::path::Path;

use crate::{Cli, Known};

/// The most a planned-words file may hold; it is a short hand list.
const MAX_PLANNED_WORDS_BYTES: u64 = 1 << 20;

/// Non-empty, non-comment lines of `docs/tutorial/planned-words.txt` (the shrink-only hand list).
///
/// # Errors
/// The file cannot be read.
// frob:ticket 01MA35WAHX30X2RM40BBS3QPYB
pub fn planned_words(root: &Path) -> Result<BTreeSet<String>, String> {
    let path = root.join("docs/tutorial/planned-words.txt");
    let shown = || gob_path::Shown::of(&path);
    let text = gob_fs::read_regular_capped(&path, MAX_PLANNED_WORDS_BYTES)
        .map_err(|e| format!("{}: {e}", shown()))?
        .ok_or_else(|| format!("{}: file not found", shown()))?;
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
    let rules: BTreeSet<String> = gob_fs::dir_entries(&dir)
        .map_err(|e| format!("{}: {e}", gob_path::Shown::of(&dir)))?
        .into_iter()
        .filter_map(|e| {
            let name = e.file_name();
            gob_path::exact_text(&name)?
                .strip_suffix(".md")
                .map(str::to_owned)
        })
        .collect();
    let mut defs = crate::tutorial_defs::cli_definitions(cli);
    for id in &rules {
        let page = dir.join(format!("{id}.md"));
        let text = gob_fs::read_regular_capped(&page, MAX_PLANNED_WORDS_BYTES)
            .map_err(|e| format!("{}: {e}", gob_path::Shown::of(&page)))?
            .unwrap_or_default();
        defs.insert(
            format!("rule:{id}"),
            crate::tutorial_page::sha256_hex(&text),
        );
    }
    Ok(Known {
        defs,
        product: product.to_owned(),
        verbs: cli.verb_flags(),
        rules,
        words,
        planned: planned_words(root)?,
    })
}
