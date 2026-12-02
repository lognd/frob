//! Manifest reads are bounded and refuse links: a hostile repository cannot make them hang, balloon or escape.

use gob_symbols::{CrateDeps, read_manifest, read_manifest_capped, read_manifest_under};

// frob:tests crates/gob-symbols/src/manifest_read.rs::read_manifest
#[test]
fn a_regular_manifest_reads() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("Cargo.toml"), "[package]\n").expect("write");
    assert_eq!(
        read_manifest(&dir.path().join("Cargo.toml")).expect("read"),
        "[package]\n"
    );
}

// frob:tests crates/gob-symbols/src/manifest_read.rs::read_manifest
#[test]
fn a_missing_manifest_is_not_found() {
    let dir = tempfile::tempdir().expect("tempdir");
    let err = read_manifest(&dir.path().join("nope.toml")).expect_err("missing");
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
}

// frob:tests crates/gob-symbols/src/manifest_read.rs::read_manifest_capped
#[test]
fn a_manifest_over_the_cap_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("Cargo.toml");
    std::fs::write(&path, "0123456789").expect("write");
    assert!(read_manifest_capped(&path, 9).is_err());
    assert!(read_manifest_capped(&path, 10).is_ok());
}

// frob:tests crates/gob-symbols/src/manifest_read.rs::read_manifest
#[test]
fn a_manifest_that_is_a_directory_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(dir.path().join("Cargo.toml")).expect("mkdir");
    assert!(read_manifest(&dir.path().join("Cargo.toml")).is_err());
}

// frob:tests crates/gob-symbols/src/manifest_read.rs::read_manifest
#[cfg(unix)]
#[test]
fn a_symlinked_manifest_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("real.toml"), "x").expect("write");
    std::os::unix::fs::symlink(dir.path().join("real.toml"), dir.path().join("Cargo.toml"))
        .expect("link");
    assert!(read_manifest(&dir.path().join("Cargo.toml")).is_err());
}

/// Whether `crates/b` (which depends on workspace member `a`) sees `a` under a root manifest padded by `pad`.
fn sees_workspace_member(pad: &str) -> bool {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(dir.path().join("crates/b")).expect("mkdir");
    std::fs::write(
        dir.path().join("Cargo.toml"),
        format!(
            "[workspace.dependencies]
a = {{ path = \"crates/a\" }}
{pad}"
        ),
    )
    .expect("write");
    std::fs::write(
        dir.path().join("crates/b/Cargo.toml"),
        "[package]
name = \"b\"
[dependencies]
a = { workspace = true }
",
    )
    .expect("write");
    CrateDeps::new(dir.path())
        .extern_crates("crates/b")
        .iter()
        .any(|(name, dir)| name == "a" && dir == "crates/a")
}

// frob:tests crates/gob-symbols/src/crates.rs::CrateDeps.new
#[test]
fn a_root_manifest_within_the_cap_resolves_workspace_members() {
    assert!(sees_workspace_member(""));
}

// frob:tests crates/gob-symbols/src/crates.rs::CrateDeps.new
#[test]
fn an_oversized_root_manifest_contributes_no_workspace_members() {
    let big = "#".repeat(usize::try_from(gob_symbols::MAX_MANIFEST_BYTES).expect("cap") + 1);
    assert!(!sees_workspace_member(&big));
}

// frob:tests crates/gob-symbols/src/manifest_read.rs::read_manifest_under
#[test]
fn a_manifest_under_plain_directories_reads() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(dir.path().join("a/b")).expect("mkdir");
    std::fs::write(dir.path().join("a/b/Cargo.toml"), "ok").expect("write");
    assert_eq!(
        read_manifest_under(dir.path(), "a/b/Cargo.toml").expect("read"),
        "ok"
    );
}

// frob:tests crates/gob-symbols/src/manifest_read.rs::read_manifest_under
#[cfg(unix)]
#[test]
fn a_manifest_below_a_symlinked_directory_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    let outside = tempfile::tempdir().expect("tempdir");
    std::fs::write(outside.path().join("Cargo.toml"), "secret").expect("write");
    std::os::unix::fs::symlink(outside.path(), dir.path().join("linked")).expect("link");
    let err = read_manifest_under(dir.path(), "linked/Cargo.toml").expect_err("linked parent");
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
}
