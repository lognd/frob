//! `walk_paths_strict` fails closed on walk errors and reports symlinks.
// frob:ticket 01M9ZC22W1GBJ7JC7MQ79RYNFF

use gob_walk::{StrictWalkError, WalkConfig, walk_paths, walk_paths_strict};

fn cfg() -> WalkConfig {
    WalkConfig::source_scan(&[])
}

// frob:tests crates/gob-walk/src/lib.rs::walk_paths_strict
#[test]
fn a_missing_root_is_an_error_naming_the_path_but_walk_paths_still_lists_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("gone");
    let err = walk_paths_strict(&gone, &cfg(), None).unwrap_err();
    assert!(matches!(err, StrictWalkError::Unreadable(_)), "{err}");
    assert!(err.to_string().contains("gone"), "{err}");
    assert!(walk_paths(&gone, &cfg()).unwrap().files.is_empty());
}

// An unreadable subdirectory cannot be built portably on Windows, so the permission case is unix-only.
// frob:tests crates/gob-walk/src/lib.rs::walk_paths_strict
#[cfg(unix)]
#[test]
fn an_unreadable_subdirectory_fails_the_walk() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().unwrap();
    let locked = dir.path().join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::write(locked.join("f"), "x").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let readable = std::fs::read_dir(&locked).is_ok(); // running as root
    let res = walk_paths_strict(dir.path(), &cfg(), None);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    if !readable {
        let err = res.unwrap_err();
        assert!(err.to_string().contains("locked"), "{err}");
    }
}

// frob:tests crates/gob-walk/src/lib.rs::walk_paths_strict
#[test]
fn symlinked_entries_are_reported_not_hidden() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("real.txt"), "x").unwrap();
    let link = dir.path().join("link.txt");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(dir.path().join("real.txt"), &link).is_ok();
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(dir.path().join("real.txt"), &link).is_ok();
    let walked = walk_paths_strict(dir.path(), &cfg(), None).unwrap();
    assert_eq!(walked.files.len(), 1);
    if made {
        assert_eq!(walked.symlinks, vec!["link.txt".to_owned()]);
    }
}

// frob:tests crates/gob-walk/src/lib.rs::walk_paths_strict
#[test]
fn the_depth_cap_and_hidden_files_are_honoured() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(".hidden"), "x").unwrap();
    let nested = dir.path().join("a").join("b");
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::write(nested.join("deep.txt"), "x").unwrap();
    std::fs::write(dir.path().join("a").join("mid.txt"), "x").unwrap();
    let capped = walk_paths_strict(dir.path(), &cfg(), Some(2)).unwrap();
    let names: Vec<&str> = capped.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(names, [".hidden", "a/mid.txt"]);
    let all = walk_paths_strict(dir.path(), &cfg(), None).unwrap();
    assert_eq!(all.files.len(), 3);
}
