//! Evidence end to end against temporary repositories: guard, store, verbs, redaction.

use gob_path::Shown;
use std::path::Path;
use std::time::Duration;

use frob_evidence::events;
use frob_evidence::guard::{CODE_MISSING, EvidenceGuard};
use frob_evidence::provider::{self, build_record, hash_file};
use frob_evidence::record::{Provider, Status};
use frob_evidence::scrub::PathScrub;
use frob_evidence::store::{BlobStore, Fetched, Stored};
use frob_evidence::{EvidenceTable, Workspace};
use frob_ledger::model::{Outcome, TicketType};
use frob_ledger::ops::NewTicket;
use frob_ledger::{Ledger, LedgerConfig, LedgerError, TicketId};
use gob_exec::{Limits, Outcome as ExecOutcome, Program, Runner, Spec};
use gob_git::Repo;

fn git(dir: &Path, args: &[&str]) {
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
        ExecOutcome::Exited(0),
        "git {args:?}: {}",
        out.stderr
    );
}

/// A repository on `main` with one commit whose message is `message`.
// frob:ticket 01M9V015F3MERBR941PWVAG3HM
fn repo(message: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path();
    git(p, &["init", "-q"]);
    git(p, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(p, &["config", "user.name", "Test User"]);
    git(p, &["config", "user.email", "test@example.com"]);
    git(p, &["config", "core.autocrlf", "false"]);
    std::fs::write(p.join("data.txt"), "hello\n").expect("write");
    // These tests keep the ledger on the working branch, so state the mode the default no longer gives.
    std::fs::write(p.join("frob.toml"), "[tickets]\nref_mode = \"trunk\"\n").expect("frob.toml");
    git(p, &["add", "-A"]);
    git(p, &["commit", "-q", "-m", message]);
    dir
}

fn ledger(dir: &Path) -> Ledger {
    Ledger::open(
        Repo::discover(dir).expect("repo"),
        LedgerConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    )
}

fn ticket(ledger: &Ledger, ty: TicketType) -> (TicketId, String) {
    let mut req = NewTicket::new("Do the thing", ty);
    req.acceptance = vec!["first".into(), "second".into()];
    let a = ledger.new_ticket(req).expect("new ticket");
    (a.ticket.front.id, a.handle)
}

fn store(dir: &Path, inline_max: u64) -> BlobStore {
    let cfg = EvidenceTable {
        inline_max_bytes: inline_max,
        ..EvidenceTable::default()
    };
    BlobStore::open(&cfg, &Repo::discover(dir).expect("repo")).expect("store")
}

#[test]
fn guard_refuses_a_task_without_evidence_and_passes_with_a_measured_record() {
    let dir = repo("base");
    let ledger = ledger(dir.path());
    let st = store(dir.path(), 16_384);
    let (id, handle) = ticket(&ledger, TicketType::Task);

    let guard = EvidenceGuard::for_ticket(&ledger, &st, id).expect("guard");
    let err = ledger
        .close(id, Some(Outcome::Done), None, &[&guard])
        .expect_err("no evidence");
    match err {
        LedgerError::GuardRefused {
            code,
            remedy,
            message,
        } => {
            assert_eq!(code, CODE_MISSING);
            // A never-started ticket has no lease to record against: the remedy is `frob work`.
            assert!(remedy.expect("remedy").contains("frob work"));
            assert!(message.contains(&handle), "{message}");
        }
        other => panic!("unexpected {other}"),
    }

    let rec = hash_file(
        dir.path(),
        "data.txt",
        &[1],
        frob_ledger::model::Stamp::from_unix(1_800_000_000),
    )
    .expect("hash");
    events::append(&ledger, id, &rec).expect("append");
    let guard = EvidenceGuard::for_ticket(&ledger, &st, id).expect("guard");
    assert_eq!(guard.measured(), 1);
    ledger
        .close(id, Some(Outcome::Done), None, &[&guard])
        .expect("closes with evidence");

    // The appended event must not break fold == frontmatter.
    let tip = ledger.tip().expect("tip").expect("some").to_string();
    let stored = ledger
        .read_ticket_at(&tip, id)
        .expect("read")
        .expect("ticket");
    let folded = frob_ledger::fold::fold(id, &ledger.read_events_at(&tip, id).expect("events"))
        .expect("fold")
        .ticket;
    assert_eq!(stored, folded);
}

#[test]
fn non_code_tickets_need_no_evidence_and_bypass_is_recorded() {
    let dir = repo("base");
    let ledger = ledger(dir.path());
    let st = store(dir.path(), 16_384);
    let (chore, _) = ticket(&ledger, TicketType::Chore);
    let guard = EvidenceGuard::for_ticket(&ledger, &st, chore).expect("guard");
    ledger
        .close(chore, Some(Outcome::Done), None, &[&guard])
        .expect("chore closes");

    let (bug, _) = ticket(&ledger, TicketType::Bug);
    let guard = EvidenceGuard::for_ticket(&ledger, &st, bug)
        .expect("guard")
        .allow_bypass("verified by hand");
    // frob:tests crates/frob-evidence/src/guard.rs::EvidenceGuard.allow_bypass
    // frob:tests crates/frob-evidence/src/guard.rs::EvidenceGuard.bypass_reason
    assert_eq!(guard.bypass_reason(), Some("verified by hand"));
    ledger
        .close(bug, Some(Outcome::Fixed), None, &[&guard])
        .expect("bypass closes");
    let appended = guard
        .record_bypass(&ledger, bug)
        .expect("record")
        .expect("some");
    let tip = ledger.tip().expect("tip").expect("some").to_string();
    let events = ledger.read_events_at(&tip, bug).expect("events");
    assert!(
        events
            .iter()
            .any(|e| e.kind == events::KIND_BYPASS && e.id == appended.event)
    );
}

#[test]
fn failing_runs_and_unmeasured_records_do_not_satisfy_the_guard() {
    let dir = repo("base");
    let st = store(dir.path(), 16_384);
    let mut rec = hash_file(
        dir.path(),
        "data.txt",
        &[],
        frob_ledger::model::Stamp::from_unix(1_800_000_000),
    )
    .expect("hash");
    rec.passed = Some(false);
    assert_eq!(
        EvidenceGuard::from_records(&[rec.clone()], &st).measured(),
        0
    );
    rec.passed = None;
    rec.status = Status::Unmeasured;
    assert_eq!(EvidenceGuard::from_records(&[rec], &st).measured(), 0);
}

// frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
#[test]
fn a_failed_latest_record_is_named_in_the_refusal_under_the_stable_code() {
    // frob:tests crates/frob-evidence/src/guard.rs::EvidenceGuard.check
    let dir = repo("base");
    let ledger = ledger(dir.path());
    let st = store(dir.path(), 16_384);
    let (id, handle) = ticket(&ledger, TicketType::Task);
    ledger
        .transition(id, frob_ledger::model::Category::InProgress, None, None)
        .expect("start");
    let mut rec = hash_file(
        dir.path(),
        "data.txt",
        &[],
        frob_ledger::model::Stamp::from_unix(1_800_000_000),
    )
    .expect("hash");
    rec.passed = Some(false);
    rec.exit_code = Some(101);
    let guard = EvidenceGuard::from_records(&[rec], &st);
    let err = ledger
        .close(id, Some(Outcome::Done), None, &[&guard])
        .expect_err("failed evidence");
    match err {
        LedgerError::GuardRefused { code, message, .. } => {
            assert_eq!(code, CODE_MISSING);
            assert!(
                message.contains("latest evidence record failed"),
                "{message}"
            );
            assert!(message.contains("exited 101"), "{message}");
            assert!(message.contains(&handle), "{message}");
        }
        other => panic!("unexpected {other}"),
    }
}

#[test]
fn transcripts_over_the_threshold_go_to_the_dir_store() {
    let dir = repo("base");
    let st = store(dir.path(), 10);
    assert_eq!(st.put("tiny").expect("put"), Stored::Inline("tiny".into()));
    let big = "x".repeat(11);
    let Stored::Uri(uri) = st.put(&big).expect("put") else {
        panic!("expected a uri");
    };
    assert!(uri.starts_with("dir:.git/frob/artifacts/"), "{uri}");
    let on_disk = dir
        .path()
        .join(".git/frob/artifacts")
        .join(uri.rsplit('/').next().unwrap());
    assert_eq!(std::fs::read_to_string(on_disk).expect("blob"), big);
    assert_eq!(st.fetch(&uri), Fetched::Found(big.into_bytes()));
}

// frob:ticket 01M7X35VAR5GZ8AQ5NGPAD8WST
#[test]
fn dir_uris_outside_the_store_or_not_regular_files_are_refused() {
    // frob:tests crates/frob-evidence/src/store.rs::BlobStore.fetch
    let dir = repo("base");
    let st = store(dir.path(), 10);
    let outside = dir.path().join("outside.txt");
    std::fs::write(&outside, "secret").expect("write");
    let abs = format!("dir:{}", Shown::of(&outside));
    let store_dir = dir.path().join(".git/frob/artifacts");
    std::fs::create_dir_all(store_dir.join("adir")).expect("mkdir");
    let big = std::fs::File::create(store_dir.join("big")).expect("create");
    big.set_len(65 * 1024 * 1024).expect("len");
    for uri in [
        abs.as_str(),
        "dir:.git/frob/artifacts/../../outside.txt",
        "dir:../outside.txt",
        "dir:C:/Windows/win.ini",
        "dir:.git/frob/artifacts/adir",
        "dir:.git/frob/artifacts/big",
    ] {
        assert!(
            matches!(st.fetch(uri), Fetched::Unmeasured { .. }),
            "{uri} must be refused"
        );
    }
}

#[test]
fn a_missing_blob_is_unmeasured_not_failed() {
    let dir = repo("base");
    let st = store(dir.path(), 10);
    let cap = provider::Capture {
        exit_code: Some(0),
        passed: true,
        measured: true,
        tests: vec![],
        failed_tests: vec![],
        non_passing: frob_evidence::NonPassing::default(),
        transcript: "y".repeat(40),
    };
    let rec = build_record(
        &st,
        &PathScrub::default(),
        Provider::Command,
        "git status",
        &cap,
        &[],
        frob_ledger::model::Stamp::from_unix(1_800_000_000),
    )
    .expect("record");
    let uri = rec.uri.clone().expect("stored by uri");
    assert_eq!(rec.effective_status(&st), Status::Measured);
    std::fs::remove_file(dir.path().join(".git/frob/artifacts").join(&rec.digest)).expect("rm");
    assert!(matches!(
        st.fetch(&uri),
        Fetched::Unmeasured { ref reason, .. } if reason.contains("missing")
    ));
    assert_eq!(rec.effective_status(&st), Status::Unmeasured);
    assert_eq!(EvidenceGuard::from_records(&[rec], &st).measured(), 0);
    assert!(matches!(
        st.fetch("https://x.example/blob"),
        Fetched::Unmeasured { .. }
    ));
}

#[test]
fn command_transcripts_are_redacted_before_they_are_stored() {
    const TOKEN: &str = "ghp_0123456789abcdefghijklmnopqrstuvwxyz";
    let dir = repo(&format!("leak {TOKEN}"));
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let rec =
        provider::capture(&ws, Provider::Command, "git log -1 --format=%B", &[]).expect("capture");
    let text = rec.inline.as_deref().expect("inline");
    assert!(text.contains("[REDACTED]"), "{text}");
    assert!(!text.contains(TOKEN));
    assert_eq!(
        rec.digest,
        frob_evidence::record::digest_hex(text.as_bytes())
    );
    assert_eq!(rec.exit_code, Some(0));
    assert_eq!(rec.passed, Some(true));
}

#[test]
fn command_tools_outside_the_allowlist_are_refused() {
    let dir = repo("base");
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let err = provider::capture(&ws, Provider::Command, "rm -rf /", &[]).expect_err("refused");
    assert!(err.to_string().starts_with("E-EVIDENCE-TOOL"), "{err}");
}

// frob:ticket 01M7X35VAR5GZ8AQ5NGPAD8WST
#[test]
fn a_command_tool_does_not_inherit_the_parent_environment() {
    // frob:tests crates/frob-evidence/src/provider.rs::run_command
    let dir = repo("base");
    let (tool, argv): (&str, Vec<String>) = if cfg!(windows) {
        ("cmd", vec!["cmd".into(), "/c".into(), "set".into()])
    } else {
        ("env", vec!["env".into()])
    };
    // cargo always sets CARGO_MANIFEST_DIR for a test; it is not on the command allowlist.
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    let runner = gob_exec::Runner::new(gob_exec::Limits::default());
    let cap = provider::run_command(
        &runner,
        &[tool.to_owned()],
        dir.path(),
        &argv,
        std::time::Duration::from_secs(60),
    )
    .expect("run");
    assert!(
        !cap.transcript.contains("CARGO_MANIFEST_DIR"),
        "{}",
        cap.transcript
    );
    assert!(
        cap.transcript.to_ascii_uppercase().contains("PATH="),
        "{}",
        cap.transcript
    );
}

fn cli() -> gob_cli::Cli {
    frob_evidence::register(gob_cli::Cli::new("frob", "0.0.0"))
}

fn json(out: &str) -> serde_json::Value {
    serde_json::from_str(out).unwrap_or_else(|e| panic!("json {e}: {out}"))
}

#[test]
fn evidence_list_shows_current_criteria_after_a_removal() {
    // frob:tests Listed.new
    let dir = repo("base");
    let ledger = ledger(dir.path());
    let (id, handle) = ticket(&ledger, TicketType::Task);
    let cli = cli();
    let run = |args: &[&str]| gob_cli::run_for_test(&cli, args, dir.path());
    let (code, out, err) = run(&[
        "--json",
        "ticket",
        "evidence",
        "add",
        &handle,
        "--provider",
        "command",
        "--ref",
        "git log -1 --format=%s",
        "--accepts",
        "1",
        "--accepts",
        "2",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    let patch = frob_ledger::ops::Patch {
        remove_acceptance: vec![1],
        ..Default::default()
    };
    ledger.update(id, &patch).expect("remove criterion 1");
    drop(ledger);

    let (code, out, _) = run(&["--json", "ticket", "evidence", "list", &handle]);
    assert_eq!(code, 0, "{out}");
    let rec = &json(&out)["data"]["records"][0];
    assert_eq!(rec["current_accepts"], serde_json::json!([1]));
    assert_eq!(rec["removed_accepts"], serde_json::json!([1]));
}

#[test]
fn verbs_add_list_and_fetch_round_trip() {
    let dir = repo("base");
    let ledger = ledger(dir.path());
    let (_, handle) = ticket(&ledger, TicketType::Task);
    drop(ledger);
    let cli = cli();
    let run = |args: &[&str]| gob_cli::run_for_test(&cli, args, dir.path());

    let (code, out, err) = run(&[
        "--json",
        "ticket",
        "evidence",
        "add",
        &handle,
        "--provider",
        "command",
        "--ref",
        "git log -1 --format=%s",
        "--accepts",
        "2",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    let v = json(&out);
    assert_eq!(v["data"]["record"]["accepts"], serde_json::json!([2]));
    assert_eq!(v["data"]["record"]["provider"], "command");

    let (code, out, _) = run(&["--json", "ticket", "evidence", "list", &handle]);
    assert_eq!(code, 0, "{out}");
    let v = json(&out);
    assert_eq!(v["data"]["count"], 1);
    assert_eq!(v["data"]["records"][0]["index"], 1);
    assert_eq!(v["data"]["records"][0]["effective_status"], "measured");

    let (code, out, _) = run(&["--json", "ticket", "evidence", "fetch", &handle, "1"]);
    assert_eq!(code, 0, "{out}");
    let v = json(&out);
    assert_eq!(v["data"]["status"], "measured");
    assert!(
        v["data"]["content"]
            .as_str()
            .expect("content")
            .contains("tickets(new)")
    );

    // Out-of-range fetch, bad --accepts and a disallowed tool are refusals.
    let (code, ..) = run(&["--json", "ticket", "evidence", "fetch", &handle, "9"]);
    assert_eq!(code, 3);
    let (code, ..) = run(&[
        "--json",
        "ticket",
        "evidence",
        "add",
        &handle,
        "--provider",
        "file",
        "--ref",
        "data.txt",
        "--accepts",
        "3",
    ]);
    assert_eq!(code, 2);
    let (code, out, _) = run(&[
        "--json",
        "ticket",
        "evidence",
        "add",
        &handle,
        "--provider",
        "command",
        "--ref",
        "sh -c ls",
    ]);
    assert_eq!(code, 3, "{out}");
    assert_eq!(json(&out)["error"]["code"], "E-EVIDENCE-TOOL");
}

// frob:ticket 01M40K5J3B39TX30FC3PFY7RCD
#[test]
fn a_hyphen_led_ref_is_taken_whole() {
    // frob:tests crates/frob-evidence/src/verbs.rs::capture_args
    let dir = repo("base");
    let ledger = ledger(dir.path());
    let (_, handle) = ticket(&ledger, TicketType::Task);
    drop(ledger);
    let cli = cli();
    let (code, out, err) = gob_cli::run_for_test(
        &cli,
        &[
            "--json",
            "ticket",
            "evidence",
            "add",
            &handle,
            "--provider",
            "command",
            "--ref",
            "-p frob-cli -E 'test(x)'",
        ],
        dir.path(),
    );
    // Not a usage error about `-p`: the whole value reached the provider, which refused the tool `-p`.
    assert_eq!(code, 3, "{out}{err}");
    let e = &json(&out)["error"];
    assert_eq!(e["code"], "E-EVIDENCE-TOOL");
    assert!(e["message"].as_str().expect("message").contains("`-p`"));
}

/// A repository holding a one-test cargo package, so nextest has something to match against.
// frob:ticket 01M9V015F3MERBR941PWVAG3HM
fn cargo_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path();
    git(p, &["init", "-q"]);
    git(p, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(p, &["config", "user.name", "Test User"]);
    git(p, &["config", "user.email", "test@example.com"]);
    std::fs::write(
        p.join("Cargo.toml"),
        "[package]\nname = \"probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .expect("manifest");
    std::fs::create_dir(p.join("src")).expect("src");
    std::fs::write(p.join("src/lib.rs"), "#[test]\nfn present() {}\n#[test]\nfn alpha() {}\n#[test]\nfn beta() {}\n#[test]\nfn gamma() {}\n").expect("lib");
    std::fs::write(p.join(".gitignore"), "target/\n").expect("ignore");
    // An explicit profile keeps an outer `NEXTEST_PROFILE` (set when this test runs under nextest) out of the probe.
    std::fs::write(
        p.join("frob.toml"),
        "[tickets]\nref_mode = \"trunk\"\n\n[evidence]\nnextest_profile = \"default\"\n",
    )
    .expect("frob.toml");
    git(p, &["add", "-A"]);
    git(p, &["commit", "-q", "-m", "base"]);
    dir
}

// frob:ticket 01M40K5J3B39TX30FC3PFY7RCD
#[test]
fn a_filter_matching_no_test_refuses_and_records_nothing() {
    // frob:tests crates/frob-evidence/src/provider.rs::capture
    let dir = cargo_repo();
    let ledger = ledger(dir.path());
    let (_, handle) = ticket(&ledger, TicketType::Task);
    drop(ledger);
    let cli = cli();
    let run = |args: &[&str]| gob_cli::run_for_test(&cli, args, dir.path());
    let (code, out, err) = run(&[
        "--json",
        "ticket",
        "evidence",
        "add",
        &handle,
        "--provider",
        "nextest",
        "--ref",
        "-E 'test(=no_such_test)'",
    ]);
    assert_eq!(code, 2, "{out}{err}");
    let e = &json(&out)["error"];
    assert_eq!(e["code"], "E-EVIDENCE-NO-TESTS");
    let msg = e["message"].as_str().expect("message");
    assert!(
        msg.contains("matched no tests") && msg.contains("no_such_test"),
        "{msg}"
    );
    assert!(
        e["remedy"]
            .as_str()
            .expect("remedy")
            .contains("cargo nextest list")
    );
    let (code, out, _) = run(&["--json", "ticket", "evidence", "list", &handle]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(json(&out)["data"]["count"], 0);
    // The same package with a matching filter still records a measured pass.
    let (code, out, err) = run(&[
        "--json",
        "ticket",
        "evidence",
        "add",
        &handle,
        "--provider",
        "nextest",
        "--ref",
        "-E 'test(=present)'",
        "--accepts",
        "1",
    ]);
    assert_eq!(code, 0, "{out}{err}");
}

/// Run `evidence add --provider nextest --ref <reference>` against a fresh cargo repo; returns (code, stdout, stderr, list count).
fn add_nextest(reference: &str) -> (i32, String, String, u64) {
    add_nextest_in(reference).1
}

// frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
/// The test names an evidence record's `tests_digest` artifact lists, read from the repo at `dir`.
fn artifact_names(dir: &Path, rec: &serde_json::Value) -> Vec<String> {
    let digest = rec["tests_digest"].as_str().expect("tests_digest");
    std::fs::read_to_string(dir.join(".git/frob/artifacts").join(digest))
        .expect("tests artifact")
        .lines()
        .map(str::to_owned)
        .collect()
}

fn add_nextest_in(reference: &str) -> (tempfile::TempDir, (i32, String, String, u64)) {
    let dir = cargo_repo();
    let ledger = ledger(dir.path());
    let (_, handle) = ticket(&ledger, TicketType::Task);
    drop(ledger);
    let cli = cli();
    let run = |args: &[&str]| gob_cli::run_for_test(&cli, args, dir.path());
    let (code, out, err) = run(&[
        "--json",
        "ticket",
        "evidence",
        "add",
        &handle,
        "--provider",
        "nextest",
        "--ref",
        reference,
        "--accepts",
        "1",
    ]);
    let (_, listed, _) = run(&["--json", "ticket", "evidence", "list", &handle]);
    let count = json(&listed)["data"]["count"].as_u64().expect("count");
    (dir, (code, out, err, count))
}

// frob:ticket 01M40P6CWYKN4V9HEBRXR3342F
#[test]
fn a_union_filter_expression_runs_both_tests_and_records_a_measured_pass() {
    // frob:tests crates/frob-evidence/src/provider.rs::split_args
    let (dir, (code, out, err, count)) = add_nextest_in("-p probe -E 'test(=alpha) | test(=beta)'");
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(count, 1);
    let v = json(&out);
    let rec = &v["data"]["record"];
    assert_eq!(rec["test_count"], 2, "{out}");
    let listed = artifact_names(dir.path(), rec);
    let names: Vec<&str> = listed.iter().map(String::as_str).collect();
    assert_eq!(names.len(), 2, "{out}");
    assert!(names.iter().any(|n| n.ends_with("alpha")), "{out}");
    assert!(names.iter().any(|n| n.ends_with("beta")), "{out}");
    assert_eq!(rec["status"], "measured", "{out}");
    assert_eq!(rec["passed"], true, "{out}");
}

// frob:ticket 01M40P6CWYKN4V9HEBRXR3342F
#[test]
fn a_quoted_argument_with_spaces_survives_tokenization() {
    // frob:tests crates/frob-evidence/src/provider.rs::split_args
    // The expression has spaces and a `|`; if it were split, nextest would reject it as a usage error.
    let (code, out, err, _) = add_nextest(r#"-E "test(=alpha)   |   test(=gamma)""#);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(json(&out)["data"]["record"]["test_count"], 2, "{out}");
}

// frob:ticket 01M40P6CWYKN4V9HEBRXR3342F
#[test]
fn a_union_matching_nothing_still_refuses() {
    // frob:tests crates/frob-evidence/src/provider.rs::capture
    let (code, out, err, count) = add_nextest("-E 'test(=nope_a) | test(=nope_b)'");
    assert_eq!(code, 2, "{out}{err}");
    assert_eq!(json(&out)["error"]["code"], "E-EVIDENCE-NO-TESTS");
    assert_eq!(count, 0);
}

// frob:ticket 01M40P6CWYKN4V9HEBRXR3342F
#[test]
fn an_unterminated_quote_is_a_usage_error_and_records_nothing() {
    // frob:tests crates/frob-evidence/src/provider.rs::split_args
    let (code, out, err, count) = add_nextest("-E 'test(=alpha) | test(=beta)");
    assert_eq!(code, 2, "{out}{err}");
    let e = &json(&out)["error"];
    assert!(
        e["message"]
            .as_str()
            .expect("message")
            .contains("unterminated quote"),
        "{out}"
    );
    assert_eq!(count, 0);
}

/// The bytes of the file at `path`.
fn read_bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).expect("read")
}

/// Every file under `dir`, recursively, as (path, bytes).
fn files_under(dir: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(files_under(&path));
        } else {
            out.push((path.clone(), read_bytes(&path)));
        }
    }
    out
}

/// Assert that every byte of every file under `<root>/tickets` is ASCII, and that there is something to check.
fn assert_tickets_ascii(root: &Path) {
    let files = files_under(&root.join("tickets"));
    assert!(!files.is_empty(), "no files under tickets/");
    for (path, bytes) in files {
        assert!(bytes.is_ascii(), "non-ASCII bytes in {}", Shown::of(&path));
    }
}

// frob:ticket 01M413T4GRZDC843XFPG31XEZ3
#[test]
fn non_ascii_provider_output_is_escaped_in_every_ledger_file_and_shown_escaped() {
    let dir = repo("box \u{2500}\u{2500} caf\u{e9}");
    let ledger = ledger(dir.path());
    let (_, handle) = ticket(&ledger, TicketType::Task);
    drop(ledger);
    let cli = cli();
    let run = |args: &[&str]| gob_cli::run_for_test(&cli, args, dir.path());
    let (code, out, err) = run(&[
        "--json",
        "ticket",
        "evidence",
        "add",
        &handle,
        "--provider",
        "command",
        "--ref",
        "git log --format=%B",
        "--accepts",
        "1",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert_tickets_ascii(dir.path());
    let (code, out, _) = run(&["--json", "ticket", "evidence", "fetch", &handle, "1"]);
    assert_eq!(code, 0, "{out}");
    let v = json(&out);
    assert_eq!(v["data"]["status"], "measured", "{out}");
    let content = v["data"]["content"].as_str().expect("content");
    assert!(
        content.contains("box \\u{2500}\\u{2500} caf\\u{e9}"),
        "{content}"
    );
    let (code, out, _) = run(&["--json", "ticket", "evidence", "list", &handle]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        json(&out)["data"]["records"][0]["effective_status"],
        "measured"
    );
}

// frob:ticket 01M413T4GRZDC843XFPG31XEZ3
#[test]
fn nextest_evidence_runs_the_provider_plain_and_writes_ascii() {
    // frob:tests crates/frob-evidence/src/provider.rs::plain_env
    let env = provider::plain_env();
    for (k, v) in [
        ("NEXTEST_HIDE_PROGRESS_BAR", "1"),
        ("NO_COLOR", "1"),
        ("LC_ALL", "C"),
    ] {
        assert!(env.iter().any(|(ek, ev)| ek == k && ev == v), "{k}");
    }
    let dir = cargo_repo();
    let ledger = ledger(dir.path());
    let (_, handle) = ticket(&ledger, TicketType::Task);
    drop(ledger);
    let cli = cli();
    let (code, out, err) = gob_cli::run_for_test(
        &cli,
        &[
            "--json",
            "ticket",
            "evidence",
            "add",
            &handle,
            "--provider",
            "nextest",
            "--ref",
            "-p probe -E 'test(=alpha)'",
            "--accepts",
            "1",
        ],
        dir.path(),
    );
    assert_eq!(code, 0, "{out}{err}");
    assert_tickets_ascii(dir.path());
    let v = json(&out);
    let inline = v["data"]["record"]["inline"].as_str().unwrap_or_default();
    assert!(inline.is_ascii() && !inline.contains('\u{1b}'), "{inline}");
}

/// Captured text naming the worktree, repository and home directory is stored with placeholders and a digest over what is stored.
#[test]
// frob:accept PATH001 because="the evidence privacy scrub is tested with literal roots and asserts none survive"
fn captured_paths_become_placeholders_in_the_event_data() {
    let dir = repo("base");
    let st = store(dir.path(), 4096);
    let scrub = PathScrub::with_home(
        Path::new("/home/ann/projects/app"),
        Path::new("/home/ann/projects/app-wt/T1"),
        Some(Path::new("/home/ann")),
    );
    let cap = provider::Capture {
        exit_code: Some(0),
        passed: true,
        measured: true,
        tests: vec![],
        failed_tests: vec![],
        non_passing: frob_evidence::NonPassing::default(),
        transcript:
            "ok /home/ann/projects/app-wt/T1/crates/x /home/ann/projects/app/src /home/ann/.cargo"
                .to_owned(),
    };
    let rec = build_record(
        &st,
        &scrub,
        Provider::Command,
        "ls /home/ann/projects/app",
        &cap,
        &[],
        frob_ledger::model::Stamp::from_unix(1_800_000_000),
    )
    .expect("record");
    let data = events::to_data(&rec).expect("data");
    let text = toml::to_string(&data.record).expect("toml");
    assert!(!text.contains("/home/ann"), "no absolute path: {text}");
    assert!(text.contains("<worktree>/crates/x"), "{text}");
    assert!(text.contains("<repo>/src"), "{text}");
    assert!(text.contains("~/.cargo"), "{text}");
    let inline = rec.inline.clone().expect("inline");
    assert_eq!(
        rec.digest,
        frob_evidence::record::digest_hex(inline.as_bytes())
    );
    assert_eq!(rec.size, inline.len() as u64);
}

/// A repository with one passing and one failing pytest test (the failure message carries a non-ASCII letter).
// frob:ticket 01M9V015F3MERBR941PWVAG3HM
fn pytest_repo(allowed_tools: Option<&str>) -> tempfile::TempDir {
    let dir = repo("base");
    let p = dir.path();
    std::fs::create_dir(p.join("tests")).expect("tests");
    std::fs::write(
        p.join("tests/test_probe.py"),
        "def test_ok():\n    assert 1 + 1 == 2\n\n\nclass TestK:\n    def test_bad(self):\n        assert 1 == 2, \"caf\\u00e9\"\n",
    )
    .expect("py");
    if let Some(tools) = allowed_tools {
        std::fs::write(
            p.join("frob.toml"),
            format!("[tickets]\nref_mode = \"trunk\"\n\n[evidence]\nallowed_tools = {tools}\n"),
        )
        .expect("frob.toml");
    }
    git(p, &["add", "-A"]);
    git(p, &["commit", "-q", "-m", "py"]);
    dir
}

/// Run `evidence add --provider pytest --ref <reference>`; returns (code, stdout, stderr, list count).
fn add_pytest(dir: &Path, reference: &str) -> (i32, String, String, u64) {
    let ledger = ledger(dir);
    let (_, handle) = ticket(&ledger, TicketType::Task);
    drop(ledger);
    let cli = cli();
    let run = |args: &[&str]| gob_cli::run_for_test(&cli, args, dir);
    let (code, out, err) = run(&[
        "--json",
        "ticket",
        "evidence",
        "add",
        &handle,
        "--provider",
        "pytest",
        "--ref",
        reference,
        "--accepts",
        "1",
    ]);
    let (_, listed, _) = run(&["--json", "ticket", "evidence", "list", &handle]);
    let count = json(&listed)["data"]["count"].as_u64().expect("count");
    (code, out, err, count)
}

// frob:ticket 01M43A5MA7GRAACT7E0M525Y1M
#[test]
fn pytest_evidence_records_per_test_results_as_a_measured_record() {
    // frob:tests crates/frob-evidence/src/provider.rs::run_pytest
    if !gob_testsupport::python_test_prerequisites("pytest_evidence_records_per_test_results") {
        return;
    }
    let dir = pytest_repo(None);
    let (code, out, err, count) = add_pytest(dir.path(), "tests/test_probe.py");
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(count, 1);
    let rec = &json(&out)["data"]["record"];
    assert_eq!(rec["provider"], "pytest", "{out}");
    assert_eq!(rec["status"], "measured", "{out}");
    assert_eq!(
        rec["passed"], false,
        "a failing test fails the record: {out}"
    );
    assert_eq!(rec["test_count"], 2, "{out}");
    let listed = std::fs::read_to_string(
        dir.path()
            .join(".git/frob/artifacts")
            .join(rec["tests_digest"].as_str().expect("tests_digest")),
    )
    .expect("tests artifact");
    assert_eq!(
        listed.lines().collect::<Vec<_>>(),
        [
            "tests/test_probe.py::test_ok",
            "tests/test_probe.py::TestK::test_bad"
        ],
        "{out}"
    );
    assert_eq!(
        names_in(rec, "failed_tests"),
        ["tests/test_probe.py::TestK::test_bad"]
    );
    let inline = rec["inline"].as_str().expect("inline transcript");
    assert!(
        inline.is_ascii(),
        "captured text goes through the escape path"
    );
    assert!(
        !inline.contains(&Shown::with_home(dir.path(), None).to_string()),
        "captured text goes through the scrub path: {inline}"
    );
}

/// The string elements of the array `rec[k]`.
fn names_in(rec: &serde_json::Value, k: &str) -> Vec<String> {
    rec[k]
        .as_array()
        .expect(k)
        .iter()
        .filter_map(|t| t.as_str().map(str::to_owned))
        .collect()
}

// frob:ticket 01M43A5MA7GRAACT7E0M525Y1M
#[test]
fn a_pytest_node_id_runs_just_that_test() {
    // frob:tests crates/frob-evidence/src/provider.rs::run_pytest
    if !gob_testsupport::python_test_prerequisites("a_pytest_node_id_runs_just_that_test") {
        return;
    }
    let dir = pytest_repo(None);
    let (code, out, err, _) = add_pytest(dir.path(), "tests/test_probe.py::test_ok");
    assert_eq!(code, 0, "{out}{err}");
    let rec = &json(&out)["data"]["record"];
    assert_eq!(rec["passed"], true, "{out}");
    assert_eq!(rec["test_count"], 1, "{out}");
    assert_eq!(
        artifact_names(dir.path(), rec),
        ["tests/test_probe.py::test_ok"]
    );
}

// frob:ticket 01M43A5MA7GRAACT7E0M525Y1M
#[test]
fn pytest_collecting_nothing_refuses_and_records_nothing() {
    // frob:tests crates/frob-evidence/src/provider.rs::capture
    if !gob_testsupport::python_test_prerequisites("pytest_collecting_nothing_refuses") {
        return;
    }
    let dir = pytest_repo(None);
    let (code, out, err, count) = add_pytest(dir.path(), "-k no_such_test_anywhere");
    assert_eq!(code, 2, "{out}{err}");
    assert_eq!(json(&out)["error"]["code"], "E-EVIDENCE-NO-TESTS");
    assert_eq!(count, 0);
}

// frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
#[test]
fn a_pytest_collection_error_is_a_runner_error_and_records_nothing() {
    // frob:tests crates/frob-evidence/src/provider.rs::run_pytest
    if !gob_testsupport::python_test_prerequisites("a_pytest_collection_error_is_a_runner_error") {
        return;
    }
    let dir = pytest_repo(None);
    std::fs::write(
        dir.path().join("tests/test_broken.py"),
        "import no_such_module_anywhere\n\ndef test_x():\n    pass\n",
    )
    .expect("broken");
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-q", "-m", "broken"]);
    let (code, out, err, count) = add_pytest(dir.path(), "tests");
    assert_eq!(code, 3, "{out}{err}");
    let e = &json(&out)["error"];
    assert_eq!(e["code"], "E-EVIDENCE-RUNNER-ERROR", "{out}");
    let message = e["message"].as_str().expect("message");
    assert!(message.contains("tests/test_broken.py"), "{message}");
    assert!(!message.contains("tests::test_broken"), "{message}");
    assert_eq!(count, 0);
}

// frob:ticket 01M43A5MA7GRAACT7E0M525Y1M
#[test]
fn pytest_outside_the_allowlist_is_refused_without_running_anything() {
    // frob:tests crates/frob-evidence/src/provider.rs::run_pytest
    let dir = pytest_repo(Some("[\"cargo\", \"git\"]"));
    let (code, out, err, count) = add_pytest(dir.path(), "tests");
    assert_eq!(code, 3, "{out}{err}");
    let e = &json(&out)["error"];
    assert_eq!(e["code"], "E-EVIDENCE-TOOL");
    assert!(e["remedy"].as_str().expect("remedy").contains("pytest"));
    assert_eq!(count, 0);
}

// frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
fn wide_capture(n: usize) -> provider::Capture {
    provider::Capture {
        exit_code: Some(0),
        passed: true,
        measured: true,
        tests: (0..n).map(|i| format!("pkg::suite::case_{i:04}")).collect(),
        failed_tests: vec![],
        non_passing: frob_evidence::NonPassing::default(),
        transcript: "ok".to_owned(),
    }
}

// frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
fn wide_record(st: &BlobStore, n: usize) -> frob_evidence::record::EvidenceRecord {
    build_record(
        st,
        &PathScrub::default(),
        Provider::Nextest,
        "-p pkg",
        &wide_capture(n),
        &[1],
        frob_ledger::model::Stamp::from_unix(1_800_000_000),
    )
    .expect("record")
}

// frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
#[test]
fn a_500_test_event_holds_count_and_digest_not_the_names() {
    let dir = repo("base");
    let st = store(dir.path(), 16_384);
    let rec = wide_record(&st, 500);
    let data = frob_evidence::events::to_data(&rec).expect("data");
    let text = toml::to_string(&data.record).expect("toml");
    assert!(text.len() < 2048, "{} bytes: {text}", text.len());
    assert!(!text.contains("case_0007"), "{text}");
    assert_eq!(rec.test_count, Some(500));
    assert!(rec.tests_digest.is_some());
    assert_eq!(rec.tests_executed(), 500);
}

// frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
#[test]
fn the_artifact_named_by_the_tests_digest_lists_every_name() {
    let dir = repo("base");
    let st = store(dir.path(), 16_384);
    let rec = wide_record(&st, 500);
    let digest = rec.tests_digest.clone().expect("digest");
    let on_disk = std::fs::read_to_string(dir.path().join(".git/frob/artifacts").join(&digest))
        .expect("artifact file");
    assert_eq!(on_disk.lines().count(), 500);
    let names = rec.test_names(&st).expect("names");
    assert_eq!(names, wide_capture(500).tests);
}

// frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
#[test]
fn an_old_event_with_an_inline_tests_list_still_folds_and_counts() {
    let dir = repo("base");
    let st = store(dir.path(), 16_384);
    let mut record = toml::Table::new();
    record.insert("provider".into(), "nextest".into());
    record.insert("ref".into(), "-p pkg".into());
    record.insert("digest".into(), "ab".into());
    record.insert("status".into(), "measured".into());
    record.insert("captured_at".into(), "2026-01-01T00:00:00Z".into());
    record.insert("size".into(), toml::Value::Integer(2));
    record.insert(
        "tests".into(),
        toml::Value::Array(vec!["a::one".into(), "a::two".into()]),
    );
    let data = frob_ledger::event::EvidenceData {
        accepts: vec![1],
        record,
    };
    let rec = frob_evidence::events::record_from_data("e", &data).expect("old event folds");
    assert_eq!(rec.tests_executed(), 2);
    assert_eq!(rec.test_names(&st).expect("names"), ["a::one", "a::two"]);
}

// frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
#[test]
fn a_ref_matching_over_50_tests_warns_with_the_count_and_exact_name_advice() {
    let dir = repo("base");
    let st = store(dir.path(), 16_384);
    let wide = frob_evidence::verbs::with_record_warnings(
        gob_cli::Payload::new(()),
        &wide_record(&st, 51),
    );
    let warned = wide
        .warnings
        .iter()
        .any(|w| w.contains("matched 51 tests") && w.contains("exact test name"));
    assert!(warned, "{:?}", wide.warnings);
    let narrow = frob_evidence::verbs::with_record_warnings(
        gob_cli::Payload::new(()),
        &wide_record(&st, 50),
    );
    assert!(narrow.warnings.is_empty(), "{:?}", narrow.warnings);
}

// frob:ticket 01M40M7QE5VN76P1HTDY06BXB6
#[test]
fn an_inherited_nextest_profile_the_project_lacks_does_not_select_the_profile() {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path();
    std::fs::write(
        p.join("Cargo.toml"),
        "[package]\nname = \"profile_pin_probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .expect("manifest");
    std::fs::create_dir_all(p.join("src")).expect("src");
    std::fs::write(p.join("src/lib.rs"), "#[test]\nfn present() {}\n").expect("lib");
    let runner = Runner::new(Limits { jobs: 1 });
    let filter = vec!["-E".to_owned(), "test(=present)".to_owned()];
    let hostile = [("NEXTEST_PROFILE".to_owned(), "ci".to_owned())];
    let cap =
        provider::run_nextest_with_env(&runner, p, &filter, "", &hostile, Duration::from_secs(600))
            .expect("capture");
    assert!(cap.measured && cap.passed, "{}", cap.transcript);
    assert_eq!(cap.tests.len(), 1, "{:?}", cap.tests);
}

// frob:ticket 01M5B4R6YPM1D0A41AX7MRCHXP
#[test]
fn a_passing_record_that_executed_zero_tests_never_satisfies_close() {
    // frob:tests crates/frob-evidence/src/record.rs::satisfies_close
    let dir = repo("base");
    let st = store(dir.path(), 1024);
    let cap = provider::Capture {
        exit_code: Some(0),
        passed: true,
        measured: true,
        tests: vec![],
        failed_tests: vec![],
        non_passing: frob_evidence::NonPassing::default(),
        transcript: "ok".to_owned(),
    };
    let mut rec = build_record(
        &st,
        &PathScrub::default(),
        Provider::Command,
        "git status",
        &cap,
        &[],
        frob_ledger::model::Stamp::from_unix(1_800_000_000),
    )
    .expect("record");
    assert!(
        rec.satisfies_close(&st),
        "exit-code-only evidence still counts"
    );
    rec.test_count = Some(0);
    assert!(!rec.satisfies_close(&st));
    rec.test_count = Some(2);
    assert!(rec.satisfies_close(&st));
}

// frob:tests capture
// frob:tests head_of
#[test]
fn capture_records_the_measured_head_commit() {
    let dir = repo("base");
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let rec =
        provider::capture(&ws, Provider::Command, "git log -1 --format=%B", &[]).expect("capture");
    let head = Repo::discover(dir.path())
        .expect("repo")
        .head()
        .expect("head")
        .oid;
    assert_eq!(rec.head, head.map(|o| o.to_string()));
    assert_eq!(rec.head.as_deref().map(str::len), Some(40));
}

// frob:ticket 01M92R0JZMJ13ZCDCEKYPT9S4K
// frob:tests stale_head_warnings
#[test]
fn a_non_ascii_head_is_shortened_on_a_character_boundary_not_panicked_on() {
    let dir = repo("base");
    let p = dir.path();
    let first = frob_evidence::guard::head_of(&Repo::discover(p).expect("repo")).expect("head");
    git(p, &["commit", "-q", "--allow-empty", "-m", "second"]);
    let tip = frob_evidence::guard::head_of(&Repo::discover(p).expect("repo")).expect("tip");
    let name = "\u{e9}a".repeat(6);
    git(p, &["branch", &name, &first]);
    git(p, &["checkout", "-q", &name]);
    git(p, &["commit", "-q", "--allow-empty", "-m", "side"]);
    git(p, &["checkout", "-q", "-"]);
    let mut rec = hash_file(
        p,
        "data.txt",
        &[],
        frob_ledger::model::Stamp::from_unix(1_800_000_000),
    )
    .expect("hash");
    rec.head = Some(name.clone());
    let repo_h = Repo::discover(p).expect("repo");
    let warns = frob_evidence::guard::stale_head_warnings(&repo_h, &[rec], &tip);
    assert_eq!(warns.len(), 1, "{warns:?}");
    let cut: String = name.chars().take(12).collect();
    assert!(warns[0].contains(&cut), "{warns:?}");
}

// frob:tests stale_head_warnings
#[test]
fn stale_head_warns_only_for_a_head_that_is_not_an_ancestor_of_the_tip() {
    let dir = repo("base");
    let p = dir.path();
    let repo_h = Repo::discover(p).expect("repo");
    let first = frob_evidence::guard::head_of(&repo_h).expect("head");
    git(p, &["commit", "-q", "--allow-empty", "-m", "second"]);
    let tip = frob_evidence::guard::head_of(&Repo::discover(p).expect("repo")).expect("tip");
    // A commit on a side branch, then back: not an ancestor of the tip.
    git(p, &["checkout", "-q", "-b", "side", &first]);
    git(p, &["commit", "-q", "--allow-empty", "-m", "side"]);
    let side = frob_evidence::guard::head_of(&Repo::discover(p).expect("repo")).expect("side");
    let mk = |head: Option<&str>| {
        let mut r = hash_file(
            p,
            "data.txt",
            &[],
            frob_ledger::model::Stamp::from_unix(1_800_000_000),
        )
        .expect("hash");
        r.head = head.map(str::to_owned);
        r
    };
    let repo_h = Repo::discover(p).expect("repo");
    let recs = [mk(Some(&first)), mk(Some(&tip)), mk(Some(&side)), mk(None)];
    let warns = frob_evidence::guard::stale_head_warnings(&repo_h, &recs, &tip);
    assert_eq!(warns.len(), 1, "{warns:?}");
    assert!(warns[0].contains(&side[..12]), "{warns:?}");
}

// frob:ticket 01M9P4MSRGAG2JJV3XFM25NQAN
// frob:tests crates/frob-evidence/src/guard.rs::stale_head_warnings
#[test]
fn evidence_re_added_after_a_rebase_supersedes_the_stale_record() {
    let dir = repo("base");
    let p = dir.path();
    let repo_h = Repo::discover(p).expect("repo");
    let first = frob_evidence::guard::head_of(&repo_h).expect("head");
    git(p, &["commit", "-q", "--allow-empty", "-m", "second"]);
    let tip = frob_evidence::guard::head_of(&Repo::discover(p).expect("repo")).expect("tip");
    git(p, &["checkout", "-q", "-b", "side", &first]);
    git(p, &["commit", "-q", "--allow-empty", "-m", "side"]);
    let side = frob_evidence::guard::head_of(&Repo::discover(p).expect("repo")).expect("side");
    let mk = |head: &str, reference: &str| {
        let mut r = hash_file(
            p,
            "data.txt",
            &[],
            frob_ledger::model::Stamp::from_unix(1_800_000_000),
        )
        .expect("hash");
        r.head = Some(head.to_owned());
        r.reference = reference.to_owned();
        r
    };
    let repo_h = Repo::discover(p).expect("repo");
    // Old measurement on the pre-rebase commit, then the same reference re-measured on the tip.
    let redone = [mk(&side, "data.txt"), mk(&tip, "data.txt")];
    assert!(frob_evidence::guard::stale_head_warnings(&repo_h, &redone, &tip).is_empty());
    // A different reference is not a re-measurement of the stale one.
    let other = [mk(&side, "data.txt"), mk(&tip, "other.txt")];
    assert_eq!(
        frob_evidence::guard::stale_head_warnings(&repo_h, &other, &tip).len(),
        1
    );
}

// frob:ticket 01M7Y5ZP89J1XC63S4448HACSB
// frob:tests crates/frob-evidence/src/provider.rs::run_command
#[test]
fn a_command_with_a_code_executing_flag_is_refused_before_it_runs() {
    let dir = repo("base");
    let runner = gob_exec::Runner::new(gob_exec::Limits::default());
    let argv: Vec<String> = ["git", "-c", "core.sshCommand=calc", "status"]
        .map(str::to_owned)
        .into();
    let err = provider::run_command(
        &runner,
        &["git".to_owned()],
        dir.path(),
        &argv,
        std::time::Duration::from_secs(60),
    )
    .expect_err("refused");
    assert!(
        matches!(&err, frob_evidence::EvidenceError::FlagDenied { flag, .. } if flag == "-c"),
        "{err}"
    );
}

// frob:ticket 01M8M95E32C3X6FMTG5G2MX04T
// frob:tests crates/frob-evidence/src/store.rs::check_dir_path
#[test]
fn a_store_dir_that_leaves_the_repository_is_refused_and_writes_nothing() {
    let dir = repo("base");
    let outside = dir.path().join("outside");
    for hostile in [
        "dir:../outside",
        "dir:a/../../outside",
        "../outside",
        "dir:C:/outside",
    ] {
        let cfg = EvidenceTable {
            store: hostile.to_owned(),
            inline_max_bytes: 1,
            ..EvidenceTable::default()
        };
        let repo = Repo::discover(dir.path()).expect("repo");
        assert!(BlobStore::open(&cfg, &repo).is_err(), "{hostile}");
    }
    assert!(!outside.exists(), "nothing was written outside the repo");
    let st = store(dir.path(), 1);
    assert!(matches!(
        st.fetch("dir:../../hostile"),
        Fetched::Unmeasured { .. }
    ));
}

// frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
fn capture_with_verdict(passed: bool) -> provider::Capture {
    provider::Capture {
        exit_code: Some(i32::from(!passed)),
        passed,
        measured: true,
        tests: vec!["pkg::t".to_owned()],
        failed_tests: vec![],
        non_passing: frob_evidence::NonPassing::default(),
        transcript: "ok".to_owned(),
    }
}

// frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
// frob:tests crates/frob-evidence/src/guard.rs::count_deciding
#[test]
fn a_later_failing_record_overrides_an_earlier_pass_in_the_close_guard() {
    let dir = repo("base");
    let st = store(dir.path(), 16_384);
    let make = |passed: bool, secs: i64, accepts: &[usize]| {
        build_record(
            &st,
            &PathScrub::default(),
            Provider::Nextest,
            "-p pkg",
            &capture_with_verdict(passed),
            accepts,
            frob_ledger::model::Stamp::from_unix(secs),
        )
        .expect("record")
    };
    let pass_then_fail = [
        make(true, 1_800_000_000, &[1]),
        make(false, 1_800_000_100, &[1]),
    ];
    assert_eq!(
        EvidenceGuard::from_records(&pass_then_fail, &st).measured(),
        0
    );
    let fail_then_pass = [
        make(false, 1_800_000_000, &[1]),
        make(true, 1_800_000_100, &[1]),
    ];
    assert_eq!(
        EvidenceGuard::from_records(&fail_then_pass, &st).measured(),
        1
    );
    // A failing record for criterion 2 does not undo a pass for criterion 1.
    let split = [
        make(true, 1_800_000_000, &[1]),
        make(false, 1_800_000_100, &[2]),
    ];
    assert_eq!(EvidenceGuard::from_records(&split, &st).measured(), 1);
    // Repeated --accepts count once.
    let dup = [make(true, 1_800_000_000, &[1, 1, 1])];
    assert_eq!(dup[0].accepts, vec![1]);
    assert_eq!(EvidenceGuard::from_records(&dup, &st).measured(), 1);
}

// frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
// frob:tests crates/frob-evidence/src/provider.rs::run_command
#[test]
fn a_missing_command_program_is_a_typed_error_not_internal() {
    let dir = repo("base");
    let runner = gob_exec::Runner::new(gob_exec::Limits::default());
    let tool = "frob-no-such-program-xyz";
    let err = provider::run_command(
        &runner,
        &[tool.to_owned()],
        dir.path(),
        &[tool.to_owned()],
        std::time::Duration::from_secs(60),
    )
    .expect_err("missing");
    assert!(
        matches!(&err, frob_evidence::EvidenceError::ToolMissing { tool: t } if t == tool),
        "{err}"
    );
    assert!(
        err.to_string().starts_with("E-EVIDENCE-TOOL-MISSING"),
        "{err}"
    );
}

// frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
// frob:tests crates/frob-evidence/src/provider.rs::run_command
#[test]
fn a_git_short_flag_that_runs_code_and_a_write_subcommand_are_refused_before_they_run() {
    let dir = repo("base");
    let runner = gob_exec::Runner::new(gob_exec::Limits::default());
    for line in [
        "grep -Ocalc hello",
        "diff --output=pwned.txt",
        "bisect run calc",
    ] {
        let mut argv = vec!["git".to_owned()];
        argv.extend(line.split(' ').map(str::to_owned));
        let err = provider::run_command(
            &runner,
            &["git".to_owned()],
            dir.path(),
            &argv,
            std::time::Duration::from_secs(60),
        )
        .expect_err(line);
        assert!(
            matches!(err, frob_evidence::EvidenceError::FlagDenied { .. }),
            "{line}: {err}"
        );
    }
    assert!(!dir.path().join("pwned.txt").exists());
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
// frob:tests crates/frob-evidence/src/guard.rs::command_evidence
// frob:tests crates/frob-evidence/src/guard.rs::test_command
#[test]
fn the_command_evidence_line_offers_every_criterion_only_when_asked() {
    use frob_evidence::guard::{command_evidence, test_command};
    assert_eq!(
        command_evidence("~A", true).render(),
        "frob ticket evidence add ~A --provider command --ref <test-command> --accepts-all"
    );
    assert_eq!(
        command_evidence("~A", false).render(),
        "frob ticket evidence add ~A --provider command --ref <test-command>"
    );
    assert_eq!(test_command().render(), "frob test run --base <ref>");
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
// frob:tests crates/frob-evidence/src/guard.rs::missing_next_command
#[test]
fn a_ticket_never_started_is_sent_to_work_and_a_started_one_to_test() {
    use frob_evidence::guard::missing_next_command;
    use frob_ledger::model::Category;
    assert_eq!(
        missing_next_command("~A", Category::Todo).render(),
        "frob work ~A"
    );
    assert_eq!(
        missing_next_command("~A", Category::InProgress).render(),
        "frob test run --base <ref>"
    );
}

// frob:ticket 01MB6XR1CY45F3J3QVPH31F3HD
#[test]
fn a_close_without_a_lease_is_counted_but_its_evidence_is_not_read() {
    // frob:tests crates/frob-evidence/src/shares.rs::read_close
    let dir = repo("base");
    let ledger = ledger(dir.path());
    let st = store(dir.path(), 16_384);
    let close_with_test = |lease: bool| {
        let (id, handle) = ticket(&ledger, TicketType::Task);
        if lease {
            ledger
                .transition(id, frob_ledger::model::Category::InProgress, None, None)
                .expect("start");
        }
        let mut rec = hash_file(
            dir.path(),
            "data.txt",
            &[1],
            frob_ledger::model::Stamp::from_unix(1_800_000_000),
        )
        .expect("hash");
        rec.tests = vec!["a_test".to_owned()];
        events::append(&ledger, id, &rec).expect("append");
        let guard = EvidenceGuard::for_ticket(&ledger, &st, id).expect("guard");
        ledger
            .close(id, Some(Outcome::Done), None, &[&guard])
            .expect("closes");
        handle
    };
    let leased = close_with_test(true);
    let unleased = close_with_test(false);
    let closes = frob_evidence::shares::recent_closes(&ledger, 10).expect("closes");
    let by = |h: &str| closes.iter().find(|c| c.handle == h).expect("close");
    assert!(by(&leased).leased);
    assert_eq!(by(&leased).tests, vec!["a_test".to_owned()]);
    assert!(!by(&unleased).leased);
    assert!(
        by(&unleased).tests.is_empty(),
        "evidence of an unleased close is skipped"
    );
    let report = frob_evidence::shares::summarize(&closes, 10);
    assert_eq!((report.leased, report.backfilled), (1, 1));
}

// frob:ticket 01MB72PN09T5CBW3687M48MYX4
// frob:tests crates/frob-evidence/src/guard.rs::EvidenceGuard.admit_deferred
#[test]
fn admitting_deferred_records_lets_a_code_ticket_close_that_had_no_evidence() {
    let dir = repo("base");
    let ledger = ledger(dir.path());
    let st = store(dir.path(), 16_384);
    let (id, _) = ticket(&ledger, TicketType::Task);
    let guard = EvidenceGuard::for_ticket(&ledger, &st, id).expect("guard");
    assert_eq!(guard.measured(), 0);
    ledger
        .close(id, Some(Outcome::Done), None, &[&guard])
        .expect_err("refused without evidence");

    let guard = guard.admit_deferred(2);
    assert_eq!(
        guard.measured(),
        2,
        "each deferred record counts as promised"
    );
    ledger
        .close(id, Some(Outcome::Done), None, &[&guard])
        .expect("a promised run satisfies the guard");
}
