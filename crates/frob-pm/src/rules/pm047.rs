//! `PM047`: a ticket closed `done` while an entity it implements still owes evidence.

// frob:ticket 01MAGTVDHNBF76ZZZDVXCTTEHR

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::host::{PmHost, relay_pm};

/// A ticket closed done while an entity it implements has an open evidence obligation or a written sorry.
///
/// Release gate only: the closeout of vmodel-v2.md 3.2, audited over the ledger as it stands.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "PM047",
    slug = "implements-unverified",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    body = relay,
    gates = [release],
    fix = Manual,
    applies = project,
    host = PmHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Pm047;

impl<P: ?Sized + PmHost> RelayRule<P> for Pm047 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        let Some(graph) = host.design_graph() else {
            tracing::debug!("PM047: host supplies no design graph; skipped");
            return Vec::new();
        };
        relay_pm(host, "PM047", |ledger| {
            crate::eval::verified::evaluate_pm047(ledger, &graph)
        })
    }
}
