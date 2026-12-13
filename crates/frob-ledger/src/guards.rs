//! Hook traits other crates implement: close guards and lease checks.

use crate::index::Summary;
use crate::model::{Category, Outcome, Ticket, TicketType};

/// What a close guard sees when a ticket would reach `done`.
#[derive(Debug)]
pub struct CloseContext<'a> {
    /// The ticket as it stands now.
    pub ticket: &'a Ticket,
    /// Its human handle (with `~`), for remedies.
    pub handle: &'a str,
    /// The outcome the caller asked for, if any.
    pub outcome: Option<Outcome>,
}

/// Why a guard refused: a stable code, a message and the exact fixing command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardFailure {
    /// Stable code such as `E-CLOSE-OUTCOME`.
    pub code: String,
    /// What is missing.
    pub message: String,
    /// The command that fixes it, when there is one.
    pub remedy: Option<String>,
}

/// A named predicate evaluated when a ticket would reach `done` (tickets.md section 3).
///
/// `frob-evidence` (T-0020) adds the evidence guard; the default set is
/// [`OutcomeGuard`] only.
pub trait CloseGuard {
    /// The guard's name as selected in `[tickets.guards]`.
    fn name(&self) -> &'static str;

    /// Allow the close or explain why not.
    ///
    /// # Errors
    ///
    /// A [`GuardFailure`] when the ticket may not reach `done` yet.
    fn check(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure>;
}

/// The default guard: a terminal ticket must carry an outcome.
#[derive(Debug, Clone, Copy, Default)]
pub struct OutcomeGuard;

impl CloseGuard for OutcomeGuard {
    fn name(&self) -> &'static str {
        "has_outcome"
    }

    // frob:ticket 01M9NNFE9K43CG4Z0897X3NJY1
    fn check(&self, cx: &CloseContext<'_>) -> Result<(), GuardFailure> {
        if cx.outcome.is_some() {
            return Ok(());
        }
        let outcome = suggested_outcome(cx.ticket.front.ty);
        let start = if cx.ticket.front.category == Category::Todo {
            format!(
                "; it is still todo, so run `frob work {}` first (evidence is recorded against a lease)",
                cx.handle
            )
        } else {
            String::new()
        };
        Err(GuardFailure {
            code: "E-CLOSE-OUTCOME".to_owned(),
            message: format!(
                "closing {} needs an outcome ({}){start}",
                cx.handle,
                Outcome::NAMES.join(", ")
            ),
            remedy: Some(format!(
                "frob ticket close {} --outcome {outcome}",
                cx.handle
            )),
        })
    }
}

/// The outcome a successful close of a `ty` ticket normally carries: a defect is `fixed`, the rest `done`.
// frob:ticket 01M9NNFE9K43CG4Z0897X3NJY1
// frob:ticket 01M9QFJY82D6M52RMP6WZB5TPA
#[must_use]
pub fn suggested_outcome(ty: TicketType) -> &'static str {
    match ty {
        TicketType::Bug | TicketType::Security => Outcome::Fixed.as_str(),
        _ => Outcome::Done.as_str(),
    }
}

/// The guards `close` evaluates when the caller passes none.
pub fn default_close_guards() -> Vec<Box<dyn CloseGuard>> {
    vec![Box::new(OutcomeGuard)]
}

/// Whether a ticket's scope is free of other leases; `doable` consults it.
///
/// `frob-lease` (T-0019) implements the real check; [`NoLeases`] passes everything.
pub trait LeaseCheck {
    /// True when no other holder's lease overlaps this ticket's scope.
    fn is_free(&self, ticket: &Summary, scope: &[String]) -> bool;

    /// The live claims by claimed ticket, so `doable` can hide what an epic claim covers (offline, from the local view).
    // frob:ticket 01M5DJ4K69T67D50C19B4NY6RM
    fn claims(&self) -> std::collections::HashMap<crate::id::TicketId, crate::claim_cover::Claim> {
        std::collections::HashMap::new()
    }
}

/// The default lease check: every ticket is free.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoLeases;

impl LeaseCheck for NoLeases {
    fn is_free(&self, _ticket: &Summary, _scope: &[String]) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9QFJY82D6M52RMP6WZB5TPA
    // frob:tests crates/frob-ledger/src/guards.rs::suggested_outcome
    #[test]
    fn defects_suggest_fixed_and_every_other_type_done() {
        assert_eq!(suggested_outcome(TicketType::Bug), "fixed");
        assert_eq!(suggested_outcome(TicketType::Security), "fixed");
        assert_eq!(suggested_outcome(TicketType::Task), "done");
    }
}
