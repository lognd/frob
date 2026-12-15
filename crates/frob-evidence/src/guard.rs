//! The close guard: code-changing tickets need measured evidence (tickets.md section 3 and 6).

use frob_ledger::guards::{CloseContext, CloseGuard, GuardFailure};
use frob_ledger::model::TicketType;
use frob_ledger::{Ledger, TicketId};

use crate::error::Result as EvResult;
use crate::events::{self, Appended};
use crate::record::EvidenceRecord;
use crate::store::BlobStore;

/// Stable code of the refusal.
pub const CODE_MISSING: &str = "E-EVIDENCE-MISSING";

/// Ticket types whose close needs evidence; docs, chores and epics do not.
pub const CODE_CHANGING: &[TicketType] = &[
    TicketType::Task,
    TicketType::Bug,
    TicketType::Security,
    TicketType::Story,
    TicketType::Incident,
    TicketType::Invariant,
];

// frob:ticket 01M5CW05SGKV3HDVCTTMAQT9TT
/// The full hex of `repo`'s `HEAD` commit, or `None` on an unborn branch.
pub fn head_of(repo: &gob_git::Repo) -> Option<String> {
    repo.head().ok()?.oid.map(|o| o.to_string())
}

// frob:ticket 01M92R0JZMJ13ZCDCEKYPT9S4K
/// The first 12 characters of `text`, cut on a character boundary (a ledger-supplied head may not be ASCII).
fn short(text: &str) -> String {
    text.chars().take(12).collect()
}

// frob:ticket 01M5CW05SGKV3HDVCTTMAQT9TT
// frob:ticket 01M92R0JZMJ13ZCDCEKYPT9S4K
/// One warning per record whose `head` is not an ancestor of `tip` (a force push or rebase after measuring).
///
/// Records without a `head` and heads the repository cannot resolve are skipped: only a provable non-ancestor warns.
/// A record that a later record of the same reference and criteria (`records` are oldest first) re-measured
/// on an ancestor of `tip` is superseded and does not warn: evidence re-added after a rebase is the fix.
// frob:ticket 01M9P4MSRGAG2JJV3XFM25NQAN
pub fn stale_head_warnings(
    repo: &gob_git::Repo,
    records: &[EvidenceRecord],
    tip: &str,
) -> Vec<String> {
    let ancestry: Vec<Option<bool>> = records
        .iter()
        .map(|r| {
            let head = r.head.as_deref()?;
            let measured = repo.rev_parse(head).ok()?;
            Some(repo.merge_base(head, tip).ok()? == Some(measured))
        })
        .collect();
    records
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            let head = r.head.as_deref()?;
            let ancestor = ancestry[i]?;
            tracing::debug!(reference = %r.reference, head, tip, ancestor, "evidence head checked");
            let superseded = (i + 1..records.len()).any(|j| {
                ancestry[j] == Some(true)
                    && records[j].reference == r.reference
                    && records[j].accepts == r.accepts
            });
            (!ancestor && !superseded).then(|| {
                format!(
                    "evidence `{}` measured {}, which is not an ancestor of {}; re-measure after the rebase or force push",
                    r.reference,
                    short(head),
                    short(tip)
                )
            })
        })
        .collect()
}

// frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
/// How many records count toward the close, the newest record per criterion deciding.
///
/// `records` are oldest first (fold order). A record offered for criteria (`accepts`) counts once for each
/// criterion on which it is the newest record and `ok` holds, so a later failing record overrides an earlier
/// pass; repeated criteria in `accepts` count once. A record offered for no criterion counts when `ok`.
///
/// The provider is deliberately not part of the rule: any measured, non-failing record from an allowed
/// provider (`command` included) can satisfy a criterion. Which provider a criterion needs is a review
/// decision, not a guard one, because `[evidence] allowed_tools` already bounds what `command` may run.
pub fn count_deciding(records: &[EvidenceRecord], ok: impl Fn(&EvidenceRecord) -> bool) -> usize {
    let mut newest: std::collections::BTreeMap<usize, bool> = std::collections::BTreeMap::new();
    let mut unscoped = 0;
    for r in records {
        let good = ok(r);
        if r.accepts.is_empty() {
            unscoped += usize::from(good);
        }
        for &c in &r.accepts {
            newest.insert(c, good);
        }
    }
    unscoped + newest.values().filter(|g| **g).count()
}

// frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
/// What the newest record says when it failed (its reference and exit code); `None` when it did not fail.
fn latest_failure(records: &[EvidenceRecord]) -> Option<String> {
    let last = records.last().filter(|r| r.passed == Some(false))?;
    Some(match last.exit_code {
        Some(code) => format!("`{}` exited {code}", last.reference),
        None => format!("`{}` did not pass", last.reference),
    })
}

// frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
/// The refusal text when no record counts because the latest one failed (the code stays `E-EVIDENCE-MISSING`).
fn failed_latest_message(handle: &str, ty: TicketType, failure: &str) -> String {
    format!(
        "closing {handle} ({ty}) has no passing evidence: the latest evidence record failed ({failure}), \
         so there is no measured passing record to count; fix the cause and re-run `frob test --base <ref>`, \
         or record a passing run with `frob ticket evidence add {handle} --provider nextest --ref <filter>`"
    )
}

/// Requires at least one measured, non-failing evidence record to close a code-changing ticket.
#[derive(Debug, Clone, Default)]
pub struct EvidenceGuard {
    measured: usize,
    bypass: Option<String>,
    latest_failed: Option<String>,
}

impl EvidenceGuard {
    /// A guard that has seen `records`, judging each against `store` (a missing blob does not count).
    pub fn from_records(records: &[EvidenceRecord], store: &BlobStore) -> Self {
        let measured = count_deciding(records, |r| r.satisfies_close(store));
        tracing::debug!(records = records.len(), measured, "evidence guard loaded");
        Self {
            measured,
            bypass: None,
            latest_failed: latest_failure(records),
        }
    }

    /// A guard loaded with the evidence events of ticket `id`.
    ///
    /// # Errors
    ///
    /// Ledger, git or format failures reading the events.
    pub fn for_ticket(ledger: &Ledger, store: &BlobStore, id: TicketId) -> EvResult<Self> {
        let records: Vec<EvidenceRecord> = events::list(ledger, id)?
            .into_iter()
            .map(|s| s.record)
            .collect();
        Ok(Self::from_records(&records, store))
    }

    /// Let the close through without evidence (`--no-evidence --reason <why>`).
    #[must_use]
    pub fn allow_bypass(mut self, reason: impl Into<String>) -> Self {
        let reason = reason.into();
        tracing::warn!(%reason, "evidence guard bypass requested");
        self.bypass = Some(reason);
        self
    }

    /// The bypass reason, when one was set.
    pub fn bypass_reason(&self) -> Option<&str> {
        self.bypass.as_deref()
    }

    /// How many measured records the guard counted.
    pub fn measured(&self) -> usize {
        self.measured
    }

    /// Write the bypass as an `evidence-bypass` event on `id`; `None` when no bypass was set.
    ///
    /// Call it once the close has succeeded so the audit trail matches what happened.
    ///
    /// # Errors
    ///
    /// Ledger, git or format failures.
    pub fn record_bypass(&self, ledger: &Ledger, id: TicketId) -> EvResult<Option<Appended>> {
        self.bypass
            .as_deref()
            .map(|reason| events::append_bypass(ledger, id, reason))
            .transpose()
    }
}

impl CloseGuard for EvidenceGuard {
    fn name(&self) -> &'static str {
        "has_evidence"
    }

    fn check(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        // frob:ticket 01M41KT4RMYMMP9SSFN8RZK7QV
        if !crate::done::guards_apply(cx.outcome) {
            return Ok(());
        }
        let ty = cx.ticket.front.ty;
        if !CODE_CHANGING.contains(&ty) {
            return Ok(());
        }
        if self.measured > 0 || self.bypass.is_some() {
            return Ok(());
        }
        // frob:ticket 01M9NNFE9K43CG4Z0897X3NJY1
        if cx.ticket.front.category == frob_ledger::model::Category::Todo {
            return Err(GuardFailure {
                code: CODE_MISSING.to_owned(),
                message: format!(
                    "closing {} ({ty}) needs a measured evidence record, and `frob test` records it against a lease; \
                     this ticket was never started, so run `frob work {}` first",
                    cx.handle, cx.handle
                ),
                remedy: Some(format!("frob work {}", cx.handle)),
            });
        }
        if let Some(failed) = &self.latest_failed {
            return Err(GuardFailure {
                code: CODE_MISSING.to_owned(),
                message: failed_latest_message(cx.handle, ty, failed),
                remedy: Some("frob test --base <ref>".to_owned()),
            });
        }
        Err(GuardFailure {
            code: CODE_MISSING.to_owned(),
            message: format!(
                "closing {} ({ty}) needs at least one measured evidence record; \
                 run `frob test --base <ref>` or `frob ticket evidence add {} --provider nextest --ref <filter>`",
                cx.handle, cx.handle
            ),
            remedy: Some("frob test --base <ref>".to_owned()),
        })
    }
}
