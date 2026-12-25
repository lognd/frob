//! EC11: the bug rule's static half, tier `added` (each check firing and silent).

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS

use frob_evidence::commit::regression::{Ask, check_added, close_failure};
use frob_evidence::provider::{Capture, build_record};
use frob_evidence::record::{EvidenceRecord, Provider, RegressionBlock, RegressionTier};
use frob_evidence::scrub::PathScrub;
use frob_evidence::{EvidenceError, NonPassing, Workspace};
use frob_ledger::TicketId;

use crate::commit_provider::{commit_file, fixture};

struct Rig {
    dir: tempfile::TempDir,
    ws: Workspace,
    id: TicketId,
    handle: String,
    ulid: String,
}

fn rig() -> Rig {
    let (dir, handle, ulid) = fixture();
    let ws = Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("ws");
    let id: TicketId = ulid.parse().expect("id");
    Rig {
        dir,
        ws,
        id,
        handle,
        ulid,
    }
}

impl Rig {
    /// A test that existed before the ticket, in a file the ticket does not touch.
    fn old_test(&self) {
        commit_file(
            self.dir.path(),
            "old.rs",
            "#[test]\nfn old_test() {}\n",
            &["old work"],
        );
    }

    /// The ticket's change: a function and the test that covers it.
    fn land(&self) -> String {
        commit_file(
            self.dir.path(),
            "feature.rs",
            "fn feature_x() {}\n#[test]\nfn feature_x_works() {}\n",
            &["feature", &format!("Frob-Ticket: {}", self.ulid)],
        )
    }

    fn record(
        &self,
        tests: &[&str],
        head: Option<&str>,
        block: Option<(&str, RegressionTier)>,
    ) -> EvidenceRecord {
        let cap = Capture {
            exit_code: Some(0),
            passed: true,
            measured: true,
            tests: tests.iter().map(|t| (*t).to_owned()).collect(),
            failed_tests: Vec::new(),
            non_passing: NonPassing::default(),
            transcript: "ok".to_owned(),
        };
        let mut r = build_record(
            &self.ws.store,
            &PathScrub::new(&self.ws.root, &self.ws.root),
            Provider::Nextest,
            "x",
            &cap,
            &[1],
            self.ws.ledger.clock().now(),
        )
        .expect("record");
        r.head = head.map(str::to_owned);
        r.regression = block.map(|(test, tier)| RegressionBlock {
            test: test.to_owned(),
            tier,
            patch: None,
            before: None,
        });
        r
    }

    fn check(&self, r: &EvidenceRecord, test: &str) -> Result<(), EvidenceError> {
        check_added(
            &self.ws.ledger,
            &self.ws.store,
            self.id,
            &self.handle,
            r,
            test,
        )
    }

    fn verdict(&self, ask: Ask) -> Option<frob_ledger::guards::GuardFailure> {
        close_failure(
            &self.ws.ledger,
            Some(&self.ws.store),
            self.id,
            &self.handle,
            "bug",
            ask,
        )
    }
}

fn code(e: &EvidenceError) -> String {
    e.to_string()
        .split(':')
        .next()
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn added_a_test_the_ticket_adds_is_accepted() {
    // frob:tests crates/frob-evidence/src/commit/regression.rs::check_added
    let r = rig();
    r.old_test();
    let sha = r.land();
    let rec = r.record(&["it::feature_x_works", "it::old_test"], Some(&sha), None);
    r.check(&rec, "it::feature_x_works")
        .expect("the diff adds it");
}

#[test]
fn added_a_test_that_already_existed_is_refused_with_the_remedy() {
    // frob:tests crates/frob-evidence/src/commit/regression.rs::check_added
    let r = rig();
    r.old_test();
    let sha = r.land();
    let rec = r.record(&["it::feature_x_works", "it::old_test"], Some(&sha), None);
    let e = r.check(&rec, "it::old_test").expect_err("not in the diff");
    assert_eq!(code(&e), "E-EVIDENCE-REGRESSION-NOT-IN-DIFF", "{e}");
    assert!(format!("{:?}", e.into_cli()).contains("--regression-test"));
}

#[test]
fn added_a_name_the_run_did_not_execute_and_an_empty_diff_are_refused() {
    // frob:tests crates/frob-evidence/src/commit/regression.rs::check_added
    let r = rig();
    let nothing = r.record(&["it::feature_x_works"], None, None);
    let e = r
        .check(&nothing, "it::feature_x_works")
        .expect_err("no diff");
    assert_eq!(code(&e), "E-EVIDENCE-REGRESSION-NOT-IN-DIFF", "{e}");
    let sha = r.land();
    let rec = r.record(&["it::feature_x_works"], Some(&sha), None);
    let e = r
        .check(&rec, "it::feature_x")
        .expect_err("not an executed test");
    assert_eq!(code(&e), "E-EVIDENCE-REGRESSION-NOT-IN-DIFF", "{e}");
    assert!(e.to_string().contains("executed"), "{e}");
}

#[test]
fn close_without_a_block_is_refused_and_a_holding_block_is_silent() {
    // frob:tests crates/frob-evidence/src/commit/regression.rs::close_failure
    let r = rig();
    let sha = r.land();
    let plain = r.record(&["it::feature_x_works"], Some(&sha), None);
    frob_evidence::events::append(&r.ws.ledger, r.id, &plain).expect("append");
    let f = r.verdict(Ask::Added).expect("no block");
    assert_eq!(f.code, "E-DONE-REGRESSION-MISSING");
    let remedy = f.remedy.expect("remedy");
    assert!(remedy.contains("--regression-test"), "{remedy}");
    assert!(remedy.contains("--no-regression"), "{remedy}");
    let named = r.record(
        &["it::feature_x_works"],
        Some(&sha),
        Some(("it::feature_x_works", RegressionTier::Added)),
    );
    frob_evidence::events::append(&r.ws.ledger, r.id, &named).expect("append");
    assert!(
        r.verdict(Ask::Added).is_none(),
        "a block that holds is silent"
    );
}

#[test]
fn close_rechecks_the_diff_and_the_asked_tier() {
    // frob:tests crates/frob-evidence/src/commit/regression.rs::close_failure
    let r = rig();
    r.old_test();
    let sha = r.land();
    let stale = r.record(
        &["it::old_test"],
        Some(&sha),
        Some(("it::old_test", RegressionTier::Added)),
    );
    frob_evidence::events::append(&r.ws.ledger, r.id, &stale).expect("append");
    let f = r.verdict(Ask::Added).expect("test not in the diff");
    assert!(
        f.message.contains("neither adds nor changes"),
        "{}",
        f.message
    );
    let good = r.record(
        &["it::feature_x_works"],
        Some(&sha),
        Some(("it::feature_x_works", RegressionTier::Added)),
    );
    frob_evidence::events::append(&r.ws.ledger, r.id, &good).expect("append");
    assert!(r.verdict(Ask::Added).is_none());
    let f = r
        .verdict(Ask::FailsBefore)
        .expect("added is below fails-before");
    assert!(f.message.contains("fails-before"), "{}", f.message);
}

#[test]
fn the_ask_reads_the_config_spelling_and_an_unknown_value_fails_closed() {
    // frob:tests crates/frob-evidence/src/commit/regression.rs::Ask.parse
    assert_eq!(Ask::parse("off"), Ask::Off);
    assert_eq!(Ask::parse("added"), Ask::Added);
    assert_eq!(Ask::parse("fails-before"), Ask::FailsBefore);
    assert_eq!(Ask::parse("whatever"), Ask::FailsBefore);
}
