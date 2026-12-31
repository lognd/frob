//! EC12: `frob test prove` (before tree, outcomes, fallback, repeat, cleanup), each rule firing and silent.

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59

use std::cell::RefCell;
use std::path::Path;

use frob_evidence::commit::prove::{Measure, Params, prove_with};
use frob_evidence::commit::regression::{Ask, close_failure_with};
use frob_evidence::provider::Capture;
use frob_evidence::record::{BeforeOutcome, Provider, RegressionTier};
use frob_evidence::{EvidenceError, NonPassing, Workspace};
use frob_ledger::TicketId;

use crate::commit_provider::{commit_file, fixture, git};

const TEST: &str = "t::adds";

/// Runs "the test" by reading `lib.rs` of the checkout: it passes when the file has the fix.
struct Fake {
    /// What a tree without the fix does: fail the test, pass it, not build, or not have the test.
    buggy: Behaviour,
    runs: RefCell<Vec<bool>>,
    seen_dirs: RefCell<Vec<std::path::PathBuf>>,
}

#[derive(Clone, Copy)]
enum Behaviour {
    Fail,
    Pass,
    NoBuild,
    Missing,
    Error,
}

impl Fake {
    fn new(buggy: Behaviour) -> Self {
        Self {
            buggy,
            runs: RefCell::new(Vec::new()),
            seen_dirs: RefCell::new(Vec::new()),
        }
    }

    fn cap(tests: &[&str], failed: &[&str], exit: i32, transcript: &str) -> Capture {
        Capture {
            exit_code: Some(exit),
            passed: exit == 0,
            measured: true,
            tests: tests.iter().map(|t| (*t).to_owned()).collect(),
            failed_tests: failed.iter().map(|t| (*t).to_owned()).collect(),
            non_passing: NonPassing::default(),
            transcript: transcript.to_owned(),
        }
    }
}

impl Measure for Fake {
    fn measure_test(&self, dir: &Path, _test: &str) -> frob_evidence::Result<Capture> {
        self.seen_dirs.borrow_mut().push(dir.to_path_buf());
        let fixed = std::fs::read_to_string(dir.join("lib.rs"))
            .unwrap_or_default()
            .contains("a + b");
        self.runs.borrow_mut().push(fixed);
        if fixed {
            return Ok(Self::cap(&[TEST], &[], 0, "ok"));
        }
        match self.buggy {
            Behaviour::Fail => Ok(Self::cap(&[TEST], &[TEST], 100, "assertion failed")),
            Behaviour::Pass => Ok(Self::cap(&[TEST], &[], 0, "ok")),
            Behaviour::NoBuild => Ok(Self::cap(&[], &[], 101, "error: could not compile `x`")),
            Behaviour::Missing => Ok(Self::cap(&[], &[], 4, "no tests to run")),
            Behaviour::Error => Err(EvidenceError::Malformed("the runner died".to_owned())),
        }
    }
}

struct Rig {
    dir: tempfile::TempDir,
    ws: Workspace,
    id: TicketId,
    handle: String,
}

/// A repo with a buggy `lib.rs`, then the ticket's commit: the fix and the test that covers it.
fn rig(with_fix: bool) -> Rig {
    let (dir, handle, ulid) = fixture();
    commit_file(
        dir.path(),
        "lib.rs",
        "fn add(a: i32, b: i32) -> i32 {\n    a - b\n}\n",
        &["old code"],
    );
    let named = format!("Frob-Ticket: {ulid}");
    if with_fix {
        std::fs::create_dir_all(dir.path().join("tests")).expect("tests dir");
        std::fs::write(dir.path().join("tests/t.rs"), "#[test]\nfn adds() {}\n")
            .expect("test file");
        commit_file(
            dir.path(),
            "lib.rs",
            "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
            &["fix add", &named],
        );
    } else {
        std::fs::create_dir_all(dir.path().join("tests")).expect("tests dir");
        commit_file(
            dir.path(),
            "tests/t.rs",
            "#[test]\nfn adds() {}\n",
            &["test only", &named],
        );
    }
    let ws = Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("ws");
    let id: TicketId = ulid.parse().expect("id");
    Rig {
        dir,
        ws,
        id,
        handle,
    }
}

