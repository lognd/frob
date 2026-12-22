//! `frob config sync --adoption-level N` declares the adoption ratchet: raises freely, never lowers, never claims a
//! level this frob cannot evaluate, and points at `frob check` (slice AD5 of
//! docs/design/shared/adoption.md).
// frob:ticket 01MADE8JC5B31NJWBWS34NMNEN

use crate::common;

use std::path::Path;
use std::process::Output;

use serde_json::Value;

fn init(dir: &Path, args: &[&str]) -> Output {
    common::frob_command()
        .current_dir(dir)
        .arg("--json")
        .args(["config", "sync"])
        .args(args)
        .output()
        .expect("run frob")
}

/// A committed repository with `frob.toml` written, which `config sync` requires.
fn initialized() -> tempfile::TempDir {
    let dir = common::git_repo();
    common::commit_all(dir.path());
    let out = common::frob_command()
        .current_dir(dir.path())
        .args(["--json", "init"])
        .output()
        .expect("init");
    assert_eq!(out.status.code(), Some(0));
    dir
}

fn envelope(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).expect("json envelope")
}

fn toml_level(dir: &Path) -> Option<i64> {
    let text = std::fs::read_to_string(dir.join("frob.toml")).unwrap_or_default();
    let t: toml::Table = toml::from_str(&text).expect("parses");
    t.get("adoption")?.get("level")?.as_integer()
}

#[test]
fn level_writes_the_table_and_points_at_check() {
    let dir = initialized();
    let out = init(dir.path(), &["--adoption-level", "1"]);
    assert_eq!(out.status.code(), Some(0));
    let v = envelope(&out);
    assert!(v["data"]["added"].to_string().contains("adoption.level"));
    assert_eq!(toml_level(dir.path()), Some(1));
}

#[test]
fn level_raises_repeats_as_a_no_op_and_never_lowers() {
    let dir = initialized();
    assert_eq!(
        init(dir.path(), &["--adoption-level", "0"]).status.code(),
        Some(0)
    );
    assert_eq!(
        init(dir.path(), &["--adoption-level", "2"]).status.code(),
        Some(0)
    );
    assert_eq!(toml_level(dir.path()), Some(2));
    let again = envelope(&init(dir.path(), &["--adoption-level", "2"]));
    assert!(
        !again["data"]["added"]
            .to_string()
            .contains("adoption.level")
    );
    let lower = init(dir.path(), &["--adoption-level", "1"]);
    assert_ne!(lower.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&lower.stdout).contains("lower"));
    assert_eq!(toml_level(dir.path()), Some(2));
}

#[test]
// frob:ticket 01MADSN5E16BKQXRY16NQCBRDF
// frob:ticket 01MADW6FRVTZN0QQQ2RADX9Y5C
// frob:tests crates/frob/src/config_adoption.rs::declare
fn level_four_is_accepted_and_level_five_is_not() {
    let dir = initialized();
    for level in ["3", "4"] {
        let out = init(dir.path(), &["--adoption-level", level]);
        assert_eq!(out.status.code(), Some(0));
    }
    assert_eq!(toml_level(dir.path()), Some(4));
    let over = init(dir.path(), &["--adoption-level", "5"]);
    assert_ne!(over.status.code(), Some(0));
    assert_eq!(toml_level(dir.path()), Some(4));
}

#[test]
fn a_level_above_the_evaluable_maximum_is_refused_with_the_tutorial() {
    let dir = initialized();
    let out = init(dir.path(), &["--adoption-level", "6"]);
    assert_ne!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("frob tutorial ratchet"));
    assert_eq!(toml_level(dir.path()), None);
}

#[test]
fn a_dry_run_writes_nothing() {
    let dir = initialized();
    let out = common::frob_command()
        .current_dir(dir.path())
        .args([
            "--json",
            "config",
            "sync",
            "--dry-run",
            "--adoption-level",
            "1",
        ])
        .output()
        .expect("run");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert_eq!(toml_level(dir.path()), None);
}
