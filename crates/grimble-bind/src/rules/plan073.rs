//! PLAN073: A `never uses` or `survives` reference names nothing

// frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A `never uses` or `survives` reference names nothing
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "PLAN073",
    slug = "plan-unresolved-ref",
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
pub struct Plan073;

impl<P: ?Sized + BindHost> RepoRule<P> for Plan073 {
    /// The verdict is computed by the product pipeline from the planning graph.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
