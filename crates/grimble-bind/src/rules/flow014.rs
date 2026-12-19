//! FLOW014: A direction of a wire flow has no versioned contract, or a persisted one is forward-only.

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A direction of a wire flow has no versioned contract, or a persisted one is forward-only.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW014",
    slug = "flow-wire-uncontracted",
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
pub struct Flow014;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow014 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
