//! EC14: `evidence add --defer` records and the train's resolution of them.

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA

use frob_evidence::commit::defer::{self, TrainRun, Verdict};
use frob_evidence::commit::stale;
use frob_evidence::record::Provider;
use frob_evidence::summary::{self, Identity, Manifest, Outcome, Source};
use frob_evidence::{EvidenceError, Workspace, events};
use frob_ledger::TicketId;

use crate::commit_provider::{commit_file, fixture, git};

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
    fn land(&self) -> String {
        commit_file(
            self.dir.path(),
            "feature.rs",
            "fn feature_x() {}\n#[test]\nfn feature_x_works() {}\n",
            &["feature", &format!("Frob-Ticket: {}", self.ulid)],
        )
    }

    fn train_summary(&self, commit: &str, rows: &[(&str, Outcome)]) -> summary::Header {
        let mut m = Manifest::default();
        for (id, o) in rows {
            m.note(id, *o);
        }
        let identity = Identity {
            commit: commit.to_owned(),
            tree: git(
                self.dir.path(),
                &["rev-parse", &format!("{commit}^{{tree}}")],
            ),
            suite: "nextest".to_owned(),
            platform: "x86_64-test".to_owned(),
            toolchain: "unknown".to_owned(),
            source: Source::Train,
            partial: false,
            recorded_at: "2026-12-24T00:00:00Z".to_owned(),
        };
        summary::write(&self.ws.store, &identity, &m).expect("write summary")
    }

    fn defer(&self, filter: &str) {
        let record =
            defer::deferred_record(&self.ws, &self.handle, Provider::Nextest, filter, &[1])
                .expect("deferred record");
        events::append(&self.ws.ledger, self.id, &record).expect("append");
    }

    fn resolve(
        &self,
        header: &summary::Header,
        sources: &[String],
    ) -> Result<Verdict, EvidenceError> {
        let summary::Loaded::Manifest(m) = summary::load(&self.ws.store, header) else {
            panic!("manifest unreadable");
        };
        let run = TrainRun {
            header,
            manifest: &m,
            sources,
            max_tests: 50,
            run_id: "run-1",
        };
        defer::resolve_member(&self.ws, self.id, &self.handle, &run)
    }
}

