//! `frob claim restore ~X --reason TEXT`: put evicted work back as `ticket/<handle>` (`distributed-tickets.md` section 4.7).
//!
//! The decision is [`crate::evict::restore_plan`] and the push is
//! [`crate::evict::restore`]; this module gathers their inputs (the live
//! lease, the remote claim, the parked refs), maps every refusal to a coded
//! [`WorktreeError`], and records the restore as a `lease` op `restore` event.

// frob:ticket 01M5DN9Q57S88B7DQQH8BAXZ01

use frob_ledger::TicketId;
use frob_ledger::event::{EventBody, LeaseData, LeaseOp};
use gob_diagnostics::{Refusal, RefusalClass, RemedyCommand};

use crate::claim::{remote_claim, sync_settings};
use crate::error::WorktreeError;
use crate::evict::{RestoreOutcome, RestoreRefusal, parked_refs, restore, restore_plan};
use crate::work::Workspace;

/// Refusal code when someone re-claimed the ticket before the restore.
pub const E_RESTORE_TAKEN: &str = "E-RESTORE-TAKEN";

/// Refusal code when no parked work exists for the ticket.
pub const E_RESTORE_NOTHING: &str = "E-RESTORE-NOTHING";

/// Refusal code when the remote cannot be reached; a restore needs it online.
pub const E_RESTORE_OFFLINE: &str = "E-RESTORE-OFFLINE";

/// What a successful restore did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restored {
    /// Full ULID.
    pub id: TicketId,
    /// Handle with `~`.
    pub handle: String,
    /// The `parked/<handle>-<n>` branch the work came from.
    pub parked: String,
    /// The restored branch tip.
    pub tip: String,
}

/// The refusal for a [`RestoreRefusal`] on `handle`.
// frob:ticket 01M5JMG3QGMK2QGCTYQ5TB9ZM4
fn plan_refusal(why: RestoreRefusal, handle: &str) -> WorktreeError {
    match why {
        RestoreRefusal::EmptyReason => {
            WorktreeError::Usage("claim restore needs a non-empty --reason".to_owned())
        }
        RestoreRefusal::Taken(by) => WorktreeError::Refused(
            Refusal::new(
                E_RESTORE_TAKEN,
                RefusalClass::GuardNeedsAction,
                format!(
                    "{handle} was claimed again by {by}; it is too late to restore (once {by} hands it back, rerun `frob claim restore {handle} --reason <why>`)"
                ),
            )
            .with_command(
                RemedyCommand::new("frob", "ticket requeue")
                    .arg(handle)
                    .flag("reason", "<why>"),
            ),
        ),
        RestoreRefusal::NothingParked => WorktreeError::Refused(
            Refusal::new(
                E_RESTORE_NOTHING,
                RefusalClass::GuardNeedsAction,
                format!("{handle} has no parked work to restore"),
            )
            .with_command(RemedyCommand::new("frob", "work").arg(handle)),
        ),
    }
}

/// The refusal for an unreachable remote.
fn offline(handle: &str, why: &str) -> WorktreeError {
    WorktreeError::Refused(
        Refusal::new(
            E_RESTORE_OFFLINE,
            RefusalClass::GuardNeedsAction,
            format!("cannot restore {handle} offline: {why}"),
        )
        .with_command(
            RemedyCommand::new("frob", "claim restore")
                .arg(handle)
                .flag("reason", "<why>"),
        ),
    )
}

/// The `lease` op `restore` event body: `parked` came back as the ticket branch at `tip`, for `reason`.
pub(crate) fn restore_event(parked: &str, tip: &str, reason: &str) -> EventBody {
    EventBody::Lease(LeaseData {
        op: LeaseOp::Restore,
        holder: None,
        observed: None,
        parked: Some(parked.to_owned()),
        tip: Some(tip.to_owned()),
        idle_secs: None,
        window_secs: None,
        reason: Some(reason.to_owned()),
        clone_id: None,
        agent: None,
        branch: None,
    })
}

