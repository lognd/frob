//! A whole tree at once: list every file below a directory, mark them read-only, and make a
//! private temp directory that is removed on drop.

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9

use std::io;
use std::path::{Path, PathBuf};

/// Every file below `dir`, never following a link into another directory.
///
/// # Errors
/// The I/O error of listing a directory of the tree.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub fn files_under(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let (mut dirs, mut files) = (vec![dir.to_path_buf()], Vec::new());
    while let Some(d) = dirs.pop() {
        for p in crate::dir_entries(&d)?.iter().map(std::fs::DirEntry::path) {
            let into = if crate::is_real_dir(&p) {
                &mut dirs
            } else {
                &mut files
            };
            into.push(p);
        }
    }
    Ok(files)
}

/// Mark every file below `dir` read-only, or writable again when `readonly` is false.
///
/// # Errors
/// The first I/O error listing a directory or changing a file's permissions.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub fn set_tree_readonly(dir: &Path, readonly: bool) -> io::Result<()> {
    for p in files_under(dir)? {
        let Some(meta) = crate::entry_metadata(&p)? else {
            continue;
        };
        let mut perm = meta.permissions();
        perm.set_readonly(readonly);
        std::fs::set_permissions(&p, perm)?;
    }
    Ok(())
}

/// A fresh, private temp directory, removed (with everything in it) when the handle drops.
///
/// # Errors
/// The I/O error of creating it.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub fn temp_dir() -> io::Result<tempfile::TempDir> {
    tempfile::tempdir()
}

#[cfg(test)]
mod tests {
    use super::{files_under, set_tree_readonly, temp_dir};

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-fs/src/tree.rs::files_under
    // frob:tests crates/gob-fs/src/tree.rs::temp_dir
    #[test]
    fn every_file_below_a_directory_is_listed() {
        let dir = temp_dir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("a/b")).expect("mkdir");
        std::fs::write(dir.path().join("top"), "x").expect("write");
        std::fs::write(dir.path().join("a/b/deep"), "x").expect("write");
        let mut names: Vec<String> = files_under(dir.path())
            .expect("list")
            .iter()
            .filter_map(|p| gob_path::exact_text(p.file_name()?).map(str::to_owned))
            .collect();
        names.sort();
        assert_eq!(names, ["deep", "top"]);
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-fs/src/tree.rs::set_tree_readonly
    #[test]
    fn a_tree_is_made_read_only_and_writable_again() {
        let dir = temp_dir().expect("tempdir");
        let file = dir.path().join("f");
        std::fs::write(&file, "x").expect("write");
        set_tree_readonly(dir.path(), true).expect("read-only");
        assert!(std::fs::write(&file, "y").is_err(), "read-only");
        set_tree_readonly(dir.path(), false).expect("writable");
        assert!(std::fs::write(&file, "y").is_ok(), "writable again");
    }
}
