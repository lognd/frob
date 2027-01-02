//! DECL013: An item sets an interface key but does not implement the interface.

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// An item sets an interface key but does not implement the interface.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL013",
    slug = "interface-key-outside",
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
pub struct Decl013;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl013 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
