//! Small public entry points of gob-dev: argument resolution and fail-fast error paths.

// frob:ticket 01M6H40PZZE3V5ZA9DD3T6JNG5

use std::path::Path;
use std::process::Command;

use gob_dev::Kind;
use gob_dev::changes::{ChangesError, diff_paths, paths_since_fork};
use gob_dev::ci::RemoteOs;
use gob_dev::ci_fast::{Scope, scope_since};
#[cfg(unix)]
use gob_dev::genrun::delegate_to_docgen;
use gob_dev::genrun::generate_files;
use gob_dev::render::inline::Outcome;
use gob_dev::wheel::{HostOs, WheelError, build_from_env};
use gob_dev::wheel_smoke::{grimble_sibling_row, smoke_from_env, version_matches};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

// frob:tests crates/gob-dev/src/changes.rs::diff_paths
#[test]
fn diff_paths_lists_files_changed_since_the_base() {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "--quiet"]);
    std::fs::write(dir.path().join("a.txt"), "1\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "--quiet", "-m", "one"]);
    std::fs::write(dir.path().join("b.txt"), "2\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "--quiet", "-m", "two"]);
    assert_eq!(diff_paths(dir.path(), "HEAD~1").unwrap(), ["b.txt"]);
}

// frob:tests crates/gob-dev/src/changes.rs::diff_paths
#[test]
fn diff_paths_reports_an_unknown_base() {
    let dir = tempfile::tempdir().unwrap();
    let err = diff_paths(dir.path(), "no-such-base").unwrap_err();
    assert!(matches!(err, ChangesError::Diff { ref base, .. } if base == "no-such-base"));
}

/// Write `text` to `rel` under `dir`, creating parent directories.
fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Stage everything in `dir` and commit it as `message`.
fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "."]);
    git(dir, &["commit", "--quiet", "-m", message]);
}

/// A repository whose `HEAD` forked from branch `base`: the fork commit holds `a.txt` and two
/// workspace crates (`b` depends on `a`); `base` then gained `c.txt`. `HEAD` itself is the fork.
fn forked_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "--quiet"]);
    put(root, "a.txt", "1\n");
    put(root, "crates/a/Cargo.toml", "[package]\nname = \"a\"\n");
    put(
        root,
        "crates/b/Cargo.toml",
        "[package]\nname = \"b\"\n[dependencies]\na = { path = \"../a\" }\n",
    );
    commit(root, "fork");
    git(root, &["checkout", "--quiet", "-b", "base"]);
    put(root, "c.txt", "3\n");
    commit(root, "landed on base after the fork");
    git(root, &["checkout", "--quiet", "-"]);
    dir
}

/// [`forked_repo`] with one commit on `HEAD` adding `b.txt` and an uncommitted edit of `a.txt`.
fn forked_repo_with_work() -> tempfile::TempDir {
    let dir = forked_repo();
    put(dir.path(), "b.txt", "2\n");
    commit(dir.path(), "work");
    put(dir.path(), "a.txt", "edited\n");
    dir
}

