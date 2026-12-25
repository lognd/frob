//! `evidence add --provider commit`: checks L1 (on the base) and L2 (names the ticket), and the `[commit]` block.

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP

use std::path::Path;
use std::time::Duration;

use frob_evidence::record::{EvidenceClass, EvidenceRecord};
use frob_ledger::model::TicketType;
use frob_ledger::ops::NewTicket;
use frob_ledger::{Ledger, LedgerConfig};
use gob_exec::{Limits, Outcome, Program, Runner, Spec};

pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
    let spec = Spec {
        program: Program::Git,
        args: args.iter().map(|a| (*a).to_owned()).collect(),
        cwd: Some(dir.to_path_buf()),
        env: Vec::new(),
        timeout: Duration::from_secs(30),
        capture: true,
    };
    let out = Runner::new(Limits { jobs: 1 }).run(&spec).expect("git");
    assert_eq!(
        out.status,
        Outcome::Exited(0),
        "git {args:?}: {}",
        out.stderr
    );
    out.stdout.trim().to_owned()
}

/// A trunk-mode repository with one ticket; returns the directory, the ticket handle and its ULID.
pub(crate) fn fixture() -> (tempfile::TempDir, String, String) {
    fixture_scoped(&[])
}

/// As [`fixture`], with the ticket's scope globs.
fn fixture_scoped(scope: &[&str]) -> (tempfile::TempDir, String, String) {
    fixture_with(scope, "first")
}

