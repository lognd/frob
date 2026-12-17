//! Doctor checks over open tickets that the fold cannot see: blockers already done and epics whose children are all done.

use std::collections::BTreeMap;

use crate::doctor::Issue;
use crate::error::Result;
use crate::id::TicketId;
use crate::index::Summary;
use crate::ledger::Ledger;
use crate::links::Edge;
use crate::model::{Category, LinkKind, TicketType};

// frob:ticket 01MA2P3JPFHZCPJAKQJZRKTPH7
/// One `E-DOCTOR-DONE-BLOCKER` issue per open ticket that a done ticket still blocks: the link is inert, so it should be dropped.
#[must_use]
pub fn done_blocker_issues(all: &[Summary], edges: &[Edge]) -> Vec<Issue> {
    let by_id: BTreeMap<TicketId, &Summary> = all.iter().map(|s| (s.id, s)).collect();
    edges
        .iter()
        .filter(|e| e.kind == LinkKind::Blocks)
        .filter_map(|e| {
            let (blocker, blocked) = (by_id.get(&e.from)?, by_id.get(&e.to)?);
            (blocker.category == Category::Done && blocked.category != Category::Done).then(|| {
                Issue {
                    code: "E-DOCTOR-DONE-BLOCKER".to_owned(),
                    ticket: blocked.id,
                    message: format!(
                        "{} is blocked-by {}, which is done; remove the link with `frob ticket unlink`",
                        blocked.handle, blocker.handle
                    ),
                }
            })
        })
        .collect()
}

// frob:ticket 01MA2P3JPFHZCPJAKQJZRKTPH7
/// One `E-DOCTOR-EPIC-CLOSABLE` issue per open epic that has children and all of them done.
#[must_use]
pub fn closable_epic_issues(all: &[Summary]) -> Vec<Issue> {
    let mut kids: BTreeMap<TicketId, (usize, usize)> = BTreeMap::new();
    for s in all {
        if let Some(p) = s.parent {
            let n = kids.entry(p).or_default();
            n.0 += 1;
            n.1 += usize::from(s.category == Category::Done);
        }
    }
    all.iter()
        .filter(|s| s.ty == TicketType::Epic && s.category != Category::Done)
        .filter(|s| kids.get(&s.id).is_some_and(|(n, done)| n == done))
        .map(|s| Issue {
            code: "E-DOCTOR-EPIC-CLOSABLE".to_owned(),
            ticket: s.id,
            message: format!(
                "epic {} is open but every child is done; close it with `frob ticket close {}`",
                s.handle, s.handle
            ),
        })
        .collect()
}

impl Ledger {
    /// The forward link edges of every ticket, for checks that need the whole graph.
    ///
    /// # Errors
    ///
    /// Index failures.
    pub fn all_edges(&self) -> Result<Vec<Edge>> {
        self.synced()?.index.edges()
    }
}
