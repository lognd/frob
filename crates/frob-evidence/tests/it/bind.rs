//! EC9: `evidence add --from-summary`, checks S1 to S5 (each firing and silent) and the `[summary]` block.

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE

use frob_evidence::commit::tie::{NoGraph, Reach, Subject, judge};
use frob_evidence::commit::{SummaryRequest, suggest, summary_record};
use frob_evidence::record::{EvidenceRecord, Provider};
use frob_evidence::summary::{self, Identity, Manifest, Outcome, Source};
use frob_evidence::{EvidenceError, Workspace};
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

/// A graph that answers the same for every selection.
struct Stub(Option<bool>);

impl Reach for Stub {
    fn reaches(&self, _: &[String], _: &std::collections::BTreeSet<String>) -> Option<bool> {
        self.0
    }
}

fn all_sources() -> Vec<String> {
    ["local", "train", "ci"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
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

    fn store(&self, commit: &str, source: Source, rows: &[(&str, Outcome)]) -> summary::Header {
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
            source,
            partial: false,
            recorded_at: "2026-12-24T00:00:00Z".to_owned(),
        };
        summary::write(&self.ws.store, &identity, &m).expect("write summary")
    }

    fn bind(
        &self,
        filter: &str,
        from: Option<&str>,
        max: usize,
        sources: &[String],
        graph: &dyn Reach,
    ) -> Result<EvidenceRecord, EvidenceError> {
        let req = SummaryRequest {
            provider: Provider::Nextest,
            filter,
            accepts: &[1],
            from,
            max_tests: max,
            sources,
        };
        summary_record(&self.ws, self.id, &self.handle, &req, graph)
    }

    fn ok(&self, filter: &str) -> Result<EvidenceRecord, EvidenceError> {
        self.bind(filter, None, 50, &all_sources(), &NoGraph)
    }
}

fn code(e: &EvidenceError) -> String {
    match e {
        EvidenceError::Summary { code, .. } => (*code).to_owned(),
        other => panic!("not a summary refusal: {other}"),
    }
}

const GOOD: &[(&str, Outcome)] = &[
    ("pkg it::feature_x_works", Outcome::Pass),
    ("pkg it::other", Outcome::Pass),
];

#[test]
fn s1_a_summary_at_a_landed_commit_binds_and_the_record_carries_the_summary_block() {
    // frob:tests crates/frob-evidence/src/commit/bind.rs::summary_record
    let r = rig();
    let sha = r.land();
    let header = r.store(&sha, Source::Local, GOOD);
    let rec = r.ok("test(=it::feature_x_works)").expect("binds");
    assert_eq!(rec.provider, Provider::Nextest);
    assert_eq!(rec.reference, "test(=it::feature_x_works)");
    assert_eq!(rec.head.as_deref(), Some(sha.as_str()));
    assert_eq!(rec.tests_executed(), 1);
    let block = rec.summary.expect("summary block");
    assert_eq!(block.digest, header.digest);
    assert_eq!(block.at.commit, sha);
    assert_eq!(block.at.suite, "nextest");
    assert_eq!(block.source, "local");
    assert!(block.flaky.is_empty());
}

#[test]
fn s1_no_summary_stored_is_missing_and_a_ticket_with_no_landed_commit_is_stale() {
    // frob:tests crates/frob-evidence/src/commit/bind.rs::summary_record
    let r = rig();
    let e = r.ok("test(=x)").expect_err("nothing landed");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-STALE", "{e}");
    r.land();
    let e = r.ok("test(=x)").expect_err("no summary stored");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-MISSING", "{e}");
    assert!(format!("{:?}", e.into_cli()).contains("frob test run"));
}

#[test]
fn s1_a_summary_before_the_work_or_an_unknown_oid_is_refused_and_the_landed_one_is_chosen() {
    // frob:tests crates/frob-evidence/src/commit/bind.rs::holds_work
    let r = rig();
    let before = git(r.dir.path(), &["rev-parse", "HEAD"]);
    let sha = r.land();
    r.store(&before, Source::Local, GOOD);
    // Only a stale summary exists.
    let e = r.ok("test(=it::feature_x_works)").expect_err("stale");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-STALE", "{e}");
    let e = r
        .bind(
            "test(=it::feature_x_works)",
            Some(&before),
            50,
            &all_sources(),
            &NoGraph,
        )
        .expect_err("explicit stale");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-STALE", "{e}");
    let e = r
        .bind(
            "test(=x)",
            Some("not-a-commit"),
            50,
            &all_sources(),
            &NoGraph,
        )
        .expect_err("not a commit");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-MISSING", "{e}");
    // Silent: a summary at the landed commit wins over the stale one, named or not.
    r.store(&sha, Source::Local, GOOD);
    let rec = r.ok("test(=it::feature_x_works)").expect("landed summary");
    assert_eq!(rec.head.as_deref(), Some(sha.as_str()));
    r.bind(
        "test(=it::feature_x_works)",
        Some(&sha),
        50,
        &all_sources(),
        &NoGraph,
    )
    .expect("named");
}

