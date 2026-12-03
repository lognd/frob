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

/// The most files one loader reads from a design directory; the rest are reported, not read.
pub(crate) const MAX_DIR_FILES: usize = 1_000;

/// The most text bytes one loader keeps from one design directory.
pub(crate) const MAX_DIR_BYTES: usize = 64 * 1024 * 1024;

/// Sort `names` and keep the first [`MAX_DIR_FILES`]; the second value counts the names left out,
/// so a hostile directory of a million files costs a bounded number of reads.
pub(crate) fn cap_names(mut names: Vec<String>) -> (Vec<String>, usize) {
    names.sort();
    let left_out = names.len().saturating_sub(MAX_DIR_FILES);
    names.truncate(MAX_DIR_FILES);
    (names, left_out)
}

/// The message naming how many files a directory loader left out.
pub(crate) fn left_out_message(left_out: usize) -> String {
    format!("{left_out} more file(s) were not read: a directory holds at most {MAX_DIR_FILES}")
}

/// The message for a directory whose files together passed [`MAX_DIR_BYTES`].
pub(crate) fn over_budget_message() -> String {
    format!("not read: the directory's files together pass {MAX_DIR_BYTES} bytes")
}

/// A running total of the text a loader has kept from one directory.
#[derive(Debug)]
pub(crate) struct ByteBudget {
    left: usize,
}

impl ByteBudget {
    /// A budget of `limit` bytes.
    pub(crate) const fn new(limit: usize) -> Self {
        Self { left: limit }
    }

    /// The budget for one design directory.
    pub(crate) const fn for_dir() -> Self {
        Self::new(MAX_DIR_BYTES)
    }

    /// Spend `bytes`; false (and nothing spent) when that would pass the limit.
    pub(crate) fn take(&mut self, bytes: usize) -> bool {
        match self.left.checked_sub(bytes) {
            Some(rest) => {
                self.left = rest;
                true
            }
            None => false,
        }
    }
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

    // frob:tests crates/crunk-spec/src/read_file.rs::cap_names
    #[test]
    fn cap_names_sorts_and_counts_the_names_left_out() {
        let names: Vec<String> = (0..MAX_DIR_FILES + 3)
            .rev()
            .map(|i| format!("{i:05}"))
            .collect();
        let (kept, left_out) = cap_names(names);
        assert_eq!(kept.len(), MAX_DIR_FILES);
        assert_eq!(kept[0], "00000");
        assert_eq!(left_out, 3);
    }

    // frob:tests crates/crunk-spec/src/read_file.rs::left_out_message
    #[test]
    fn the_left_out_message_names_the_count() {
        assert!(left_out_message(7).starts_with("7 more file(s)"));
    }

    // frob:tests crates/crunk-spec/src/read_file.rs::over_budget_message
    #[test]
    fn the_budget_message_names_the_limit() {
        assert!(over_budget_message().contains(&MAX_DIR_BYTES.to_string()));
    }

    // frob:tests ByteBudget.take
    #[test]
    fn a_budget_refuses_what_passes_its_limit_and_keeps_what_is_left() {
        let mut budget = ByteBudget::new(10);
        assert!(budget.take(6));
        assert!(!budget.take(5));
        assert!(budget.take(4));
        assert!(!budget.take(1));
    }

    // frob:tests ByteBudget.for_dir
    #[test]
    fn the_directory_budget_holds_the_directory_limit() {
        let mut budget = ByteBudget::for_dir();
        assert!(budget.take(MAX_DIR_BYTES));
        assert!(!budget.take(1));
    }
}
