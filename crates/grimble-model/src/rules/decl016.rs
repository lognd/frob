//! DECL016: A node implements an interface but does not list its super.

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A node implements an interface but does not list its super.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL016",
    slug = "interface-super-unlisted",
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
pub struct Decl016;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl016 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
