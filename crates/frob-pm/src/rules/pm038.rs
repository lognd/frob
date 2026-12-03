//! `PM038`: a ticket closed `done` while an entity it implements is still `declared`.

// frob:ticket 01M4FDBDC401KMNN4C12QTA3PK

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::host::{PmHost, relay_pm};

/// A ticket closed done while an entity it implements is still declared at `status_hi`.
///
/// The close guard `design_bound` refuses the close; this rule audits tickets that reached `done`
/// by another route.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "PM038",
    slug = "implements-declared",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    body = relay,
    fix = Manual,
    applies = project,
    host = PmHost,
    version = 1,
    since = "0.532.0",
)]
pub struct Pm038;

impl<P: ?Sized + PmHost> RelayRule<P> for Pm038 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        let Some(graph) = host.design_graph() else {
            tracing::debug!("PM038: host supplies no design graph; skipped");
            return Vec::new();
        };
        relay_pm(host, "PM038", |ledger| {
            crate::eval::design::evaluate_pm038(ledger, &graph)
        })
    }
}
