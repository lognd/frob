//! UNIT007: A `bound` on a metric with no registered dimension.

// frob:ticket 01MA302GTR90HTBSVJ6A70Q0VR

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A `bound` on a metric with no registered dimension.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT007",
    slug = "unit-metric-unregistered",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = MdlHost,
    version = 1,
    since = "0.533.0",
)]
pub struct Unit007;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit007 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
