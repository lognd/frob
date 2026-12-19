//! FLOW012: A goal marked `critical;` has no `survives all but` claim.

// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A goal marked `critical;` has no `survives all but` claim.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW012",
    slug = "flow-critical-unclaimed",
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
pub struct Flow012;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow012 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
