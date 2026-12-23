//! `DRIFT007`: a lock row rests on a ticket that is missing from the ledger or closed.

// frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::eval::{Raw, drift007};
use crate::host::AckHost;

/// A lock row rests on a ticket that is missing from the ledger or closed.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DRIFT007",
    slug = "ticket-not-open",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    body = relay,
    fix = Manual,
    applies = universal(needs = [Comments], min_fidelity = F1),
    host = AckHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Drift007;

impl<P: ?Sized + AckHost> RelayRule<P> for Drift007 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        let found: Vec<Finding> = drift007(host.inputs())
            .into_iter()
            .map(Raw::into_finding)
            .collect();
        tracing::debug!(found = found.len(), "DRIFT007 evaluated");
        found
    }
}
