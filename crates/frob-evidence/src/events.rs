//! Evidence as ledger events: append and read `evidence` events of one ticket.
//!
//! The ledger owns the event kinds ([`frob_ledger::event::EventBody::Evidence`]
//! and `EvidenceBypass`) and [`Ledger::append`] writes, re-folds and commits;
//! this module only converts between [`EvidenceRecord`] and the event body.

use frob_ledger::event::{Event, EventBody, EvidenceBypassData, EvidenceData};
use frob_ledger::{Applied, EventId, Ledger, TicketId};
use gob_git::Oid;
use serde::Serialize;

use crate::attestation::escape_non_ascii;
use crate::error::{EvidenceError, Result};
use crate::record::EvidenceRecord;

/// The event `kind` of a measurement.
pub const KIND_EVIDENCE: &str = "evidence";
/// The event `kind` recording a `--no-evidence --reason` close bypass.
pub const KIND_BYPASS: &str = "evidence-bypass";

/// An evidence event read back from the ledger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct StoredEvidence {
    /// The event id.
    pub event: String,
    /// When the event was written.
    pub at: String,
    /// Who wrote it.
    pub actor: String,
    /// The record.
    pub record: EvidenceRecord,
}

/// A committed evidence event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appended {
    /// The new event's id.
    pub event: EventId,
    /// The ledger commit that holds it.
    pub commit: Oid,
}

/// Split a record into the ledger's `accepts` plus the record's remaining keys.
///
/// Public so any evidence target (a ticket, a milestone) writes the one record format.
///
/// # Errors
///
/// [`EvidenceError::Malformed`] when the record cannot be rendered as TOML.
pub fn to_data(record: &EvidenceRecord) -> Result<EvidenceData> {
    let mut table = toml::Table::try_from(record)
        .map_err(|e| EvidenceError::Malformed(format!("rendering the record: {e}")))?;
    table.remove("accepts");
    // An attestation's statement is a person's exact words and its digest is over them; it is escaped on render instead.
    let attestation = table.remove("attestation");
    ascii_table(&mut table);
    if let Some(a) = attestation {
        table.insert("attestation".to_owned(), a);
    }
    Ok(EvidenceData {
        accepts: record.accepts.clone(),
        record: table,
    })
}

/// Escape non-ASCII in every string of `table`, the backstop that keeps ledger event files ASCII.
fn ascii_table(table: &mut toml::Table) {
    for (_, value) in table.iter_mut() {
        ascii_value(value);
    }
}

fn ascii_value(value: &mut toml::Value) {
    match value {
        toml::Value::String(s) => *s = escape_non_ascii(s),
        toml::Value::Array(items) => items.iter_mut().for_each(ascii_value),
        toml::Value::Table(t) => ascii_table(t),
        _ => {}
    }
}

/// Rebuild the record an `evidence` event carries.
fn to_record(event: &Event, data: &EvidenceData) -> Result<EvidenceRecord> {
    record_from_data(&event.id.to_string(), data)
}

/// Rebuild the record of evidence `data` carried by event `event` (named in errors only).
///
/// # Errors
///
/// [`EvidenceError::Malformed`] when the data does not parse as a record.
pub fn record_from_data(event: &str, data: &EvidenceData) -> Result<EvidenceRecord> {
    let mut table = data.record.clone();
    if !data.accepts.is_empty() {
        let accepts = data
            .accepts
            .iter()
            .map(|n| i64::try_from(*n).map(toml::Value::Integer))
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| EvidenceError::Malformed(format!("event {event}: {e}")))?;
        table.insert("accepts".to_owned(), toml::Value::Array(accepts));
    }
    table
        .try_into()
        .map_err(|e: toml::de::Error| EvidenceError::Malformed(format!("event {event}: {e}")))
}

fn appended(applied: &Applied, what: &str) -> Result<Appended> {
    let event = applied
        .events
        .first()
        .copied()
        .ok_or_else(|| EvidenceError::Malformed(format!("the {what} event was not written")))?;
    let commit = applied
        .commit
        .ok_or_else(|| EvidenceError::Malformed(format!("the {what} event was not committed")))?;
    tracing::info!(event = %event, commit = %commit, what, "evidence event committed");
    Ok(Appended { event, commit })
}

/// Append `record` to ticket `id` as an `evidence` event.
///
/// # Errors
///
/// Ledger lookup (`E-TICKET-NOT-FOUND`), fold, git or format failures.
pub fn append(ledger: &Ledger, id: TicketId, record: &EvidenceRecord) -> Result<Appended> {
    let applied = ledger.append(id, EventBody::Evidence(to_data(record)?))?;
    appended(&applied, KIND_EVIDENCE)
}

/// Record that closing `id` bypassed the evidence guard, with the reason given.
///
/// # Errors
///
/// As [`append`].
pub fn append_bypass(ledger: &Ledger, id: TicketId, reason: &str) -> Result<Appended> {
    append_scoped_bypass(ledger, id, reason, None, None)
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
/// Record a bypass with its `scope` (`regression`) and the `kind` the waiver gave.
///
/// # Errors
///
/// As [`append`].
pub fn append_scoped_bypass(
    ledger: &Ledger,
    id: TicketId,
    reason: &str,
    scope: Option<&str>,
    kind: Option<&str>,
) -> Result<Appended> {
    let body = EventBody::EvidenceBypass(EvidenceBypassData {
        reason: reason.to_owned(),
        scope: scope.map(str::to_owned),
        waiver: kind.map(str::to_owned),
        reviewer: None,
        subject: None,
        verdict: None,
    });
    let applied = ledger.append(id, body)?;
    appended(&applied, KIND_BYPASS)
}

/// A reviewer agent's verdict on a waiver, as the `evidence-bypass` event that holds it.
#[derive(Debug, Clone)]
pub struct Review {
    /// `regression-review` or `evidence-review`: never a scope a close counts as a waiver.
    pub scope: String,
    /// The `--no-regression` kind the waiver names.
    pub kind: Option<String>,
    /// The waiver's reason.
    pub reason: String,
    /// The reviewer, `agent:NAME`.
    pub reviewer: String,
    /// The digest of the claim the verdict covers.
    pub subject: String,
    /// The verdict document, ASCII-escaped.
    pub verdict: String,
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// Record a reviewer's verdict on a waiver.
///
/// # Errors
///
/// As [`append`].
pub fn append_review(ledger: &Ledger, id: TicketId, review: &Review) -> Result<Appended> {
    let body = EventBody::EvidenceBypass(EvidenceBypassData {
        reason: review.reason.clone(),
        scope: Some(review.scope.clone()),
        waiver: review.kind.clone(),
        reviewer: Some(review.reviewer.clone()),
        subject: Some(review.subject.clone()),
        verdict: Some(review.verdict.clone()),
    });
    let applied = ledger.append(id, body)?;
    appended(&applied, KIND_BYPASS)
}

/// Every evidence event of ticket `id` at the ledger tip, in fold order.
///
/// # Errors
///
/// Ledger, git or format failures; an evidence event whose body does not parse is an error.
pub fn list(ledger: &Ledger, id: TicketId) -> Result<Vec<StoredEvidence>> {
    let mut out = Vec::new();
    for event in ledger.events(id)? {
        let EventBody::Evidence(data) = &event.body else {
            continue;
        };
        let record = to_record(&event, data)?;
        out.push(StoredEvidence {
            event: event.id.to_string(),
            at: event.at.to_string(),
            actor: event.actor,
            record,
        });
    }
    tracing::debug!(ticket = %id, count = out.len(), "evidence listed");
    Ok(out)
}
