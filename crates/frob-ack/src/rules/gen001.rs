//! `GEN001`: an embedded mirror differs from the repository file it copies.

// frob:ticket 01MA2Z3F7WRWH2M1699JHKQCT0

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::eval::Raw;
use crate::host::AckHost;
use crate::mirror::gen001;

/// An embedded mirror differs from the repository file it copies.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "GEN001",
    slug = "embedded-mirror-stale",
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
pub struct Gen001;

impl<P: ?Sized + AckHost> RelayRule<P> for Gen001 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        let found: Vec<Finding> = gen001(host.inputs())
            .into_iter()
            .map(Raw::into_finding)
            .collect();
        tracing::debug!(found = found.len(), "GEN001 evaluated");
        found
    }
}
