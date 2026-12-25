//! PLAN046: A unit a `handler` realization binds is reached by nothing running

// frob:ticket 01MANDD60S3YV5MGEMSADX2JZT

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A unit a `handler` realization binds is reached by nothing running
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "PLAN046",
    slug = "plan-unreached",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.12",
)]
pub struct Plan046;

impl<P: ?Sized + BindHost> RepoRule<P> for Plan046 {
    /// The verdict is computed by the product pipeline from the planning graph.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
