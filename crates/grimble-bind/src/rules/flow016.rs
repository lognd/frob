//! FLOW016: A `ships with` that no config row shows to be one deployable.

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A `ships with` that no config row shows to be one deployable.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW016",
    slug = "flow-ships-unbacked",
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
pub struct Flow016;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow016 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
