//! The creation gate of `ticket new`: a ticket states how it is accepted and where it sits.
//!
//! A new ticket must carry at least one acceptance criterion (types that claim no
//! change, and the `no-criteria` label, are exempt) and either a parent or an
//! explicit `--standalone --reason TEXT`. Epics are the roots of the tree and need
//! no parent. The gate is read only at creation, so existing tickets are never
//! re-judged. `FROB_TICKET_GATES=off` in the environment disables it and the start gate
//! (`frob_worktree::ready_gate`); test harnesses and migrations use it, and it is logged.

use frob_evidence::done::{criteria_required, criteria_waived};
use frob_ledger::model::TicketType;
use gob_cli::{CliError, Refusal, RefusalClass};

/// The label `--standalone` records on a ticket that has no parent.
pub const STANDALONE_LABEL: &str = "standalone";

/// The refusal code of a ticket created without criteria or a place in the tree.
pub const CODE: &str = "E-TICKET-NEW-INCOMPLETE";

/// What `ticket new` was asked to create, as far as the gate judges it.
#[derive(Debug, Clone, Copy)]
pub struct Shape<'a> {
    /// The ticket type.
    pub ty: TicketType,
    /// The `--acceptance` criteria.
    pub acceptance: &'a [String],
    /// The `--label` values.
    pub labels: &'a [String],
    /// Whether `--parent` was given.
    pub has_parent: bool,
    /// Whether `--standalone` was given.
    pub standalone: bool,
    /// The `--reason` text.
    pub reason: Option<&'a str>,
}

// frob:ticket 01MA2P3MG9DJQ2G7W84P5191G9
/// What is missing from `shape`, one phrase per gap; empty when the ticket may be created.
fn gaps(shape: &Shape<'_>) -> Vec<&'static str> {
    let mut gaps = Vec::new();
    let waived = criteria_waived(shape.labels);
    if criteria_required(shape.ty) && shape.acceptance.is_empty() && !waived {
        gaps.push("an acceptance criterion (--acceptance TEXT)");
    }
    let reasoned = shape.standalone && shape.reason.is_some_and(|r| !r.trim().is_empty());
    if shape.ty != TicketType::Epic && !shape.has_parent && !reasoned {
        gaps.push(
            "a parent (--parent TICKET, the epic it belongs under) or --no-parent --reason TEXT",
        );
    }
    gaps
}

// frob:ticket 01MA2P3MG9DJQ2G7W84P5191G9
/// Refuse a ticket that lacks criteria or a place in the tree; a `--standalone` without a reason is a usage error.
///
/// # Errors
///
/// `E-TICKET-NEW-INCOMPLETE` naming each gap and the form to retry with.
pub fn check(shape: &Shape<'_>) -> Result<(), CliError> {
    if shape.standalone && shape.has_parent {
        return Err(CliError::Usage(
            "--standalone and --parent are exclusive".to_owned(),
        ));
    }
    let gaps = gaps(shape);
    if gaps.is_empty() {
        return Ok(());
    }
    tracing::info!(gaps = gaps.len(), "ticket new refused: incomplete");
    let msg = format!("ticket new needs {}", gaps.join(" and "));
    let remedy = "retry with `--acceptance \"...\"` and `--parent TICKET`, or `--no-parent --reason \"why it has no parent\"` (alias of --standalone); chore, docs and epic tickets need no criteria, and the `no-criteria` label waives them";
    Err(Refusal::new(CODE, RefusalClass::GuardNeedsAction, msg)
        .with_remedy(remedy)
        .into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: &[String] = &[];

    fn shape(ty: TicketType, acceptance: &[String]) -> Shape<'_> {
        Shape {
            ty,
            acceptance,
            labels: NONE,
            has_parent: false,
            standalone: false,
            reason: None,
        }
    }

    // frob:tests crates/frob/src/ticket/new_gate.rs::check
    #[test]
    fn a_task_needs_criteria_and_a_parent() {
        let err = check(&shape(TicketType::Task, NONE)).expect_err("refused");
        let text = err.to_string();
        assert!(text.contains("acceptance criterion"), "{text}");
        assert!(text.contains("parent"), "{text}");
    }

    // frob:tests crates/frob/src/ticket/new_gate.rs::check
    #[test]
    fn criteria_and_a_parent_pass() {
        let ac = vec!["it works".to_owned()];
        let mut s = shape(TicketType::Task, &ac);
        s.has_parent = true;
        assert!(check(&s).is_ok());
    }

    // frob:tests crates/frob/src/ticket/new_gate.rs::check
    #[test]
    fn standalone_needs_a_reason_and_excludes_a_parent() {
        let ac = vec!["it works".to_owned()];
        let mut s = shape(TicketType::Task, &ac);
        s.standalone = true;
        assert!(check(&s).is_err(), "no reason");
        s.reason = Some("  ");
        assert!(check(&s).is_err(), "blank reason");
        s.reason = Some("a one-off migration");
        assert!(check(&s).is_ok());
        s.has_parent = true;
        assert!(matches!(check(&s), Err(CliError::Usage(_))));
    }

    // frob:tests crates/frob/src/ticket/new_gate.rs::check
    #[test]
    fn exempt_types_need_no_criteria() {
        let mut chore = shape(TicketType::Chore, NONE);
        chore.has_parent = true;
        assert!(check(&chore).is_ok());
        assert!(check(&shape(TicketType::Epic, NONE)).is_ok(), "epic roots");
    }

    // frob:tests crates/frob/src/ticket/new_gate.rs::check
    #[test]
    fn the_waiver_label_needs_no_criteria() {
        let labels = vec!["no-criteria".to_owned()];
        let mut task = shape(TicketType::Task, NONE);
        task.labels = &labels;
        task.has_parent = true;
        assert!(check(&task).is_ok());
    }
}
