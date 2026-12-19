//! FLOW019: A grant whose slot names a declared node is written on the node instead of the flow.

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A grant whose slot names a declared node is written on the node instead of the flow.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW019",
    slug = "grant-off-flow",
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
pub struct Flow019;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow019 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