fn sources() -> Vec<String> {
    ["local", "train"].iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_deferred_record_is_unmeasured_names_its_criteria_and_is_pending() {
    // frob:tests crates/frob-evidence/src/commit/defer.rs::deferred_record
    let r = rig();
    r.defer("test(=it::feature_x_works)");
    let waiting = defer::pending(&r.ws.ledger, r.id).expect("pending");
    assert_eq!(waiting.len(), 1);
    assert!(waiting[0].record.deferred);
    assert_eq!(
        waiting[0].record.status,
        frob_evidence::record::Status::Unmeasured
    );
    assert_eq!(
        defer::deferred_criteria(&r.ws.ledger, r.id).expect("crit"),
        vec![1]
    );
}

#[test]
fn defer_without_accepts_or_with_an_unreadable_filter_is_refused() {
    // frob:tests crates/frob-evidence/src/commit/defer.rs::deferred_record
    let r = rig();
    let none = defer::deferred_record(&r.ws, &r.handle, Provider::Nextest, "test(=a)", &[]);
    assert!(matches!(none, Err(EvidenceError::BadAccepts(_))));
    let bad = defer::deferred_record(&r.ws, &r.handle, Provider::Nextest, "a & b", &[1]);
    assert!(matches!(
        bad,
        Err(EvidenceError::Summary {
            code: "E-EVIDENCE-SUMMARY-TEST",
            ..
        })
    ));
}

#[test]
fn a_green_train_run_resolves_the_deferred_record_to_a_measured_one() {
    // frob:tests crates/frob-evidence/src/commit/defer.rs::resolve_member
    let r = rig();
    let sha = r.land();
    r.defer("test(=it::feature_x_works)");
    let header = r.train_summary(&sha, &[("pkg it::feature_x_works", Outcome::Pass)]);
    let verdict = r.resolve(&header, &sources()).expect("resolve");
    assert_eq!(verdict, Verdict::Resolved(1));
    assert!(
        defer::pending(&r.ws.ledger, r.id)
            .expect("pending")
            .is_empty()
    );
    let last = events::list(&r.ws.ledger, r.id)
        .expect("list")
        .pop()
        .expect("record");
    assert!(!last.record.deferred);
    assert_eq!(
        last.record.summary.expect("block").run.as_deref(),
        Some("run-1")
    );
}

#[test]
fn a_named_test_that_failed_or_did_not_run_is_red_with_its_name_and_writes_nothing() {
    // frob:tests crates/frob-evidence/src/commit/defer.rs::resolve_member
    let r = rig();
    let sha = r.land();
    r.defer("test(=it::feature_x_works)");
    let failed = r.train_summary(&sha, &[("pkg it::feature_x_works", Outcome::Fail)]);
    let Verdict::Red(red) = r.resolve(&failed, &sources()).expect("resolve") else {
        panic!("expected red");
    };
    assert!(
        red.tests
            .iter()
            .any(|t| t.contains("feature_x_works") && t.contains("fail")),
        "{red:?}"
    );
    let missing = r.train_summary(&sha, &[("pkg it::other", Outcome::Pass)]);
    let Verdict::Red(red) = r.resolve(&missing, &sources()).expect("resolve") else {
        panic!("expected red");
    };
    assert!(
        red.tests.iter().any(|t| t.contains("did not run")),
        "{red:?}"
    );
    assert_eq!(
        defer::pending(&r.ws.ledger, r.id).expect("pending").len(),
        1
    );
}

#[test]
fn a_train_run_whose_source_is_not_listed_is_refused() {
    // frob:tests crates/frob-evidence/src/commit/defer.rs::resolve_member
    let r = rig();
    let sha = r.land();
    r.defer("test(=it::feature_x_works)");
    let header = r.train_summary(&sha, &[("pkg it::feature_x_works", Outcome::Pass)]);
    let local_only = vec!["local".to_owned()];
    let e = r.resolve(&header, &local_only).expect_err("refused");
    assert!(matches!(
        e,
        EvidenceError::Summary {
            code: "E-EVIDENCE-SUMMARY-SOURCE",
            ..
        }
    ));
}

#[test]
fn a_ticket_with_nothing_deferred_resolves_to_nothing_and_has_no_stale_proof() {
    // frob:tests crates/frob-evidence/src/commit/stale.rs::check_unchanged
    let r = rig();
    let sha = r.land();
    let header = r.train_summary(&sha, &[("pkg it::a", Outcome::Pass)]);
    assert_eq!(
        r.resolve(&header, &sources()).expect("resolve"),
        Verdict::Nothing
    );
    assert!(stale::check_unchanged(&r.ws.ledger, r.id, &r.handle, &sha).is_ok());
}

#[test]
fn the_trains_filterset_covers_every_named_test() {
    // frob:tests crates/frob-evidence/src/commit/defer.rs::nextest_expression
    let expr = defer::nextest_expression(&[
        "test(=a::one) | test(~two)".to_owned(),
        "-E 'bare'".to_owned(),
    ])
    .expect("expression");
    assert_eq!(expr, "test(=a::one) | test(~two) | test(~bare)");
    assert!(defer::nextest_expression(&["package(=x)".to_owned()]).is_err());
}

#[test]
fn failures_outside_the_named_tests_are_found() {
    // frob:tests crates/frob-evidence/src/commit/defer.rs::unnamed_failures
    let mut m = Manifest::default();
    m.note("bin a::one", Outcome::Fail);
    m.note("b::other", Outcome::Fail);
    m.note("c::fine", Outcome::Pass);
    let filters = ["test(=a::one)".to_owned()];
    assert_eq!(defer::unnamed_failures(&m, &filters), ["b::other"]);
    assert_eq!(
        defer::unnamed_failures(&m, &["???(".to_owned()]),
        ["b::other", "bin a::one"],
        "an unreadable filter names nothing: unknown fails closed"
    );
}

// frob:ticket 01MB72PN09T5CBW3687M48MYX4
// frob:tests crates/frob-evidence/src/done.rs::DoneGuard.admit_deferred
#[test]
fn admitting_promised_criteria_drops_the_tie_refusal_of_a_bound_but_untied_close() {
    use frob_evidence::done::DoneGuard;
    use frob_ledger::guards::{CloseContext, CloseGuard};
    use frob_ledger::model::Outcome as Closed;
    let r = rig();
    let rec = frob_evidence::provider::hash_file(
        r.dir.path(),
        "data.txt",
        &[1],
        frob_ledger::model::Stamp::from_unix(1_800_000_000),
    )
    .expect("hash");
    events::append(&r.ws.ledger, r.id, &rec).expect("append");
    let view = r.ws.ledger.show(r.id).expect("ticket");
    let cx = CloseContext {
        ticket: &view.ticket,
        handle: &r.handle,
        outcome: Some(Closed::Done),
    };
    let guard = || {
        DoneGuard::for_ticket(&r.ws.ledger, r.id, r.dir.path())
            .expect("guard")
            .allow_no_changelog("test fixture has no changelog")
    };
    let before = guard().check(&cx);
    let admitted = guard().admit_deferred(&[1]).check(&cx);
    assert!(
        before.is_err(),
        "the tie judges the file evidence: {before:?}"
    );
    assert!(admitted.is_ok(), "{admitted:?}");
}
