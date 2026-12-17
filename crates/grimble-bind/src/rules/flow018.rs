//! FLOW018: A flow's contract shape names no file or no type in it.

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A flow's contract shape names no file or no type in it.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW018",
    slug = "flow-shape-type",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.7",
)]
pub struct Flow018;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow018 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
