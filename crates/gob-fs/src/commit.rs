//! All-or-nothing multi-file writes: the one rewrite engine shared by `crunk rename` and `frob refactor move`
//! (docs/design/shared/refactoring.md section 8, open question Q8).

// frob:ticket 01MAE08QD24HNS913A3J604SVY

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// One file a verb will write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// Absolute path.
    pub path: PathBuf,
    /// The text the plan was built from, None when the file does not exist yet.
    pub before: Option<String>,
    /// The text to write.
    pub after: String,
}

/// Why a commit failed.
#[derive(Debug)]
pub struct CommitError {
    /// The file that failed.
    pub path: PathBuf,
    /// The OS error.
    pub source: io::Error,
    /// Files restored to their previous text.
    pub restored: usize,
}

impl fmt::Display for CommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cannot write {}: {} ({} earlier write(s) rolled back)",
            gob_path::Shown::of(&self.path),
            self.source,
            self.restored
        )
    }
}

impl std::error::Error for CommitError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// Put one already-written edit back to its previous state; true when it was restored.
fn rollback_one(done: &Edit, write: &impl Fn(&Path, &[u8]) -> io::Result<()>) -> bool {
    match &done.before {
        Some(text) => write(&done.path, text.as_bytes()).is_ok(),
        None => std::fs::remove_file(&done.path).is_ok(),
    }
}

/// Refuse a write when the file no longer holds the text the plan was built from, so an edit made
/// between planning and writing is never overwritten.
fn check_unchanged(edit: &Edit, read: &impl Fn(&Path) -> io::Result<String>) -> io::Result<()> {
    let now = match read(&edit.path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    if now == edit.before {
        Ok(())
    } else {
        Err(io::Error::other(
            "the file changed since the plan was made; rerun the command",
        ))
    }
}

/// Write every edit through `write` after checking each file with `read`; if one fails, put every earlier file back.
///
/// # Errors
///
/// [`CommitError`] naming the first file that failed to write.
pub fn commit_with(
    edits: &[Edit],
    read: impl Fn(&Path) -> io::Result<String>,
    write: impl Fn(&Path, &[u8]) -> io::Result<()>,
) -> Result<(), CommitError> {
    for (i, edit) in edits.iter().enumerate() {
        let result =
            check_unchanged(edit, &read).and_then(|()| write(&edit.path, edit.after.as_bytes()));
        if let Err(source) = result {
            tracing::warn!(path = %gob_path::Shown::of(&edit.path), error = %source, "write failed; rolling back");
            let mut restored = 0;
            for done in edits[..i].iter().rev() {
                if rollback_one(done, &write) {
                    restored += 1;
                } else {
                    tracing::error!(path = %gob_path::Shown::of(&done.path), "rollback failed");
                }
            }
            return Err(CommitError {
                path: edit.path.clone(),
                source,
                restored,
            });
        }
        tracing::debug!(path = %gob_path::Shown::of(&edit.path), "wrote");
    }
    Ok(())
}

/// Write `edits` with atomic per-file writes and all-or-nothing rollback.
///
/// # Errors
///
/// See [`commit_with`].
pub fn commit_atomic(edits: &[Edit]) -> Result<(), CommitError> {
    commit_with(edits, |p| std::fs::read_to_string(p), crate::write_atomic)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(path: &Path, after: &str) -> Edit {
        Edit {
            path: path.to_path_buf(),
            before: Some(std::fs::read_to_string(path).expect("read")),
            after: after.to_owned(),
        }
    }

    // frob:tests crates/gob-fs/src/commit.rs::commit_atomic
    #[test]
    fn a_file_edited_after_the_plan_rolls_every_earlier_write_back() {
        let dir = tempfile::tempdir().expect("dir");
        let (a, b) = (dir.path().join("a.txt"), dir.path().join("b.txt"));
        std::fs::write(&a, "old-a").expect("a");
        std::fs::write(&b, "old-b").expect("b");
        let plan = vec![edit(&a, "new-a"), edit(&b, "new-b")];
        std::fs::write(&b, "edited-meanwhile").expect("b2");
        let err = commit_atomic(&plan).expect_err("stale");
        assert_eq!((err.path, err.restored), (b.clone(), 1));
        assert_eq!(std::fs::read_to_string(&a).expect("a"), "old-a");
        assert_eq!(std::fs::read_to_string(&b).expect("b"), "edited-meanwhile");
    }

    // frob:tests crates/gob-fs/src/commit.rs::commit_atomic
    #[test]
    fn every_edit_lands_when_nothing_moved() {
        let dir = tempfile::tempdir().expect("dir");
        let a = dir.path().join("a.txt");
        std::fs::write(&a, "old").expect("a");
        commit_atomic(&[edit(&a, "new")]).expect("commit");
        assert_eq!(std::fs::read_to_string(&a).expect("a"), "new");
    }
}
