//! Small public entry points of the evidence crate that no other test reached directly: the display spellings, the waiver command, the share report and the review event.

use frob_evidence::Workspace;
use frob_evidence::events::{Review, append_review};
use frob_evidence::floor::Form;
use frob_evidence::record::EvidenceClass;
use frob_evidence::shares;
use frob_evidence::summary;
use frob_evidence::waiver::Claim;

use crate::commit_provider::fixture;

/// A workspace over the trunk fixture, with the ticket's handle and ULID.
// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
fn ws() -> (tempfile::TempDir, Workspace, String, String) {
    let (dir, handle, ulid) = fixture();
    let ws = Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("ws");
    (dir, ws, handle, ulid)
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/frob-evidence/src/floor.rs::Form.as_str
#[test]
fn each_criterion_form_has_its_refusal_spelling() {
    assert_eq!(Form::Free.as_str(), "free-form");
    assert_eq!(Form::Gwt.as_str(), "Given/When/Then");
    assert_eq!(Form::Numeric.as_str(), "numeric");
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/frob-evidence/src/record.rs::EvidenceClass.as_str
#[test]
fn each_evidence_class_has_its_json_spelling() {
    assert_eq!(EvidenceClass::Waived.as_str(), "waived");
    assert_eq!(EvidenceClass::Landed.as_str(), "landed");
    assert_eq!(EvidenceClass::Attested.as_str(), "attested");
    assert_eq!(EvidenceClass::Measured.as_str(), "measured");
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/frob-evidence/src/waiver.rs::Claim.command
#[test]
fn the_review_command_names_the_scope_and_the_kind_when_there_is_one() {
    let plain = Claim::new("evidence", None, "because");
    let cmd = plain.command("T-1");
    assert!(cmd.contains("waive T-1 --scope evidence"), "{cmd}");
    assert!(!cmd.contains("--kind"), "{cmd}");
    assert!(cmd.ends_with("--review"), "{cmd}");
    let kinded = Claim::new("regression", Some("docs"), "because");
    assert!(kinded.command("T-1").contains("--kind docs"));
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/frob-evidence/src/summary.rs::newest_age_secs
#[test]
fn no_stored_summary_has_no_age() {
    let (_dir, ws, _h, _u) = ws();
    assert_eq!(summary::newest_age_secs(&ws.store, 1_800_000_000), None);
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/frob-evidence/src/shares.rs::recent_closes
// frob:tests crates/frob-evidence/src/shares.rs::report
#[test]
fn a_ledger_with_no_closed_ticket_reports_no_closes() {
    let (_dir, ws, _h, _u) = ws();
    assert!(
        shares::recent_closes(&ws.ledger, 10)
            .expect("closes")
            .is_empty()
    );
    let report = shares::report(&ws.ledger, 10).expect("report");
    assert_eq!(report.window, 10);
    assert_eq!(report.leased, 0);
    assert_eq!(report.backfilled, 0);
    assert_eq!(report.newest_summary_age_secs, None);
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/frob-evidence/src/events.rs::append_review
#[test]
fn a_review_verdict_is_written_as_a_ledger_event() {
    let (_dir, ws, _h, ulid) = ws();
    let id = ulid.parse().expect("ticket id");
    let review = Review {
        scope: "evidence-review".to_owned(),
        kind: None,
        reason: "a reason of a good length".to_owned(),
        reviewer: "agent:tester".to_owned(),
        subject: "abc".to_owned(),
        verdict: "approved".to_owned(),
    };
    let done = append_review(&ws.ledger, id, &review).expect("append");
    assert!(!done.commit.to_string().is_empty());
}
