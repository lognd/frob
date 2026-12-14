//! Attestation evidence against temporary repositories: who may attest, from where, resting on what.

use std::path::Path;
use std::time::Duration;

use frob_evidence::attestation::{Presence, Request, attest};
use frob_evidence::events;
use frob_evidence::{EvidenceError, Workspace};
use frob_ledger::model::TicketType;
use frob_ledger::ops::NewTicket;
use gob_exec::{Limits, Outcome as ExecOutcome, Program, Runner, Spec};

fn git(dir: &Path, args: &[&str]) -> String {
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
    out.stdout.trim().to_owned()
}

/// A repository on `main` with one commit and `attesters` written to its frob.toml.
// frob:ticket 01M9V015F3MERBR941PWVAG3HM
fn repo(attesters: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path();
    git(p, &["init", "-q"]);
    git(p, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(p, &["config", "user.name", "Owner"]);
    git(p, &["config", "user.email", "owner@example.com"]);
    git(p, &["config", "core.autocrlf", "false"]);
    std::fs::write(
        p.join("frob.toml"),
        format!("[tickets]\nref_mode = \"trunk\"\n\n[evidence]\nattesters = {attesters}\n"),
    )
    .expect("write");
    git(p, &["add", "-A"]);
    git(p, &["commit", "-q", "-m", "base"]);
    dir
}

fn request(statement: &str, facts: &[&str]) -> Request {
    Request {
        statement: statement.to_owned(),
        facts: facts.iter().map(|f| (*f).to_owned()).collect(),
        accepts: vec![1],
    }
}

fn refused(ws: &Workspace, presence: &Presence, req: &Request) -> EvidenceError {
    attest(ws, presence, req).expect_err("must refuse")
}

#[test]
fn an_attester_at_a_terminal_binds_a_ticket_criterion() {
    // frob:ticket 01M40AKKXBN7K30090V7KQSA8Z
    // frob:tests crates/frob-evidence/src/attestation.rs::attest
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let mut t = NewTicket::new("Manage two repos", TicketType::Task);
    t.acceptance = vec!["two outside repositories managed for two cycles".into()];
    let a = ws.ledger.new_ticket(t).expect("ticket");
    let id = a.ticket.front.id;
    let commit = git(dir.path(), &["rev-parse", "HEAD"]);
    let rec = attest(
        &ws,
        &Presence::interactive(),
        &request(
            "I managed both repositories for two cycles with no data loss",
            &["https://example.com/report", &commit[..10], &a.handle],
        ),
    )
    .expect("attests");
    assert_eq!(rec.passed, Some(true));
    events::append(&ws.ledger, id, &rec).expect("append");
    let view = ws.ledger.show(id).expect("show");
    assert!(
        view.ticket.front.acceptance[0].bound,
        "the attestation binds"
    );
    let label = rec.attestation_label().expect("label");
    assert!(
        label.starts_with("[attested by owner@example.com: \""),
        "{label}"
    );
    let stored = events::list(&ws.ledger, id).expect("list");
    assert_eq!(
        stored[0]
            .record
            .attestation
            .as_ref()
            .expect("a")
            .facts
            .len(),
        3
    );
}

#[test]
fn an_agent_marker_or_a_pipe_refuses_and_names_a_human_remedy() {
    // frob:ticket 01M40AKKXBN7K30090V7KQSA8Z
    // frob:tests crates/frob-evidence/src/attestation.rs::attest
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let agent = Presence::from_parts(true, true, |n| (n == "CLAUDECODE").then(|| "1".to_owned()));
    let err = refused(&ws, &agent, &request("fine", &[]));
    assert!(matches!(err, EvidenceError::NotHuman { .. }), "{err}");
    assert!(err.to_string().contains("CLAUDECODE"));
    let piped = Presence::from_parts(false, false, |_| None);
    let err = refused(&ws, &piped, &request("fine", &[]));
    assert!(err.to_string().contains("stdin is not a terminal"), "{err}");
    let gob_cli::CliError::Refusal(r) = err.into_cli() else {
        panic!("a refusal")
    };
    assert!(r.requires_human);
    assert_eq!(r.code, "E-ATTEST-NOT-HUMAN");
    assert!(
        !r.remedy.expect("remedy").contains("frob "),
        "never a command line"
    );
}

#[test]
fn a_non_attester_and_an_empty_list_refuse() {
    // frob:ticket 01M40AKKXBN7K30090V7KQSA8Z
    // frob:tests crates/frob-evidence/src/attestation.rs::attest
    let other = repo(r#"["someone-else@example.com"]"#);
    let ws = Workspace::open(other.path(), std::sync::Arc::new(gob_time::SystemClock))
        .expect("workspace");
    let err = refused(&ws, &Presence::interactive(), &request("fine", &[]));
    assert!(matches!(err, EvidenceError::NotAttester { .. }), "{err}");
    assert!(err.to_string().contains("owner@example.com"));
}

#[test]
fn a_non_attester_and_an_empty_list_refuse_part_2() {
    let empty = repo("[]");
    let ws = Workspace::open(empty.path(), std::sync::Arc::new(gob_time::SystemClock))
        .expect("workspace");
    let err = refused(&ws, &Presence::interactive(), &request("fine", &[]));
    assert!(err.to_string().contains("nobody may attest"), "{err}");
}

#[test]
fn an_empty_statement_refuses() {
    // frob:ticket 01M40AKKXBN7K30090V7KQSA8Z
    // frob:tests crates/frob-evidence/src/attestation.rs::attest
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    for s in ["", "   \n"] {
        let err = refused(&ws, &Presence::interactive(), &request(s, &[]));
        assert!(matches!(err, EvidenceError::EmptyStatement), "{err}");
    }
}

#[test]
fn facts_must_have_a_shape_and_commits_and_tickets_must_exist() {
    // frob:ticket 01M40AKKXBN7K30090V7KQSA8Z
    // frob:tests crates/frob-evidence/src/attestation.rs::validate_facts
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let at = |fact: &str| refused(&ws, &Presence::interactive(), &request("fine", &[fact]));
    assert!(matches!(
        at("deadbeefdeadbeef"),
        EvidenceError::MissingFact { kind: "commit", .. }
    ));
    assert!(matches!(
        at("~ZZZZZZZ"),
        EvidenceError::MissingFact { kind: "ticket", .. }
    ));
    assert!(matches!(
        at("01M40AKKXBN7K30090V7KQSA8Z"),
        EvidenceError::MissingFact { kind: "ticket", .. }
    ));
    assert!(matches!(at("just words"), EvidenceError::BadFact { .. }));
    assert!(matches!(
        at("ftp://example.com/x"),
        EvidenceError::BadFact { .. }
    ));
}

#[test]
fn a_tampered_statement_degrades_to_unmeasured() {
    // frob:ticket 01M40AKKXBN7K30090V7KQSA8Z
    // frob:tests crates/frob-evidence/src/record.rs::EvidenceRecord.effective_status
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let mut rec = attest(
        &ws,
        &Presence::interactive(),
        &request("true statement", &[]),
    )
    .expect("ok");
    assert_eq!(
        rec.effective_status(&ws.store),
        frob_evidence::Status::Measured
    );
    rec.attestation.as_mut().expect("a").statement = "forged".to_owned();
    assert_eq!(
        rec.effective_status(&ws.store),
        frob_evidence::Status::Unmeasured
    );
}

#[test]
fn a_non_ascii_statement_or_fact_is_refused_naming_the_character() {
    // frob:ticket 01M415HTAQ7YSKXW09DG39YHBW
    // frob:tests crates/frob-evidence/src/attestation.rs::attest
    // frob:tests crates/frob-evidence/src/attestation.rs::validate_facts
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let human = Presence::interactive();
    let err = refused(&ws, &human, &request("caf\u{e9} works", &[]));
    let EvidenceError::NonAscii {
        what,
        position,
        escape,
    } = &err
    else {
        panic!("NonAscii, got {err}")
    };
    assert_eq!(
        (*what, *position, escape.as_str()),
        ("statement", 4, "\\u{00E9}")
    );
    assert!(err.to_string().is_ascii(), "{err}");
    let err = refused(
        &ws,
        &human,
        &request("fine", &["https://example.com/\u{2500}"]),
    );
    assert!(
        matches!(&err, EvidenceError::NonAscii { what: "fact", position: 21, escape } if escape == "\\u{2500}"),
        "{err}"
    );
}

#[test]
fn an_ascii_statement_still_attests() {
    // frob:ticket 01M415HTAQ7YSKXW09DG39YHBW
    // frob:tests crates/frob-evidence/src/attestation.rs::attest
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let rec = attest(
        &ws,
        &Presence::interactive(),
        &request("plain ascii\twith a tab", &["https://example.com/x"]),
    )
    .expect("attests");
    assert!(rec.attestation.is_some());
}

#[test]
fn a_design_clause_anchor_is_an_accepted_fact_and_is_read_back() {
    // frob:ticket 01M6BYM5XMG4WD49JAQXZR3S4S
    // frob:tests crates/frob-evidence/src/attestation.rs::anchor_facts
    // frob:tests crates/frob-evidence/src/attestation.rs::validate_facts
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let row = "impl/w.checkout.system.shows/verified_by[0]";
    let rec = attest(
        &ws,
        &Presence::interactive(),
        &request("walked it by hand", &[row, "https://example.com/x"]),
    )
    .expect("an anchor fact attests");
    let a = rec.attestation.expect("attestation");
    assert_eq!(frob_evidence::attestation::anchor_facts(&a), vec![row]);
    let bad = refused(
        &ws,
        &Presence::interactive(),
        &request("x", &["impl/w.x/verified_by[z]"]),
    );
    assert!(matches!(bad, EvidenceError::BadFact { .. }), "{bad}");
}

#[test]
fn an_agent_actors_refusal_names_the_agent_usable_providers() {
    // frob:ticket 01M5MMEYZXZW5MNXSTMZ9F7SRN
    // frob:tests crates/frob-evidence/src/attestation.rs::attest
    // frob:tests crates/frob-evidence/src/record.rs::Provider.agent_usable
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let agent = Presence::from_parts(true, true, |n| (n == "CLAUDECODE").then(|| "1".to_owned()));
    let text = refused(&ws, &agent, &request("fine", &[])).to_string();
    for provider in ["nextest", "pytest", "vitest", "jest", "command", "file"] {
        assert!(text.contains(provider), "{provider} missing from: {text}");
    }
    let (_, offered) = text.split_once("measuring providers: ").expect("list");
    assert!(
        !offered.contains("attestation"),
        "an agent is not offered attestation: {offered}"
    );
}

#[test]
fn an_attestation_naming_a_ticket_runs_the_design_stamp_without_failing() {
    // frob:ticket 01M6C5CMTKAAN38SR012V265H6
    // frob:tests crates/frob-evidence/src/attestation.rs::attest
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let a = ws
        .ledger
        .new_ticket(NewTicket::new("Stamped", TicketType::Task))
        .expect("ticket");
    let rec = attest(
        &ws,
        &Presence::interactive(),
        &request("checked the design", &[&a.handle]),
    )
    .expect("attests");
    assert!(rec.design.is_empty(), "no model names the ticket");
}

/// An intact attestation record and the workspace that owns its store.
fn intact_record() -> (tempfile::TempDir, Workspace, frob_evidence::EvidenceRecord) {
    let dir = repo(r#"["owner@example.com"]"#);
    let ws =
        Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    let rec = attest(
        &ws,
        &Presence::interactive(),
        &request("true statement", &[]),
    )
    .expect("ok");
    (dir, ws, rec)
}

#[test]
fn an_attestation_provider_record_without_its_block_is_unmeasured() {
    // frob:ticket 01M93FY1DEJ5W5T1JTWPH1XYMJ
    // frob:tests crates/frob-evidence/src/record.rs::EvidenceRecord.effective_status
    let (_dir, ws, mut rec) = intact_record();
    rec.attestation = None;
    assert_eq!(
        rec.effective_status(&ws.store),
        frob_evidence::Status::Unmeasured
    );
}

#[test]
fn a_forged_attestation_without_its_block_never_satisfies_close() {
    // frob:ticket 01M93FY1DEJ5W5T1JTWPH1XYMJ
    // frob:tests crates/frob-evidence/src/record.rs::EvidenceRecord.satisfies_close
    let (_dir, ws, mut rec) = intact_record();
    rec.attestation = None;
    assert!(!rec.satisfies_close(&ws.store));
}

#[test]
fn an_attestation_record_with_no_verdict_is_unmeasured() {
    // frob:ticket 01M93FY27YKX18CJX4JTBEJ657
    // frob:tests crates/frob-evidence/src/record.rs::EvidenceRecord.effective_status
    let (_dir, ws, mut rec) = intact_record();
    rec.passed = None;
    assert_eq!(
        rec.effective_status(&ws.store),
        frob_evidence::Status::Unmeasured
    );
}
