//! The bug rule, static half (`docs/design/frob/evidence-classes.md` section 4): a ticket of a type in
//! `[pm.evidence] regression_types` closes `fixed` or `done` only when a measured record offered for one of its
//! criteria names one regression test, by its exact id, at the tier `[pm.evidence] regression` asks.
//!
//! This slice checks tier `added` without running anything: the test is one of the record's executed tests, the record
//! passed, and the ticket's diff adds or changes the test (a new test file counts). `fails-before` (revert the fix and
//! watch the test fail) is a later slice; a record at that tier is accepted wherever `added` is asked, and where
//! `fails-before` is asked only such a record counts.

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS

use frob_ledger::guards::GuardFailure;
use frob_ledger::{EventId, Ledger, TicketId};

use super::tie::{Diff, branch_diffs, landed, test_in_diff};
use super::{Ctx, context_of};
use crate::error::{EvidenceError, Result};
use crate::record::{
    BeforeOutcome, EvidenceClass, EvidenceRecord, RegressionBlock, RegressionTier,
};
use crate::store::BlobStore;

/// Stable code of a bug or incident closed without a named regression test.
pub const CODE_REGRESSION_MISSING: &str = "E-DONE-REGRESSION-MISSING";

/// The kinds `--no-regression` takes: why no automated regression test is feasible.
pub const WAIVER_KINDS: [&str; 7] = [
    "ci",
    "infra",
    "docs",
    "flaky",
    "environment",
    "external",
    "not-reproducible",
];

/// The tier `[pm.evidence] regression` asks of a bug.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// No regression test is asked.
    Off,
    /// A test the ticket's diff adds or changes (static).
    Added,
    /// A test that also fails with the fix reverted.
    FailsBefore,
}

impl Ask {
    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    /// Read the config spelling; an unknown value asks for the strictest tier (unknown fails closed).
    #[must_use]
    pub fn parse(text: &str) -> Self {
        match text.trim() {
            "off" => Self::Off,
            "added" => Self::Added,
            "fails-before" => Self::FailsBefore,
            other => {
                tracing::warn!(
                    value = other,
                    "unknown [pm.evidence] regression; asking fails-before"
                );
                Self::FailsBefore
            }
        }
    }

