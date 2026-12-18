//! `DRIFT006`: a lock row does not meet the approval tier its drift class is configured for.

// frob:ticket 01MA5F9DRZ7WHKT0JGXXT3AYNF

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::eval::{Raw, drift006};
use crate::host::AckHost;

/// A lock row does not meet the approval tier its drift class is configured for.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DRIFT006",
    slug = "tier-not-met",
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
pub struct Drift006;

impl<P: ?Sized + AckHost> RelayRule<P> for Drift006 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        let found: Vec<Finding> = drift006(host.inputs())
            .into_iter()
            .map(Raw::into_finding)
            .collect();
        tracing::debug!(found = found.len(), "DRIFT006 evaluated");
        found
    }
}