/// As [`fixture_scoped`], with the text of the ticket's one acceptance criterion.
fn fixture_with(scope: &[&str], criterion: &str) -> (tempfile::TempDir, String, String) {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path();
    git(p, &["init", "-q"]);
    git(p, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(p, &["config", "user.name", "Test User"]);
    git(p, &["config", "user.email", "test@example.com"]);
    git(p, &["config", "core.autocrlf", "false"]);
    // A runner without git templates has no `info/` directory yet.
    std::fs::create_dir_all(p.join(".git/info")).expect("info dir");
    std::fs::write(p.join(".git/info/exclude"), ".frob/\n").expect("exclude");
    std::fs::write(p.join("data.txt"), "hello\n").expect("write");
    std::fs::write(p.join("frob.toml"), "[tickets]\nref_mode = \"trunk\"\n").expect("frob.toml");
    git(p, &["add", "-A"]);
    git(p, &["commit", "-q", "-m", "base"]);
    let ledger = Ledger::open(
        gob_git::Repo::discover(p).expect("repo"),
        LedgerConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    );
    let mut req = NewTicket::new("Do the thing", TicketType::Task);
    req.acceptance = vec![criterion.into()];
    req.scope = scope.iter().map(|g| (*g).to_owned()).collect();
    let made = ledger.new_ticket(req).expect("ticket");
    drop(ledger);
    git(p, &["reset", "-q", "--hard"]);
    (dir, made.handle, made.ticket.front.id.to_string())
}

pub(crate) fn commit_file(dir: &Path, name: &str, body: &str, message: &[&str]) -> String {
    std::fs::write(dir.join(name), body).expect("write");
    git(dir, &["add", "-A"]);
    let mut args = vec!["commit", "-q"];
    for m in message {
        args.extend(["-m", m]);
    }
    git(dir, &args);
    git(dir, &["rev-parse", "HEAD"])
}

fn add(dir: &Path, handle: &str, extra: &[&str]) -> (i32, serde_json::Value, String) {
    let cli = frob_evidence::register(gob_cli::Cli::new("frob", "0"));
    let mut args = vec![
        "--json",
        "ticket",
        "evidence",
        "add",
        handle,
        "--provider",
        "commit",
        "--accepts",
        "1",
    ];
    args.extend_from_slice(extra);
    let (code, out, err) = gob_cli::run_for_test(&cli, &args, dir);
    let v = serde_json::from_str(&out).unwrap_or(serde_json::Value::Null);
    (code, v, format!("{out}{err}"))
}

fn record(v: &serde_json::Value) -> EvidenceRecord {
    serde_json::from_value(v["data"]["record"].clone()).expect("record")
}

#[test]
fn a_base_commit_naming_the_ticket_is_recorded_as_landed_with_its_commit_block() {
    // frob:tests crates/frob-evidence/src/commit.rs::record
    let (dir, handle, ulid) = fixture();
    let p = dir.path();
    let sha = commit_file(
        p,
        "f.txt",
        "one\n",
        &["work", &format!("Frob-Ticket: {ulid}")],
    );
    let (code, v, text) = add(p, &handle, &["--commit", &sha]);
    assert_eq!(code, 0, "{text}");
    let r = record(&v);
    assert_eq!(r.reference, sha);
    assert_eq!(r.class(), EvidenceClass::Landed);
    let block = r.commit.expect("block");
    assert_eq!(block.named_by, "trailer");
    assert_eq!(block.cited, None);
    assert_eq!(block.paths, ["f.txt"]);
}

#[test]
fn with_no_commit_given_the_newest_base_commit_naming_the_ticket_is_used() {
    // frob:tests crates/frob-evidence/src/commit.rs::record
    let (dir, handle, ulid) = fixture();
    let p = dir.path();
    commit_file(p, "a.txt", "a\n", &[&format!("first (ticket {ulid})")]);
    let newest = commit_file(p, "b.txt", "b\n", &[&format!("second (ticket {ulid})")]);
    let (code, v, text) = add(p, &handle, &[]);
    assert_eq!(code, 0, "{text}");
    let r = record(&v);
    assert_eq!(r.reference, newest);
    assert_eq!(r.commit.expect("block").named_by, "message");
}

#[test]
fn a_commit_that_does_not_name_the_ticket_is_refused_with_a_remedy() {
    // frob:tests crates/frob-evidence/src/commit.rs::admit
    let (dir, handle, _) = fixture();
    let p = dir.path();
    let sha = commit_file(p, "f.txt", "one\n", &["unrelated work"]);
    let (code, _, text) = add(p, &handle, &["--commit", &sha]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-EVIDENCE-COMMIT-UNNAMED"), "{text}");
    assert!(text.contains("Frob-Ticket:"), "{text}");
    let (_, listed, _) = {
        let cli = frob_evidence::register(gob_cli::Cli::new("frob", "0"));
        let (c, o, e) =
            gob_cli::run_for_test(&cli, &["--json", "ticket", "evidence", "list", &handle], p);
        (
            c,
            serde_json::from_str::<serde_json::Value>(&o).unwrap_or_default(),
            e,
        )
    };
    assert_eq!(listed["data"]["records"].as_array().map(Vec::len), Some(0));
}

#[test]
fn a_commit_off_the_base_is_refused_until_a_patch_equal_base_commit_names_the_ticket() {
    // frob:tests crates/frob-evidence/src/commit.rs::admit
    let (dir, handle, ulid) = fixture();
    let p = dir.path();
    git(p, &["checkout", "-q", "-b", "side"]);
    let side = commit_file(p, "f.txt", "one\n", &["work on the side"]);
    git(p, &["checkout", "-q", "main"]);
    let (code, _, text) = add(p, &handle, &["--commit", &side]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-EVIDENCE-COMMIT-NOT-ON-BASE"), "{text}");
    assert!(text.contains("frob land"), "{text}");

    git(p, &["cherry-pick", &side]);
    git(
        p,
        &[
            "commit",
            "-q",
            "--amend",
            "-m",
            "work",
            "-m",
            &format!("Frob-Ticket: {ulid}"),
        ],
    );
    let picked = git(p, &["rev-parse", "HEAD"]);
    let (code, v, text) = add(p, &handle, &["--commit", &side]);
    assert_eq!(code, 0, "{text}");
    let r = record(&v);
    assert_eq!(r.reference, picked, "the base commit is recorded");
    assert_eq!(
        r.commit.expect("block").cited.as_deref(),
        Some(side.as_str())
    );
}

#[test]
fn an_unknown_commit_is_a_reference_error_naming_how_to_find_one() {
    // frob:tests crates/frob-evidence/src/commit.rs::resolve
    let (dir, handle, _) = fixture();
    let (code, _, text) = add(dir.path(), &handle, &["--commit", "deadbeefdeadbeef"]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("git log --oneline"), "{text}");
}

#[test]
fn commit_is_a_registered_provider_and_its_flag_belongs_to_it_alone() {
    // frob:tests crates/frob-evidence/src/verbs.rs::commit_reference
    assert!(frob_evidence::Provider::NAMES.contains(&"commit"));
    let (dir, handle, _) = fixture();
    let cli = frob_evidence::register(gob_cli::Cli::new("frob", "0"));
    let (code, _, err) = gob_cli::run_for_test(
        &cli,
        &[
            "ticket",
            "evidence",
            "add",
            &handle,
            "--provider",
            "file",
            "--ref",
            "data.txt",
            "--commit",
            "abc",
            "--accepts",
            "1",
        ],
        dir.path(),
    );
    assert_ne!(code, 0, "{err}");
}

#[test]
fn a_commit_with_no_substantive_line_in_scope_is_off_scope() {
    // frob:tests crates/frob-evidence/src/commit/checks.rs::in_scope
    let (dir, handle, ulid) = fixture_scoped(&["src/**"]);
    let p = dir.path();
    let msg = format!("Frob-Ticket: {ulid}");
    let sha = commit_file(p, "docs.md", "text\n", &["docs", &msg]);
    let (code, _, text) = add(p, &handle, &["--commit", &sha]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-EVIDENCE-COMMIT-OFF-SCOPE"), "{text}");
    assert!(text.contains("src/**"), "{text}");
    std::fs::create_dir_all(p.join("src")).expect("dir");
    let sha = commit_file(p, "src/a.rs", "// only a comment\n\n", &["comment", &msg]);
    let (code, _, text) = add(p, &handle, &["--commit", &sha]);
    assert_ne!(code, 0, "a comment-only change is not substantive: {text}");
    let sha = commit_file(p, "src/b.rs", "fn b() {}\n", &["code", &msg]);
    let (code, v, text) = add(p, &handle, &["--commit", &sha]);
    assert_eq!(code, 0, "{text}");
    let block = record(&v).commit.expect("block");
    assert_eq!((block.scope_lines, block.surviving), (Some(1), Some(1)));
    assert!(!block.unscoped);
}

#[test]
fn a_ticket_without_scope_is_admitted_and_marked_unscoped() {
    // frob:tests crates/frob-evidence/src/commit/checks.rs::run
    let (dir, handle, ulid) = fixture();
    let p = dir.path();
    let sha = commit_file(
        p,
        "f.txt",
        "one\n",
        &["work", &format!("Frob-Ticket: {ulid}")],
    );
    let (code, v, text) = add(p, &handle, &["--commit", &sha]);
    assert_eq!(code, 0, "{text}");
    assert!(record(&v).commit.expect("block").unscoped);
}

#[test]
fn a_commit_whose_lines_were_rewritten_away_is_gone() {
    // frob:tests crates/frob-evidence/src/commit/checks.rs::surviving
    let (dir, handle, ulid) = fixture_scoped(&["f.txt"]);
    let p = dir.path();
    let msg = format!("Frob-Ticket: {ulid}");
    let sha = commit_file(p, "f.txt", "a\nb\nc\nd\n", &["work", &msg]);
    commit_file(p, "f.txt", "a\nx\ny\nz\n", &["rewrite"]);
    let (code, _, text) = add(p, &handle, &["--commit", &sha]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-EVIDENCE-COMMIT-GONE"), "{text}");
    assert!(text.contains("1 of the 4"), "{text}");
}

#[test]
fn survival_follows_a_rename_and_a_half_surviving_commit_passes() {
    // frob:tests crates/frob-evidence/src/commit/checks.rs::tip_paths
    let (dir, handle, ulid) = fixture_scoped(&["f.txt"]);
    let p = dir.path();
    let sha = commit_file(
        p,
        "f.txt",
        "alpha\nbeta\ngamma\ndelta\nepsilon\nzeta\n",
        &["work", &format!("Frob-Ticket: {ulid}")],
    );
    git(p, &["mv", "f.txt", "g.txt"]);
    git(p, &["commit", "-q", "-m", "rename"]);
    commit_file(p, "g.txt", "alpha\nbeta\ngamma\ndelta\nq\nr\n", &["edit"]);
    let (code, v, text) = add(p, &handle, &["--commit", &sha]);
    assert_eq!(code, 0, "{text}");
    let block = record(&v).commit.expect("block");
    assert_eq!((block.scope_lines, block.surviving), (Some(6), Some(4)));
}

#[test]
fn a_reverted_commit_is_refused_naming_the_revert() {
    // frob:tests crates/frob-evidence/src/commit/checks.rs::reverted_by
    let (dir, handle, ulid) = fixture_scoped(&["f.txt"]);
    let p = dir.path();
    let sha = commit_file(
        p,
        "f.txt",
        "one\n",
        &["work", &format!("Frob-Ticket: {ulid}")],
    );
    git(p, &["revert", "--no-edit", &sha]);
    let revert = git(p, &["rev-parse", "HEAD"]);
    let (code, _, text) = add(p, &handle, &["--commit", &sha]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-EVIDENCE-COMMIT-REVERTED"), "{text}");
    assert!(text.contains(&revert), "{text}");
}

#[test]
fn a_criterion_that_quotes_a_tracked_path_needs_that_file_in_the_diff() {
    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    // frob:tests crates/frob-evidence/src/commit/checks.rs::quoted_in_diff
    let (dir, handle, ulid) =
        fixture_with(&[], "`data.txt` carries the fix; `nowhere.rs` is no file");
    let p = dir.path();
    let msg = format!("Frob-Ticket: {ulid}");
    let other = commit_file(p, "f.txt", "one\n", &["other file", &msg]);
    let (code, _, text) = add(p, &handle, &["--commit", &other]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-EVIDENCE-COMMIT-OFF-SCOPE"), "{text}");
    assert!(text.contains("data.txt"), "{text}");
    assert!(
        !text.contains("nowhere.rs"),
        "an untracked name is not a path: {text}"
    );
    let right = commit_file(p, "data.txt", "hello\nfixed\n", &["the file", &msg]);
    let (code, _, text) = add(p, &handle, &["--commit", &right]);
    assert_eq!(code, 0, "{text}");
}

#[test]
fn close_runs_the_commit_checks_again_and_refuses_a_commit_reverted_since() {
    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    // frob:tests crates/frob-evidence/src/commit.rs::close_failure
    let (dir, handle, ulid) = fixture_scoped(&["f.txt"]);
    let p = dir.path();
    let sha = commit_file(
        p,
        "f.txt",
        "one\n",
        &["work", &format!("Frob-Ticket: {ulid}")],
    );
    let (code, _, text) = add(p, &handle, &["--commit", &sha]);
    assert_eq!(code, 0, "{text}");
    let open = || {
        Ledger::open(
            gob_git::Repo::discover(p).expect("repo"),
            LedgerConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        )
    };
    let id = ulid.parse().expect("ulid");
    assert!(
        frob_evidence::commit::close_failure(&open(), id)
            .expect("checks")
            .is_none()
    );
    git(p, &["revert", "--no-edit", &sha]);
    let failure = frob_evidence::commit::close_failure(&open(), id)
        .expect("checks")
        .expect("refused");
    assert_eq!(failure.code, "E-EVIDENCE-COMMIT-REVERTED");
    assert!(failure.remedy.is_some_and(|r| r.contains("--commit SHA")));
}
