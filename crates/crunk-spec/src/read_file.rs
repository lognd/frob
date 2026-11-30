//! Reading the authored design files a rule loads: capped, regular files only, links refused.
//!
//! A design file is data a hostile repo shapes, so a loader never reads one whole without a bound,
//! never follows a symlink out of the project, and never blocks on a FIFO or a device.

// frob:ticket 01M8NH60JBERPBBR7YD0WK0V19

use std::io;
use std::path::Path;

/// The most bytes read from one authored design file.
pub const MAX_DESIGN_FILE_BYTES: u64 = 4 * 1024 * 1024;

/// The UTF-8 text of the regular, non-link file at `path`, at most [`MAX_DESIGN_FILE_BYTES`] bytes.
///
/// # Errors
/// [`io::ErrorKind::NotFound`] when absent, [`io::ErrorKind::InvalidInput`] for a symlink, a
/// non-regular file or one over the cap, [`io::ErrorKind::InvalidData`] for non-UTF-8, and any
/// other I/O error.
pub fn read_design_file(path: &Path) -> io::Result<String> {
    if std::fs::symlink_metadata(path)?.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a symbolic link is not followed",
        ));
    }
    gob_fs::read_regular_capped(path, MAX_DESIGN_FILE_BYTES)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "file vanished before the read"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-spec/src/read_file.rs::read_design_file
    // frob:ticket 01M8NH60JBERPBBR7YD0WK0V19
    #[test]
    fn reads_a_regular_file_and_refuses_a_directory_and_a_missing_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let f = dir.path().join("a.toml");
        std::fs::write(&f, "x = 1").expect("write");
        assert_eq!(read_design_file(&f).expect("read"), "x = 1");
        assert!(read_design_file(dir.path()).is_err());
        let missing = read_design_file(&dir.path().join("none")).unwrap_err();
        assert_eq!(missing.kind(), io::ErrorKind::NotFound);
    }

    // frob:tests crates/crunk-spec/src/read_file.rs::read_design_file
    // frob:ticket 01M8NH60JBERPBBR7YD0WK0V19
    #[test]
    fn refuses_a_file_over_the_cap() {
        let dir = tempfile::tempdir().expect("tempdir");
        let f = dir.path().join("big.toml");
        let big = vec![b'a'; usize::try_from(MAX_DESIGN_FILE_BYTES).expect("fits") + 1];
        std::fs::write(&f, big).expect("write");
        assert!(read_design_file(&f).is_err());
    }

    // frob:tests crates/crunk-spec/src/read_file.rs::read_design_file
    // frob:ticket 01M8NH60JBERPBBR7YD0WK0V19
    #[cfg(unix)]
    #[test]
    fn refuses_a_symlink() {
        let dir = tempfile::tempdir().expect("tempdir");
        let real = dir.path().join("real.toml");
        std::fs::write(&real, "x = 1").expect("write");
        let link = dir.path().join("link.toml");
        std::os::unix::fs::symlink(&real, &link).expect("symlink");
        assert!(read_design_file(&link).is_err());
    }
}
