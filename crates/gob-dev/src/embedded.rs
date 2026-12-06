//! Per-crate mirrors of repository files that a crate embeds with `include_str!`.
//!
//! The repository file stays the source of truth. A crate that embeds it includes a copy under
//! `crates/<crate>/embedded/<repo-relative path>` instead, so the packaged crate holds every file
//! its build reads. The copies are generated (`cargo dev gen embedded`) and checked (GEN001), so a
//! stale mirror fails CI. Which files to mirror is read from the sources: each non-test include
//! that resolves under the crate's `embedded/` names its source by the rest of the path.

// frob:ticket 01M952AEW2F9WCHMWWMM4VNWEH

use std::collections::BTreeMap;
use std::path::Path;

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
    Ok(files
        .into_iter()
        .map(|(path, content)| GenFile { path, content })
        .collect())
}
