//! `DRIFT005`: a tutorial topic has no row in `frob.lock`.

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::eval::{Raw, drift005};
use crate::host::AckHost;

/// A tutorial topic has no row in `frob.lock`: it was never acked.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DRIFT005",
    slug = "missing-link-row",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    body = relay,
    fix = Manual,
    applies = universal(needs = [Comments], min_fidelity = F1),
    host = AckHost,
    version = 1,
    since = "0.533.7",
)]
pub struct Drift005;

impl<P: ?Sized + AckHost> RelayRule<P> for Drift005 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        let found: Vec<Finding> = drift005(host.inputs())
            .into_iter()
            .map(Raw::into_finding)
            .collect();
        tracing::debug!(found = found.len(), "DRIFT005 evaluated");
        found
    }
}
