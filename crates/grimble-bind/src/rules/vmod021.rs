//! VMOD021: A critical obligation's counting evidence has fewer than two distinct kinds

// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A critical obligation is met by counting evidence of one kind only
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "VMOD021",
    slug = "insufficient-evidence",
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
pub struct Vmod021;

impl<P: ?Sized + BindHost> RepoRule<P> for Vmod021 {
    /// The verdict is computed by the product pipeline from the planning graph.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
