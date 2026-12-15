//! VMOD014: A verified_by clause cites a unit that is not a test

// frob:ticket 01M9WXZ80AX255ZB5S864DVW47

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A `verified_by` clause resolves only to units that are not tests
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "VMOD014",
    slug = "evidence-not-evidence",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.6",
)]
pub struct Vmod014;

impl<P: ?Sized + BindHost> RepoRule<P> for Vmod014 {
    /// The verdict is computed by the product pipeline from the planning graph.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
