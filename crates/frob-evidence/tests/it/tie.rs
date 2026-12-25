//! EC7: rules M2, M3 and M4 (a measured record is tied to the change, and to the landed tree), each firing and silent.

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG

use std::path::Path;

use frob_evidence::commit::tie::{NoGraph, Reach, Subject, close_failure, judge};
use frob_evidence::provider::{Capture, build_record};
use frob_evidence::record::{EvidenceRecord, Provider};
use frob_evidence::scrub::PathScrub;
use frob_evidence::{EvidenceError, NonPassing, Workspace};
use frob_ledger::TicketId;

use crate::commit_provider::{commit_file, fixture, git};

/// A graph that always answers the same.
struct Stub(Option<bool>);

impl Reach for Stub {
    fn reaches(&self, _: &[String], _: &std::collections::BTreeSet<String>) -> Option<bool> {
        self.0
    }
}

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
    fn p(&self) -> &Path {
        self.dir.path()
    }

    /// Land the ticket's change: a function and the test that covers it.
    fn land(&self) -> String {
        commit_file(
            self.p(),
            "feature.rs",
            "fn feature_x() {}\n#[test]\nfn feature_x_works() {}\n",
            &["feature", &format!("Frob-Ticket: {}", self.ulid)],
        )
    }

    fn record(&self, tests: &[String], head: Option<&str>) -> EvidenceRecord {
        let cap = Capture {
            exit_code: Some(0),
            passed: true,
            measured: true,
            tests: tests.to_vec(),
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
        r
    }

    fn judge(
        &self,
        r: &EvidenceRecord,
        max: usize,
        graph: &dyn Reach,
    ) -> Result<(), EvidenceError> {
        let subject = Subject {
            handle: &self.handle,
            record: r,
            criteria: &[1],
            max_tests: max,
        };
        judge(&self.ws.ledger, &self.ws.store, self.id, &subject, graph)
    }
}

fn names(n: &[&str]) -> Vec<String> {
    n.iter().map(|s| (*s).to_owned()).collect()
}

fn code(e: &EvidenceError) -> String {
    e.to_string()
        .split(':')
        .next()
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn m2a_a_test_defined_in_the_diff_is_tied_and_an_unrelated_test_is_not() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::judge
    let r = rig();
    let sha = r.land();
    let tied = r.record(&names(&["it::feature_x_works"]), Some(&sha));
    r.judge(&tied, 50, &NoGraph).expect("tied");
    let loose = r.record(&names(&["it::something_else"]), Some(&sha));
    let e = r.judge(&loose, 50, &NoGraph).expect_err("unrelated");
    assert_eq!(code(&e), "E-EVIDENCE-UNRELATED", "{e}");
    let refusal = e.into_cli();
    assert!(format!("{refusal:?}").contains("frob ticket evidence add"));
}

#[test]
fn m2c_a_frob_tests_directive_naming_a_touched_file_ties_a_test_defined_elsewhere() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::directive_tie
    let r = rig();
    commit_file(
        r.p(),
        "suite.rs",
        "// frob:tests feature.rs\n#[test]\nfn covers_feature() {}\n#[test]\nfn covers_nothing() {}\n",
        &["suite"],
    );
    let sha = r.land();
    let tied = r.record(&names(&["it::covers_feature"]), Some(&sha));
    r.judge(&tied, 50, &NoGraph).expect("directive ties");
    let untied = r.record(&names(&["it::covers_nothing"]), Some(&sha));
    let e = r.judge(&untied, 50, &NoGraph).expect_err("no directive");
    assert_eq!(code(&e), "E-EVIDENCE-UNRELATED");
}

#[test]
fn m2c_a_directive_naming_an_untouched_file_does_not_tie() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::target_touched
    let r = rig();
    commit_file(
        r.p(),
        "suite.rs",
        "// frob:tests elsewhere.rs\n#[test]\nfn covers_other() {}\n",
        &["suite"],
    );
    let sha = r.land();
    let t = r.record(&names(&["it::covers_other"]), Some(&sha));
    assert!(r.judge(&t, 50, &NoGraph).is_err());
}

#[test]
fn m2b_the_graph_ties_a_narrow_record_and_has_no_say_when_it_has_no_answer() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::tied
    let r = rig();
    let sha = r.land();
    let t = r.record(&names(&["it::reached"]), Some(&sha));
    r.judge(&t, 50, &Stub(Some(true))).expect("graph reaches");
    assert!(r.judge(&t, 50, &Stub(Some(false))).is_err());
    assert!(
        r.judge(&t, 50, &Stub(None)).is_err(),
        "unknown fails closed"
    );
}

