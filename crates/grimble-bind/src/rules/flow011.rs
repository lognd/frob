//! FLOW011: A grant on a flow whose operation class does not fit the flow's verb.

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A grant on a flow whose operation class does not fit the flow's verb.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW011",
    slug = "flow-data-against-verb",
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
pub struct Flow011;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow011 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
