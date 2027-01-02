//! DECL011: A short name resolves to two or more nodes.

// frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A short name resolves to two or more nodes.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL011",
    slug = "name-ambiguous",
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
pub struct Decl011;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl011 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