impl Workspace<'_> {
    /// Restore the newest parked work of `ticket` as `ticket/<handle>` on the remote and note it on the ticket.
    ///
    /// # Errors
    /// A usage error without a reason; [`E_RESTORE_TAKEN`], [`E_RESTORE_NOTHING`]
    /// and [`E_RESTORE_OFFLINE`] refusals; ledger, lease and git failures.
    // frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
    pub fn restore_claim(&self, ticket: &str, reason: &str) -> Result<Restored, WorktreeError> {
        let id = self.ledger.resolve(ticket)?;
        let handle = self.ledger.show(id)?.summary.handle;
        let bare = handle.trim_start_matches('~');
        let repo = self.ledger.repo();
        let (remote, timeout) = sync_settings(repo);
        let other = self.leases.live_lease(id)?.map(|l| l.holder.actor);
        let present = remote_claim(repo, &remote, &format!("ticket/{bare}"), timeout)?
            .map_err(|why| offline(&handle, &why))?
            .is_some();
        let parked =
            parked_refs(repo, &remote, bare, timeout)?.map_err(|why| offline(&handle, &why))?;
        let name = restore_plan(reason, other.as_deref(), present, &parked, bare)
            .map_err(|why| plan_refusal(why, &handle))?;
        let outcome = restore(repo, bare, &name)?;
        self.note_restored(outcome, id, handle, (name, reason))
    }

    // frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
    /// Record a finished restore on the ticket, or refuse when another clone won or the remote is offline.
    fn note_restored(
        &self,
        outcome: RestoreOutcome,
        id: TicketId,
        handle: String,
        (name, reason): (String, &str),
    ) -> Result<Restored, WorktreeError> {
        match outcome {
            RestoreOutcome::Restored { tip } => {
                self.ledger.append(id, restore_event(&name, &tip, reason))?;
                tracing::info!(ticket = %id, parked = %name, "claim restored and recorded");
                Ok(Restored {
                    id,
                    handle,
                    parked: name,
                    tip,
                })
            }
            RestoreOutcome::Taken => Err(plan_refusal(
                RestoreRefusal::Taken("another clone".to_owned()),
                &handle,
            )),
            RestoreOutcome::Offline(why) => Err(offline(&handle, &why)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-worktree/src/claim_restore.rs::plan_refusal
    #[test]
    fn refusals_carry_their_codes() {
        let code = |why| match plan_refusal(why, "~X") {
            WorktreeError::Refused(r) => r.code.clone(),
            other => other.to_string(),
        };
        assert_eq!(code(RestoreRefusal::NothingParked), E_RESTORE_NOTHING);
        assert_eq!(code(RestoreRefusal::Taken("b".into())), E_RESTORE_TAKEN);
        assert!(code(RestoreRefusal::EmptyReason).starts_with("usage:"));
    }

    // frob:tests crates/frob-worktree/src/claim_restore.rs::plan_refusal
    #[test]
    fn taken_remedy_names_only_real_commands() {
        let WorktreeError::Refused(r) = plan_refusal(RestoreRefusal::Taken("b".into()), "~X")
        else {
            panic!("not a refusal");
        };
        let remedy = r.remedy.clone().unwrap_or_default();
        assert!(
            remedy.contains("frob ticket requeue ~X --reason"),
            "{remedy}"
        );
        assert!(r.next_command.is_some());
        assert!(r.message.contains("frob claim restore ~X"), "{}", r.message);
        assert!(!remedy.contains("--from"), "{remedy}");
    }

    // frob:tests crates/frob-worktree/src/claim_restore.rs::restore_event
    #[test]
    fn restore_event_names_source_tip_and_reason() {
        let EventBody::Lease(d) = restore_event("parked/X-1", "abc", "oops") else {
            panic!("not a lease event");
        };
        assert_eq!(d.op, LeaseOp::Restore);
        assert_eq!(d.parked.as_deref(), Some("parked/X-1"));
        assert_eq!(d.tip.as_deref(), Some("abc"));
        assert_eq!(d.reason.as_deref(), Some("oops"));
    }
}
