//! The close guard: code-changing tickets need measured evidence (tickets.md section 3 and 6).

use frob_ledger::guards::{CloseContext, CloseGuard, GuardFailure};
use frob_ledger::model::{Category, TicketType};
use frob_ledger::{Ledger, TicketId};
use gob_diagnostics::RemedyCommand;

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
pub(crate) fn count_deciding(
    records: &[EvidenceRecord],
    ok: impl Fn(&EvidenceRecord) -> bool,
) -> usize {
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
// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// The refusal text when no record counts because the latest one failed (the code stays `E-EVIDENCE-MISSING`).
fn failed_latest_message(handle: &str, ty: TicketType, failure: &str) -> String {
    format!(
        "run `{}` again once the cause is fixed: closing {handle} ({ty}) has no passing evidence, because the latest \
         evidence record failed ({failure}); or record a passing run with `{}`",
        test_command().render(),
        command_evidence(handle, true).render()
    )
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// The refusal text when the ticket has no evidence at all: `frob test run` first, and the line it prints when it selects nothing.
fn no_record_message(handle: &str, ty: TicketType) -> String {
    format!(
        "run `{}`: closing {handle} ({ty}) needs at least one measured evidence record; when it selects no tests, \
         record the check you ran with `{}`",
        test_command().render(),
        command_evidence(handle, true).render()
    )
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// The refusal text for a ticket that was never started: `frob work` first, since `frob test run` records against a lease.
fn never_started_message(handle: &str, ty: TicketType) -> String {
    format!(
        "run `frob work {handle}` first: closing {handle} ({ty}) needs a measured evidence record, and `frob test run` \
         records it against a lease, but this ticket was never started"
    )
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// `frob test run --base <ref>`: measure the change against its base and record the run.
pub fn test_command() -> RemedyCommand {
    RemedyCommand::new("frob", "test run").flag("base", "<ref>")
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// `frob ticket evidence add <handle> --provider command --ref <test-command>`: the way to record a check `frob test run`
/// cannot select, offered for every criterion when `accepts_all` (a ticket without criteria refuses `--accepts-all`).
pub fn command_evidence(handle: &str, accepts_all: bool) -> RemedyCommand {
    let add = RemedyCommand::new("frob", "ticket evidence add")
        .arg(handle)
        .flag("provider", "command")
        .flag("ref", "<test-command>");
    if accepts_all {
        add.switch("accepts-all")
    } else {
        add
    }
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// The command an `E-EVIDENCE-MISSING` refusal leads with for `handle` in `category`: `frob work` for a ticket
/// never started, else `frob test run --base <ref>`.
pub fn missing_next_command(handle: &str, category: Category) -> RemedyCommand {
    if category == Category::Todo {
        RemedyCommand::new("frob", "work").arg(handle)
    } else {
        test_command()
    }
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// The registry entry of [`CODE_MISSING`]: `frob explain E-EVIDENCE-MISSING` prints it.
pub const EVIDENCE_MISSING: gob_cli::ErrorDoc = gob_cli::ErrorDoc {
    code: CODE_MISSING,
    product: Some("frob"),
    summary: "A code-changing ticket has no measured passing evidence; the refusal leads with `frob work` for a ticket never started, else `frob test run`, and when `frob test run` selects nothing it prints the `frob ticket evidence add --provider command` line to run.",
    next: "test run --base <ref>",
    topic: "tickets",
};

gob_cli::error_docs!(EVIDENCE_MISSING);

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

    // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
    /// Count `n` deferred records as promised evidence: the merge train admits a member whose tests it will run itself.
    #[must_use]
    pub const fn admit_deferred(mut self, n: usize) -> Self {
        self.measured += n;
        self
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
        // frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
        let category = cx.ticket.front.category;
        let message = if category == Category::Todo {
            never_started_message(cx.handle, ty)
        } else if let Some(failed) = &self.latest_failed {
            failed_latest_message(cx.handle, ty, failed)
        } else {
            no_record_message(cx.handle, ty)
        };
        Err(GuardFailure {
            code: CODE_MISSING.to_owned(),
            message,
            remedy: Some(missing_next_command(cx.handle, category).render()),
        })
    }
}
