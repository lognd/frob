//! FLOW015: The shape of a wire contract changed in a way its declared compat does not survive, or changed without a new version.

// frob:ticket 01MACSR191X642EF234Y9MBBMW

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// The shape of a wire contract changed in a way its declared compat does not survive, or changed without a new version.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW015",
    slug = "flow-skew-unsafe",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Flow015;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow015 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
