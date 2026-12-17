//! Per-crate mirrors of repository files that a crate embeds with `include_str!`.
//!
//! The repository file stays the source of truth. A crate that embeds it includes a copy under
//! `crates/<crate>/embedded/<repo-relative path>` instead, so the packaged crate holds every file
//! its build reads. The copies are generated (`cargo dev gen embedded`) and checked (GEN001), so a
//! stale mirror fails CI. Which files to mirror is read from the sources: each non-test include
//! that resolves under the crate's `embedded/` names its source by the rest of the path.

// frob:ticket 01M952AEW2F9WCHMWWMM4VNWEH

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::files::GenFile;
use crate::package_includes::{self, GuardError};

/// Directory of a crate that holds the mirrored files.
pub const EMBEDDED_DIR: &str = "embedded";

/// Why the mirrors could not be generated.
#[derive(Debug, thiserror::Error)]
pub enum EmbeddedError {
    /// A crate includes a file outside its directory, or a source could not be scanned.
    #[error(transparent)]
    Guard(#[from] GuardError),
    /// A mirrored source file is missing or not UTF-8 text.
    #[error("{krate}: mirrors `{source_path}` but cannot read it: {source}")]
    Source {
        /// The crate that includes the mirror.
        krate: String,
        /// The repo-relative source path.
        source_path: String,
        /// Underlying error.
        source: std::io::Error,
    },
}

// frob:ticket 01M952AEW2F9WCHMWWMM4VNWEH
/// Whether `path` (repo-relative, `/`-separated) is a mirrored copy under a crate's `embedded/`.
pub fn is_embedded_path(path: &str) -> bool {
    path.starts_with("crates/") && path.contains(&format!("/{EMBEDDED_DIR}/"))
}

// frob:ticket 01M952AEW2F9WCHMWWMM4VNWEH
/// The repo-relative source a mirror at `target` copies, when `target` is under `<crate_dir>/embedded/`.
pub fn mirror_source<'a>(crate_dir: &str, target: &'a str) -> Option<&'a str> {
    target
        .strip_prefix(crate_dir)?
        .strip_prefix('/')?
        .strip_prefix(EMBEDDED_DIR)?
        .strip_prefix('/')
}

/// The text of `source_path`: a file generated in this run wins over the one on disk.
fn mirror_content(
    root: &Path,
    krate: &str,
    source_path: &str,
    generated: &[GenFile],
) -> Result<String, EmbeddedError> {
    if let Some(file) = generated.iter().find(|f| f.path == source_path) {
        return Ok(file.content.clone());
    }
    std::fs::read_to_string(root.join(source_path)).map_err(|source| EmbeddedError::Source {
        krate: krate.to_owned(),
        source_path: source_path.to_owned(),
        source,
    })
}

/// The mirror files every publishable crate under `root` needs, after checking no include leaves
/// its crate (the packaging guard).
///
/// `generated` is what the other generators produced in the same run: a mirrored file that is
/// itself generated is copied from there, so one `cargo dev gen all` leaves nothing stale.
///
/// # Errors
/// [`EmbeddedError`] when an include leaves its crate, or a mirrored source cannot be read.
pub fn generate(root: &Path, generated: &[GenFile]) -> Result<Vec<GenFile>, EmbeddedError> {
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for (dir, includes) in package_includes::check(root)? {
        for include in includes {
            let Some(rest) = mirror_source(&dir, &include.target) else {
                continue;
            };
            let content = mirror_content(root, &dir, rest, generated)?;
            files.insert(include.target, content);
        }
    }
    tracing::info!(files = files.len(), "embedded mirrors");
    let mut out: Vec<GenFile> = files
        .into_iter()
        .map(|(path, content)| GenFile { path, content })
        .collect();
    out.extend(tutorial_manifest(root)?);
    Ok(out)
}

/// Repo-relative path of the generated tutorial manifest.
pub const TUTORIAL_MANIFEST: &str = "docs/tutorial/MANIFEST.toml";

/// The topic id and path of each `*.md` file among `paths`.
// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
fn topic_files(paths: Vec<PathBuf>) -> Vec<(String, PathBuf)> {
    paths
        .into_iter()
        .filter(|f| f.extension().is_some_and(|e| e == "md"))
        .filter_map(|f| {
            let id = f
                .file_stem()
                .and_then(gob_path::exact_text)
                .map(str::to_owned)?;
            Some((id, f))
        })
        .collect()
}

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9
// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
/// `docs/tutorial/MANIFEST.toml`: the sha256, token count and status of every topic file plus the set digests (lock c of docs/design/shared/tutorial.md section 4a). None when there is no `docs/tutorial`.
fn tutorial_manifest(root: &Path) -> Result<Option<GenFile>, EmbeddedError> {
    let dir = root.join("docs/tutorial");
    let Ok(products) = gob_fs::dir_entries(&dir) else {
        return Ok(None);
    };
    let io = |krate: &str, path: &Path, source| EmbeddedError::Source {
        krate: krate.to_owned(),
        source_path: gob_path::Shown::with_home(path, None).to_string(),
        source,
    };
    let mut sets = Vec::new();
    for entry in products.into_iter().filter(|e| e.path().is_dir()) {
        let Some(product) = gob_path::exact_text(&entry.file_name()).map(str::to_owned) else {
            continue;
        };
        let mut topics = Vec::new();
        let listing =
            gob_fs::dir_entries(&entry.path()).map_err(|e| io(&product, &entry.path(), e))?;
        let paths: Vec<PathBuf> = listing.iter().map(std::fs::DirEntry::path).collect();
        for (id, file) in topic_files(paths) {
            let text = std::fs::read_to_string(&file).map_err(|e| io(&product, &file, e))?;
            topics.push((id, text));
        }
        sets.push((product, topics));
    }
    let marker = crate::render::marker_text("embedded");
    Ok(Some(GenFile {
        path: TUTORIAL_MANIFEST.to_owned(),
        content: gob_cli::manifest_toml(&marker, &sets),
    }))
}
