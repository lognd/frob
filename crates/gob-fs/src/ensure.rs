//! Idempotent filesystem steps (ensure a parent, remove if present, copy a tree) that callers
//! would otherwise guard with an `exists()` check, so no caller branches on data and then acts.

use std::fs;
use std::io;
use std::path::Path;

/// Create the parent directory of `path` (and its ancestors); a path with no parent needs none.
///
/// # Errors
/// The I/O error from creating the directory.
pub fn ensure_parent(path: &Path) -> io::Result<()> {
    path.parent().map_or(Ok(()), fs::create_dir_all)
}

/// Remove the file at `path`; a file that is already absent is success.
///
/// # Errors
/// Any I/O error other than the file not existing, after a transient sharing violation was retried.
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
pub fn remove_file_if_present(path: &Path) -> io::Result<()> {
    absent_is_ok(crate::retry_transient(|| fs::remove_file(path)))
}

/// Remove the directory tree at `path`; a tree that is already absent is success.
///
/// # Errors
/// Any I/O error other than the directory not existing, after a transient sharing violation was retried.
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
// frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
pub fn remove_dir_all_if_present(path: &Path) -> io::Result<()> {
    absent_is_ok(crate::transient::retry_transient_patient(|| {
        fs::remove_dir_all(path)
    }))
}

/// True when the file at `path` reads as UTF-8 text satisfying `pred`; unreadable counts as false.
pub fn text_matches(path: &Path, pred: impl FnOnce(&str) -> bool) -> bool {
    fs::read_to_string(path).is_ok_and(|text| pred(&text))
}

/// The UTF-8 text at `path`, or `None` when the file does not exist.
///
/// # Errors
/// Any I/O error other than "not found".
pub fn read_optional(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// The UTF-8 text of the regular file at `path`, read at most `cap` bytes, or `None` when the
/// file does not exist. A directory, FIFO, device or a file larger than `cap` is an error rather
/// than a hang or an unbounded allocation (a config file is data an attacker may shape).
///
/// # Errors
/// [`io::ErrorKind::InvalidInput`] for a non-regular or oversized file, [`io::ErrorKind::InvalidData`]
/// for non-UTF-8 content, and any I/O error other than "not found".
// frob:ticket 01M91R3BZZJFZMT64P9MK8WFJX
pub fn read_regular_capped(path: &Path, cap: u64) -> io::Result<Option<String>> {
    open_regular_within(path, cap)?
        .map(|file| read_capped(file, cap))
        .transpose()
}

/// The bytes of the regular file at `path`, read at most `cap` bytes, or `None` when the file
/// does not exist; the byte-level twin of [`read_regular_capped`] for binary stores and digests.
///
/// # Errors
/// [`io::ErrorKind::InvalidInput`] for a non-regular or oversized file, and any I/O error other
/// than "not found".
// frob:ticket 01M91R3BZZJFZMT64P9MK8WFJX
pub fn read_regular_capped_bytes(path: &Path, cap: u64) -> io::Result<Option<Vec<u8>>> {
    open_regular_within(path, cap)?
        .map(|file| read_capped_bytes(file, cap))
        .transpose()
}

/// The most a repository configuration or manifest file is read by [`read_repo_file_capped`] callers.
pub const MAX_CONFIG_BYTES: u64 = 16 * 1024 * 1024;

/// The UTF-8 text of the repository file `root/rel`, or `None` when it does not exist.
///
/// Repository files are data their author shapes, so every component of `rel` below `root` must be
/// a real directory or file: a symbolic link anywhere on the way (the file itself or a parent) is
/// refused rather than followed out of the repository, and the read is capped like
/// [`read_regular_capped`].
///
/// # Errors
/// [`io::ErrorKind::InvalidInput`] for a linked component, a `..`, rooted or drive-prefixed `rel`
/// (which would leave `root`), a non-regular or oversized file, plus
/// the errors of [`read_regular_capped`].
// frob:ticket 01M91GFH3CTB77GY2E6YVFF26Y
pub fn read_repo_file_capped(
    root: &Path,
    rel: impl AsRef<Path>,
    cap: u64,
) -> io::Result<Option<String>> {
    let mut at = root.to_path_buf();
    for part in rel.as_ref().components() {
        match part {
            std::path::Component::Normal(_) => {}
            std::path::Component::CurDir => continue,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "a repository file path must stay below its root (no `..`, root or drive)",
                ));
            }
        }
        at.push(part);
        match fs::symlink_metadata(&at) {
            Ok(meta) if meta.is_symlink() => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "a symbolic link on the path of a repository file",
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        }
    }
    read_regular_capped(&at, cap)
}

