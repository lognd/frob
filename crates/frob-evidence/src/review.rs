//! A reviewer agent attests a ticket criterion (`evidence-classes.md` section 4, checks A1 to A4).
//!
//! `ticket evidence add --provider attestation --review` goes through the one review path of
//! [`gob_review::review_packets`], the one `frob ack --review` and `grimble approve grants --review`
//! use: the reviewer is named and listed at the base ref, is none of the authors of the ticket's
//! files (A1), reads a packet frob builds from git objects (A3), and answers every question with a
//! cite checked byte for byte (A4). Any doubt writes nothing.

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT

use std::collections::BTreeMap;
use std::path::Path;

use frob_ledger::TicketId;
use gob_lock::Packet;

use crate::attestation::{Request, require_ascii, validate_facts};
use crate::commit::{Changes, of_ticket};
use crate::error::{EvidenceError, Result};
use crate::record::EvidenceRecord;
use crate::workspace::Workspace;

/// What a reviewer-agent attestation is asked for.
#[derive(Debug, Clone, Copy)]
pub struct Ask<'a> {
    /// The ticket's handle, for the packet.
    pub handle: &'a str,
    /// The ticket's acceptance criteria, in order.
    pub criteria: &'a [String],
    /// The statement, facts and 1-based criteria offered.
    pub request: &'a Request,
    /// `--reviewer NAME`, else the base ref's `[review] reviewer`.
    pub reviewer: Option<&'a str>,
    /// `--verdict FILE`: one verdict instead of the configured runner.
    pub verdict_file: Option<&'a Path>,
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// The packet one criterion's review reads: the criterion and statement as quoted author data, the
/// ticket's base diff, and the attestations already recorded.
fn packet(id: TicketId, ask: &Ask<'_>, n: usize, changes: &Changes) -> Packet {
    let criterion = ask.criteria.get(n - 1).cloned().unwrap_or_default();
    let mut fingerprint = blake3::Hasher::new();
    fingerprint.update(criterion.as_bytes());
    fingerprint.update(b"\0");
    fingerprint.update(changes.diff.as_bytes());
    Packet {
        class: "attestation".to_owned(),
        subject: format!("ticket {id} criterion {n}"),
        fingerprint: fingerprint.finalize().to_hex().to_string(),
        claim: BTreeMap::from([
            ("criterion".to_owned(), criterion),
            ("statement".to_owned(), ask.request.statement.clone()),
            ("facts".to_owned(), ask.request.facts.join("\n")),
        ]),
        derived: BTreeMap::from([
            ("ticket".to_owned(), ask.handle.to_owned()),
            ("commits".to_owned(), changes.commits.join(" ")),
        ]),
        diff: changes.diff.clone(),
        history: Vec::new(),
        probes: Vec::new(),
    }
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// One packet per offered criterion, keyed `criterion-N`.
fn packets(id: TicketId, ask: &Ask<'_>, changes: &Changes) -> BTreeMap<String, Packet> {
    ask.request
        .accepts
        .iter()
        .map(|&n| (format!("criterion-{n}"), packet(id, ask, n, changes)))
        .collect()
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// The request checks that need no git: criteria offered and exist, statement present and ASCII.
fn check_ask(ask: &Ask<'_>) -> Result<()> {
    let req = ask.request;
    if req.accepts.is_empty() {
        return Err(EvidenceError::BadAccepts(
            "--review judges the criteria you offer; add --accepts N (or --accepts-all)".to_owned(),
        ));
    }
    if req.statement.trim().is_empty() {
        return Err(EvidenceError::EmptyStatement);
    }
    require_ascii("statement", &req.statement)
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
fn no_changes(handle: &str) -> EvidenceError {
    EvidenceError::Review {
        code: "E-REVIEW-AUTHOR-UNKNOWN",
        message: format!(
            "no commit on the base branch names {handle}, so there is no change to review and no author to keep out of the review"
        ),
        remedy: format!(
            "land the work first (`frob land {handle}`), then rerun; for a ticket with nothing to review ask a person to attest"
        ),
    }
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
fn refused(r: gob_lock::ReviewRefusal) -> EvidenceError {
    EvidenceError::Review {
        code: r.code,
        message: r.message,
        remedy: r.remedy,
    }
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// Judge every packet through [`gob_review::review_packets`], then recheck that none moved meanwhile.
fn judge(
    ws: &Workspace,
    id: TicketId,
    ask: &Ask<'_>,
    changes: &Changes,
) -> Result<gob_review::Reviewed> {
    let cfg = gob_review::review_at_base(&ws.root);
    let listed = gob_review::reviewers_at_base(&ws.root);
    let asked = packets(id, ask, changes);
    let req = gob_review::Request {
        root: &ws.root,
        cfg: &cfg,
        name: ask
            .reviewer
            .map(str::to_owned)
            .or_else(|| cfg.reviewer.clone()),
        listed: &listed.names,
        base_ref: listed.base_ref.as_deref(),
        review: ask.verdict_file.is_none(),
        verdict_file: ask.verdict_file,
        reason: Some(&ask.request.statement),
        files: &changes.files,
        extra_stock: &["attest", "attestation"],
        keep_rejected: false,
    };
    let done = gob_review::review_packets(&req, &asked).map_err(refused)?;
    let again = of_ticket(ws, id)?;
    let now = packets(id, ask, &again)
        .into_iter()
        .map(|(k, p)| (k, p.subject_digest()))
        .collect();
    gob_review::recheck(&asked, &now).map_err(refused)?;
    Ok(done)
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// The passing record of the reviewer `done.principal`; the verdict documents ride in `inline` (ASCII-escaped).
fn record(
    ws: &Workspace,
    req: &Request,
    facts: Vec<String>,
    done: gob_review::Reviewed,
) -> EvidenceRecord {
    let mut record = crate::attestation::record_of(ws, done.principal, req, facts);
    let docs: Vec<String> = done.docs.into_values().collect();
    record.inline = Some(crate::attestation::escape_non_ascii(&docs.join("\n")));
    record
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// Record a reviewer agent's attestation of the criteria in `ask`; nothing is written unless every packet is approved.
///
/// # Errors
///
/// [`EvidenceError::Review`] with the `E-REVIEW-*` code of the shared review path (no runner, not
/// listed, the reviewer authored the change, rejected, void verdict, stale), or the checks on the
/// statement, facts and criteria.
pub fn attest_by_review(ws: &Workspace, id: TicketId, ask: &Ask<'_>) -> Result<EvidenceRecord> {
    check_ask(ask)?;
    if let Some(bad) = ask
        .request
        .accepts
        .iter()
        .find(|n| **n == 0 || **n > ask.criteria.len())
    {
        return Err(EvidenceError::BadAccepts(format!(
            "--accepts {bad} but {} has {} acceptance criteria (1-based)",
            ask.handle,
            ask.criteria.len()
        )));
    }
    let facts = validate_facts(ws, &ask.request.facts)?;
    let changes = of_ticket(ws, id)?;
    if changes.files.is_empty() {
        return Err(no_changes(ask.handle));
    }
    let done = judge(ws, id, ask, &changes)?;
    tracing::info!(reviewer = %done.principal, criteria = done.marks.len(), "reviewer attestation approved");
    Ok(record(ws, ask.request, facts, done))
}
