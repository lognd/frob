//! Directory test that never follows a link, so a recursive scan cannot loop.

// frob:ticket 01M8M95CFGE93NDR60FPATX686

use std::path::Path;

/// True when `path` is itself a directory: a symlink, or on Windows a junction or other reparse
/// point, is not, even when it points at a directory.
///
/// `Path::is_dir` follows links, so a hand-rolled recursive scan that uses it re-enters a
/// directory through a link to its own ancestor until the stack overflows.
#[must_use]
pub fn is_real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

/// The readable entries of directory `dir`, in the order the host lists them; an entry that cannot
/// be read is skipped.
///
/// The one place the workspace lists a directory outside `gob-walk`, so a caller never spells
/// `std::fs::read_dir` itself.
///
/// # Errors
/// The I/O error of opening `dir`, such as a missing or denied directory.
// frob:ticket 01MA35WAHX30X2RM40BBS3QPYB
pub fn dir_entries(dir: &Path) -> std::io::Result<Vec<std::fs::DirEntry>> {
    Ok(std::fs::read_dir(dir)?.flatten().collect())
}

/// The metadata of `path` itself, never of a link's target; `None` when nothing is there (a
/// missing entry, or a parent that is not a directory).
///
/// # Errors
/// Any other I/O error, such as a denied stat.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
pub fn entry_metadata(path: &Path) -> std::io::Result<Option<std::fs::Metadata>> {
    match std::fs::symlink_metadata(path) {
        Ok(m) => Ok(Some(m)),
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::{dir_entries, entry_metadata, is_real_dir};

    // frob:tests crates/gob-fs/src/realdir.rs::dir_entries
    #[test]
    fn dir_entries_lists_a_directory_and_refuses_a_missing_one() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("a"), "x").expect("write");
        let names: Vec<_> = dir_entries(dir.path())
            .expect("list")
            .iter()
            .map(std::fs::DirEntry::file_name)
            .collect();
        assert_eq!(names, [std::ffi::OsString::from("a")]);
        assert!(dir_entries(&dir.path().join("missing")).is_err());
    }

    // frob:tests crates/gob-fs/src/realdir.rs::entry_metadata
    #[test]
    fn entry_metadata_is_none_when_missing_or_under_a_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("f");
        std::fs::write(&file, "x").expect("write");
        assert!(
            entry_metadata(&file)
                .expect("stat")
                .expect("present")
                .is_file()
        );
        assert!(
            entry_metadata(&dir.path().join("missing"))
                .expect("stat")
                .is_none()
        );
        assert!(entry_metadata(&file.join("under")).expect("stat").is_none());
    }

    // frob:tests crates/gob-fs/src/realdir.rs::is_real_dir
    #[test]
    fn a_plain_directory_is_real_and_a_file_is_not() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(is_real_dir(dir.path()));
        let file = dir.path().join("f");
        std::fs::write(&file, "x").expect("write");
        assert!(!is_real_dir(&file));
        assert!(!is_real_dir(&dir.path().join("missing")));
    }

    // frob:tests crates/gob-fs/src/realdir.rs::is_real_dir
    #[cfg(unix)]
    #[test]
    fn a_symlink_to_the_parent_is_not_a_real_directory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let link = dir.path().join("loop");
        std::os::unix::fs::symlink(dir.path(), &link).expect("symlink");
        assert!(!is_real_dir(&link));
    }

    // frob:tests crates/gob-fs/src/realdir.rs::is_real_dir
    #[cfg(windows)]
    #[test]
    fn a_directory_link_to_the_parent_is_not_a_real_directory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let link = dir.path().join("loop");
        if std::os::windows::fs::symlink_dir(dir.path(), &link).is_err() {
            return; // creating links needs a privilege this account lacks
        }
        assert!(link.is_dir(), "the link does resolve to a directory");
        assert!(!is_real_dir(&link));
    }
}
