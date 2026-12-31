//! Leftover `<name>.removing` worktree directories: land renames a landed worktree aside
//! and deletes it on a thread that dies with the process, so the rest must be swept later.
// frob:ticket 01M4HF7GJZZ2EX5JNABSVTM10F

use gob_path::Shown;
use std::path::{Path, PathBuf};

use gob_git::Repo;

use super::jail::Jail;
use super::scan::scan;

/// Suffix of a worktree directory renamed aside and waiting for its deletion.
pub const SUFFIX: &str = ".removing";

/// File `frob land` writes into a worktree just before renaming it to `*.removing`; only directories carrying it are ours to delete.
pub const MARKER: &str = ".frob-removing";

/// Whether `dir` carries the removal marker, proving a land renamed it aside rather than an unrelated `*.removing` directory.
pub fn marked(dir: &Path) -> bool {
    std::fs::symlink_metadata(dir.join(MARKER)).is_ok_and(|m| m.is_file())
}

/// Every marked `*.removing` directory directly under `parent` that no registered worktree names.
pub fn leftovers(repo: &Repo, parent: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return Vec::new();
    };
    let canon = |p: &Path| gob_exec::canonical(p).unwrap_or_else(|_| p.to_path_buf());
    let registered: Vec<PathBuf> = match repo.list_worktrees() {
        Ok(infos) => infos.iter().map(|i| canon(&i.path)).collect(),
        Err(e) => {
            tracing::warn!(error = %e, "removing sweep could not list worktrees; sweeping nothing");
            return Vec::new();
        }
    };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| crate::pathtext::name_text(&e.file_name()).ends_with(SUFFIX))
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .filter(|p| marked(p))
        .filter(|p| !registered.contains(&canon(p)))
        .collect();
    out.sort();
    out
}

/// Delete every marked `*.removing` directory directly under `parent`, at once and whatever the gc throttle or report-only setting says.
///
/// A land on Windows can fail to delete the renamed-aside worktree because a build tool still holds a handle;
/// the lock is transient, so the next entry point (`work`, `land`, `refresh`) deletes what is left. Returns one warning per
/// directory that could not be deleted, each carrying the OS error text.
// frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
pub fn sweep_marked(parent: &Path) -> Vec<String> {
    marked_children(parent)
        .iter()
        .filter_map(|dir| delete_leftover(dir))
        .collect()
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// The marked `*.removing` directories directly under `parent`, sorted.
fn marked_children(parent: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| crate::pathtext::name_text(&e.file_name()).ends_with(SUFFIX))
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .filter(|p| marked(p))
        .collect();
    dirs.sort();
    dirs
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// Delete one leftover directory; the warning text when it could not be deleted.
fn delete_leftover(dir: &Path) -> Option<String> {
    match gob_fs::remove_dir_all_if_present(dir) {
        Ok(()) => {
            tracing::info!(dir = %Shown::of(dir), "removing leftover deleted");
            None
        }
        Err(e) => {
            let msg = format!("{}: leftover deletion failed: {e}", Shown::of(dir));
            tracing::warn!("{msg}");
            Some(msg)
        }
    }
}

/// Delete each of `dirs` through a jail rooted at `parent`; returns `(dir, bytes)` removed and the failures.
pub fn sweep(parent: &Path, dirs: &[PathBuf]) -> (Vec<(PathBuf, u64)>, Vec<String>) {
    let jail = Jail::new([parent.to_path_buf()]);
    let (mut done, mut failed) = (Vec::new(), Vec::new());
    for dir in dirs {
        let bytes = scan(dir).bytes;
        match jail.remove(dir) {
            Ok(_) => {
                tracing::info!(dir = %Shown::of(dir), bytes, "removing leftover deleted");
                done.push((dir.clone(), bytes));
            }
            Err(e) => failed.push(e),
        }
    }
    (done, failed)
}
