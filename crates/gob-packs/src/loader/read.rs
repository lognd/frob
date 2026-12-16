//! Bounded single reads and glob expansion inside one pack directory.

use std::collections::BTreeSet;
use std::io::Read as _;
use std::path::Path;

use gob_walk::{Dialect, Pattern};

use crate::error::PackError;

/// Largest single pack file the loader will hold in memory.
pub(crate) const MAX_FILE_BYTES: usize = 4 * 1024 * 1024;
/// Deepest directory nesting the glob walk descends.
const MAX_DEPTH: usize = 16;

/// Reads `root/rel` once as UTF-8 text, never past [`MAX_FILE_BYTES`].
pub(crate) fn read_text(root: &Path, rel: &str, key: &str) -> Result<(String, String), PackError> {
    let path = root.join(rel);
    let label = gob_path::Shown::with_home(&path, None).to_string();
    let io = |e: std::io::Error| PackError::malformed(&label, key, format!("cannot read: {e}"));
    let mut buf = Vec::new();
    std::fs::File::open(&path)
        .map_err(io)?
        .take(MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut buf)
        .map_err(io)?;
    if buf.len() > MAX_FILE_BYTES {
        return Err(PackError::malformed(
            &label,
            key,
            format!("is over the {MAX_FILE_BYTES} byte limit"),
        ));
    }
    let text =
        String::from_utf8(buf).map_err(|_| PackError::malformed(&label, key, "must be UTF-8"))?;
    tracing::debug!(file = %label, bytes = text.len(), "pack file read");
    Ok((label, text))
}

// frob:ticket 01M9ZC22W1GBJ7JC7MQ79RYNFF
/// Every file and symlinked entry under `root` (relative, `/`-separated), failing on any
/// unreadable directory. Hidden files are listed; no ignore file prunes the walk. gob-walk
/// never enters `.git`, `.frob` or `.grimble` (no pack ships those) and the generated report
/// dirs are opted back in, so nothing a pack could declare is hidden.
fn walk(root: &Path) -> Result<Vec<String>, gob_walk::StrictWalkError> {
    let config = gob_walk::WalkConfig {
        exclude: gob_walk::GENERATED_DIRS
            .iter()
            .map(|d| format!("!{}", d.name))
            .collect(),
        size_cap: u64::MAX,
        ignore_files: false,
        ..gob_walk::WalkConfig::default()
    };
    // Files in a directory MAX_DEPTH levels down sit at walker depth MAX_DEPTH + 1.
    let walked = gob_walk::walk_paths_strict(root, &config, Some(MAX_DEPTH + 1))?;
    let mut files: Vec<String> = walked.files.into_iter().map(|f| f.path).collect();
    files.extend(walked.symlinks);
    Ok(files)
}

/// Expands `patterns` against the files under `root`; sorted, de-duplicated relative paths.
///
/// A pattern matching nothing is PACK005 (a declared rule file that is absent is never skipped).
pub(crate) fn expand(
    root: &Path,
    patterns: &[String],
    key: &str,
) -> Result<Vec<String>, PackError> {
    let label = gob_path::Shown::with_home(root, None).to_string();
    let files =
        walk(root).map_err(|e| PackError::malformed(&label, key, format!("cannot list: {e}")))?;
    let mut found = BTreeSet::new();
    for p in patterns {
        let matcher = Pattern::new(p, Dialect::Plain)
            .map_err(|e| PackError::malformed(&label, key, format!("bad glob `{p}`: {e}")))?;
        let before = found.len();
        found.extend(
            files
                .iter()
                .filter(|f| matcher.is_match(f.as_str()))
                .cloned(),
        );
        if found.len() == before {
            return Err(PackError::malformed(
                &label,
                key,
                format!("`{p}` matches no file"),
            ));
        }
    }
    Ok(found.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::{MAX_DEPTH, walk};

    // frob:ticket 01M9ZC22W1GBJ7JC7MQ79RYNFF
    // frob:tests crates/gob-packs/src/loader/read.rs::walk
    #[test]
    fn walk_lists_hidden_files_and_honours_the_depth_cap() {
        let dir = tempfile::tempdir().unwrap();
        let mut deep = dir.path().to_path_buf();
        for i in 0..MAX_DEPTH {
            deep.push(format!("d{i}"));
        }
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(deep.join("edge.rule"), "x").unwrap();
        std::fs::write(dir.path().join(".hidden.rule"), "x").unwrap();
        let too_deep = deep.join("one_more");
        std::fs::create_dir_all(&too_deep).unwrap();
        std::fs::write(too_deep.join("lost.rule"), "x").unwrap();
        let files = walk(dir.path()).unwrap();
        assert!(files.contains(&".hidden.rule".to_owned()), "{files:?}");
        assert!(files.iter().any(|f| f.ends_with("/edge.rule")), "{files:?}");
        assert!(!files.iter().any(|f| f.ends_with("lost.rule")), "{files:?}");
    }

    // frob:ticket 01M9ZC22W1GBJ7JC7MQ79RYNFF
    // frob:tests crates/gob-packs/src/loader/read.rs::walk
    #[test]
    fn walk_fails_when_the_directory_cannot_be_listed() {
        let dir = tempfile::tempdir().unwrap();
        let err = walk(&dir.path().join("absent")).unwrap_err();
        assert!(err.to_string().contains("absent"), "{err}");
    }
}
