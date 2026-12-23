//! GEN001: a per-crate mirror under `crates/<crate>/embedded/` that no longer equals its source.
//!
//! The cheap half of the generated-file check (docs/design/shared/drift-lock-v2.md 3.5, slice
//! DL7): an embedded mirror is a byte copy of a repository file, so staleness is one comparison
//! and needs no generator. The full regeneration check stays `cargo dev gen --check`.

use std::path::{Path, PathBuf};

use gob_rules::RuleDecl;

use crate::eval::Raw;
use crate::inputs::Inputs;
use crate::rules::gen001::Gen001;

/// Directory of a crate that holds its mirrored files.
const EMBEDDED_DIR: &str = "embedded";

// frob:ticket 01MA2Z3F7WRWH2M1699JHKQCT0
/// Every file below `dir`, depth first, in name order.
fn files_below(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut entries: Vec<PathBuf> = read.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    entries
        .into_iter()
        .flat_map(|p| if p.is_dir() { files_below(&p) } else { vec![p] })
        .collect()
}

// frob:ticket 01MA2Z3F7WRWH2M1699JHKQCT0
/// The `/`-separated path of `path` relative to `root`.
fn rel(root: &Path, path: &Path) -> Option<String> {
    let rest = path.strip_prefix(root).ok()?;
    let parts: Option<Vec<&str>> = rest.iter().map(|p| p.to_str()).collect();
    Some(parts?.join("/"))
}

// frob:ticket 01MA2Z3F7WRWH2M1699JHKQCT0
/// The `(mirror, source)` repo-relative paths of every mirror whose bytes differ from its source.
///
/// A mirror whose source file does not exist is not judged here (the generator reports it).
pub(crate) fn stale_mirrors(root: &Path) -> Vec<(String, String)> {
    let Ok(crates) = std::fs::read_dir(root.join("crates")) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = crates.filter_map(|e| e.ok().map(|e| e.path())).collect();
    dirs.sort();
    let mut out = Vec::new();
    for dir in dirs {
        let base = dir.join(EMBEDDED_DIR);
        for mirror in files_below(&base) {
            let Some(source) = mirror
                .strip_prefix(&base)
                .ok()
                .and_then(|r| rel(Path::new(""), r))
            else {
                continue;
            };
            let Ok(want) = std::fs::read(root.join(&source)) else {
                continue;
            };
            if std::fs::read(&mirror).ok().as_ref() != Some(&want)
                && let Some(shown) = rel(root, &mirror)
            {
                out.push((shown, source));
            }
        }
    }
    out
}

// frob:ticket 01MA2Z3F7WRWH2M1699JHKQCT0
/// GEN001: one finding per stale embedded mirror, naming the command that rewrites it.
pub(crate) fn gen001(inputs: &Inputs) -> Vec<Raw> {
    stale_mirrors(&inputs.root)
        .into_iter()
        .map(|(mirror, source)| {
            Raw::new(
                Gen001::DEF,
                None,
                format!(
                    "`{mirror}` differs from its source `{source}`; run `cargo dev gen embedded` (or `cargo dev gen all`) and commit the result"
                ),
                &mirror,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, path: &str, text: &str) {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
        std::fs::write(full, text).expect("write");
    }

    // frob:tests crates/frob-ack/src/mirror.rs::stale_mirrors
    #[test]
    fn only_a_differing_mirror_with_a_source_is_stale() {
        let tmp = tempfile::tempdir().expect("tmp");
        put(tmp.path(), "docs/a.md", "one\n");
        put(tmp.path(), "docs/b.md", "same\n");
        put(tmp.path(), "crates/x/embedded/docs/a.md", "old\n");
        put(tmp.path(), "crates/x/embedded/docs/b.md", "same\n");
        put(tmp.path(), "crates/x/embedded/docs/orphan.md", "x\n");
        let stale = stale_mirrors(tmp.path());
        assert_eq!(
            stale,
            vec![(
                "crates/x/embedded/docs/a.md".to_owned(),
                "docs/a.md".to_owned()
            )]
        );
    }
}
