//! FLOW007: The declared dependency graph has a cycle.

// frob:ticket 01MA2PM9096HBD96RX665J64MK

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// The declared dependency graph has a cycle.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW007",
    slug = "flow-dependency-cycle",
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
pub struct Flow007;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow007 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
