//! The scheduled audit behind `frob test prove --audit` (`docs/design/frob/evidence-classes.md` 4.3).
//!
//! A clean runner replays a sample of recent `fails-before` records: with the ticket's non-test hunks reversed at the
//! checked-out tip, does the named test still fail? A replay that disagrees is written to the ticket as a comment
//! starting with [`MARKER`] and `ticket doctor` reports it as `E-DOCTOR-REGRESSION-UNPROVEN`. The audit reports and
//! reopens nothing, and writes no evidence record.

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M

use std::collections::BTreeSet;

use frob_ledger::doctor::Issue;
use frob_ledger::event::{Event, EventBody};
use frob_ledger::model::{Category, CommentSubtype};
use frob_ledger::{Ledger, TicketId};

use super::prove::{self, Checkout, Measure, Params, Runner};
use super::{context_of, revert};
use crate::done::guards_apply;
use crate::error::Result;
use crate::record::{BeforeOutcome, Provider, RegressionTier};
use crate::workspace::Workspace;

/// First word of the comment an audit replay leaves on its ticket.
pub const MARKER: &str = "frob-audit-replay:";

/// The code `ticket doctor` reports for a replay that found the test no longer failing on the before tree.
pub const CODE_UNPROVEN: &str = "E-DOCTOR-REGRESSION-UNPROVEN";

/// Runs of the test on the before tree per replay: it must fail at least once, so an intermittent bug is not accused.
pub const REPLAY_RUNS: u32 = 3;

/// What a replay concluded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The test failed on the before tree: the record stands.
    Confirmed,
    /// The test passed on the before tree every time: it does not detect the bug, whatever the record says.
    Unproven,
    /// The before tree could not be measured (no build, a hunk that does not reverse, a test not there, no fix reachable): nothing is claimed.
    Inconclusive,
}

impl Verdict {
    /// The spelling in the comment and the report.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::Unproven => "unproven",
            Self::Inconclusive => "inconclusive",
        }
    }
}

/// A `fails-before` record chosen for replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The ticket.
    pub id: TicketId,
    /// Its handle.
    pub handle: String,
    /// The regression test's exact id.
    pub test: String,
    /// The runner that ran it.
    pub provider: Provider,
    /// The evidence event holding the record.
    pub event: String,
}

