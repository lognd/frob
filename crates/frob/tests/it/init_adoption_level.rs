//! `frob init` declares the adoption level: 1 in a repository with no commit yet, none in one with history,
//! and `--adoption-level N` either way (decision AD-3 of docs/design/shared/adoption.md).
// frob:ticket 01MADRJ4P8JT1P0Y4TCX9PQVK6

use crate::common;

use std::path::Path;

fn init(dir: &Path, args: &[&str]) -> std::process::Output {
    common::frob_command()
        .current_dir(dir)
        .args(["--json", "init"])
        .args(args)
        .output()
        .expect("run frob")
}

fn level(dir: &Path) -> Option<i64> {
    let text = std::fs::read_to_string(dir.join("frob.toml")).unwrap_or_default();
    let t: toml::Table = toml::from_str(&text).expect("parses");
    t.get("adoption")?.get("level")?.as_integer()
}

// frob:tests crates/frob/src/init.rs::ensure_adoption
#[test]
fn a_new_repository_gets_level_one() {
    let dir = common::git_repo();
    assert_eq!(init(dir.path(), &[]).status.code(), Some(0));
    assert_eq!(level(dir.path()), Some(1));
}

// frob:tests crates/frob/src/init.rs::ensure_adoption
#[test]
fn a_repository_with_history_gets_no_level() {
    let dir = common::git_repo();
    common::commit_all(dir.path());
    assert_eq!(init(dir.path(), &[]).status.code(), Some(0));
    assert_eq!(level(dir.path()), None);
}

// frob:tests crates/frob/src/init.rs::ensure_adoption
#[test]
fn the_flag_overrides_the_default_and_never_lowers_on_a_rerun() {
    let dir = common::git_repo();
    common::commit_all(dir.path());
    assert_eq!(
        init(dir.path(), &["--adoption-level", "2"]).status.code(),
        Some(0)
    );
    assert_eq!(level(dir.path()), Some(2));
    assert_ne!(
        init(dir.path(), &["--adoption-level", "0"]).status.code(),
        Some(0)
    );
    assert_eq!(level(dir.path()), Some(2));
}

// frob:tests crates/frob/src/next_cmd.rs::with_pretty_rows
#[test]
fn next_names_the_next_adoption_level() {
    let dir = common::git_repo();
    assert_eq!(init(dir.path(), &[]).status.code(), Some(0));
    let out = common::frob_command()
        .current_dir(dir.path())
        .args(["--text", "next"])
        .output()
        .expect("next");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("--adoption-level 2"), "{text}");
}