    /// The config spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Added => "added",
            Self::FailsBefore => "fails-before",
        }
    }

    // frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
    /// Whether `block` meets this ask. `fallback` says whether `[pm.evidence] regression_fallback = "added"` lets a
    /// block `frob test prove` wrote at tier `added` stand in where the before tree could not be measured.
    fn met_by(self, block: &RegressionBlock, fallback: bool) -> bool {
        match self {
            Self::Off | Self::Added => true,
            Self::FailsBefore => match block.tier {
                RegressionTier::FailsBefore => {
                    block.patch.is_some()
                        && block
                            .before
                            .as_ref()
                            .is_some_and(|b| b.outcome == BeforeOutcome::Failed)
                }
                RegressionTier::Added => {
                    fallback
                        && block
                            .before
                            .as_ref()
                            .is_some_and(|b| b.outcome.unmeasurable())
                }
            },
        }
    }
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
/// The tier-`added` check of `test` as the regression test of ticket `id`, for `record` (add, close and land all run it).
///
/// # Errors
///
/// [`EvidenceError::RegressionNotInDiff`] when the record is not a passing measured record, `test` is not one of its
/// executed tests, or the ticket's diff neither adds nor changes it; git failures.
pub fn check_added(
    ledger: &Ledger,
    store: &BlobStore,
    id: TicketId,
    handle: &str,
    record: &EvidenceRecord,
    test: &str,
) -> Result<()> {
    let refuse = |why: String| EvidenceError::RegressionNotInDiff {
        handle: handle.to_owned(),
        test: test.to_owned(),
        why,
    };
    if record.class() != EvidenceClass::Measured || record.passed != Some(true) {
        return Err(refuse(
            "the record is not a passing measured run of tests, and a regression test must have run and passed on the tip".to_owned(),
        ));
    }
    let Some(names) = record.test_names(store) else {
        return Err(refuse(
            "the record's list of executed tests cannot be read, so the test cannot be checked"
                .to_owned(),
        ));
    };
    if !names.iter().any(|n| n == test) {
        let shown: Vec<&str> = names.iter().take(5).map(String::as_str).collect();
        return Err(refuse(format!(
            "it is not one of the record's executed tests; name one exactly as listed, e.g. {}",
            if shown.is_empty() {
                "(none)".to_owned()
            } else {
                shown.join(", ")
            }
        )));
    }
    let ctx = context_of(ledger, id)
        .map_err(|e| refuse(format!("the ticket's diff cannot be read: {e}")))?;
    let diff = ticket_diff(&ctx, record)?;
    if diff.is_empty() {
        return Err(refuse(
            "the ticket's diff is empty (no commit on the base names it, and the record's head adds nothing over the base), so no test is shown to be added by it".to_owned(),
        ));
    }
    if test_in_diff(&diff, test) {
        tracing::info!(handle, test, "regression test is in the ticket's diff");
        return Ok(());
    }
    Err(refuse(
        "the ticket's diff neither adds nor changes this test (a test that already existed shows nothing the ticket did); add a test for the bug in the ticket's own commits".to_owned(),
    ))
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
/// The ticket's diff as the tie check reads it: its commits on the base plus the record's head when that is on a branch.
fn ticket_diff(ctx: &Ctx<'_>, record: &EvidenceRecord) -> Result<Diff> {
    let landed = landed(ctx)?;
    let mut patch = landed.patches.concat();
    let head_on_branch = record
        .head
        .as_deref()
        .filter(|h| ctx.probe.repo.rev_parse(h).is_ok() && !ctx.on_base(h));
    if let Some((whole, _)) = head_on_branch
        .map(|h| branch_diffs(ctx, h))
        .transpose()?
        .flatten()
    {
        patch.push_str(&whole);
    }
    Ok(Diff::parse(&patch))
}

/// What the close guard found, worst last.
enum Found {
    /// A block that holds.
    Holds,
    /// Blocks exist but none holds: why the best one does not.
    Fails(String),
    /// No measured record names a regression test.
    NoBlock,
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
/// Judge every record of ticket `id` against `ask`.
fn judge_records(
    ledger: &Ledger,
    store: &BlobStore,
    id: TicketId,
    handle: &str,
    ask: Ask,
    fallback: bool,
) -> Result<Found> {
    let mut found = Found::NoBlock;
    for stored in crate::events::list(ledger, id)? {
        let record = &stored.record;
        let Some(block) = &record.regression else {
            continue;
        };
        let event: EventId = stored
            .event
            .parse()
            .map_err(|e: frob_ledger::id::ParseIdError| EvidenceError::Malformed(e.to_string()))?;
        let bound = ledger
            .criteria_now(id, event, &record.accepts)?
            .into_iter()
            .flatten()
            .next()
            .is_some();
        let why = if !bound {
            Some("it is offered for no criterion the ticket still has".to_owned())
        } else if !record.satisfies_close(store) || record.class() != EvidenceClass::Measured {
            Some("its record is not a passing, intact, measured run".to_owned())
        } else if !ask.met_by(block, fallback) {
            Some(format!(
                "its tier is `{}` but [pm.evidence] regression asks `{}` (run `frob test prove {handle} --test ID`, which proves the test fails on the before tree{})",
                block.tier.as_str(),
                ask.as_str(),
                if fallback {
                    ""
                } else {
                    "; regression_fallback = \"none\" leaves no static fallback"
                }
            ))
        } else if block.tier == RegressionTier::Added {
            check_added(ledger, store, id, handle, record, &block.test)
                .err()
                .map(|e| e.to_string())
        } else {
            None
        };
        match why {
            None => return Ok(Found::Holds),
            Some(w) => found = Found::Fails(format!("`{}`: {w}", block.test)),
        }
    }
    Ok(found)
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
/// The close-time verdict of the bug rule for ticket `id` of type `ty_name`: `E-DONE-REGRESSION-MISSING` when no record holds.
///
/// A store, ledger or git failure is a failure too: unknown fails closed.
#[must_use]
pub fn close_failure(
    ledger: &Ledger,
    store: Option<&BlobStore>,
    id: TicketId,
    handle: &str,
    ty_name: &str,
    ask: Ask,
) -> Option<GuardFailure> {
    close_failure_with(ledger, store, id, handle, ty_name, ask, true)
}

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
/// [`close_failure`] with `[pm.evidence] regression_fallback` read: `fallback` is true for `added`.
#[must_use]
pub fn close_failure_with(
    ledger: &Ledger,
    store: Option<&BlobStore>,
    id: TicketId,
    handle: &str,
    ty_name: &str,
    ask: Ask,
    fallback: bool,
) -> Option<GuardFailure> {
    let found = match store {
        Some(store) => judge_records(ledger, store, id, handle, ask, fallback),
        None => Err(EvidenceError::Malformed(
            "the evidence store could not be opened".to_owned(),
        )),
    };
    let detail = match found {
        Ok(Found::Holds) => return None,
        Ok(Found::NoBlock) => {
            "no measured record offered for a criterion names a regression test".to_owned()
        }
        Ok(Found::Fails(why)) => format!("the regression test named does not count: {why}"),
        Err(e) => format!("the evidence could not be read: {e}"),
    };
    Some(GuardFailure {
        code: CODE_REGRESSION_MISSING.to_owned(),
        message: format!(
            "closing {handle} needs a regression test: a {ty_name} ticket closes `fixed` or `done` only when a measured record bound to a criterion names one test that the ticket adds or changes and that passes (tier `{}`); {detail}",
            ask.as_str()
        ),
        remedy: Some(format!(
            "add a test that fails without the fix, run it, and name it (`frob test prove` runs it on the before tree and writes the record): frob ticket evidence add {handle} --provider nextest --ref 'test(=<exact test id>)' --accepts N --regression-test <exact test id> (frob test run lists the ids); \
             when no automated test is feasible, audited: frob ticket close {handle} --outcome fixed --no-regression KIND --reason TEXT, KIND one of {}; \
             or, if this is not a bug, frob ticket update {handle} --type task",
            WAIVER_KINDS.join(", ")
        )),
    })
}

/// The registry entries of the regression refusals: `frob explain CODE` prints them.
mod docs {
    macro_rules! doc {
        ($name:ident, $code:literal, $summary:literal, $next:literal) => {
            // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
            pub(super) const $name: gob_cli::ErrorDoc = gob_cli::ErrorDoc {
                code: $code,
                product: Some("frob"),
                summary: $summary,
                next: $next,
                topic: "tickets",
            };
        };
    }

    doc!(
        MISSING,
        "E-DONE-REGRESSION-MISSING",
        "A ticket whose type is in `[pm.evidence] regression_types` (default bug and incident) closes `fixed` or `done` only when a measured record offered for one of its criteria names one regression test (`--regression-test ID` on `ticket evidence add`) at the tier `[pm.evidence] regression` asks. Where no automated test is feasible, `--no-regression KIND --reason TEXT` waives it and is recorded.",
        "ticket evidence add <ticket> --provider nextest --ref <filter> --accepts <N> --regression-test <ID>"
    );
    doc!(
        NOT_IN_DIFF,
        "E-EVIDENCE-REGRESSION-NOT-IN-DIFF",
        "The test named with `--regression-test` is not one of the record's executed tests, the record did not pass, or the ticket's diff neither adds nor changes the test (tier `added`): a test that already existed shows nothing the ticket did.",
        "ticket evidence add <ticket> --provider nextest --ref <filter> --accepts <N> --regression-test <ID>"
    );

    gob_cli::error_docs!(MISSING, NOT_IN_DIFF);
}
