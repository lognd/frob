//! What a product's tutorial tests read from the repository: the registries and the pinned digest.
// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use std::collections::BTreeSet;
use std::path::Path;

use crate::{Cli, Known, TopicFile, product_digest};

/// Non-empty, non-comment lines of `docs/tutorial/planned-words.txt` (the shrink-only hand list).
///
/// # Errors
/// The file cannot be read.
pub fn planned_words(root: &Path) -> Result<BTreeSet<String>, String> {
    let path = root.join("docs/tutorial/planned-words.txt");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", gob_path::Shown::of(&path)))?;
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
            gob_path::exact_text(&name)?.strip_suffix(".md").map(str::to_owned)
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

/// The digest `docs/tutorial/MANIFEST.toml` pins for `product`, if it lists one.
fn pinned(manifest: &str, product: &str) -> Option<String> {
    let header = format!("[products.{product}]");
    let rest = manifest.split_once(header.as_str())?.1;
    let line = rest.lines().find(|l| l.trim_start().starts_with("digest"))?;
    Some(line.split('"').nth(1)?.to_owned())
}

/// Lock c: the embedded topics hash to the digest the manifest pins.
///
/// # Errors
/// The manifest is unreadable, lists no digest for the product, or pins a different one.
pub fn verify_digest(root: &Path, product: &str, files: &[TopicFile]) -> Result<(), String> {
    let path = root.join("docs/tutorial/MANIFEST.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", gob_path::Shown::of(&path)))?;
    let pinned = pinned(&text, product).ok_or_else(|| format!("{product}: no digest pinned"))?;
    let actual = product_digest(files);
    if pinned == actual {
        Ok(())
    } else {
        Err(format!(
            "{product}: topics hash to {actual} but the manifest pins {pinned}; run `cargo dev gen embedded` and review the change"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-cli/src/tutorial_known.rs::pinned
    #[test]
    fn the_pinned_digest_is_read_per_product() {
        let m = "[products.a]\ndigest = \"1\"\n\n[products.b]\ndigest = \"2\"\n";
        assert_eq!(pinned(m, "b").as_deref(), Some("2"));
        assert_eq!(pinned(m, "c"), None);
    }

    // frob:tests crates/gob-cli/src/tutorial_known.rs::verify_digest
    #[test]
    fn a_stale_digest_fails() {
        let dir = tempfile::tempdir().expect("tmp");
        std::fs::create_dir_all(dir.path().join("docs/tutorial")).expect("mkdir");
        let files: &[TopicFile] = &[("first", "x")];
        let good = product_digest(files);
        let write = |d: &str| {
            std::fs::write(
                dir.path().join("docs/tutorial/MANIFEST.toml"),
                format!("[products.p]\ndigest = \"{d}\"\n"),
            )
            .expect("write");
        };
        write(&good);
        assert_eq!(verify_digest(dir.path(), "p", files), Ok(()));
        write("stale");
        assert!(verify_digest(dir.path(), "p", files).is_err());
    }
}
