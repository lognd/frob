//! The `regression.patch` check of the train (`docs/design/frob/evidence-classes.md` 4.3 and 5.5): a fix edited after
//! `frob test prove` is proved again, so the newest `fails-before` block must still equal the fingerprint of the
//! ticket's non-test hunks. The train never builds a before tree (it holds `land.lock`); it only compares.

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA

use frob_ledger::{Ledger, TicketId};

use super::context_of;
use super::prove::fix_fingerprint;
use crate::error::{EvidenceError, Result};
use crate::record::RegressionTier;

/// The stable code of a `fails-before` proof whose fix changed after it ran.
pub const CODE_STALE: &str = "E-EVIDENCE-REGRESSION-STALE";

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The `regression.patch` the newest `fails-before` record of ticket `id` carries; `None` when no record has one.
fn proved_patch(ledger: &Ledger, id: TicketId) -> Result<Option<String>> {
    let mut newest = None;
    for stored in crate::events::list(ledger, id)? {
        let block = stored.record.regression;
        if let Some(b) = block.filter(|b| b.tier == RegressionTier::FailsBefore) {
            newest = Some(b.patch.unwrap_or_default());
        }
    }
    Ok(newest)
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
/// Refuse when the newest `fails-before` proof of ticket `id` no longer matches its non-test hunks as they stand at `tip`.
///
/// A ticket with no `fails-before` record passes: the bug rule's presence check (`E-DONE-REGRESSION-MISSING`) is a
/// separate guard. A proof whose stored patch is empty, or a tip whose hunks cannot be read, is stale: unknown fails closed.
///
/// # Errors
///
/// [`EvidenceError::Regression`] with `E-EVIDENCE-REGRESSION-STALE`; ledger and git failures.
pub fn check_unchanged(ledger: &Ledger, id: TicketId, handle: &str, tip: &str) -> Result<()> {
    let Some(proved) = proved_patch(ledger, id)? else {
        return Ok(());
    };
    let ctx = context_of(ledger, id)?;
    let now = fix_fingerprint(&ctx, tip)?;
    if now.as_deref() == Some(proved.as_str()) {
        return Ok(());
    }
    Err(stale_refusal(handle, tip))
}

/// The refusal that a ticket's fix changed after its regression test was proved.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn stale_refusal(handle: &str, tip: &str) -> EvidenceError {
    EvidenceError::Regression {
        code: CODE_STALE,
        message: format!(
            "{handle}'s non-test hunks at {} are not the ones its regression test was proved against (the fix changed after `frob test prove`, so the proof says nothing about it)",
            tip.chars().take(12).collect::<String>()
        ),
        remedy: format!("frob test prove {handle} --test <exact test id>"),
    }
}

/// The registry entry of `E-EVIDENCE-REGRESSION-STALE`: `frob explain CODE` prints it.
mod docs {
    // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
    pub(super) const STALE: gob_cli::ErrorDoc = gob_cli::ErrorDoc {
        code: "E-EVIDENCE-REGRESSION-STALE",
        product: Some("frob"),
        summary: "The ticket's fix was edited after `frob test prove` showed its regression test failing on the before tree: `regression.patch` no longer equals the fingerprint of the ticket's non-test hunks. The land train compares and never rebuilds; prove again.",
        next: "test prove <ticket> --test <ID>",
        topic: "tickets",
    };

    gob_cli::error_docs!(STALE);
}
