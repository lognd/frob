//! The blob store: inline under the threshold, the `dir:` store above it.
//!
//! Blobs are addressed by blake3 hex. Milestone 1 supports exactly `dir:` and
//! `https://` stores (tickets.md section 6, audit M35): `dir:` blobs live under
//! `.git/frob/artifacts` by default (outside `.frob/`, non-authoritative), and
//! `https://` URIs are recorded but never downloaded or uploaded.

use gob_path::{RelPath, Shown};
use std::path::{Path, PathBuf};

use gob_git::Repo;

use crate::config::EvidenceTable;
use crate::error::{EvidenceError, Result};
use crate::record::digest_hex;

/// Largest blob `fetch` reads; a bigger file is unmeasured, not loaded.
const MAX_BLOB_BYTES: u64 = 64 * 1024 * 1024;

/// Refuse anything but a regular file (never a symlink) of at most [`MAX_BLOB_BYTES`].
fn check_blob_file(path: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if !meta.is_file() {
        return Err(std::io::Error::other("not a regular file"));
    }
    if meta.len() > MAX_BLOB_BYTES {
        return Err(std::io::Error::other("blob exceeds the read cap"));
    }
    Ok(())
}

/// Read the blob at `path` once [`check_blob_file`] accepts it; the cap holds even when the file
/// grows between the metadata check and the read.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
fn read_capped(path: &Path) -> std::io::Result<Vec<u8>> {
    check_blob_file(path)?;
    gob_fs::read_capped_bytes(std::fs::File::open(path)?, MAX_BLOB_BYTES)
}

/// Store schemes of later milestones, rejected with a clear message.
const UNSUPPORTED: &[&str] = &["gh-artifact:", "gh-release:", "s3:", "gcs:"];

/// Where a stored blob can be found again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stored {
    /// Small enough to live in the event file.
    Inline(String),
    /// In a store; the event carries this URI.
    Uri(String),
}

/// The result of fetching a blob by URI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fetched {
    /// The verified bytes.
    Found(Vec<u8>),
    /// The blob cannot be measured now (missing, expired, corrupt or not downloadable).
    Unmeasured {
        /// The URI that was asked for.
        uri: String,
        /// Why it is unmeasured.
        reason: String,
    },
}

// frob:ticket 01M8M95E32C3X6FMTG5G2MX04T
/// Refuse a `dir:` store path that could leave the repository: absolute, rooted, drive-prefixed or containing `..`.
///
/// Both `/` and `\` count as separators on every platform, so a path that is harmless on this OS but escapes on another is refused too.
///
/// # Errors
///
/// [`EvidenceError::Config`] naming the offending path.
pub fn check_dir_path(rel: &str) -> Result<()> {
    let bytes = rel.as_bytes();
    let drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    let rooted = rel.starts_with(['/', '\\']) || Path::new(rel).has_root();
    let climbs = rel.split(['/', '\\']).any(|c| c == "..");
    if drive || rooted || climbs || Path::new(rel).is_absolute() {
        return Err(EvidenceError::Config(format!(
            "store directory `{rel}` must stay inside the repository: no `..`, absolute path or drive prefix"
        )));
    }
    Ok(())
}

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
/// Refuse a named-file name that is empty, hidden or holds anything but `[A-Za-z0-9._-]`.
fn check_named(name: &str) -> Result<()> {
    let ok = !name.is_empty()
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    if ok {
        Ok(())
    } else {
        Err(EvidenceError::Config(format!(
            "store file name `{name}` must be letters, digits, `.`, `_` or `-`"
        )))
    }
}

#[derive(Debug, Clone)]
enum Target {
    Dir { rel: String },
    Https { base: String },
}

/// The configured store plus the repository paths relative locations resolve against.
#[derive(Debug, Clone)]
pub struct BlobStore {
    target: Target,
    inline_max: usize,
    work_dir: Option<PathBuf>,
    common_dir: PathBuf,
}

