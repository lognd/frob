//! Filesystem primitives shared by every goblin: the one atomic file write, the one
//! path canonicalization ([`canonical`]) and the git common-dir lookup ([`git_common_dir`]).
//!
//! Every write that must leave the target wholly old or wholly new goes through
//! [`write_atomic`] (or [`write_atomic_private`] for owner-only files); the
//! inventory test in `tests/it/inventory.rs` fails on any hand-rolled temp-and-rename.

// frob:ticket 01M43JETBHW7FYNMR6SGVWFAEV

// frob:ticket 01M4M52WKHGXADHPQ08J1AS8BJ
mod commit;
mod ensure;
mod gitdir;
mod node_modules;
mod path;
mod realdir;
mod transient;
mod tree;

pub use commit::{CommitError, Edit, commit_atomic, commit_with};
pub use ensure::{
    MAX_CONFIG_BYTES, copy_tree, ensure_parent, read_capped_bytes, read_optional,
    read_regular_capped, read_regular_capped_bytes, read_repo_file_capped,
    remove_dir_all_if_present, remove_file_if_present, text_matches,
};

pub use gitdir::git_common_dir;
pub use node_modules::{bin_shim, node_modules_dirs};
pub use path::{
    Style, canonical, has_dot_component, path_has_dot_component, path_strictly_inside,
    simplify_verbatim, strictly_inside,
};
pub use realdir::{dir_entries, entry_metadata, is_real_dir};
pub use transient::{
    ATTEMPTS, backoff, is_transient, is_transient_code, retry_transient, retry_with,
};
pub use tree::{files_under, set_tree_readonly, temp_dir};

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Process-wide counter so concurrent writers of one target never share a temp name.
static SEQ: AtomicU64 = AtomicU64::new(0);

/// How the staged file is created.
#[derive(Clone, Copy)]
enum Perms {
    /// Inherit the target's permissions when it exists.
    Inherit,
    /// Owner read/write only (mode 0600 on Unix).
    Private,
    /// Executable (mode 0755 on Unix), for scripts and hooks.
    Executable,
}

/// The sibling temp path a write of `path` stages into.
///
/// The name is derived from the process and a counter alone, never from the target's own name,
/// so a target whose name is already at the OS limit still gets a temp name that fits.
// frob:ticket 01M91R3CK132XR0HR8M020Q3PJ
fn temp_sibling(path: &Path) -> PathBuf {
    let name = format!(
        ".frob-{}-{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    );
    path.with_file_name(name)
}

/// Create the staged file exclusively with the requested permissions.
fn create_staged(tmp: &Path, target: &Path, perms: Perms) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        match perms {
            Perms::Private => {
                opts.mode(0o600);
            }
            Perms::Executable => {
                opts.mode(0o755);
            }
            Perms::Inherit => {}
        }
    }
    let file = opts.open(tmp)?;
    if matches!(perms, Perms::Inherit)
        && let Ok(meta) = fs::metadata(target)
    {
        file.set_permissions(meta.permissions())?;
    }
    Ok(file)
}

/// Flush the directory entry of a renamed file to disk (Unix; a no-op elsewhere).
#[cfg_attr(not(unix), allow(clippy::unnecessary_wraps))]
fn sync_parent(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        let dir = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };
        File::open(dir)?.sync_all()?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

/// Rename the staged file over `target`.
///
/// On Windows a read-only target refuses the replace. That is a deliberate protection, so the
/// refusal is returned as it is and the caller's cleanup removes the staged file; the flag is
/// never cleared on the caller's behalf. A transient sharing violation is retried first.
// frob:ticket 01M91R3CK132XR0HR8M020Q3PJ
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
fn commit_staged(tmp: &Path, target: &Path) -> io::Result<()> {
    // A reader holding the target open makes Windows refuse the replace for a moment.
    retry_transient(|| fs::rename(tmp, target))
}

/// Shared body: stage, sync, rename, sync the parent, clean up on failure.
// frob:ticket 01M91R3CK132XR0HR8M020Q3PJ
fn write_with(
    path: &Path,
    bytes: &[u8],
    perms: Perms,
    put: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let tmp = temp_sibling(path);
    let staged = (|| {
        let mut file = create_staged(&tmp, path, perms)?;
        put(&mut file, bytes)?;
        file.sync_all()
    })();
    let done = staged.and_then(|()| commit_staged(&tmp, path));
    if let Err(err) = &done {
        tracing::warn!(path = ?path, %err, "atomic write failed; target untouched");
        // every failure after the temp may exist removes it; a leftover is only logged
        if let Err(rm) = remove_file_if_present(&tmp) {
            tracing::warn!(tmp = ?tmp, err = %rm, "could not remove the staged temp file");
        }
        return done;
    }
    // The rename is committed and the content is in place; a failed directory sync only means
    // the entry may not be durable yet, which is logged rather than reported as a failed write.
    if let Err(err) = sync_parent(path) {
        tracing::warn!(path = ?path, %err, "parent directory sync failed after the rename committed");
    }
    tracing::debug!(path = ?path, bytes = bytes.len(), "atomic write committed");
    Ok(())
}

