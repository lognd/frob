//! FLOW009: A flow whose object owns code names no surface.

// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A flow whose object owns code names no surface.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW009",
    slug = "flow-surface-missing",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Flow009;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow009 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