impl Rig {
    fn params(repeat: u32, dry_run: bool) -> Params {
        Params {
            test: TEST.to_owned(),
            provider: Provider::Nextest,
            accepts: vec![1],
            repeat,
            dry_run,
        }
    }

    fn prove(
        &self,
        fake: &Fake,
        repeat: u32,
    ) -> frob_evidence::Result<frob_evidence::commit::prove::Proved> {
        prove_with(
            &self.ws,
            self.id,
            &self.handle,
            &Self::params(repeat, false),
            fake,
        )
    }

    fn records(&self) -> usize {
        frob_evidence::events::list(&self.ws.ledger, self.id)
            .expect("list")
            .len()
    }

    fn checkout(&self) -> std::path::PathBuf {
        self.ws
            .ledger
            .repo()
            .common_dir()
            .join("frob")
            .join("prove-checkout")
    }

    fn assert_clean(&self) {
        assert!(!self.checkout().exists(), "the prove checkout is removed");
        let list = git(self.dir.path(), &["worktree", "list"]);
        assert_eq!(
            list.lines().count(),
            1,
            "no worktree is left registered: {list}"
        );
        assert_eq!(
            std::fs::read_to_string(self.dir.path().join("lib.rs")).expect("lib.rs"),
            "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n"
                .replace("a + b", if self.fixed_here() { "a + b" } else { "a - b" }),
            "the user's working tree is untouched"
        );
        assert!(
            git(self.dir.path(), &["status", "--porcelain"])
                .lines()
                .all(|l| l.contains(".frob")),
            "the work tree is clean"
        );
    }

    fn fixed_here(&self) -> bool {
        std::fs::read_to_string(self.dir.path().join("lib.rs")).is_ok_and(|t| t.contains("a + b"))
    }

