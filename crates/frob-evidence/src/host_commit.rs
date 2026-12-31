//! The `commit` record host land writes for a ticket it just recorded as landed (evidence-classes.md section 11, EC6).
// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS

use frob_ledger::{EventId, TicketId};
use frob_pm::PmConfig;

use crate::class_low::ClassFloors;
use crate::error::{EvidenceError, Result};
use crate::record::Provider;
use crate::workspace::Workspace;

// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
/// Whether ticket `id` already has a `commit` record.
fn has_commit_record(ws: &Workspace, id: TicketId) -> Result<bool> {
    Ok(crate::events::list(&ws.ledger, id)?
        .iter()
        .any(|s| s.record.provider == Provider::Commit))
}

// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
/// The criteria a `commit` record written for ticket `id` now would be bound to: the one rule host land and the backfill plan share.
fn landed_accepts(ws: &Workspace, id: TicketId) -> Result<Vec<usize>> {
    let pm = PmConfig::load(&ws.root).map_err(|e| EvidenceError::Config(e.to_string()))?;
    let max = crate::done::landed_max_points(&ws.root, &ws.ledger.config().ref_name, &pm);
    let front = ws.ledger.show(id)?.ticket.front;
    Ok(ClassFloors::read(&ws.ledger, id, max)?.landed_criteria(&front))
}

// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
/// Write the `commit` record of ticket `id` at its `land` commit (checks L1 to L5), bound to every criterion `landed` may meet; `None` when it already has one or no criterion can be met that way.
///
/// The record is never a waiver: a ticket whose other criteria need more stays open and the close guard names them.
///
/// # Errors
///
/// The L1 to L5 refusals of [`crate::commit::record`], ledger and config failures.
pub fn write_for_land(ws: &Workspace, id: TicketId, handle: &str) -> Result<Option<EventId>> {
    if has_commit_record(ws, id)? {
        return Ok(None);
    }
    let accepts = landed_accepts(ws, id)?;
    if accepts.is_empty() {
        tracing::info!(handle, "no criterion a commit can meet; no commit record");
        return Ok(None);
    }
    let record = crate::commit::record(ws, id, handle, "", &accepts)?;
    let appended = crate::events::append(&ws.ledger, id, &record)?;
    tracing::info!(handle, ?accepts, "host land wrote the commit record");
    Ok(Some(appended.event))
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// The criteria of ticket `id` (1-based, with text) a `commit` record cannot meet, and the class each needs; empty when `landed` is enough for all.
///
/// # Errors
///
/// Ledger and config failures.
pub fn needs_more(
    ws: &Workspace,
    id: TicketId,
) -> Result<Vec<(usize, String, crate::record::EvidenceClass)>> {
    let pm = PmConfig::load(&ws.root).map_err(|e| EvidenceError::Config(e.to_string()))?;
    let max = crate::done::landed_max_points(&ws.root, &ws.ledger.config().ref_name, &pm);
    let front = ws.ledger.show(id)?.ticket.front;
    Ok(ClassFloors::read(&ws.ledger, id, max)?.above_landed(&front))
}

/// What the evidence guard says about closing ticket `id` as `done`: its refusal, or `None`.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn guard_refusal(
    ws: &Workspace,
    id: TicketId,
) -> Result<Option<frob_ledger::guards::GuardFailure>> {
    use frob_ledger::guards::{CloseContext, CloseGuard};
    let shown = ws.ledger.show(id)?;
    let guard = crate::guard::EvidenceGuard::for_ticket(&ws.ledger, &ws.store, id)?;
    let cx = CloseContext {
        ticket: &shown.ticket,
        handle: &shown.summary.handle,
        outcome: Some(frob_ledger::model::Outcome::Done),
    };
    Ok(guard.check(&cx).err())
}

// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
/// What the real close guard for measured evidence ([`crate::guard::EvidenceGuard`]) says about ticket `id` as it stands, with a `done` outcome: `None` when it would let the close through.
///
/// It is the very guard `ticket close` and host land run, so a dry run that asks it classifies what the close will do. The `commit` record host land writes first counts as a record for the criteria it is bound to (the guard's own rule, unchanged here), so a ticket the guard refuses now is a gap only when no `commit` record can be written for it either.
///
/// # Errors
///
/// Ledger and git failures reading the ticket and its evidence.
pub fn measured_gap(
    ws: &Workspace,
    id: TicketId,
) -> Result<Option<frob_ledger::guards::GuardFailure>> {
    let refused = guard_refusal(ws, id)?;
    if refused.is_some() && !has_commit_record(ws, id)? && !landed_accepts(ws, id)?.is_empty() {
        return Ok(None);
    }
    Ok(refused)
}
