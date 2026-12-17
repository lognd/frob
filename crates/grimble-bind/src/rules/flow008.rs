//! FLOW008: A flow names more of its object than the code touches.

// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A flow names more of its object than the code touches.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW008",
    slug = "flow-slack",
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
pub struct Flow008;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow008 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
