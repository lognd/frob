//! The start gate of `work` and `start`: a ticket must meet the definition of ready.
//!
//! `[pm] ready_requires` was judged only for cycle members, so a ticket outside any
//! cycle could be started with no criteria, points, scope or parent. This gate applies
//! it to every ticket that takes a fresh slot (re-entering a held ticket is never
//! re-judged), refusing `E-TICKET-NOT-READY` with the failed predicates named.
//! Two shapes are exempt where the predicate cannot apply: a chore, docs or custom ticket
//! states no criterion, and an epic needs no parent; the `no-criteria` and `standalone`
//! labels record the explicit waivers `ticket new` accepts.

// frob:ticket 01MA2P3MG9DJQ2G7W84P5191G9

use frob_ledger::model::{Frontmatter, TicketType};
use frob_pm::ReadyRequirement;
use frob_pm::legacy::cycle_plan::ready_failures;
use gob_diagnostics::{Refusal, RefusalClass};

use crate::error::WorktreeError;

/// The refusal code of starting a ticket that is not ready.
pub const CODE: &str = "E-TICKET-NOT-READY";

/// The environment switch that turns the creation and start gates off when set to `off`.
pub const ESCAPE_ENV: &str = "FROB_TICKET_GATES";

const NO_CRITERIA: &str = "no-criteria";
const STANDALONE: &str = "standalone";

// frob:ticket 01MA2P3MG9DJQ2G7W84P5191G9
/// The predicates of `required` that `front` fails and that its shape does not exempt.
#[must_use]
pub fn failures(front: &Frontmatter, required: &[ReadyRequirement]) -> Vec<ReadyRequirement> {
    let has = |label: &str| front.labels.iter().any(|l| l == label);
    let criteria_exempt = matches!(
        front.ty,
        TicketType::Chore | TicketType::Docs | TicketType::Epic | TicketType::Custom
    ) || has(NO_CRITERIA);
    let parent_exempt = front.ty == TicketType::Epic || has(STANDALONE);
    ready_failures(front, required)
        .into_iter()
        .filter(|r| match r {
            ReadyRequirement::Criteria => !criteria_exempt,
            ReadyRequirement::Parent => !parent_exempt,
            _ => true,
        })
        .collect()
}

// frob:ticket 01MA2P3MG9DJQ2G7W84P5191G9
/// Refuse to start `handle` while it fails any predicate of `required`.
///
/// # Errors
///
/// `E-TICKET-NOT-READY` naming each failed predicate and how to fix it.
pub fn check(
    handle: &str,
    front: &Frontmatter,
    required: &[ReadyRequirement],
) -> Result<(), WorktreeError> {
    let failed = failures(front, required);
    if failed.is_empty() {
        return Ok(());
    }
    let names: Vec<&str> = failed.iter().map(|r| r.as_str()).collect();
    tracing::info!(handle, failed = ?names, "work refused: ticket not ready");
    let msg = format!(
        "cannot start {handle}: it is not ready ({}). `[pm] ready_requires` applies to every ticket",
        names.join(", ")
    );
    let remedy = format!(
        "fix it with `frob ticket update {handle}` (--acceptance, --points, --scope, --parent), or label it `{NO_CRITERIA}` or `{STANDALONE}` where that is the truth"
    );
    Err(WorktreeError::Refused(
        Refusal::new(CODE, RefusalClass::GuardNeedsAction, msg).with_remedy(remedy),
    ))
}

// frob:ticket 01MA2P3MG9DJQ2G7W84P5191G9
/// Whether the environment turns the gates off (`FROB_TICKET_GATES=off`).
#[must_use]
pub fn gates_off(value: Option<&str>) -> bool {
    let off = value.is_some_and(|v| v.eq_ignore_ascii_case("off"));
    if off {
        tracing::warn!("{ESCAPE_ENV}=off: ticket gates are disabled");
    }
    off
}

#[cfg(test)]
mod tests {
    use super::*;
    use frob_ledger::TicketId;
    use frob_ledger::model::{Category, Class, Priority, Stamp};

    fn front(ty: TicketType, labels: &[&str]) -> Frontmatter {
        Frontmatter {
            id: TicketId::mint(),
            title: "t".into(),
            ty,
            flavour: None,
            category: Category::Todo,
            outcome: None,
            priority: Priority::Medium,
            class: Class::Standard,
            due: None,
            points: None,
            claim_idle_days: None,
            parent: None,
            reporter: "t".into(),
            assignee: None,
            created: Stamp::from_unix(1_790_000_000),
            updated: Stamp::from_unix(1_790_000_000),
            persona: None,
            capability: None,
            outcome_text: None,
            idempotency_key: None,
            aliases: vec![],
            implements: vec![],
            labels: labels.iter().map(|l| (*l).to_owned()).collect(),
            scope: vec![],
            links: vec![],
            acceptance: vec![],
        }
    }

    // frob:tests crates/frob-worktree/src/ready_gate.rs::check
    #[test]
    fn a_bare_task_fails_every_predicate_and_the_refusal_names_them() {
        let err = check(
            "~ABC",
            &front(TicketType::Task, &[]),
            &ReadyRequirement::ALL,
        )
        .expect_err("refused");
        let WorktreeError::Refused(r) = err else {
            panic!("not a refusal");
        };
        assert_eq!(r.code, CODE);
        for name in ["criteria", "points", "scope", "parent"] {
            assert!(r.message.contains(name), "{}", r.message);
        }
    }

    // frob:tests crates/frob-worktree/src/ready_gate.rs::failures
    #[test]
    fn the_waiver_labels_and_exempt_types_drop_only_their_predicate() {
        let all = ReadyRequirement::ALL;
        let waived = failures(
            &front(TicketType::Task, &["no-criteria", "standalone"]),
            &all,
        );
        assert_eq!(
            waived,
            [ReadyRequirement::Points, ReadyRequirement::Scope],
            "points and scope stay required"
        );
        let chore = failures(&front(TicketType::Chore, &[]), &all);
        assert!(!chore.contains(&ReadyRequirement::Criteria));
        assert!(chore.contains(&ReadyRequirement::Parent));
    }

    // frob:tests crates/frob-worktree/src/ready_gate.rs::gates_off
    #[test]
    fn only_off_disables_the_gates() {
        assert!(gates_off(Some("off")));
        assert!(!gates_off(Some("1")));
        assert!(!gates_off(None));
    }
}