/// Open `path` for reading when it is a regular file no larger than `cap`; `None` when absent.
///
/// The type and size are checked twice: on the path first (so a directory is refused with a
/// clear kind), then again on the opened handle, because the path can be swapped for a FIFO or
/// device between the first check and the open. On Unix the open is non-blocking so a FIFO
/// swapped in cannot hang it, and the handle's own metadata is the one that decides.
// frob:ticket 01M91R3BZZJFZMT64P9MK8WFJX
fn open_regular_within(path: &Path, cap: u64) -> io::Result<Option<fs::File>> {
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    check_meta_within(&meta, cap)?;
    open_checked(path, cap).map(Some)
}

/// Open `path` and re-check the opened handle's own type and size against `cap`.
// frob:ticket 01M91R3BZZJFZMT64P9MK8WFJX
fn open_checked(path: &Path, cap: u64) -> io::Result<fs::File> {
    let file = open_nonblocking(path)?;
    check_meta_within(&file.metadata()?, cap)?;
    Ok(file)
}

/// Open `path` read-only without blocking on a FIFO (Unix); a plain open elsewhere.
fn open_nonblocking(path: &Path) -> io::Result<fs::File> {
    let mut opts = fs::OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NONBLOCK);
    }
    opts.open(path)
}

/// Refuse metadata that is not a regular file or is past `cap`.
fn check_meta_within(meta: &fs::Metadata, cap: u64) -> io::Result<()> {
    if !meta.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    if meta.len() > cap {
        return Err(over_cap(cap));
    }
    Ok(())
}

/// The refusal for a file past the read cap.
fn over_cap(cap: u64) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("larger than the {cap}-byte read cap"),
    )
}

/// Read the whole of `file`, never more than `cap` bytes.
///
/// # Errors
/// [`io::ErrorKind::InvalidInput`] when more than `cap` bytes are available, and any read error.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
pub fn read_capped_bytes(file: impl io::Read, cap: u64) -> io::Result<Vec<u8>> {
    use io::Read as _;
    let mut bytes = Vec::new();
    // the limit holds even if the file grows between the metadata call and the read
    file.take(cap.saturating_add(1)).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > cap {
        return Err(over_cap(cap));
    }
    Ok(bytes)
}

