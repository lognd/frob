//! DECL019: A pack file says that a node implements an interface.

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A pack file says that a node implements an interface.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL019",
    slug = "implements-foreign",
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
pub struct Decl019;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl019 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