impl BlobStore {
    /// Build the store described by `cfg` for `repo`.
    ///
    /// # Errors
    ///
    /// [`EvidenceError::Config`] for a store scheme other than `dir:` or `https://`.
    pub fn open(cfg: &EvidenceTable, repo: &Repo) -> Result<Self> {
        let raw = cfg.store.trim();
        let target = if raw.starts_with("https://") {
            Target::Https {
                base: raw.trim_end_matches('/').to_owned(),
            }
        } else if let Some(rel) = raw.strip_prefix("dir:") {
            Target::Dir {
                rel: rel.trim_end_matches('/').to_owned(),
            }
        } else if raw.contains("://") || UNSUPPORTED.iter().any(|p| raw.starts_with(p)) {
            return Err(EvidenceError::Config(format!(
                "store `{raw}` is not supported in milestone 1; use `dir:<path>` or an https URL"
            )));
        } else {
            Target::Dir {
                rel: raw.trim_end_matches('/').to_owned(),
            }
        };
        if let Target::Dir { rel } = &target {
            if rel.is_empty() {
                return Err(EvidenceError::Config("store directory is empty".to_owned()));
            }
            check_dir_path(rel)?;
        }
        let inline_max = usize::try_from(cfg.inline_max_bytes).unwrap_or(usize::MAX);
        tracing::debug!(store = raw, inline_max, "blob store opened");
        Ok(Self {
            target,
            inline_max,
            work_dir: repo.work_dir().map(Path::to_path_buf),
            common_dir: repo.common_dir().to_path_buf(),
        })
    }

    /// Resolve a `dir:` path: absolute as is, `.git/...` under the common dir, else under the work tree.
    fn resolve(&self, rel: &str) -> PathBuf {
        let path = Path::new(rel);
        if path.is_absolute() {
            return path.to_path_buf();
        }
        if let Some(rest) = rel.strip_prefix(".git/") {
            return self.common_dir.join(rest);
        }
        self.work_dir
            .as_deref()
            .unwrap_or(&self.common_dir)
            .join(rel)
    }

    /// Store `text`: inline when within the threshold, else in the store.
    ///
    /// With an `https://` store nothing is uploaded in milestone 1, so oversized
    /// text stays inline (and a warning is logged).
    ///
    /// # Errors
    ///
    /// [`EvidenceError::Io`] when the `dir:` store cannot be written.
    pub fn put(&self, text: &str) -> Result<Stored> {
        if text.len() <= self.inline_max {
            tracing::debug!(bytes = text.len(), "evidence stored inline");
            return Ok(Stored::Inline(text.to_owned()));
        }
        match &self.target {
            Target::Https { base } => {
                tracing::warn!(
                    base,
                    bytes = text.len(),
                    "https store is record-only in milestone 1; keeping the transcript inline"
                );
                Ok(Stored::Inline(text.to_owned()))
            }
            Target::Dir { rel } => Ok(Stored::Uri(self.write_dir(rel, text)?)),
        }
    }

    // frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
    /// Store `text` in the `dir:` store whatever its size; `None` for an `https://` store (record-only).
    ///
    /// # Errors
    ///
    /// [`EvidenceError::Io`] when the `dir:` store cannot be written.
    pub fn put_artifact(&self, text: &str) -> Result<Option<String>> {
        match &self.target {
            Target::Dir { rel } => self.write_dir(rel, text).map(Some),
            Target::Https { .. } => Ok(None),
        }
    }

    // frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
    /// The `dir:` URI of the artifact with `digest`; `None` for an `https://` store.
    pub fn artifact_uri(&self, digest: &str) -> Option<String> {
        match &self.target {
            Target::Dir { rel } => Some(format!("dir:{rel}/{digest}")),
            Target::Https { .. } => None,
        }
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// Write `text` under the mutable `name` in the `dir:` store (a run-summary header: `summary.<commit>...`).
    ///
    /// Unlike a blob the name is not a digest, so a later write replaces it. The same symlink and containment checks as a blob apply.
    ///
    /// # Errors
    ///
    /// [`EvidenceError::Config`] for an `https://` store or a name outside `[A-Za-z0-9._-]`, [`EvidenceError::Io`] when the write fails.
    pub fn put_named(&self, name: &str, text: &str) -> Result<()> {
        let Target::Dir { rel } = &self.target else {
            return Err(EvidenceError::Config(
                "run summaries need a `dir:` store; set [evidence] store = \"dir:.git/frob/artifacts\"".to_owned(),
            ));
        };
        check_named(name)?;
        check_dir_path(rel)?;
        let dir = self.resolve(rel);
        self.refuse_symlinked_store(rel, &dir)?;
        std::fs::create_dir_all(&dir).map_err(|e| EvidenceError::io(&dir, e))?;
        let path = dir.join(name);
        gob_fs::write_atomic(&path, text.as_bytes()).map_err(|e| EvidenceError::io(&path, e))
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// The text of the named file `name`, or `None` when it is absent, unreadable or the store is not a `dir:` store.
    pub fn read_named(&self, name: &str) -> Option<String> {
        let Target::Dir { rel } = &self.target else {
            return None;
        };
        check_named(name).ok()?;
        let bytes = read_capped(&self.resolve(rel).join(name)).ok()?;
        String::from_utf8(bytes).ok()
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// The names of the named files that start with `prefix`, sorted (empty for an `https://` store or an absent directory).
    pub fn list_named(&self, prefix: &str) -> Vec<String> {
        let Target::Dir { rel } = &self.target else {
            return Vec::new();
        };
        let Ok(entries) = gob_fs::dir_entries(&self.resolve(rel)) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .into_iter()
            .filter_map(|e| {
                gob_path::exact_text(std::path::Path::new(&e.file_name())).map(str::to_owned)
            })
            .filter(|n| n.starts_with(prefix) && check_named(n).is_ok())
            .collect();
        names.sort();
        names
    }

    /// Write `text` under its digest in the `dir:` store and return its `dir:` URI.
    // frob:ticket 01M8M95E32C3X6FMTG5G2MX04T
    fn write_dir(&self, rel: &str, text: &str) -> Result<String> {
        check_dir_path(rel)?;
        let hex = digest_hex(text.as_bytes());
        let dir = self.resolve(rel);
        self.refuse_symlinked_store(rel, &dir)?;
        let path = dir.join(&hex);
        // A file under the digest's name is trusted only when it still hashes to it: a torn or
        // tampered blob is rewritten instead of staying unmeasured forever.
        let intact = read_capped(&path).is_ok_and(|b| digest_hex(&b) == hex);
        if intact {
            tracing::debug!(path = %Shown::of(&path), "blob already stored");
        } else {
            std::fs::create_dir_all(&dir).map_err(|e| EvidenceError::io(&dir, e))?;
            gob_fs::write_atomic(&path, text.as_bytes())
                .map_err(|e| EvidenceError::io(&path, e))?;
            tracing::info!(path = %Shown::of(&path), bytes = text.len(), "blob stored");
        }
        Ok(format!("dir:{rel}/{hex}"))
    }

    // frob:ticket 01M8MR4ZGCA72ZCRM2PF5J1PJJ
    /// Refuse a store directory that is, or sits under, a symlink inside the repository: a link at
    /// `evidence/` would redirect writes to wherever the committer pointed it.
    ///
    /// Only the components below the repository base are inspected, so a system symlink above it
    /// (`/var` on some hosts) is not mistaken for one the repository planted.
    fn refuse_symlinked_store(&self, rel: &str, dir: &Path) -> Result<()> {
        let mut checked: Vec<PathBuf> = vec![dir.to_path_buf()];
        let mut contain_in: Option<PathBuf> = None;
        if !Path::new(rel).is_absolute() {
            let (base, tail) = match rel.strip_prefix(".git/") {
                Some(rest) => (self.common_dir.clone(), rest),
                None => (
                    self.work_dir
                        .clone()
                        .unwrap_or_else(|| self.common_dir.clone()),
                    rel,
                ),
            };
            contain_in = Some(base.clone());
            let mut at = base;
            for part in tail.split('/').filter(|p| !p.is_empty()) {
                at.push(part);
                checked.push(at.clone());
            }
        }
        for p in checked {
            if std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) {
                tracing::warn!(path = %Shown::of(&p), "evidence store path is a symlink; refused");
                return Err(EvidenceError::Config(format!(
                    "store directory `{rel}` is or passes through a symlink; replace it with a real directory"
                )));
            }
        }
        // A junction or mount point is not a symlink to `symlink_metadata` on every platform, so
        // the resolved directory must also sit under the resolved base.
        if let Some(base) = contain_in
            && let (Ok(real_dir), Ok(real_base)) =
                (gob_fs::canonical(dir), gob_fs::canonical(&base))
            && !real_dir.starts_with(&real_base)
        {
            tracing::warn!(path = %Shown::of(dir), "evidence store resolves outside the repository; refused");
            return Err(EvidenceError::Config(format!(
                "store directory `{rel}` resolves outside the repository"
            )));
        }
        Ok(())
    }

    // frob:ticket 01M7X35VAR5GZ8AQ5NGPAD8WST
    /// The host path of the blob a `dir:` URI names, only when it is `<store dir>/<one file name>`.
    ///
    /// A ledger event is untrusted input: an absolute path, a drive prefix, a `..` segment or a
    /// different directory is refused rather than read.
    fn confine(&self, rel: &str) -> std::result::Result<PathBuf, &'static str> {
        let Target::Dir { rel: store } = &self.target else {
            return Err("no dir: store is configured");
        };
        let (parent, name) = rel
            .rsplit_once('/')
            .ok_or("blob path is not inside the store")?;
        if parent != store || RelPath::new(name).is_err() {
            return Err("blob path is not inside the store");
        }
        Ok(self.resolve(rel))
    }

    /// Fetch the blob at `uri`; a missing blob (or an https URI) is `Unmeasured`, never an error.
    pub fn fetch(&self, uri: &str) -> Fetched {
        let Some(rel) = uri.strip_prefix("dir:") else {
            let reason = if uri.starts_with("https://") {
                "https artifacts are recorded only in milestone 1 (no download)"
            } else {
                "unsupported store scheme"
            };
            tracing::debug!(uri, reason, "blob not fetchable");
            return Fetched::Unmeasured {
                uri: uri.to_owned(),
                reason: reason.to_owned(),
            };
        };
        let path = match self.confine(rel) {
            Ok(p) => p,
            Err(reason) => {
                tracing::warn!(uri, reason, "dir: blob URI refused");
                return Fetched::Unmeasured {
                    uri: uri.to_owned(),
                    reason: reason.to_owned(),
                };
            }
        };
        match read_capped(&path) {
            Ok(bytes) => Fetched::Found(bytes),
            Err(e) => {
                tracing::info!(uri, path = %Shown::of(&path), error = %e, "blob missing; evidence is unmeasured");
                Fetched::Unmeasured {
                    uri: uri.to_owned(),
                    reason: format!("blob missing: {e}"),
                }
            }
        }
    }

    /// [`Self::fetch`] plus a blake3 check against `digest`; a mismatch is `Unmeasured`.
    pub fn fetch_verified(&self, uri: &str, digest: &str) -> Fetched {
        match self.fetch(uri) {
            Fetched::Found(bytes) if digest_hex(&bytes) != digest => {
                tracing::warn!(uri, "blob does not match its recorded digest");
                Fetched::Unmeasured {
                    uri: uri.to_owned(),
                    reason: "blob does not match its recorded digest".to_owned(),
                }
            }
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::check_dir_path;

    // frob:ticket 01M8M95E32C3X6FMTG5G2MX04T
    // frob:tests crates/frob-evidence/src/store.rs::check_dir_path
    #[test]
    fn escaping_store_paths_are_refused() {
        for bad in [
            "../../x",
            "a/../../x",
            "..",
            "/etc/x", // frob:accept PATH001 because="the escape under test"
            "\\\\server\\share",
            "C:/x",
            "C:\\x",
            "c:x",
            ".git/../../x",
            "a\\..\\..\\x",
        ] {
            assert!(check_dir_path(bad).is_err(), "{bad} must be refused");
        }
    }

    // frob:ticket 01M8M95E32C3X6FMTG5G2MX04T
    // frob:tests crates/frob-evidence/src/store.rs::check_dir_path
    #[test]
    fn in_repo_store_paths_are_accepted() {
        for ok in [".git/frob/artifacts", "build/blobs", "a..b/x", "x"] {
            assert!(check_dir_path(ok).is_ok(), "{ok} must be accepted");
        }
    }
}
