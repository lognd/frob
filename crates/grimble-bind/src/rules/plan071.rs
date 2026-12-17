//! PLAN071: A scenario an actor triggers contains a step the actor `never uses`

// frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A scenario an actor triggers contains a step the actor `never uses`
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "PLAN071",
    slug = "plan-never-uses-violated",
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
pub struct Plan071;

impl<P: ?Sized + BindHost> RepoRule<P> for Plan071 {
    /// The verdict is computed by the product pipeline from the planning graph.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