/// The result of one replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replay {
    /// What was replayed.
    pub candidate: Candidate,
    /// The conclusion.
    pub verdict: Verdict,
    /// What the before tree showed (`None` when nothing was reversible).
    pub outcome: Option<BeforeOutcome>,
    /// Why nothing could be claimed, when it could not.
    pub detail: String,
    /// The commit the replay ran at.
    pub tip: String,
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
/// `[pm.evidence] audit_sample`, read from the base ref so a branch cannot turn its own audit off; a config that cannot be read audits nothing and says so.
///
/// # Errors
///
/// [`crate::EvidenceError::Config`] when the base ref's `frob.toml` is unreadable.
pub fn sample_size(ws: &Workspace) -> Result<usize> {
    let r = &ws.ledger.config().ref_name;
    let base = r.strip_prefix("refs/heads/").unwrap_or(r);
    let cfg = frob_pm::PmConfig::load_repo_wide(&ws.root, base)
        .map_err(|e| crate::EvidenceError::Config(e.to_string()))?;
    Ok(usize::try_from(cfg.evidence.audit_sample).unwrap_or(usize::MAX))
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
/// Replay one candidate and write the note; a replay that cannot run is an inconclusive replay carrying the error, so one broken ticket never hides the rest.
#[must_use]
pub fn replay_and_note(ws: &Workspace, cand: &Candidate) -> Replay {
    let replayed = replay(ws, cand).and_then(|r| note(ws, &r).map(|_| r));
    replayed.unwrap_or_else(|e| Replay {
        candidate: cand.clone(),
        verdict: Verdict::Inconclusive,
        outcome: None,
        detail: e.to_string(),
        tip: String::new(),
    })
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
/// The newest `fails-before` record of each of the newest closed tickets, at most `sample` of them (none when `sample` is 0).
///
/// # Errors
///
/// Ledger, git or format failures.
pub fn candidates(ledger: &Ledger, sample: usize) -> Result<Vec<Candidate>> {
    let mut out = Vec::new();
    if sample == 0 {
        return Ok(out);
    }
    let filter = frob_ledger::index::ListFilter {
        category: Some(Category::Done),
        ..Default::default()
    };
    let mut done: Vec<_> = ledger
        .list(&filter)?
        .into_iter()
        .filter(|s| guards_apply(s.outcome))
        .collect();
    done.sort_by_key(|s| std::cmp::Reverse(s.updated));
    for summary in done {
        if let Some(found) = newest_proof(ledger, summary.id, &summary.handle)? {
            out.push(found);
        }
        if out.len() >= sample {
            break;
        }
    }
    Ok(out)
}

/// The newest `fails-before` regression record of one ticket.
fn newest_proof(ledger: &Ledger, id: TicketId, handle: &str) -> Result<Option<Candidate>> {
    let mut found = None;
    for stored in crate::events::list(ledger, id)? {
        let r = &stored.record;
        let Some(block) = r.regression.as_ref() else {
            continue;
        };
        if block.tier == RegressionTier::FailsBefore
            && matches!(r.provider, Provider::Nextest | Provider::Pytest)
        {
            found = Some(Candidate {
                id,
                handle: handle.to_owned(),
                test: block.test.clone(),
                provider: r.provider,
                event: stored.event.clone(),
            });
        }
    }
    Ok(found)
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
/// Replay `cand` with the provider's own runner in the audit checkout's own target dir.
///
/// # Errors
///
/// As [`replay_with`].
pub fn replay(ws: &Workspace, cand: &Candidate) -> Result<Replay> {
    let target = ws
        .ledger
        .repo()
        .common_dir()
        .join("frob")
        .join("audit-target");
    let runner = Runner::new(ws, cand.provider, target);
    replay_with(ws, cand, &runner)
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
/// Reverse the ticket's non-test hunks at the checked-out tip in a throwaway worktree and run the test there.
///
/// # Errors
///
/// Ledger, git and runner failures. A ticket with nothing to reverse is an [`Verdict::Inconclusive`] replay, not an error.
pub fn replay_with(ws: &Workspace, cand: &Candidate, measure: &dyn Measure) -> Result<Replay> {
    let ctx = context_of(&ws.ledger, cand.id)?;
    let tip = ctx.probe.out(&["rev-parse", "HEAD"])?.trim().to_owned();
    let patches = prove::patches(&ctx, &tip)?;
    let plan = revert::plan(&patches, &|path| {
        ctx.probe.out(&["show", &format!("{tip}:{path}")]).ok()
    });
    let mut replay = Replay {
        candidate: cand.clone(),
        verdict: Verdict::Inconclusive,
        outcome: None,
        detail: String::new(),
        tip: tip.clone(),
    };
    if plan.non_test_hunks == 0 {
        replay.detail = format!(
            "no non-test hunk of {} is reachable from {} (the work is not in this checkout)",
            cand.handle,
            tip.chars().take(12).collect::<String>()
        );
        return Ok(replay);
    }
    let common = ws.ledger.repo().common_dir().join("frob");
    let checkout = Checkout::create(&ctx, common.join("audit-checkout"), &tip)?;
    let tree = checkout
        .git(&checkout.path, &["rev-parse", &format!("{tip}^{{tree}}")])?
        .trim()
        .to_owned();
    let params = Params {
        test: cand.test.clone(),
        provider: cand.provider,
        accepts: Vec::new(),
        repeat: REPLAY_RUNS,
        dry_run: false,
    };
    let mut proved = prove::Proved::empty(&tip);
    let before = prove::run_before(ws, &checkout, measure, &params, &plan, tree, &mut proved)?;
    drop(checkout);
    replay.outcome = Some(before.outcome);
    replay.detail = proved.detail;
    replay.verdict = match before.outcome {
        BeforeOutcome::Failed => Verdict::Confirmed,
        BeforeOutcome::Passed => Verdict::Unproven,
        _ => Verdict::Inconclusive,
    };
    tracing::info!(handle = %cand.handle, test = %cand.test, verdict = replay.verdict.as_str(), "audit replay finished");
    Ok(replay)
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
/// Write the replay to its ticket as a note, the record `ticket doctor` reads; an inconclusive replay writes nothing.
///
/// # Errors
///
/// Ledger failures.
pub fn note(ws: &Workspace, replay: &Replay) -> Result<bool> {
    if replay.verdict == Verdict::Inconclusive {
        return Ok(false);
    }
    let c = &replay.candidate;
    let outcome = replay.outcome.map_or("none", BeforeOutcome::as_str);
    let body = format!(
        "{MARKER} {} test={} before={outcome} record={} tip={}\n\nAudit replay of the `fails-before` record: with the ticket's non-test hunks reversed the test {}.",
        replay.verdict.as_str(),
        c.test,
        c.event,
        replay.tip.chars().take(12).collect::<String>(),
        if replay.verdict == Verdict::Confirmed {
            "still fails, so the record stands"
        } else {
            "passes, so it does not detect the bug"
        }
    );
    ws.ledger.comment(c.id, CommentSubtype::Note, &body)?;
    Ok(true)
}

/// The test and verdict an audit comment states, when `body` is one.
fn parse(body: &str) -> Option<(String, String)> {
    let first = body.lines().next()?.strip_prefix(MARKER)?.trim();
    let mut words = first.split_whitespace();
    let verdict = words.next()?.to_owned();
    let test = words.find_map(|w| w.strip_prefix("test="))?.to_owned();
    Some((test, verdict))
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
/// The newest audit replay verdict per test among `events`, in event order.
#[must_use]
pub fn latest_verdicts(events: &[Event]) -> std::collections::BTreeMap<String, String> {
    let mut newest = std::collections::BTreeMap::new();
    for event in events {
        if let EventBody::Comment(c) = &event.body
            && let Some((test, verdict)) = parse(&c.body)
        {
            newest.insert(test, verdict);
        }
    }
    newest
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
/// One `E-DOCTOR-REGRESSION-UNPROVEN` issue per test whose newest audit replay on this ticket was `unproven`; a later `confirmed` replay clears it.
#[must_use]
pub fn unproven_issues(ticket: TicketId, events: &[Event]) -> Vec<Issue> {
    let flagged: BTreeSet<_> = latest_verdicts(events)
        .into_iter()
        .filter(|(_, v)| v == Verdict::Unproven.as_str())
        .map(|(t, _)| t)
        .collect();
    flagged
        .into_iter()
        .map(|test| Issue {
            code: CODE_UNPROVEN.to_owned(),
            ticket,
            message: format!(
                "the scheduled audit replayed the regression test `{test}` with the ticket's non-test hunks reversed and it passed, so it may not detect the bug; run `frob test prove <ticket> --test {test}`, or write a test that fails without the fix"
            ),
        })
        .collect()
}

/// The registry entry of the doctor code: `frob explain E-DOCTOR-REGRESSION-UNPROVEN` prints it.
mod docs {
    // frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
    pub(super) const UNPROVEN: gob_cli::ErrorDoc = gob_cli::ErrorDoc {
        code: "E-DOCTOR-REGRESSION-UNPROVEN",
        product: Some("frob"),
        summary: "The scheduled audit (`frob test prove --audit`) replayed a `fails-before` regression test on a clean runner with the ticket's non-test hunks reversed, and the test passed: it may not detect the bug. The audit only reports; nothing is reopened. Rerun `frob test prove <ticket> --test ID` (a later confirming replay clears the issue), write a test that fails without the fix, or retire the claim with a reviewed waiver.",
        next: "test prove <ticket> --test <ID>",
        topic: "tickets",
    };

    gob_cli::error_docs!(UNPROVEN);
}