    fn verdict(&self, fallback: bool) -> Option<frob_ledger::guards::GuardFailure> {
        close_failure_with(
            &self.ws.ledger,
            Some(&self.ws.store),
            self.id,
            &self.handle,
            "bug",
            Ask::FailsBefore,
            fallback,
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
fn a_test_that_fails_on_the_before_tree_writes_a_fails_before_record() {
    // frob:tests crates/frob-evidence/src/commit/prove.rs::prove_with
    let r = rig(true);
    let fake = Fake::new(Behaviour::Fail);
    let proved = r.prove(&fake, 1).expect("proved");
    assert_eq!(proved.tier, Some(RegressionTier::FailsBefore));
    assert_eq!(proved.outcome, Some(BeforeOutcome::Failed));
    assert_eq!(proved.files, vec!["lib.rs".to_owned()]);
    assert_eq!((proved.fix_hunks, proved.test_hunks), (1, 1));
    assert_eq!(
        *fake.runs.borrow(),
        vec![true, false],
        "the tip first, then the before tree"
    );
    let block = proved.record.expect("record").regression.expect("block");
    assert_eq!(block.tier, RegressionTier::FailsBefore);
    assert!(block.patch.is_some(), "the fix is fingerprinted");
    let before = block.before.expect("before run");
    assert_eq!(
        (before.outcome, before.runs, before.failed),
        (BeforeOutcome::Failed, 1, 1)
    );
    assert_eq!(before.tree.len(), 40, "the before tree is a git tree id");
    assert_eq!(r.records(), 1);
    r.assert_clean();
    assert!(
        r.verdict(true).is_none(),
        "the close guard accepts a fails-before record"
    );
    assert!(r.verdict(false).is_none(), "and needs no fallback for it");
}

#[test]
fn a_test_that_passes_on_the_before_tree_is_refused_without_a_fallback() {
    // frob:tests crates/frob-evidence/src/commit/prove.rs::prove_with
    let r = rig(true);
    let e = r
        .prove(&Fake::new(Behaviour::Pass), 1)
        .expect_err("passes before");
    assert_eq!(code(&e), "E-EVIDENCE-REGRESSION-PASSES-BEFORE", "{e}");
    assert!(format!("{:?}", e.into_cli()).contains("--no-regression"));
    assert_eq!(r.records(), 0, "nothing is written");
    r.assert_clean();
}

#[test]
fn an_unbuildable_or_missing_before_tree_falls_back_to_added_with_the_outcome_kept() {
    // frob:tests crates/frob-evidence/src/commit/prove.rs::prove_with
    for (behaviour, outcome) in [
        (Behaviour::NoBuild, BeforeOutcome::BuildFailed),
        (Behaviour::Missing, BeforeOutcome::TestMissing),
    ] {
        let r = rig(true);
        let proved = r.prove(&Fake::new(behaviour), 1).expect("fallback");
        assert_eq!(proved.tier, Some(RegressionTier::Added));
        let block = proved.record.expect("record").regression.expect("block");
        assert_eq!(block.tier, RegressionTier::Added);
        assert_eq!(block.patch, None);
        assert_eq!(block.before.expect("before").outcome, outcome);
        assert!(
            r.verdict(true).is_none(),
            "the recorded fallback meets fails-before at close"
        );
        let f = r
            .verdict(false)
            .expect("regression_fallback = none does not honour it");
        assert!(f.message.contains("fails-before"), "{}", f.message);
        r.assert_clean();
    }
}

#[test]
fn a_hunk_that_does_not_revert_is_a_conflict_and_falls_back() {
    // frob:tests crates/frob-evidence/src/commit/revert.rs::plan
    let r = rig(true);
    commit_file(
        r.dir.path(),
        "lib.rs",
        "fn add(a: i32, b: i32) -> i32 {\n    a + b + 0\n}\n",
        &["later rewrite"],
    );
    let fake = Fake::new(Behaviour::Fail);
    let proved = r.prove(&fake, 1).expect("fallback");
    assert_eq!(proved.outcome, Some(BeforeOutcome::RevertConflict));
    assert_eq!(proved.tier, Some(RegressionTier::Added));
    assert!(proved.detail.contains("lib.rs"), "{}", proved.detail);
    assert_eq!(fake.runs.borrow().len(), 1, "only the tip ran");
}

#[test]
fn a_ticket_with_no_non_test_hunk_has_no_fix() {
    // frob:tests crates/frob-evidence/src/commit/prove.rs::prove_with
    let r = rig(false);
    let fake = Fake::new(Behaviour::Fail);
    let e = r.prove(&fake, 1).expect_err("no fix");
    assert_eq!(code(&e), "E-EVIDENCE-REGRESSION-NO-FIX", "{e}");
    assert!(fake.runs.borrow().is_empty(), "nothing ran");
    assert_eq!(r.records(), 0);
}

#[test]
fn repeat_runs_the_tip_every_time_and_stops_a_failing_before_tree_at_its_first_failure() {
    // frob:tests crates/frob-evidence/src/commit/prove.rs::prove_with
    let r = rig(true);
    let fake = Fake::new(Behaviour::Fail);
    let proved = r.prove(&fake, 3).expect("proved");
    assert_eq!(*fake.runs.borrow(), vec![true, true, true, false]);
    assert_eq!(proved.before_runs, (1, 1));
}

#[test]
fn repeat_runs_a_before_tree_that_never_fails_on_every_repeat() {
    // frob:tests crates/frob-evidence/src/commit/prove.rs::prove_with
    let r = rig(true);
    let fake = Fake::new(Behaviour::Pass);
    let e = r.prove(&fake, 3).expect_err("never fails");
    assert_eq!(code(&e), "E-EVIDENCE-REGRESSION-PASSES-BEFORE", "{e}");
    assert_eq!(fake.runs.borrow().len(), 6, "three runs on each tree");
}

#[test]
fn the_checkout_is_removed_when_the_runner_fails() {
    // frob:tests crates/frob-evidence/src/commit/prove.rs::Checkout
    let r = rig(true);
    let e = r
        .prove(&Fake::new(Behaviour::Error), 1)
        .expect_err("runner died");
    assert!(e.to_string().contains("runner died"), "{e}");
    assert_eq!(r.records(), 0);
    r.assert_clean();
}

#[test]
fn a_test_that_does_not_pass_at_the_tip_is_refused() {
    // frob:tests crates/frob-evidence/src/commit/prove.rs::prove_with
    struct Red;
    impl Measure for Red {
        fn measure_test(&self, _: &Path, _: &str) -> frob_evidence::Result<Capture> {
            Ok(Fake::cap(&[TEST], &[TEST], 100, "red"))
        }
    }
    let r = rig(true);
    let e = prove_with(&r.ws, r.id, &r.handle, &Rig::params(1, false), &Red)
        .expect_err("red at the tip");
    assert_eq!(code(&e), "E-EVIDENCE-REGRESSION-TIP", "{e}");
    r.assert_clean();
}

#[test]
fn a_dry_run_names_the_revert_and_runs_nothing() {
    // frob:tests crates/frob-evidence/src/commit/prove.rs::prove_with
    let r = rig(true);
    let fake = Fake::new(Behaviour::Fail);
    let proved = prove_with(&r.ws, r.id, &r.handle, &Rig::params(1, true), &fake).expect("dry run");
    assert_eq!(proved.files, vec!["lib.rs".to_owned()]);
    assert!(proved.tier.is_none() && proved.record.is_none());
    assert!(fake.runs.borrow().is_empty());
    assert_eq!(r.records(), 0);
    assert!(!r.checkout().exists());
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
mod audit {
    use super::*;
    use frob_evidence::commit::audit::{
        CODE_UNPROVEN, Candidate, Verdict, candidates, note, replay, replay_and_note, replay_with,
        sample_size, unproven_issues,
    };

    fn candidate(r: &Rig) -> Candidate {
        Candidate {
            id: r.id,
            handle: r.handle.clone(),
            test: TEST.to_owned(),
            provider: Provider::Nextest,
            event: "01EVENT".to_owned(),
        }
    }

    fn issues(r: &Rig) -> Vec<frob_ledger::doctor::Issue> {
        let events = r.ws.ledger.events(r.id).expect("events");
        unproven_issues(r.id, &events)
    }

    #[test]
    fn a_test_that_still_fails_without_the_fix_is_confirmed_and_leaves_a_clean_checkout() {
        let r = rig(true);
        let replay =
            replay_with(&r.ws, &candidate(&r), &Fake::new(Behaviour::Fail)).expect("replay");
        assert_eq!(replay.verdict, Verdict::Confirmed);
        assert_eq!(replay.outcome, Some(BeforeOutcome::Failed));
        assert!(note(&r.ws, &replay).expect("note"));
        assert!(issues(&r).is_empty());
        assert_eq!(r.records(), 0, "an audit writes no evidence record");
        assert!(!r.dir.path().join(".git/frob/audit-checkout").exists());
    }

    #[test]
    fn a_test_that_passes_without_the_fix_is_unproven_until_a_later_replay_confirms_it() {
        let r = rig(true);
        let replay =
            replay_with(&r.ws, &candidate(&r), &Fake::new(Behaviour::Pass)).expect("replay");
        assert_eq!(replay.verdict, Verdict::Unproven);
        assert!(note(&r.ws, &replay).expect("note"));
        let found = issues(&r);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].code, CODE_UNPROVEN);
        assert!(found[0].message.contains(TEST));
        let again =
            replay_with(&r.ws, &candidate(&r), &Fake::new(Behaviour::Fail)).expect("replay");
        note(&r.ws, &again).expect("note");
        assert!(issues(&r).is_empty(), "the newest replay decides");
    }

    fn closed_with_proof(r: &Rig) {
        r.prove(&Fake::new(Behaviour::Fail), 1).expect("prove");
        r.ws.ledger
            .close(r.id, Some(frob_ledger::model::Outcome::Done), None, &[])
            .expect("close");
    }

    #[test]
    fn candidates_are_the_newest_fails_before_proofs_of_closed_tickets() {
        // frob:tests crates/frob-evidence/src/commit/audit.rs::candidates
        let r = rig(true);
        assert!(
            candidates(&r.ws.ledger, 5).expect("open").is_empty(),
            "an open ticket is not audited"
        );
        closed_with_proof(&r);
        let found = candidates(&r.ws.ledger, 5).expect("closed");
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].id, found[0].test.as_str()), (r.id, TEST));
        assert_eq!(found[0].provider, Provider::Nextest);
        assert!(candidates(&r.ws.ledger, 0).expect("zero").is_empty());
    }

    #[test]
    fn a_closed_ticket_without_a_fails_before_record_is_not_a_candidate() {
        // frob:tests crates/frob-evidence/src/commit/audit.rs::candidates
        let r = rig(true);
        r.ws.ledger
            .close(r.id, Some(frob_ledger::model::Outcome::Done), None, &[])
            .expect("close");
        assert!(candidates(&r.ws.ledger, 5).expect("closed").is_empty());
    }

    #[test]
    fn what_cannot_be_measured_claims_nothing() {
        let r = rig(true);
        for behaviour in [Behaviour::NoBuild, Behaviour::Missing] {
            let replay = replay_with(&r.ws, &candidate(&r), &Fake::new(behaviour)).expect("replay");
            assert_eq!(replay.verdict, Verdict::Inconclusive);
            assert!(!note(&r.ws, &replay).expect("note"), "no note for it");
        }
        assert!(issues(&r).is_empty());
    }

    #[test]
    fn a_ticket_with_no_fix_in_this_checkout_is_inconclusive() {
        let r = rig(false);
        let fake = Fake::new(Behaviour::Pass);
        let replay = replay_with(&r.ws, &candidate(&r), &fake).expect("replay");
        assert_eq!(replay.verdict, Verdict::Inconclusive);
        assert!(fake.runs.borrow().is_empty(), "nothing ran");
    }

    // frob:ticket 01MB6WGSX1CNJ4WAM4EVN3G6XF
    #[test]
    fn the_audit_sample_is_read_from_the_base_ref() {
        // frob:tests crates/frob-evidence/src/commit/audit.rs::sample_size
        let r = rig(true);
        assert_eq!(sample_size(&r.ws).expect("default"), 5, "the default");
        commit_file(
            r.dir.path(),
            "frob.toml",
            "[tickets]\nref_mode = \"trunk\"\n\n[pm.evidence]\naudit_sample = 7\n",
            &["raise the sample"],
        );
        let ws =
            Workspace::open(r.dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("ws");
        assert_eq!(sample_size(&ws).expect("configured"), 7);
    }

    // frob:ticket 01MB6WGSX1CNJ4WAM4EVN3G6XF
    #[test]
    fn a_replay_that_cannot_run_is_inconclusive_and_carries_the_error() {
        // frob:tests crates/frob-evidence/src/commit/audit.rs::replay
        // frob:tests crates/frob-evidence/src/commit/audit.rs::replay_and_note
        let r = rig(true);
        let mut cand = candidate(&r);
        cand.id = "01ARZ3NDEKTSV4RRFFQ69G5FAV".parse().expect("other id");
        assert!(replay(&r.ws, &cand).is_err(), "no such ticket");
        let noted = replay_and_note(&r.ws, &cand);
        assert_eq!(noted.verdict, Verdict::Inconclusive);
        assert_eq!(noted.outcome, None);
        assert!(!noted.detail.is_empty(), "the error is carried");
        assert!(noted.tip.is_empty());
        assert_eq!(noted.candidate, cand);
        assert!(issues(&r).is_empty(), "no note for an inconclusive replay");
    }
}

