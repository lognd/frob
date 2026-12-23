//! `frob approve accept:PATH:RULE` through the real verb: independence, the single-member
//! override, and the invariant that no approval row ever adds or removes a finding.
// frob:ticket 01M9XEZ8TM4X1Z6YS5S2M48WSH

use crate::common;

fn git(dir: &std::path::Path, args: &[&str]) {
    let s = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git");
    assert!(s.success(), "git {args:?}");
}

/// A repo whose only commit, by `test@example.com`, wrote the accept; `toml` is its frob.toml.
fn repo(toml: &str) -> tempfile::TempDir {
    let dir = common::git_repo();
    std::fs::write(dir.path().join("frob.toml"), toml).unwrap();
    std::fs::write(
        dir.path().join("a.rs"),
        "// frob:accept DOC001 reason\nfn a() {}\n",
    )
    .unwrap();
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-q", "-m", "add accept"]);
    dir
}

fn approve(dir: &std::path::Path, extra: &[&str]) -> (i32, String) {
    let mut args = vec!["approve", "accept:a.rs:DOC001"];
    args.extend_from_slice(extra);
    let (code, out, err) = gob_cli::run_for_test(&frob_cli::cli(), &args, dir);
    (code, format!("{out}{err}"))
}

const SOLO: &str = "[evidence]\nattesters = [\"test@example.com\"]\n";

// frob:tests crates/frob/src/approve_cmd.rs::Approve
#[test]
fn the_author_is_refused_and_the_single_member_override_is_recorded_marked() {
    let dir = repo(SOLO);
    let (code, text) = approve(dir.path(), &[]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-APPROVE-SELF"), "{text}");
    assert!(!dir.path().join("frob.lock").exists());
    let (code, text) = approve(dir.path(), &["--override-self", "sole owner"]);
    assert_eq!(code, 0, "{text}");
    let lock = std::fs::read_to_string(dir.path().join("frob.lock")).unwrap();
    assert!(lock.contains("accept:a.rs:DOC001"), "{lock}");
    assert!(lock.contains("sole owner"), "{lock}");
}

// frob:tests crates/frob/src/approve_cmd.rs::Approve
#[test]
fn a_second_listed_principal_approves_and_the_override_closes() {
    let dir = repo("[evidence]\nattesters = [\"test@example.com\", \"rev@example.com\"]\n");
    let (code, text) = approve(dir.path(), &["--override-self", "r"]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-APPROVE-OVERRIDE-UNAVAILABLE"), "{text}");
    git(dir.path(), &["config", "user.email", "rev@example.com"]);
    let (code, text) = approve(dir.path(), &[]);
    assert_eq!(code, 0, "{text}");
    let lock = std::fs::read_to_string(dir.path().join("frob.lock")).unwrap();
    assert!(lock.contains("rev@example.com"), "{lock}");
    assert!(!lock.contains("self_override"), "{lock}");
}

// frob:tests crates/frob/src/approve_cmd.rs::Approve
#[test]
fn an_unlisted_identity_is_not_a_principal() {
    let dir = repo(SOLO);
    git(
        dir.path(),
        &["config", "user.email", "stranger@example.com"],
    );
    let (code, text) = approve(dir.path(), &[]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-APPROVE-NOT-PRINCIPAL"), "{text}");
}

// frob:tests crates/frob/src/approve_cmd.rs::Approve
#[test]
fn deleting_every_approval_row_removes_no_finding() {
    let dir = repo(SOLO);
    let check = |d: &std::path::Path| {
        let o = common::frob_command()
            .current_dir(d)
            .args(["check", "--json", "--fail-on", "none"])
            .output()
            .expect("run frob");
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    let before = check(dir.path());
    let (code, text) = approve(dir.path(), &["--override-self", "sole owner"]);
    assert_eq!(code, 0, "{text}");
    let with_rows = check(dir.path());
    let path = dir.path().join("frob.lock");
    let mut lock = gob_lock::LockFile::load(&path).unwrap();
    assert!(!lock.approvals.is_empty());
    lock.approvals.clear();
    std::fs::write(&path, lock.to_toml().unwrap()).unwrap();
    let without_rows = check(dir.path());
    assert_eq!(with_rows, without_rows);
    // The lock file itself is a new opaque file (AFFECT001), whatever its rows say; every
    // finding that existed before the approval still exists with the rows gone.
    let rules = |s: &str| -> std::collections::BTreeSet<String> {
        let v: serde_json::Value = serde_json::from_str(s).expect("json");
        v["data"]["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .map(|f| f["rule"].as_str().expect("rule").to_owned())
            .filter(|r| r != "AFFECT001")
            .collect()
    };
    assert_eq!(rules(&before), rules(&without_rows));
}

const SKIP_TOML: &str = "[evidence]\nattesters = [\"test@example.com\", \"rev@example.com\"]\n[adoption]\nskip = [{ capability = \"ci\", reason = \"no CI here\", ticket = \"T1\" }]\n";

fn approve_skip(dir: &std::path::Path, extra: &[&str]) -> (i32, String) {
    let mut args = vec!["approve", "adopt:skip:ci"];
    args.extend_from_slice(extra);
    let (code, out, err) = gob_cli::run_for_test(&frob_cli::cli(), &args, dir);
    (code, format!("{out}{err}"))
}

// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
// frob:tests crates/frob/src/approve_cmd.rs::run_waiver
#[test]
fn a_waiver_needs_reason_ticket_and_an_approver_who_did_not_write_the_skip() {
    let dir = repo(SKIP_TOML);
    let (code, text) = approve_skip(dir.path(), &[]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("--reason"), "{text}");
    let terms = ["--reason", "no CI here", "--ticket", "T1"];
    let (code, text) = approve_skip(dir.path(), &terms);
    assert_ne!(
        code, 0,
        "the author of frob.toml cannot approve its skip: {text}"
    );
    assert!(!dir.path().join("frob.lock").exists());
    git(dir.path(), &["config", "user.email", "rev@example.com"]);
    let (code, text) = approve_skip(dir.path(), &terms);
    assert_eq!(code, 0, "{text}");
    let lock = std::fs::read_to_string(dir.path().join("frob.lock")).unwrap();
    assert!(lock.contains("adopt:skip:ci"), "{lock}");
    assert!(lock.contains("adoption-waiver"), "{lock}");
    assert!(lock.contains("no CI here"), "{lock}");
}
