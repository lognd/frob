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

#[cfg(test)]
mod tests {
    use super::is_real_dir;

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
    fn a_junction_to_the_parent_is_not_a_real_directory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let link = dir.path().join("loop");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(dir.path())
            .output()
            .expect("cmd runs");
        if !made.status.success() {
            return; // junction creation unavailable here
        }
        assert!(link.is_dir(), "the junction does resolve to a directory");
        assert!(!is_real_dir(&link));
    }
}