#[test]
fn m3_a_record_over_the_cap_is_tied_only_by_a_defined_test_or_a_directive() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::tied
    let r = rig();
    let sha = r.land();
    let many: Vec<String> = (0..60).map(|i| format!("it::t{i}")).collect();
    let wide = r.record(&many, Some(&sha));
    let e = r
        .judge(&wide, 50, &Stub(Some(true)))
        .expect_err("graph does not count over the cap");
    assert!(e.to_string().contains("max_tests_per_criterion"), "{e}");
    r.judge(&wide, 100, &Stub(Some(true)))
        .expect("under a raised cap the graph counts");
    let mut with_defined = many;
    with_defined.push("it::feature_x_works".to_owned());
    let wide = r.record(&with_defined, Some(&sha));
    r.judge(&wide, 50, &NoGraph)
        .expect("(a) counts at any width");
}

#[test]
fn m4_a_head_before_the_landed_commit_is_stale_and_the_landed_head_is_not() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::stale_head
    let r = rig();
    let before = git(r.p(), &["rev-parse", "HEAD"]);
    let sha = r.land();
    let t = names(&["it::feature_x_works"]);
    r.judge(&r.record(&t, Some(&sha)), 50, &NoGraph)
        .expect("landed head");
    let e = r
        .judge(&r.record(&t, Some(&before)), 50, &NoGraph)
        .expect_err("stale");
    assert_eq!(code(&e), "E-EVIDENCE-STALE-HEAD", "{e}");
    assert!(format!("{:?}", e.into_cli()).contains("frob test run"));
}

#[test]
fn m4_a_head_off_the_base_is_admitted_only_when_its_patch_equals_the_landed_one() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::stale_head
    let r = rig();
    let before = git(r.p(), &["rev-parse", "HEAD"]);
    git(r.p(), &["checkout", "-q", "-b", "side", &before]);
    let same = commit_file(
        r.p(),
        "feature.rs",
        "fn feature_x() {}\n#[test]\nfn feature_x_works() {}\n",
        &["same change on a branch"],
    );
    git(r.p(), &["checkout", "-q", "-b", "other", &before]);
    let other = commit_file(
        r.p(),
        "feature.rs",
        "fn feature_x() {}\n#[test]\nfn feature_x_works() {}\nfn extra() {}\n",
        &["different"],
    );
    git(r.p(), &["checkout", "-q", "main"]);
    r.land();
    let t = names(&["it::feature_x_works"]);
    r.judge(&r.record(&t, Some(&same)), 50, &NoGraph)
        .expect("patch-equal head");
    let e = r
        .judge(&r.record(&t, Some(&other)), 50, &NoGraph)
        .expect_err("different patch");
    assert_eq!(code(&e), "E-EVIDENCE-STALE-HEAD");
}

#[test]
fn a_ticket_with_no_change_and_a_record_that_is_not_measured_are_not_judged() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::judge
    let r = rig();
    let t = r.record(&names(&["it::anything"]), None);
    r.judge(&t, 50, &NoGraph).expect("nothing to tie to");
    r.land();
    let landed = r.record(&[], None);
    r.judge(&landed, 50, &NoGraph)
        .expect("a landed-class record is not judged here");
}

#[test]
fn close_names_the_unrelated_record_with_a_remedy_and_binds_nothing_else() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::close_failure
    let r = rig();
    let sha = r.land();
    let ok = r.record(&names(&["it::feature_x_works"]), Some(&sha));
    frob_evidence::events::append(&r.ws.ledger, r.id, &ok).expect("append");
    assert!(
        close_failure(&r.ws.ledger, &r.ws.store, r.id, &r.handle, 50, &NoGraph)
            .expect("ok")
            .is_none()
    );
    let bad = r.record(&names(&["it::something_else"]), Some(&sha));
    frob_evidence::events::append(&r.ws.ledger, r.id, &bad).expect("append");
    let f = close_failure(&r.ws.ledger, &r.ws.store, r.id, &r.handle, 50, &NoGraph)
        .expect("ran")
        .expect("failure");
    assert_eq!(f.code, "E-EVIDENCE-UNRELATED");
    assert!(
        f.remedy
            .expect("remedy")
            .contains("frob ticket evidence add")
    );
}
