//! `ticket evidence add --defer` and the train's resolution of it (`docs/design/frob/evidence-classes.md` 5.5).
//!
//! The author names the tests (provider, filter, criteria) and runs none: the record is `unmeasured` and `deferred`, so it
//! binds nothing and never satisfies a close. After the merge train has run the tests once on its candidate, each member's
//! pending deferred records are resolved against that run's manifest (S2, S5 and the tie check) and written as measured; a
//! member whose named test failed or did not run is red, with the names.

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA

use std::collections::BTreeMap;

use frob_ledger::{Ledger, TicketId};

use super::bind::{self, Request};
use crate::error::{EvidenceError, Result};
use crate::events::{self, StoredEvidence};
use crate::provider::{Capture, NonPassing, build_record};
use crate::record::{EvidenceRecord, Provider};
use crate::summary::{Header, Manifest};
use crate::workspace::Workspace;

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The `deferred` record of the tests `filter` will select: no test runs, nothing binds.
///
/// # Errors
///
/// [`EvidenceError::BadAccepts`] with no criterion named; `E-EVIDENCE-SUMMARY-TEST` for a filter the binder cannot read; blob store failures.
pub fn deferred_record(
    ws: &Workspace,
    handle: &str,
    provider: Provider,
    filter: &str,
    accepts: &[usize],
) -> Result<EvidenceRecord> {
    if accepts.is_empty() {
        return Err(EvidenceError::BadAccepts(format!(
            "--defer names the criteria the train will resolve: add --accepts N (or --accepts-all); frob ticket show {handle} lists them"
        )));
    }
    bind::check_filter(filter, handle)?;
    let capture = Capture {
        exit_code: None,
        passed: false,
        measured: false,
        tests: Vec::new(),
        failed_tests: Vec::new(),
        non_passing: NonPassing::default(),
        transcript: format!(
            "deferred to the merge train: {} {filter}\nno test was run; the train resolves this against its own run\n",
            provider.as_str()
        ),
    };
    let mut record = build_record(
        &ws.store,
        &ws.scrub(),
        provider,
        filter,
        &capture,
        accepts,
        ws.ledger.clock().now(),
    )?;
    record.head = crate::guard::head_of(ws.ledger.repo());
    record.deferred = true;
    tracing::info!(handle, filter, "evidence deferred to the train");
    Ok(record)
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The deferred records still waiting: each is the newest record of at least one criterion it names.
///
/// # Errors
///
/// Ledger and format failures reading the events.
pub fn pending(ledger: &Ledger, id: TicketId) -> Result<Vec<StoredEvidence>> {
    let all = events::list(ledger, id)?;
    let mut newest: BTreeMap<usize, usize> = BTreeMap::new();
    for (i, stored) in all.iter().enumerate() {
        for &c in &stored.record.accepts {
            newest.insert(c, i);
        }
    }
    Ok(all
        .into_iter()
        .enumerate()
        .filter(|(i, s)| {
            s.record.deferred && s.record.accepts.iter().any(|c| newest.get(c) == Some(i))
        })
        .map(|(_, s)| s)
        .collect())
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The provider and filter of every pending deferred record: what the train must run for this ticket.
///
/// # Errors
///
/// As [`pending`].
pub fn pending_filters(ledger: &Ledger, id: TicketId) -> Result<Vec<(Provider, String)>> {
    Ok(pending(ledger, id)?
        .into_iter()
        .map(|s| (s.record.provider, s.record.reference))
        .collect())
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The nextest filterset the train runs for `filters` (see [`pending_filters`]).
///
/// # Errors
///
/// The reason a filter cannot be read, as text.
pub fn nextest_expression(filters: &[String]) -> std::result::Result<String, String> {
    bind::nextest_expression(filters)
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// S4 for the train's run: the tests that failed in `manifest` and that no member's `filters` name (fail closed).
#[must_use]
pub fn unnamed_failures(manifest: &Manifest, filters: &[String]) -> Vec<String> {
    bind::unnamed_failures(manifest, filters)
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The criteria (1-based, numbered now) a pending deferred record is waiting to bind: what enqueue admits as promised.
///
/// # Errors
///
/// As [`pending`].
pub fn deferred_criteria(ledger: &Ledger, id: TicketId) -> Result<Vec<usize>> {
    let mut out = Vec::new();
    for stored in pending(ledger, id)? {
        let event: frob_ledger::EventId = stored
            .event
            .parse()
            .map_err(|e: frob_ledger::id::ParseIdError| EvidenceError::Malformed(e.to_string()))?;
        out.extend(
            ledger
                .criteria_now(id, event, &stored.record.accepts)?
                .into_iter()
                .flatten(),
        );
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

/// The train's one run, as a member's deferred records see it.
#[derive(Debug, Clone)]
pub struct TrainRun<'a> {
    /// The run summary header (source `train`, commit the candidate).
    pub header: &'a Header,
    /// Its manifest.
    pub manifest: &'a Manifest,
    /// `[pm.evidence] summary_sources`.
    pub sources: &'a [String],
    /// `[pm.evidence] max_tests_per_criterion`.
    pub max_tests: usize,
    /// The train run id, written into each record's `[summary]` block.
    pub run_id: &'a str,
}

/// A member the train run does not show green: the test names and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Red {
    /// The named tests that failed, were skipped or did not run (or the filter that could not be read).
    pub tests: Vec<String>,
    /// The sentence `E-LAND-CHECK-RED` carries.
    pub message: String,
}

/// What resolving one member's deferred records did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// The member had nothing deferred.
    Nothing,
    /// This many deferred records were written as measured.
    Resolved(usize),
    /// A named test failed or did not run; nothing was written.
    Red(Red),
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The train's run summary must come from a source `[pm.evidence] summary_sources` lists, or `handle`'s deferred evidence cannot bind.
fn check_source(run: &TrainRun<'_>, handle: &str) -> Result<()> {
    let source = run.header.source.as_str();
    if run.sources.iter().any(|s| s == source) {
        return Ok(());
    }
    Err(EvidenceError::Summary {
        code: "E-EVIDENCE-SUMMARY-SOURCE",
        message: format!(
            "the train's run summary has source `{source}`, which [pm.evidence] summary_sources ({}) does not list, so {handle}'s deferred evidence cannot bind",
            run.sources.join(", ")
        ),
        remedy: "add `train` to summary_sources in frob.toml on the base branch (a branch cannot widen it for itself)".to_owned(),
    })
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// `record` tied to the change, or the reason the member is red when it is unrelated or stale.
fn tie_or_red(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
    record: EvidenceRecord,
) -> Result<std::result::Result<EvidenceRecord, Red>> {
    match crate::verbs::tie_check(ws, id, handle, &record) {
        Ok(()) => Ok(Ok(record)),
        Err(e @ (EvidenceError::Unrelated { .. } | EvidenceError::StaleHead { .. })) => {
            Ok(Err(Red {
                tests: record.tests.clone(),
                message: e.to_string(),
            }))
        }
        Err(other) => Err(other),
    }
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// One pending record resolved against `run`: the measured record, or why the member is red.
fn resolve_one(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
    run: &TrainRun<'_>,
    pending: &EvidenceRecord,
) -> Result<std::result::Result<EvidenceRecord, Red>> {
    check_source(run, handle)?;
    let req = Request {
        provider: pending.provider,
        filter: &pending.reference,
        accepts: &pending.accepts,
        from: None,
        max_tests: run.max_tests,
        sources: run.sources,
    };
    let bound = bind::bind_manifest(ws, run.header, run.manifest, &req, handle);
    let mut record = match bound {
        Ok(r) => r,
        Err(EvidenceError::Summary { message, .. }) => {
            let tests = bind::shortfall(run.manifest, &pending.reference);
            return Ok(Err(Red { tests, message }));
        }
        Err(other) => return Err(other),
    };
    if let Some(block) = record.summary.as_mut() {
        block.run = Some(run.run_id.to_owned());
    }
    crate::design::stamp(ws, id, &mut record);
    tie_or_red(ws, id, handle, record)
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// Resolve every pending deferred record of ticket `id` against the train's `run`, writing measured records only when all hold.
///
/// # Errors
///
/// `E-EVIDENCE-SUMMARY-SOURCE` when the run's source is not a listed one; ledger, git and store failures. A red member is a
/// [`Verdict::Red`], not an error.
pub fn resolve_member(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
    run: &TrainRun<'_>,
) -> Result<Verdict> {
    let waiting = pending(&ws.ledger, id)?;
    if waiting.is_empty() {
        return Ok(Verdict::Nothing);
    }
    let mut records = Vec::new();
    let mut red: Vec<Red> = Vec::new();
    for stored in &waiting {
        match resolve_one(ws, id, handle, run, &stored.record)? {
            Ok(record) => records.push(record),
            Err(r) => red.push(r),
        }
    }
    if !red.is_empty() {
        let tests: Vec<String> = red.iter().flat_map(|r| r.tests.clone()).collect();
        let message = red
            .iter()
            .map(|r| r.message.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        return Ok(Verdict::Red(Red { tests, message }));
    }
    for record in &records {
        events::append(&ws.ledger, id, record)?;
    }
    tracing::info!(
        handle,
        resolved = records.len(),
        run = run.run_id,
        "deferred evidence resolved by the train"
    );
    Ok(Verdict::Resolved(records.len()))
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// `[pm.evidence]` `max_tests_per_criterion` and `summary_sources` as the base branch states them (every source when unreadable).
fn settings(ws: &Workspace) -> (usize, Vec<String>) {
    let base = ws.ledger.config().ref_name.clone();
    match frob_pm::PmConfig::load(&ws.root) {
        Ok(pm) => (
            crate::done::max_tests_per_criterion(&ws.root, &base, &pm),
            crate::done::summary_sources(&ws.root, &base, &pm),
        ),
        Err(_) => (
            50,
            vec!["local".to_owned(), "train".to_owned(), "ci".to_owned()],
        ),
    }
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The train's own run summary of `commit` (the candidate), when one is stored and readable.
fn train_summary(ws: &Workspace, commit: &str) -> Option<(Header, Manifest)> {
    let header = crate::summary::find(&ws.store, commit)
        .into_iter()
        .rev()
        .find(|h| h.source == crate::summary::Source::Train)?;
    match crate::summary::load(&ws.store, &header) {
        crate::summary::Loaded::Manifest(m) => Some((header, m)),
        crate::summary::Loaded::Unmeasured(_) => None,
    }
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// Resolve ticket `id`'s deferred records against the train's run summary of the candidate `commit`.
///
/// `None` when the member has deferred records but the train stored no readable summary for `commit`: the caller must keep the
/// member queued (unknown fails closed), never land it on a promise.
///
/// # Errors
///
/// As [`resolve_member`].
pub fn resolve_at_candidate(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
    commit: &str,
    run_id: &str,
) -> Result<Option<Verdict>> {
    if pending(&ws.ledger, id)?.is_empty() {
        return Ok(Some(Verdict::Nothing));
    }
    let Some((header, manifest)) = train_summary(ws, commit) else {
        return Ok(None);
    };
    let (max_tests, sources) = settings(ws);
    let run = TrainRun {
        header: &header,
        manifest: &manifest,
        sources: &sources,
        max_tests,
        run_id,
    };
    resolve_member(ws, id, handle, &run).map(Some)
}
