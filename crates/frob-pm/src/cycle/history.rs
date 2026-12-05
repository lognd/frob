//! What closed cycles delivered, read from the ledger: the one source of velocity and capacity inputs for the verbs and the PM rules.
// frob:ticket 01M4CT036SCVJMN2E3GHDTYDAJ

use std::collections::BTreeMap;

use frob_ledger::index::Summary;
use frob_ledger::model::{Category, Outcome};
use frob_ledger::{Ledger, TicketId};

use crate::cycle::lifecycle::{MemberFacts, MemberStatus};
use crate::cycle::velocity::{Delivery, delivery};
use crate::error::PmError;
use crate::event::{CycleEventData, CycleOp, PmBody, PmEvent};
use crate::model::{Cycle, ObjectId, ObjectKind, State};
use crate::store::PmStore;

/// The `cycle` events of `c` in fold order; unreadable history is logged and treated as empty.
pub fn cycle_events(store: PmStore<'_>, c: &Cycle) -> Vec<CycleEventData> {
    let read = store
        .ledger()
        .tip_hex()
        .map_err(PmError::from)
        .and_then(|tip| {
            tip.map_or(Ok(Vec::new()), |t| {
                store.read_events_at(&t, ObjectKind::Cycle, c.id)
            })
        });
    match read {
        Ok(events) => events
            .into_iter()
            .filter_map(|e: PmEvent| match e.body {
                PmBody::Cycle(d) => Some(*d),
                _ => None,
            })
            .collect(),
        Err(e) => {
            tracing::warn!(cycle = %c.id, error = %e, "cycle events unreadable");
            Vec::new()
        }
    }
}

/// The index summary of each of `ids`, read in one view of the ledger; one that cannot be read is logged and left out.
// frob:ticket 01M92Y4FMXMDA2EQM1G1DR1HHS
pub fn member_summaries(ledger: &Ledger, ids: &[TicketId]) -> BTreeMap<TicketId, Summary> {
    let found = ledger.summaries_of(ids).unwrap_or_else(|e| {
        tracing::warn!(error = %e, "member tickets unreadable");
        BTreeMap::new()
    });
    for id in ids.iter().filter(|id| !found.contains_key(id)) {
        tracing::warn!(ticket = %id, "member ticket unreadable");
    }
    found
}

/// A member's standing from its category and outcome.
pub fn member_status(category: Category, outcome: Option<Outcome>) -> MemberStatus {
    match (category, outcome) {
        (Category::Done, Some(Outcome::Fixed | Outcome::Done)) => MemberStatus::Finished,
        (Category::Done, _) => MemberStatus::Dropped,
        (Category::InProgress, _) => MemberStatus::InProgress,
        _ => MemberStatus::Open,
    }
}

/// The delivery of every closed cycle, by the close-time definition: the recorded ratio event, else the finished members.
// frob:ticket 01M92Y4FMXMDA2EQM1G1DR1HHS
pub fn deliveries(
    store: PmStore<'_>,
    ledger: &Ledger,
    all: &[Cycle],
) -> BTreeMap<ObjectId, Delivery> {
    let closed: Vec<&Cycle> = all.iter().filter(|c| c.state == State::Closed).collect();
    let ids: Vec<TicketId> = closed.iter().flat_map(|c| c.tickets.clone()).collect();
    let summaries = member_summaries(ledger, &ids);
    closed
        .into_iter()
        .map(|c| {
            let recorded = cycle_events(store, c)
                .into_iter()
                .rev()
                .find(|d| d.op == CycleOp::Ratio)
                .and_then(|d| d.committed.zip(d.done));
            let members: Vec<MemberFacts> = c
                .tickets
                .iter()
                .filter_map(|id| summaries.get(id).map(|s| (*id, s)))
                .map(|(id, s)| MemberFacts {
                    id,
                    handle: s.handle.clone(),
                    status: member_status(s.category, s.outcome),
                    live_lease: false,
                    points: u32::from(s.points.unwrap_or(0)),
                })
                .collect();
            (c.id, delivery(recorded, &members))
        })
        .collect()
}

/// Done points per closed cycle, the input of velocity and capacity.
pub fn done_points(deliveries: &BTreeMap<ObjectId, Delivery>) -> BTreeMap<ObjectId, u32> {
    deliveries.iter().map(|(id, d)| (*id, d.done)).collect()
}
