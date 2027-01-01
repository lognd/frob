//! The path discipline of every deletion: admit a path only inside a known root.
//!
//! Roots are canonicalised once (through `gob_exec::canonical`). A candidate is admitted when it
//! is absolute, free of any `.` or `..` component in any path style (refused before any
//! comparison), is not itself a symlink, and its canonical form lies strictly below a root
//! (compared by whole normalized components through `gob_exec::path_strictly_inside`, never by
//! string prefix, so
//! `/a/target-old` is not inside `/a/target`). A path that reaches outside through a
//! symlinked parent canonicalises outside the roots and is refused. The admitted,
//! canonical path is what callers delete, so no check is made on one path and the
//! delete on another.
// frob:ticket 01M424QEMYGC9VZZYX9BZXZK29

use gob_path::Shown;
use std::path::{Path, PathBuf};

/// Why a path was not admitted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum JailError {
    /// The path is relative or contains a `.` or `..` component.
    #[error("{0} is not an absolute path without `.` or `..` components")]
    NotAbsolute(PathBuf),
    /// The path itself is a symlink; frob never deletes through or instead of one.
    #[error("{0} is a symlink")]
    Symlink(PathBuf),
    /// The path cannot be resolved (missing or unreadable).
    #[error("{path} cannot be resolved: {reason}")]
    Unresolvable {
        /// The path asked about.
        path: PathBuf,
        /// The OS error text.
        reason: String,
    },
    /// The path resolves outside every root, or is a root itself.
    #[error("{0} is outside the directories frob may collect")]
    Outside(PathBuf),
}

/// A set of canonical roots that deletions must stay strictly below.
#[derive(Debug, Clone, Default)]
pub struct Jail {
    roots: Vec<PathBuf>,
}

impl Jail {
    /// A jail over `roots`; a root that does not exist is dropped (nothing can be below it).
    pub fn new(roots: impl IntoIterator<Item = PathBuf>) -> Self {
        let roots = roots
            .into_iter()
            .filter_map(|r| match gob_exec::canonical(&r) {
                Ok(c) => Some(c),
                Err(e) => {
                    tracing::debug!(root = %Shown::of(&r), error = %e, "gc root absent; dropped");
                    None
                }
            })
            .collect();
        Self { roots }
    }

    /// The canonical roots.
    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    /// The canonical form of `path` when it may be deleted, else the reason it may not.
    ///
    /// # Errors
    ///
    /// A [`JailError`] for a relative or `..` path, a symlink, an unresolvable path
    /// or one that resolves outside (or equal to) every root.
    pub fn admit(&self, path: &Path) -> Result<PathBuf, JailError> {
        if !path.is_absolute() || gob_exec::path_has_dot_component(path) {
            return Err(JailError::NotAbsolute(path.to_path_buf()));
        }
        let meta = std::fs::symlink_metadata(path).map_err(|e| JailError::Unresolvable {
            path: path.to_path_buf(),
            reason: e.to_string(),
        })?;
        if meta.file_type().is_symlink() {
            return Err(JailError::Symlink(path.to_path_buf()));
        }
        let canon = gob_exec::canonical(path).map_err(|e| JailError::Unresolvable {
            path: path.to_path_buf(),
            reason: e.to_string(),
        })?;
        if self
            .roots
            .iter()
            .any(|r| gob_exec::path_strictly_inside(r, &canon))
        {
            Ok(canon)
        } else {
            // frob:ticket 01MA5508ATAGFPBCYW8558FC21
            // Not a warning: every caller reports the refusal itself (a kept-because reason, a gc
            // warning, or the returned error), and a worktree that lives outside gc's roots by
            // design (another drive, the land checkout) would otherwise warn on every land.
            tracing::debug!(path = %Shown::of(path), resolved = %Shown::of(&canon), "gc refused a path outside its roots");
            Err(JailError::Outside(path.to_path_buf()))
        }
    }

    /// Delete the tree at `path` after admitting it; returns the canonical path removed.
    ///
    /// `std::fs::remove_dir_all` unlinks a symlink inside the tree instead of
    /// following it, so nothing outside the admitted tree is touched.
    ///
    /// # Errors
    ///
    /// The [`JailError`] when not admitted, or the OS error text when deleting fails.
    // frob:ticket 01MB853VFAF26V6THZEB5YN1JN
    pub fn remove(&self, path: &Path) -> Result<PathBuf, String> {
        let canon = self.admit(path).map_err(|e| e.to_string())?;
        let meta = std::fs::symlink_metadata(&canon).map_err(|e| e.to_string())?;
        match delete_entry(&canon, meta.is_dir()) {
            Ok(()) => {
                tracing::info!(path = %Shown::of(&canon), "gc removed");
                Ok(canon)
            }
            Err(e) => {
                tracing::warn!(path = %Shown::of(&canon), error = %e, "gc removal failed");
                Err(format!("{}: {e}", Shown::of(&canon)))
            }
        }
    }
}

// frob:ticket 01MB853VFAF26V6THZEB5YN1JN
/// Delete `canon`: a directory with everything under it, anything else as a single file.
fn delete_entry(canon: &Path, is_dir: bool) -> std::io::Result<()> {
    if is_dir {
        gob_fs::remove_dir_all_if_present(canon)
    } else {
        gob_fs::remove_file_if_present(canon)
    }
}
