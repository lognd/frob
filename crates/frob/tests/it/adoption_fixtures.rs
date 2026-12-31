//! The adoption fixture bank (`docs/design/shared/adoption.md` section 9, slice AD3): each tree under
//! `tests/fixtures/adoption/<name>/` is copied to a temp git repository, then `frob next --json` and
//! `frob check --json` run over it and are compared with `expect.next.json`.
//!
//! A tree is a `tree.json` map of relative path to file text rather than checked-in files, so cargo,
//! CI and the repository's own scans never see a fake `Cargo.lock`, workflow or `.rs` file.

// frob:ticket 01MA51R7GG58CWWCV12EHJ5K2F

use crate::common;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// Ids of every detector that exists; the property test switches them all off.
const DETECTORS: [&str; 7] = [
    "ADOPT001", "ADOPT003", "ADOPT004", "ADOPT006", "ADOPT007", "ADOPT009", "ADOPT010",
];

/// The fixtures this slice can express.
const NAMES: [&str; 8] = [
    "agent-repo",
    "bare",
    "partial",
    "docs-only",
    "rust-only",
    "rust-tests",
    "rust-tests-ci",
    "ui-only",
];

fn bank() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/adoption")
}

fn read_json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).expect("read fixture file");
    serde_json::from_str(&text).expect("fixture json")
}

/// The fixture names, sorted.
fn names() -> Vec<String> {
    NAMES.iter().map(|n| (*n).to_owned()).collect()
}

/// A temp git repository holding the tree of fixture `name`.
fn materialise(name: &str) -> tempfile::TempDir {
    let dir = common::git_repo();
    let tree = read_json(&bank().join(name).join("tree.json"));
    for (rel, text) in tree.as_object().expect("tree is an object") {
        let path = dir.path().join(rel);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(&path, text.as_str().expect("file text")).expect("write");
    }
    dir
}

fn run(dir: &Path, args: &[&str]) -> std::process::Output {
    common::frob_command()
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run frob")
}

// frob:ticket 01MAGMH6VV0Z249H43EGEZBVHS
#[test]
fn the_bank_holds_the_fixtures_this_slice_can_express() {
    // The other section 9 fixtures need slices that do not exist yet: partial-waived (waiver rows, AD6), full (level 5 is refused until specified, AD5) and
    // dismissed (dismissal rows, AD6). `partial` declares level 1 with no CI step: a regression.
    let on_disk = gob_fs::dir_entries(&bank()).expect("fixture bank").len();
    assert_eq!(on_disk, NAMES.len(), "every fixture directory is listed");
}

#[test]
fn every_fixture_gives_its_expected_next_steps_and_check_exit() {
    for name in names() {
        let expect = read_json(&bank().join(&name).join("expect.next.json"));
        let dir = materialise(&name);

        let next = run(dir.path(), &["next", "--json", "--all"]);
        assert_eq!(next.status.code(), Some(0), "{name}: next always exits 0");
        let v: Value = serde_json::from_slice(&next.stdout).expect("next json");
        let got: Vec<Value> = v["data"]["steps"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}: steps"))
            .iter()
            .map(|s| serde_json::json!({"id": s["id"], "run": s["run"], "topic": s["topic"]}))
            .collect();
        assert_eq!(Value::Array(got), expect["steps"], "{name}: next steps");

        let check = run(dir.path(), &["check", "--json", "--skip-tools"]);
        assert_eq!(
            i64::from(check.status.code().expect("exit code")),
            expect["check_exit"].as_i64().expect("check_exit"),
            "{name}: check exit"
        );
    }
}

// frob:ticket 01MAGMH6VV0Z249H43EGEZBVHS
// Property (a): a heuristic never fails a build.
#[test]
fn check_exits_the_same_with_every_adopt_rule_off() {
    for name in names() {
        let dir = materialise(&name);
        let Ok(config) = std::fs::read_to_string(dir.path().join("frob.toml")) else {
            continue;
        };
        if config.contains("[adoption]") {
            // no config: check refuses with E-NO-CONFIG; a declared level is opt-in, so a regression
            // there is a fact and may fail (adoption.md section 3)
            continue;
        }
        let loud = run(dir.path(), &["check", "--json", "--skip-tools"]);
        let mut off = String::new();
        for id in DETECTORS {
            writeln!(off, "[rules.{id}]").expect("write");
            off.push_str("severity = \"off\"\nreason = \"property test\"\n");
        }
        std::fs::write(dir.path().join("frob.toml"), off).expect("frob.toml");
        let quiet = run(dir.path(), &["check", "--json", "--skip-tools"]);
        assert_eq!(loud.status.code(), quiet.status.code(), "{name}");
        let v: Value = serde_json::from_slice(&quiet.stdout).expect("json");
        assert_eq!(
            v["data"]["next"].as_array().map(Vec::len),
            Some(0),
            "{name}"
        );
    }
}

// Property (b): determinism.
#[test]
fn two_runs_of_next_are_byte_equal() {
    for name in names() {
        let dir = materialise(&name);
        let first = run(dir.path(), &["next", "--json", "--all"]);
        let second = run(dir.path(), &["next", "--json", "--all"]);
        assert_eq!(first.stdout, second.stdout, "{name}");
    }
}
