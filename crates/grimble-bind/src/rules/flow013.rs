//! FLOW013: A label rests at a node with no answer for how it leaves.

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A label rests at a node with no answer for how it leaves.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW013",
    slug = "flow-rest-unanswered",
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
pub struct Flow013;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow013 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