#[test]
fn s2_a_selection_binds_only_passing_tests_the_run_listed_within_the_cap() {
    // frob:tests crates/frob-evidence/src/commit/bind.rs::select
    let r = rig();
    let sha = r.land();
    r.store(
        &sha,
        Source::Local,
        &[
            ("pkg it::feature_x_works", Outcome::Pass),
            ("pkg it::feature_x_skipped", Outcome::Skip),
            ("pkg it::feature_x_broken", Outcome::Fail),
            ("pkg it::feature_x_shaky", Outcome::Flaky),
        ],
    );
    for (filter, why) in [
        ("test(=it::missing)", "unlisted"),
        ("test(=it::feature_x_skipped)", "skip never binds"),
        (
            "test(=it::feature_x_works) | test(=it::feature_x_broken)",
            "a fail in the selection",
        ),
        ("test(/feature/)", "regex"),
        ("test(=a) & test(=b)", "operators"),
        ("package(pkg)", "unsupported term"),
        ("", "empty"),
    ] {
        let e = r.ok(filter).expect_err(why);
        assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-TEST", "{why}: {e}");
    }
    // Over the cap.
    let e = r
        .bind("test(~feature_x)", None, 1, &all_sources(), &NoGraph)
        .expect_err("over cap");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-TEST");
    assert!(e.to_string().contains("max_tests_per_criterion"), "{e}");
    // Silent: exact, bare and a flaky test that is admitted and shown.
    // (The run's one failure is shown unrelated by the graph, so S4 admits it.)
    let unrelated = Stub(Some(false));
    let go = |f: &str| r.bind(f, None, 50, &all_sources(), &unrelated);
    go("it::feature_x_works").expect("bare id");
    let rec = go("test(=it::feature_x_works) | test(=it::feature_x_shaky)").expect("flaky binds");
    assert_eq!(
        rec.summary.expect("block").flaky,
        ["pkg it::feature_x_shaky"]
    );
}

#[test]
fn s3_a_passing_test_unrelated_to_the_change_is_refused_by_the_tie_check() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::judge
    let r = rig();
    let sha = r.land();
    r.store(&sha, Source::Local, GOOD);
    let rel = r.ok("test(=it::feature_x_works)").expect("bind");
    let tied = |rec: &EvidenceRecord| {
        let subject = Subject {
            handle: &r.handle,
            record: rec,
            criteria: &[1],
            max_tests: 50,
        };
        judge(&r.ws.ledger, &r.ws.store, r.id, &subject, &NoGraph)
    };
    tied(&rel).expect("related test is tied");
    let loose = r.ok("test(=it::other)").expect("binds, then judged");
    let e = tied(&loose).expect_err("unrelated");
    assert!(e.to_string().starts_with("E-EVIDENCE-UNRELATED"), "{e}");
}

#[test]
fn s4_a_failed_test_that_may_reach_the_diff_refuses_and_a_green_run_does_not() {
    // frob:tests crates/frob-evidence/src/commit/tie.rs::failed_reaching
    let r = rig();
    let sha = r.land();
    let red: Vec<(&str, Outcome)> = GOOD
        .iter()
        .copied()
        .chain([("pkg it::elsewhere_fails", Outcome::Fail)])
        .collect();
    r.store(&sha, Source::Local, &red);
    let e = r.ok("test(=it::feature_x_works)").expect_err("red");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-RED", "{e}");
    assert!(e.to_string().contains("it::elsewhere_fails"));
    assert!(format!("{:?}", e.into_cli()).contains("frob test run"));
    // The graph says the failure does not reach the diff: the run may be red elsewhere.
    r.bind(
        "test(=it::feature_x_works)",
        None,
        50,
        &all_sources(),
        &Stub(Some(false)),
    )
    .expect("unrelated failure admitted");
}

#[test]
fn s5_a_source_outside_summary_sources_or_an_altered_blob_is_refused() {
    // frob:tests crates/frob-evidence/src/commit/bind.rs::attempt
    let r = rig();
    let sha = r.land();
    let header = r.store(&sha, Source::Ci, GOOD);
    let local_only = vec!["local".to_owned()];
    let e = r
        .bind(
            "test(=it::feature_x_works)",
            None,
            50,
            &local_only,
            &NoGraph,
        )
        .expect_err("ci not listed");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-SOURCE", "{e}");
    r.ok("test(=it::feature_x_works)")
        .expect("listed source binds");
    let blob = r
        .dir
        .path()
        .join(".git/frob/artifacts")
        .join(header.uri.rsplit('/').next().expect("name"));
    std::fs::write(&blob, "pass\tpkg it::feature_x_works\npass\tevil\n").expect("alter");
    let e = r
        .ok("test(=it::feature_x_works)")
        .expect_err("digest mismatch");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-SOURCE", "{e}");
}

