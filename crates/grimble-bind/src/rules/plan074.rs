//! PLAN074: An impl realization kind is outside the channels of the actor that owns its step

// frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// An impl realization kind is outside the channels of the actor that owns its step
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "PLAN074",
    slug = "plan-channel-outside",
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
pub struct Plan074;

impl<P: ?Sized + BindHost> RepoRule<P> for Plan074 {
    /// The verdict is computed by the product pipeline from the planning graph.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
