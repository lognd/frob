//! Path-to-text bridges for this crate, built on `gob_path` (docs/design/shared/architecture.md section 3).
// frob:ticket 01M41S1MDS78B52KFYDQVZS5DW

use std::ffi::OsStr;
use std::path::Path;

use gob_path::Shown;

/// `path` as text without `~` collapsing (lossy for a non-Unicode path).
pub(crate) fn text(path: &Path) -> String {
    Shown::with_home(path, None).to_string()
}

/// A file name as text (lossy for a non-Unicode name).
pub(crate) fn name_text(name: &OsStr) -> String {
    text(Path::new(name))
}

// frob:ticket 01M91R8S12AQY548HZBA41SCEB
/// True when the regular file at `path` is UTF-8 text within the config read cap and `pred` accepts it.
///
/// A symlink to a device, a FIFO, a directory or an oversized file is a repository's way to exhaust memory or hang a
/// scan, so none of them is read: they count as not matching.
pub(crate) fn text_matches(path: &Path, pred: impl FnOnce(&str) -> bool) -> bool {
    matches!(
        gob_fs::read_regular_capped(path, gob_fs::MAX_CONFIG_BYTES),
        Ok(Some(text)) if pred(&text)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M91R8S12AQY548HZBA41SCEB
    // frob:tests crates/frob-evidence/src/pathtext.rs::text_matches
    #[test]
    fn a_regular_file_with_the_needle_matches() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.cs");
        std::fs::write(&file, "[Fact] void T() {}").expect("write");
        assert!(text_matches(&file, |t| t.contains("[Fact")));
    }

    // frob:ticket 01M91R8S12AQY548HZBA41SCEB
    // frob:tests crates/frob-evidence/src/pathtext.rs::text_matches
    #[test]
    fn a_directory_is_never_read_as_text() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(!text_matches(dir.path(), |_| true));
    }

    // frob:ticket 01M91R8S12AQY548HZBA41SCEB
    // frob:tests crates/frob-evidence/src/pathtext.rs::text_matches
    #[test]
    fn a_file_over_the_cap_is_not_read() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("big.cs");
        std::fs::File::create(&file)
            .and_then(|f| f.set_len(gob_fs::MAX_CONFIG_BYTES + 1))
            .expect("sparse file");
        assert!(!text_matches(&file, |_| true));
    }
}
