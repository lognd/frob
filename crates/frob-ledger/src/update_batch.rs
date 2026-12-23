//! `Ledger::update_batch`: many ticket patches validated together and committed as ONE ledger commit.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::{LedgerError, Result};
use crate::id::TicketId;
use crate::ledger::{Applied, Ledger};
use crate::ops::Patch;

impl Ledger {
    // frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
    /// Apply one patch per ticket as ONE ledger commit, all or nothing.
    ///
    /// Every item is planned first, each against the parents the earlier items set, so
    /// a cycle that only exists through the batch is caught. Every refusal (an unknown
    /// ticket, a cycle, a bad value, a ticket listed twice) is collected and reported
    /// together, with `prior` (problems the caller found before calling) first, and
    /// nothing is written when there is any. An item whose patch changes nothing is
    /// `already`. The result has one entry per item, in order.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] listing every refused item, plus store failures.
    pub fn update_batch(
        &self,
        items: &[(TicketId, Patch)],
        prior: &[String],
    ) -> Result<Vec<Applied>> {
        let _gate = crate::write_gate::WriteGate::enter(self.index_path());
        let s = self.synced()?;
        let mut moved: BTreeMap<TicketId, Option<TicketId>> = BTreeMap::new();
        let mut seen = BTreeSet::new();
        let mut problems: Vec<String> = prior.to_vec();
        let mut writes = Vec::new();
        let mut already: Vec<(usize, Applied)> = Vec::new();
        for (i, (id, patch)) in items.iter().enumerate() {
            if !seen.insert(*id) {
                problems.push(format!("{id}: listed twice"));
                continue;
            }
            match self.plan_update_over(&s, *id, patch, &moved) {
                Ok((_, events)) if events.is_empty() => already.push((i, Self::already(&s, *id)?)),
                Ok((work, events)) => {
                    moved.insert(*id, work.front.parent);
                    writes.push((*id, events));
                }
                Err(e) => problems.push(format!("{id}: {e}")),
            }
        }
        if !problems.is_empty() {
            tracing::info!(
                refused = problems.len(),
                "batch update refused, nothing written"
            );
            return Err(LedgerError::invalid(format!(
                "{} of {} updates refused and nothing was written: {}; fix those and rerun the same `frob ticket update` command",
                problems.len(),
                items.len(),
                problems.join("; ")
            )));
        }
        drop(s);
        let mut applied = if writes.is_empty() {
            Vec::new()
        } else {
            self.commit_events_many("update", &writes)?
        };
        let mut out = Vec::with_capacity(items.len());
        for i in 0..items.len() {
            match already.iter().position(|(j, _)| *j == i) {
                Some(p) => out.push(already.remove(p).1),
                None => out.push(applied.remove(0)),
            }
        }
        Ok(out)
    }
}