/// [`forked_repo`] with an uncommitted source edit in crate `a`.
fn forked_repo_editing_crate_a() -> tempfile::TempDir {
    let dir = forked_repo();
    put(
        dir.path(),
        "crates/a/Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\n",
    );
    dir
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/gob-dev/src/changes.rs::paths_since_fork
#[test]
fn paths_since_fork_lists_work_and_edits_but_not_what_landed_on_the_base() {
    let dir = forked_repo_with_work();
    assert_eq!(
        paths_since_fork(dir.path(), "base").unwrap(),
        ["a.txt", "b.txt"]
    );
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/gob-dev/src/changes.rs::paths_since_fork
#[test]
fn paths_since_fork_reports_an_unknown_base() {
    let dir = forked_repo();
    let err = paths_since_fork(dir.path(), "no-such-base").unwrap_err();
    assert!(matches!(err, ChangesError::Diff { ref base, .. } if base == "no-such-base"));
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/gob-dev/src/ci_fast.rs::scope_since
#[test]
fn scope_since_names_the_changed_crate_and_its_reverse_dependencies() {
    let dir = forked_repo_editing_crate_a();
    let (scope, files) = scope_since(dir.path(), "base").unwrap();
    assert_eq!(
        (scope, files),
        (Scope::Packages(vec!["a".to_owned(), "b".to_owned()]), 1)
    );
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/gob-dev/src/ci_fast.rs::scope_since
#[test]
fn scope_since_is_the_workspace_when_a_lockfile_changed() {
    let dir = forked_repo();
    put(dir.path(), "Cargo.lock", "# edited\n");
    commit(dir.path(), "lock");
    let (scope, _) = scope_since(dir.path(), "base").unwrap();
    assert_eq!(scope, Scope::Workspace);
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/gob-dev/src/ci_fast.rs::scope_since
#[test]
fn scope_since_reports_an_unknown_base() {
    let dir = forked_repo();
    let err = scope_since(dir.path(), "no-such-base").unwrap_err();
    assert!(err.to_string().contains("no-such-base"), "{err}");
}

// frob:tests crates/gob-dev/src/wheel.rs::HostOs.current
#[test]
fn the_current_host_os_matches_the_build_target() {
    let want = if cfg!(windows) {
        HostOs::Windows
    } else if cfg!(target_os = "macos") {
        HostOs::Macos
    } else {
        HostOs::Linux
    };
    assert_eq!(HostOs::current(), want);
}

// frob:tests crates/gob-dev/src/wheel.rs::build_from_env
#[test]
fn build_from_env_fails_on_a_root_without_products() {
    let root = tempfile::tempdir().unwrap();
    let err = build_from_env(root.path(), None, None, Vec::new()).unwrap_err();
    assert!(matches!(err, WheelError::Products { .. }), "{err}");
}

// frob:tests crates/gob-dev/src/wheel_smoke.rs::smoke_from_env
#[test]
fn smoke_from_env_fails_on_a_root_without_products() {
    let root = tempfile::tempdir().unwrap();
    let err = smoke_from_env(root.path(), Path::new("wheels"), None).unwrap_err();
    assert!(matches!(err, WheelError::Products { .. }), "{err}");
}

// frob:ticket 01M94EVDQM9HW5SCKNB47VPZDB
// frob:tests crates/gob-dev/src/wheel_smoke.rs::version_matches
#[test]
fn version_matches_accepts_bare_build_id_and_dev_forms() {
    assert!(version_matches("frob 1.2.3", "frob", "1.2.3"));
    assert!(version_matches("frob 1.2.3+abc123def", "frob", "1.2.3"));
    assert!(version_matches("frob 1.2.3-dev+abc123def", "frob", "1.2.3"));
}

// frob:ticket 01M94EVDQM9HW5SCKNB47VPZDB
// frob:tests crates/gob-dev/src/wheel_smoke.rs::version_matches
#[test]
fn version_matches_rejects_another_version_or_product() {
    assert!(!version_matches("frob 1.2.30", "frob", "1.2.3"));
    assert!(!version_matches("frob 1.2.4+abc", "frob", "1.2.3"));
    assert!(!version_matches("grimble 1.2.3", "frob", "1.2.3"));
}

// frob:ticket 01M93X26HQ4AA3BC5408T0X44C
// frob:tests crates/gob-dev/src/wheel_smoke.rs::grimble_sibling_row
#[test]
fn grimble_sibling_row_finds_the_row_with_fields_between_product_and_version() {
    let doctor = r#"{"verb":"doctor","data":{"siblings":[{"product":"grimble","location":"beside-frob","path":"/b/grimble","version":"grimble 1.0.0"}]}}"#;
    let row = grimble_sibling_row(doctor).unwrap();
    assert_eq!(row["location"], "beside-frob");
    assert_eq!(row["version"], "grimble 1.0.0");
}

// frob:ticket 01M93X26HQ4AA3BC5408T0X44C
// frob:tests crates/gob-dev/src/wheel_smoke.rs::grimble_sibling_row
#[test]
fn grimble_sibling_row_is_none_for_output_that_is_not_json() {
    assert!(grimble_sibling_row("doctor failed").is_none());
}

// frob:tests crates/gob-dev/src/genrun.rs::generate_files
#[test]
fn generate_files_refuses_when_frob_is_not_registered() {
    // This test binary never calls register_frob.
    let err = generate_files(Kind::Schemas, true, None).unwrap_err();
    assert!(err.starts_with("error:"), "{err}");
}

// frob:tests crates/gob-dev/src/genrun.rs::delegate_to_docgen
#[cfg(unix)]
#[test]
fn delegate_to_docgen_rejects_a_root_that_is_not_unicode() {
    use std::os::unix::ffi::OsStrExt;
    let root = Path::new(std::ffi::OsStr::from_bytes(b"bad-\xff"));
    let err = delegate_to_docgen(Kind::All, true, Some(root)).unwrap_err();
    assert_eq!(err, "error: --root is not valid unicode");
}

// frob:tests crates/gob-dev/src/ci.rs::RemoteOs.needs_term
#[test]
fn a_linux_helper_is_selected_with_the_os_needs_term() {
    assert_eq!(RemoteOs::Linux.needs_term(), "os=linux");
}

// frob:tests crates/gob-dev/src/render/inline.rs::Outcome.dir
#[test]
fn outcomes_name_their_resource_directories() {
    assert_eq!(Outcome::Ok.dir(), "ok");
    assert_eq!(Outcome::Err.dir(), "err");
}