/// Read `file` as UTF-8, never more than `cap` bytes.
fn read_capped(file: fs::File, cap: u64) -> io::Result<String> {
    String::from_utf8(read_capped_bytes(file, cap)?)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Treat "not found" as success, pass every other outcome through.
fn absent_is_ok(done: io::Result<()>) -> io::Result<()> {
    match done {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Recursively copy the directory `from` into `to`, creating `to` and every subdirectory.
///
/// A linked directory is never descended into (a link to an ancestor would recurse until the stack
/// overflows, and a link out of the tree would copy what lies outside it): copying it is the
/// error `fs::copy` reports for a directory.
///
/// # Errors
/// The first I/O error met while reading `from` or writing `to`.
pub fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let src = entry?.path();
        let dest = to.join(entry_name(&src));
        copier_for(&src)(&src, &dest)?;
    }
    Ok(())
}

/// The final component of `path`, or an empty path for a path that has none.
fn entry_name(path: &Path) -> &std::ffi::OsStr {
    path.file_name().unwrap_or_default()
}

/// The copy step for `src`: recurse into a directory, copy a file.
// frob:ticket 01M91GFH3CTB77GY2E6YVFF26Y
fn copier_for(src: &Path) -> fn(&Path, &Path) -> io::Result<()> {
    if crate::is_real_dir(src) {
        copy_tree
    } else {
        copy_file
    }
}

/// Copy the single file `from` to `to`.
fn copy_file(from: &Path, to: &Path) -> io::Result<()> {
    fs::copy(from, to).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
    // frob:tests crates/gob-fs/src/ensure.rs::read_capped_bytes
    #[test]
    fn read_capped_bytes_reads_up_to_the_cap_and_refuses_one_byte_more() {
        assert_eq!(read_capped_bytes(&b"abcd"[..], 4).unwrap(), b"abcd");
        assert_eq!(read_capped_bytes(&b""[..], 0).unwrap(), b"");
        let e = read_capped_bytes(&b"abcde"[..], 4).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn copy_tree_copies_nested_files() {
        let src = tempfile::tempdir().unwrap();
        let dst = tempfile::tempdir().unwrap();
        fs::create_dir_all(src.path().join("a/b")).unwrap();
        fs::write(src.path().join("a/b/f.txt"), "x").unwrap();
        copy_tree(src.path(), &dst.path().join("out")).unwrap();
        assert_eq!(
            fs::read_to_string(dst.path().join("out/a/b/f.txt")).unwrap(),
            "x"
        );
    }

    // frob:tests crates/gob-fs/src/ensure.rs::text_matches
    #[test]
    fn text_matches_applies_the_predicate_and_counts_unreadable_as_false() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("f");
        fs::write(&f, "needle").unwrap();
        assert!(text_matches(&f, |t| t == "needle"));
        assert!(!text_matches(&f, |t| t == "other"));
        assert!(!text_matches(&dir.path().join("none"), |_| true));
    }

    #[test]
    fn removals_tolerate_absence_and_ensure_parent_creates() {
        let dir = tempfile::tempdir().unwrap();
        remove_file_if_present(&dir.path().join("none")).unwrap();
        remove_dir_all_if_present(&dir.path().join("none")).unwrap();
        let file = dir.path().join("p/q/f");
        ensure_parent(&file).unwrap();
        assert!(dir.path().join("p/q").is_dir());
    }

    // frob:tests crates/gob-fs/src/ensure.rs::read_regular_capped
    // frob:ticket 01M8MR4ZGCA72ZCRM2PF5J1PJJ
    #[test]
    fn capped_read_refuses_directories_and_oversize_and_tolerates_absence() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            read_regular_capped(&dir.path().join("none"), 10).unwrap(),
            None
        );
        let err = read_regular_capped(dir.path(), 10).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
        let f = dir.path().join("f");
        fs::write(&f, "0123456789").unwrap();
        assert_eq!(
            read_regular_capped(&f, 10).unwrap().as_deref(),
            Some("0123456789")
        );
        fs::write(&f, "0123456789x").unwrap();
        assert!(read_regular_capped(&f, 10).is_err());
    }

    // frob:tests crates/gob-fs/src/ensure.rs::read_regular_capped_bytes
    #[test]
    fn a_capped_byte_read_returns_binary_content_and_none_when_absent() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            read_regular_capped_bytes(&dir.path().join("none"), 4).unwrap(),
            None
        );
        let f = dir.path().join("f");
        fs::write(&f, [0u8, 255, 1, 2]).unwrap();
        assert_eq!(
            read_regular_capped_bytes(&f, 4).unwrap(),
            Some(vec![0, 255, 1, 2])
        );
    }

    // frob:tests crates/gob-fs/src/ensure.rs::read_regular_capped_bytes
    #[test]
    fn a_capped_byte_read_refuses_oversize_and_directories() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("f");
        fs::write(&f, [0u8; 5]).unwrap();
        assert!(read_regular_capped_bytes(&f, 4).is_err());
        let err = read_regular_capped_bytes(dir.path(), 4).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-fs/src/ensure.rs::read_repo_file_capped
    #[test]
    fn a_repo_file_reads_when_present_and_is_none_when_any_component_is_absent() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("a/b")).unwrap();
        fs::write(dir.path().join("a/b/f.toml"), "x = 1").unwrap();
        for (rel, want) in [
            ("a/b/f.toml", Some("x = 1")),
            ("a/none/f.toml", None),
            ("a/b/none.toml", None),
        ] {
            let got = read_repo_file_capped(dir.path(), rel, 16).unwrap();
            assert_eq!(got.as_deref(), want, "{rel}");
        }
    }

    // frob:tests crates/gob-fs/src/ensure.rs::read_repo_file_capped
    #[test]
    fn a_repo_file_over_the_cap_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("f"), "0123456789").unwrap();
        assert!(read_repo_file_capped(dir.path(), "f", 9).is_err());
    }

    // frob:tests crates/gob-fs/src/ensure.rs::read_repo_file_capped
    // frob:ticket 01M91GFH3CTB77GY2E6YVFF26Y
    #[test]
    fn a_repo_file_path_that_leaves_the_root_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("repo");
        fs::create_dir_all(root.join("a")).unwrap();
        fs::write(dir.path().join("secret"), "s").unwrap();
        let err = read_repo_file_capped(&root, "a/../../secret", 16).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }

    // frob:tests crates/gob-fs/src/ensure.rs::copy_tree
    // frob:ticket 01M91GFH3CTB77GY2E6YVFF26Y
    #[cfg(unix)]
    #[test]
    fn copy_tree_does_not_follow_a_link_to_an_ancestor() {
        let src = tempfile::tempdir().unwrap();
        let dst = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(src.path(), src.path().join("loop")).unwrap();
        assert!(copy_tree(src.path(), &dst.path().join("out")).is_err());
    }

    // frob:tests crates/gob-fs/src/ensure.rs::read_repo_file_capped
    #[cfg(unix)]
    #[test]
    fn a_repo_file_below_a_symlinked_parent_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("f"), "secret").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked")).unwrap();
        let err = read_repo_file_capped(dir.path(), "linked/f", 16).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }
}
