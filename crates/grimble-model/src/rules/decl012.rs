//! DECL012: A fn parameter or quantifier variable has the same name as a node.

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A fn parameter or quantifier variable has the same name as a node.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL012",
    slug = "name-shadows",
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
pub struct Decl012;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl012 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
