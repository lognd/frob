//! `DRIFT008`: a stale lock row is older than its class allows.

// frob:ticket 01MA2Z3F7WRWH2M1699JHKQCT0

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::age::drift008;
use crate::eval::Raw;
use crate::host::AckHost;

/// A stale lock row is older than its class allows.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DRIFT008",
    slug = "age-past-ladder",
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
pub struct Drift008;

impl<P: ?Sized + AckHost> RelayRule<P> for Drift008 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        let found: Vec<Finding> = drift008(host.inputs())
            .into_iter()
            .map(Raw::into_finding)
            .collect();
        tracing::debug!(found = found.len(), "DRIFT008 evaluated");
        found
    }
}
