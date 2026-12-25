//! Candidate tests for `ticket backfill` (evidence-classes.md 5.6, slice EC10): the tests a ticket's commits added or
//! changed that pass in the newest stored run summary that holds the work.
//!
//! Read-only. The binding checks of `--from-summary` (S1, S4 and S5) decide which summary is used; the answer is a
//! list of test ids the author may confirm with `evidence add --from-summary`, which runs S2 and the tie check again.
//! With no stored summary that holds the work it refuses, saying how to write one.

use frob_ledger::TicketId;

use super::bind::{Request, candidate_commits, failed_ids, short, trusted_manifest};
use super::context;
use super::tie::{Diff, Reach, failed_reaching, landed, test_in_diff};
use crate::error::{EvidenceError, Result};
use crate::record::Provider;
use crate::summary::{self, Outcome};
use crate::workspace::Workspace;

/// Tests a summary shows passing that the ticket's commits added or changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    /// The commit the summary ran at.
    pub commit: String,
    /// The summary's source (`local`, `train` or `ci`).
    pub source: String,
    /// The runner the ids belong to.
    pub provider: Provider,
    /// Exact manifest ids, at most the cap, in manifest order.
    pub tests: Vec<String>,
    /// How many more matched beyond the cap.
    pub omitted: usize,
}

/// The runner a suite name starts with, `nextest` when it names none.
fn provider_of(suite: &str) -> Provider {
    suite
        .split('+')
        .find_map(|part| Provider::ALL.iter().copied().find(|p| p.as_str() == part))
        .unwrap_or(Provider::Nextest)
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// The tests ticket `id`'s commits added or changed that pass in the newest stored summary that holds them (checks S1, S4 and S5); `None` when no usable summary lists such a test.
///
/// # Errors
///
/// [`EvidenceError::Summary`] with `E-EVIDENCE-SUMMARY-MISSING` when no summary is stored (its remedy says how to write one), `-STALE`, `-SOURCE` or `-RED` when every stored one is refused; git failures.
pub fn suggest(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
    max_tests: usize,
    sources: &[String],
    graph: &dyn Reach,
) -> Result<Option<Suggestion>> {
    let ctx = context(ws, id)?;
    let ticket = landed(&ctx)?;
    let req = Request {
        provider: Provider::Nextest,
        filter: "",
        accepts: &[],
        from: None,
        max_tests,
        sources,
    };
    let commits = candidate_commits(ws, &ctx, handle, &req, &ticket.commits)?;
    let diff = Diff::parse(&ticket.patches.concat());
    let mut first: Option<EvidenceError> = None;
    for commit in &commits {
        for header in summary::find(&ws.store, commit).iter().rev() {
            let manifest = match trusted_manifest(ws, &ctx, header, sources) {
                Ok(m) => m,
                Err(e) => {
                    first.get_or_insert(e);
                    continue;
                }
            };
            let failed = failed_ids(&manifest);
            if !failed_reaching(&ctx, commit, &ticket, &failed, graph)?.is_empty() {
                first.get_or_insert_with(|| red(commit, handle));
                continue;
            }
            let mut tests: Vec<String> = manifest
                .iter()
                .filter(|(t, o)| *o == Outcome::Pass && test_in_diff(&diff, t))
                .map(|(t, _)| t.to_owned())
                .collect();
            if tests.is_empty() {
                continue;
            }
            let omitted = tests.len().saturating_sub(max_tests);
            tests.truncate(max_tests);
            return Ok(Some(Suggestion {
                commit: commit.clone(),
                source: header.source.as_str().to_owned(),
                provider: provider_of(&header.suite),
                tests,
                omitted,
            }));
        }
    }
    first.map_or(Ok(None), Err)
}

/// The refusal for a summary a failing test may reach.
fn red(commit: &str, handle: &str) -> EvidenceError {
    EvidenceError::Summary {
        code: "E-EVIDENCE-SUMMARY-RED",
        message: format!(
            "the run summary at {} has failing tests that may reach {handle}'s diff",
            short(commit)
        ),
        remedy: "fix the failing tests and record a fresh run: frob test run --all".to_owned(),
    }
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// [`suggest`] with the base's `[pm.evidence]` cap and summary sources and no selection graph, as `evidence add --from-summary` reads them.
///
/// # Errors
///
/// As [`suggest`].
pub fn suggest_configured(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
) -> Result<Option<Suggestion>> {
    let base = ws.ledger.config().ref_name.clone();
    let (max_tests, sources) = match frob_pm::PmConfig::load(&ws.root) {
        Ok(pm) => (
            crate::done::max_tests_per_criterion(&ws.root, &base, &pm),
            crate::done::summary_sources(&ws.root, &base, &pm),
        ),
        Err(_) => (
            50,
            vec!["local".to_owned(), "train".to_owned(), "ci".to_owned()],
        ),
    };
    suggest(ws, id, handle, max_tests, &sources, &super::tie::NoGraph)
}