/// Write `bytes` to `path` so the target is wholly old or wholly new, never truncated.
///
/// `put` performs the byte transfer into the staged file (tests inject a fault there).
///
/// # Errors
/// The I/O error from staging, syncing or renaming; the target is left untouched
/// and the temp file removed.
pub fn write_atomic_with(
    path: &Path,
    bytes: &[u8],
    put: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
) -> io::Result<()> {
    write_with(path, bytes, Perms::Inherit, put)
}

/// Write `bytes` to `path` atomically (temp sibling, fsync, rename, parent fsync).
///
/// An existing target keeps its permissions.
///
/// # Errors
/// The I/O error from staging, syncing or renaming; the target is left untouched.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_with(path, bytes, Perms::Inherit, Write::write_all)
}

/// Write `bytes` to `path` atomically into an owner-only (0600 on Unix) file.
///
/// # Errors
/// The I/O error from staging, syncing or renaming; the target is left untouched.
pub fn write_atomic_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_with(path, bytes, Perms::Private, Write::write_all)
}

/// Write `bytes` to `path` atomically into an executable (0755 on Unix) file.
///
/// # Errors
/// The I/O error from staging, syncing or renaming; the target is left untouched.
pub fn write_atomic_executable(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_with(path, bytes, Perms::Executable, Write::write_all)
}

/// Hard-link `from` to `to` without clobbering: a `to` that already exists is left as it is.
///
/// Used to put a moved-aside record back only when nothing new took its name meanwhile.
///
/// # Errors
/// Any link failure other than `to` already existing.
// frob:ticket 01M92B4D7ZNKBW5ACK3WAVAEDX
pub fn link_no_clobber(from: &Path, to: &Path) -> io::Result<()> {
    match fs::hard_link(from, to) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => Err(e),
        Ok(()) | Err(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-fs/src/lib.rs::link_no_clobber
    // frob:ticket 01M92B4D7ZNKBW5ACK3WAVAEDX
    #[test]
    fn link_no_clobber_keeps_an_existing_target_and_reports_other_failures() {
        let dir = tempfile::tempdir().unwrap();
        let from = dir.path().join("from");
        let to = dir.path().join("to");
        fs::write(&from, "new").unwrap();
        fs::write(&to, "held").unwrap();
        link_no_clobber(&from, &to).unwrap();
        assert_eq!(fs::read_to_string(&to).unwrap(), "held");
        fs::remove_file(&to).unwrap();
        link_no_clobber(&from, &to).unwrap();
        assert_eq!(fs::read_to_string(&to).unwrap(), "new");
        assert!(link_no_clobber(&dir.path().join("missing"), &dir.path().join("x")).is_err());
    }

    // frob:tests crates/gob-fs/src/lib.rs::write_atomic_with
    #[test]
    fn killed_write_leaves_the_old_file_whole() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.txt");
        fs::write(&path, "old contents").unwrap();
        let err = write_atomic_with(&path, b"brand new contents", |f, b| {
            f.write_all(&b[..5])?;
            Err(io::Error::other("killed after 5 bytes"))
        });
        assert!(err.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "old contents");
        let leftovers = fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(leftovers, 1, "temp file removed");
    }

    // frob:tests crates/gob-fs/src/lib.rs::write_atomic
    #[test]
    fn completed_write_is_wholly_new() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.txt");
        fs::write(&path, "old").unwrap();
        write_atomic(&path, b"new").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    // frob:tests crates/gob-fs/src/lib.rs::write_atomic
    // frob:ticket 01M91R3CK132XR0HR8M020Q3PJ
    #[test]
    fn a_target_name_at_the_os_limit_still_writes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a".repeat(250));
        write_atomic(&path, b"long").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"long");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    // frob:tests crates/gob-fs/src/lib.rs::write_atomic
    // frob:ticket 01M91R3CK132XR0HR8M020Q3PJ
    #[cfg(windows)]
    #[test]
    fn a_read_only_target_is_refused_untouched_and_leaves_no_temp_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ro.txt");
        fs::write(&path, "old").unwrap();
        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&path, perms).unwrap();
        assert!(write_atomic(&path, b"new").is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    // frob:tests crates/gob-fs/src/lib.rs::write_atomic
    #[test]
    fn bare_relative_parent_syncs_the_current_dir() {
        assert!(sync_parent(Path::new("bare.txt")).is_ok());
    }

    // frob:tests crates/gob-fs/src/lib.rs::write_atomic_private
    // frob:ticket 01M8NH6MBVVSJWWP9GBGS21ZFH
    #[cfg(unix)]
    #[test]
    fn a_symlink_planted_at_the_target_is_replaced_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let victim = dir.path().join("victim.txt");
        fs::write(&victim, "untouched").unwrap();
        let path = dir.path().join("explain-1-x.md");
        std::os::unix::fs::symlink(&victim, &path).unwrap();
        write_atomic_private(&path, b"page").unwrap();
        assert_eq!(fs::read_to_string(&victim).unwrap(), "untouched");
        assert_eq!(fs::read_to_string(&path).unwrap(), "page");
        assert!(
            !fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    // frob:tests crates/gob-fs/src/lib.rs::write_atomic_private
    #[cfg(unix)]
    #[test]
    fn private_write_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("k");
        write_atomic_private(&path, b"secret").unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    // frob:tests crates/gob-fs/src/lib.rs::write_atomic
    #[cfg(unix)]
    #[test]
    fn existing_permissions_are_kept() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.sh");
        fs::write(&path, "a").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        write_atomic(&path, b"b").unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o755
        );
    }
}