// frob:ticket 01MB72PN09T5CBW3687M48MYX4
// frob:tests crates/frob-evidence/src/commit/prove.rs::prove
#[test]
fn a_dry_run_of_prove_reports_the_hunks_it_would_reverse_and_runs_nothing() {
    let r = rig(true);
    let proved = frob_evidence::commit::prove::prove(&r.ws, r.id, &r.handle, &Rig::params(1, true))
        .expect("dry run");
    assert_eq!(proved.files, vec!["lib.rs".to_owned()]);
    assert_eq!((proved.fix_hunks, proved.test_hunks), (1, 1));
    assert!(proved.tier.is_none() && proved.record.is_none() && proved.event.is_none());
    assert_eq!(proved.before_runs, (0, 0));
    assert_eq!(r.records(), 0, "nothing is recorded");
    assert!(!r.checkout().exists(), "no checkout is made");
}

// frob:ticket 01MB72PN09T5CBW3687M48MYX4
// frob:tests crates/frob-evidence/src/commit/prove.rs::prove
#[test]
fn prove_refuses_a_ticket_whose_commits_change_only_tests_before_running_anything() {
    let r = rig(false);
    let e = frob_evidence::commit::prove::prove(&r.ws, r.id, &r.handle, &Rig::params(1, false))
        .expect_err("no fix to reverse");
    assert_eq!(code(&e), "E-EVIDENCE-REGRESSION-NO-FIX", "{e}");
    assert!(e.to_string().contains(&r.handle), "{e}");
    assert_eq!(r.records(), 0);
    assert!(!r.checkout().exists());
}
