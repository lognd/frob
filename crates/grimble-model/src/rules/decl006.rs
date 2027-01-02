//! DECL006: A `where` condition whose types do not fit.

// frob:ticket 01MBASPG0AG43JNHT831WKPCW3

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A `where` condition whose types do not fit.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL006",
    slug = "expr-type",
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
pub struct Decl006;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl006 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
