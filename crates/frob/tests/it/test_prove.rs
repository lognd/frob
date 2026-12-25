//! EC12: `frob test prove` on the command line: the breadcrumbs, the NO-FIX refusal and the dry run.

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59

use std::path::Path;
use std::process::Output;

use serde_json::Value;

use crate::common;

pub(crate) fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .expect("git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

pub(crate) fn frob(dir: &Path, args: &[&str]) -> Output {
    common::frob_command()
        .current_dir(dir)
        .env_remove("FROB_LOG")
        .arg("--json")
        .args(args)
        .output()
        .expect("run frob")
}

pub(crate) fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("not JSON ({e}): {}", String::from_utf8_lossy(&out.stdout)))
}

/// A trunk-mode repository with a buggy `lib.rs`, one bug ticket and the ticket's id.
pub(crate) fn repo() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path();
    git(p, &["init", "-q"]);
    git(p, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(p, &["config", "user.name", "Test User"]);
    git(p, &["config", "user.email", "test@example.com"]);
    git(p, &["config", "core.autocrlf", "false"]);
    common::seed_trunk(p);
    assert_eq!(frob(p, &["init"]).status.code(), Some(0));
    std::fs::write(
        p.join("lib.rs"),
        "fn add(a: i32, b: i32) -> i32 {\n    a - b\n}\n",
    )
    .expect("lib.rs");
    git(p, &["add", "-A"]);
    git(p, &["commit", "-q", "-m", "base"]);
    let made = json(&frob(
        p,
        &[
            "ticket",
            "new",
            "--title",
            "b",
            "--type",
            "bug",
            "--acceptance",
            "adds",
        ],
    ));
    let id = made["data"]["id"].as_str().expect("id").to_owned();
    git(p, &["add", "-A"]);
    git(p, &["commit", "-q", "-m", "ticket", "--allow-empty"]);
    (dir, id)
}

pub(crate) fn commit(dir: &Path, id: &str, files: &[(&str, &str)]) {
    for (name, body) in files {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
        std::fs::write(path, body).expect("write");
    }
    git(dir, &["add", "-A"]);
    git(
        dir,
        &[
            "commit",
            "-q",
            "-m",
            "work",
            "-m",
            &format!("Frob-Ticket: {id}"),
        ],
    );
}

// frob:tests crates/frob-tests/src/prove_verb.rs::ProveVerb
#[test]
fn help_names_the_flags_and_the_group_lists_the_verb() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out = common::frob_command()
        .current_dir(dir.path())
        .args(["test", "prove", "--help"])
        .output()
        .expect("help");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    for want in [
        "--test",
        "--accepts",
        "--repeat",
        "--provider",
        "before tree",
        "ticket close",
    ] {
        assert!(text.contains(want), "`{want}` missing from:\n{text}");
    }
    let out = common::frob_command()
        .current_dir(dir.path())
        .args(["test", "--help"])
        .output()
        .expect("group help");
    assert!(String::from_utf8_lossy(&out.stdout).contains("test prove"));
}

// frob:tests crates/frob-evidence/src/commit/prove.rs::prove_with
#[test]
fn a_test_only_ticket_has_no_fix_to_revert_and_the_remedy_says_what_to_do() {
    let (dir, id) = repo();
    commit(
        dir.path(),
        &id,
        &[("tests/t.rs", "#[test]\nfn adds() {}\n")],
    );
    let out = frob(dir.path(), &["test", "prove", &id, "--test", "t::adds"]);
    assert_ne!(out.status.code(), Some(0));
    let v = json(&out);
    assert_eq!(v["error"]["code"], "E-EVIDENCE-REGRESSION-NO-FIX", "{v}");
    assert!(
        v["error"]["remedy"]
            .as_str()
            .unwrap_or_default()
            .contains("--no-regression"),
        "{v}"
    );
}

// frob:tests crates/frob-evidence/src/commit/prove.rs::prove_with
#[test]
fn a_dry_run_lists_the_files_it_would_revert_and_runs_nothing() {
    let (dir, id) = repo();
    commit(
        dir.path(),
        &id,
        &[
            ("lib.rs", "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n"),
            ("tests/t.rs", "#[test]\nfn adds() {}\n"),
        ],
    );
    let out = frob(
        dir.path(),
        &["test", "prove", &id, "--test", "t::adds", "--dry-run"],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let v = json(&out);
    assert_eq!(v["data"]["dry_run"], true);
    assert_eq!(v["data"]["files"][0], "lib.rs");
    assert_eq!(v["data"]["fix_hunks"], 1);
    assert_eq!(v["data"]["tier"], Value::Null);
    let listed = json(&frob(dir.path(), &["ticket", "evidence", "list", &id]));
    assert_eq!(
        listed["data"]["records"].as_array().map_or(0, Vec::len),
        0,
        "nothing written"
    );
}

// frob:tests crates/frob-tests/src/prove_verb.rs::ProveVerb
#[test]
fn repeat_above_twenty_and_an_unknown_criterion_are_usage_errors() {
    let (dir, id) = repo();
    let out = frob(
        dir.path(),
        &["test", "prove", &id, "--test", "t::adds", "--repeat", "21"],
    );
    assert_ne!(out.status.code(), Some(0));
    let out = frob(
        dir.path(),
        &[
            "test",
            "prove",
            &id,
            "--test",
            "t::adds",
            "--accepts",
            "9",
            "--dry-run",
        ],
    );
    assert_eq!(json(&out)["error"]["code"], "E-EVIDENCE-ACCEPTS");
}

// frob:tests crates/frob-evidence/src/commit/prove.rs::docs
#[test]
fn every_prove_code_is_explained() {
    let dir = tempfile::tempdir().expect("tempdir");
    for code in ["PASSES-BEFORE", "NO-FIX", "TIP", "UNMEASURED", "CHECKOUT"] {
        let full = format!("E-EVIDENCE-REGRESSION-{code}");
        let out = common::frob_command()
            .current_dir(dir.path())
            .args(["--json", "explain", &full])
            .output()
            .expect("explain");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{full}: {}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
}
