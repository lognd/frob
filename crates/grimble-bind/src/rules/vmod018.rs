//! VMOD018: A test cited as evidence of an impl does not reach the unit the impl binds

// frob:ticket 01MA229YD4XYRCH68AG3B2K7NV

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A test cited for an impl makes no call that reaches the impl
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "VMOD018",
    slug = "evidence-does-not-reach",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.7",
)]
pub struct Vmod018;

impl<P: ?Sized + BindHost> RepoRule<P> for Vmod018 {
    /// The verdict is computed by the product pipeline from the planning graph.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
