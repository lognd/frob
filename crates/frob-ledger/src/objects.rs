//! Generic object access for crates that store other ledger objects beside tickets.
//!
//! Milestones and cycles (`frob-pm`) live under the tickets directory in
//! their own sub-directories (`_milestones/<ULID>/`), event-sourced like
//! tickets (pm-and-releases.md section 18). This module is the whole of what such a
//! crate needs from the ledger: read files of the ledger tip and commit
//! files through the same compare-and-swap path every ticket verb uses. It
//! knows nothing about the formats it carries, and ticket reads never see
//! these paths (a ticket is a `<ULID>/ticket.md` directly below the tickets
//! directory).

// frob:ticket 01M4069QWSJEH5KW8K0YR8CA0D
use gob_git::{CommitOptions, Oid, RelPath};

pub use crate::integrate;

use crate::error::Result;
use crate::ledger::Ledger;

/// One file below a directory of a ledger tip, with its text when the caller asked for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeFile {
    /// Path relative to the directory that was read.
    pub path: String,
    /// `None` when the file was not selected; `Some(Err(reason))` when it was unreadable or not UTF-8.
    pub text: Option<std::result::Result<String, String>>,
}

impl Ledger {
    /// The current ledger tip as a hex commit id, or `None` before the first commit.
    ///
    /// # Errors
    ///
    /// [`crate::LedgerError::RefMissing`], detached HEAD in branch mode, or git failures.
    pub fn tip_hex(&self) -> Result<Option<String>> {
        let ref_name = self.ledger_ref()?;
        Ok(self.tip_of(&ref_name)?.map(|t| t.to_string()))
    }

    /// Repo-relative paths of every file below `dir` at commit `tip`, relative to `dir`; empty when absent.
    ///
    /// # Errors
    ///
    /// Git read failures.
    pub fn list_files_below(&self, tip: &str, dir: &str) -> Result<Vec<String>> {
        self.list_files(&format!("{tip}:{dir}"))
    }

    /// Every file below `dir` at commit `tip` from one tree walk, with the text of those `keep` selects read in one batch.
    ///
    /// Equal to [`Self::list_files_below`] plus one [`Self::read_text_at`] per selected file, without
    /// resolving the revision and the path again for each of them. Files come in path order.
    ///
    /// # Errors
    ///
    /// Git read failures of the walk or of the blobs themselves; one file that is not UTF-8 or too
    /// large is reported in its own [`TreeFile::text`] instead.
    // frob:ticket 01M92Y4FMXMDA2EQM1G1DR1HHS
    pub fn read_files_below(
        &self,
        tip: &str,
        dir: &str,
        keep: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<TreeFile>> {
        let listed = self.list_blobs(&format!("{tip}:{dir}"))?;
        let oids: Vec<Oid> = listed
            .iter()
            .filter(|(path, _)| keep(path))
            .map(|(_, oid)| *oid)
            .collect();
        let mut blobs = self.read_event_blobs(&oids)?.into_iter();
        Ok(listed
            .into_iter()
            .map(|(path, _)| {
                let text = keep(&path).then(|| {
                    blobs
                        .next()
                        .unwrap_or_else(|| Err("blob missing from the batch".to_owned()))
                        .and_then(|b| {
                            String::from_utf8(b).map_err(|_| "not valid UTF-8".to_owned())
                        })
                });
                TreeFile { path, text }
            })
            .collect())
    }

    /// The UTF-8 text of `path` at commit `tip`, or `None` when the file does not exist.
    ///
    /// # Errors
    ///
    /// Git read failures or [`crate::LedgerError::Malformed`] for non-UTF-8 content.
    pub fn read_text_at(&self, tip: &str, path: &str) -> Result<Option<String>> {
        self.text(tip, path)
    }

    /// Commit `changes` (`None` deletes) on the ledger ref in one commit with CAS retry.
    ///
    /// Paths are repo-relative and must lie below the tickets directory. This
    /// is the append path for non-ticket objects: callers write event files
    /// and re-folded frontmatter together, exactly as ticket verbs do.
    ///
    /// # Errors
    ///
    /// A path error, or git failures including exhausted compare-and-swap retries.
    pub fn commit_files(
        &self,
        message: &str,
        changes: &[(String, Option<Vec<u8>>)],
    ) -> Result<Oid> {
        let ref_name = self.ledger_write_ref()?;
        let mut rel = Vec::with_capacity(changes.len());
        for (path, bytes) in changes {
            if let Some(b) = bytes {
                self.refuse_private(&String::from_utf8_lossy(b))?;
            }
            rel.push((RelPath::new(path.clone())?, bytes.clone()));
        }
        let opts = CommitOptions {
            cas_retries: self.cfg.cas_retries,
            author: None,
        };
        let out = self.repo.commit_paths(&ref_name, &rel, message, &opts)?;
        tracing::info!(commit = %out.oid, files = changes.len(), retries = out.retries, message, "ledger object commit");
        Ok(out.oid)
    }

    /// [`Self::commit_files`] that only commits on top of the tip `expected` (`None` = no commits yet).
    ///
    /// For a caller that decided what to write from the tree at `expected` (a uniqueness check):
    /// when another writer moved the ref meanwhile, [`gob_git::GitError::TipMoved`] is returned
    /// instead of silently re-applying `changes` over the newer tip, and the caller re-reads and decides again.
    ///
    /// # Errors
    ///
    /// [`gob_git::GitError::TipMoved`] when the ledger is not at `expected`, an unparsable `expected`,
    /// plus everything [`Self::commit_files`] returns.
    // frob:ticket 01M97GZS4F7H60D7MP7HYXQ7WG
    pub fn commit_files_expecting(
        &self,
        expected: Option<&str>,
        message: &str,
        changes: &[(String, Option<Vec<u8>>)],
    ) -> Result<Oid> {
        let ref_name = self.ledger_write_ref()?;
        let expected = expected
            .map(|hex| Oid::from_hex(hex.as_bytes()))
            .transpose()
            .map_err(|e| crate::LedgerError::invalid(format!("not a commit id: {e}")))?;
        let mut rel = Vec::with_capacity(changes.len());
        for (path, bytes) in changes {
            if let Some(b) = bytes {
                self.refuse_private(&String::from_utf8_lossy(b))?;
            }
            rel.push((RelPath::new(path.clone())?, bytes.clone()));
        }
        let opts = CommitOptions {
            cas_retries: self.cfg.cas_retries,
            author: None,
        };
        let out = self
            .repo
            .commit_paths_expecting(&ref_name, expected, &rel, message, &opts)?;
        tracing::info!(commit = %out.oid, files = changes.len(), retries = out.retries, message, "ledger object commit on an expected tip");
        Ok(out.oid)
    }
}
