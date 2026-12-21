//! FLOW017: A double whose unit drifted from the real callee.

// frob:ticket 01MACVB571YM1F9SA4MYJS39PD

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A double whose unit drifted from the real callee.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW017",
    slug = "flow-double-drift",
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
pub struct Flow017;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow017 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