#[test]
fn a_green_summary_at_a_newer_commit_is_used_when_an_older_one_is_red() {
    // frob:tests crates/frob-evidence/src/commit/bind.rs::summary_record
    let r = rig();
    let sha = r.land();
    r.store(
        &sha,
        Source::Local,
        &[("pkg it::feature_x_works", Outcome::Fail)],
    );
    let later = commit_file(r.dir.path(), "later.txt", "x\n", &["later"]);
    r.store(&later, Source::Local, GOOD);
    let rec = r
        .ok("test(=it::feature_x_works)")
        .expect("newer green summary");
    assert_eq!(rec.head.as_deref(), Some(later.as_str()));
}

impl Rig {
    fn suggest(
        &self,
        max: usize,
        sources: &[String],
        graph: &dyn Reach,
    ) -> Result<Option<frob_evidence::commit::Suggestion>, EvidenceError> {
        suggest(&self.ws, self.id, &self.handle, max, sources, graph)
    }
}

#[test]
fn suggest_fails_closed_without_a_summary_and_says_how_to_write_one() {
    // frob:tests crates/frob-evidence/src/commit/suggest.rs::suggest
    let r = rig();
    r.land();
    let e = r
        .suggest(50, &all_sources(), &NoGraph)
        .expect_err("no summary");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-MISSING", "{e}");
    assert!(format!("{:?}", e.into_cli()).contains("frob test run"));
}

#[test]
fn suggest_offers_only_the_passing_tests_the_work_defined() {
    // frob:tests crates/frob-evidence/src/commit/suggest.rs::suggest
    let r = rig();
    let sha = r.land();
    r.store(
        &sha,
        Source::Local,
        &[
            ("pkg it::feature_x_works", Outcome::Pass),
            ("pkg it::other", Outcome::Pass),
        ],
    );
    let found = r
        .suggest(50, &all_sources(), &NoGraph)
        .expect("suggests")
        .expect("one test");
    assert_eq!(found.tests, ["pkg it::feature_x_works"]);
    assert_eq!(found.commit, sha);
    assert_eq!(found.source, "local");
    assert_eq!(found.provider, Provider::Nextest);
    assert_eq!(found.omitted, 0);
    // The suggestion binds when the author confirms it.
    r.ok("test(=pkg it::feature_x_works)").expect("binds");
}

#[test]
fn suggest_skips_a_skipped_test_and_answers_none_when_nothing_binds() {
    // frob:tests crates/frob-evidence/src/commit/suggest.rs::suggest
    let r = rig();
    let sha = r.land();
    r.store(
        &sha,
        Source::Local,
        &[
            ("pkg it::feature_x_works", Outcome::Skip),
            ("pkg it::other", Outcome::Pass),
        ],
    );
    let none = r.suggest(50, &all_sources(), &NoGraph).expect("suggests");
    assert_eq!(none, None);
}

#[test]
fn suggest_caps_the_list_and_counts_what_it_left_out() {
    // frob:tests crates/frob-evidence/src/commit/suggest.rs::suggest
    let r = rig();
    let sha = commit_file(
        r.dir.path(),
        "many.rs",
        "#[test]\nfn many_a() {}\n#[test]\nfn many_b() {}\n#[test]\nfn many_c() {}\n",
        &["many", &format!("Frob-Ticket: {}", r.ulid)],
    );
    r.store(
        &sha,
        Source::Local,
        &[
            ("pkg it::many_a", Outcome::Pass),
            ("pkg it::many_b", Outcome::Pass),
            ("pkg it::many_c", Outcome::Pass),
        ],
    );
    let found = r
        .suggest(2, &all_sources(), &NoGraph)
        .expect("suggests")
        .expect("tests");
    assert_eq!(found.tests.len(), 2);
    assert_eq!(found.omitted, 1);
}

#[test]
fn suggest_refuses_a_red_run_an_unlisted_source_and_a_summary_before_the_work() {
    // frob:tests crates/frob-evidence/src/commit/suggest.rs::suggest
    let r = rig();
    let before = git(r.dir.path(), &["rev-parse", "HEAD"]);
    let sha = r.land();
    r.store(&before, Source::Local, GOOD);
    let e = r.suggest(50, &all_sources(), &NoGraph).expect_err("stale");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-STALE", "{e}");
    let red: Vec<(&str, Outcome)> = GOOD
        .iter()
        .copied()
        .chain([("pkg it::elsewhere_fails", Outcome::Fail)])
        .collect();
    r.store(&sha, Source::Ci, &red);
    let e = r
        .suggest(50, &["local".to_owned()], &NoGraph)
        .expect_err("ci not listed");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-SOURCE", "{e}");
    let e = r.suggest(50, &all_sources(), &NoGraph).expect_err("red");
    assert_eq!(code(&e), "E-EVIDENCE-SUMMARY-RED", "{e}");
    let found = r
        .suggest(50, &all_sources(), &Stub(Some(false)))
        .expect("unrelated failure admitted")
        .expect("test");
    assert_eq!(found.tests, ["pkg it::feature_x_works"]);
}
