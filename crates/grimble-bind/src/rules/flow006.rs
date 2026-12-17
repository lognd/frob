//! FLOW006: A flow's producer or consumer path matches no file, or is not owned by the flow's end node.

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A flow's producer or consumer path matches no file, or is not owned by the flow's end node.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW006",
    slug = "flow-end-path",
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
pub struct Flow006;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow006 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
