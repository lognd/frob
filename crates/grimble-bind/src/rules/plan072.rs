//! PLAN072: A path of a scenario that writes terminal evidence has none of its own where it owes one

// frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A path of a scenario that writes terminal evidence has none of its own where it owes one
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "PLAN072",
    slug = "plan-leaf-unverified",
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
pub struct Plan072;

impl<P: ?Sized + BindHost> RepoRule<P> for Plan072 {
    /// The verdict is computed by the product pipeline from the planning graph.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
