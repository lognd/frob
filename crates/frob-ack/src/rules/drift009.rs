//! `DRIFT009`: a `frob.lock` row is bound to a document file that no longer exists.

// frob:ticket 01MB7BF4K8B8HRBJDF602HRAK1

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::eval::{Raw, drift009};
use crate::host::AckHost;

/// A `frob.lock` row is bound to a document file that no longer exists.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DRIFT009",
    slug = "row-without-file",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    body = relay,
    fix = Manual,
    applies = universal(needs = [Comments], min_fidelity = F1),
    host = AckHost,
    version = 1,
    since = "0.533.12",
)]
pub struct Drift009;

impl<P: ?Sized + AckHost> RelayRule<P> for Drift009 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        let found: Vec<Finding> = drift009(host.inputs())
            .into_iter()
            .map(Raw::into_finding)
            .collect();
        tracing::debug!(found = found.len(), "DRIFT009 evaluated");
        found
    }
}
