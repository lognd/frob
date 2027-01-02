//! DECL017: A `where` reads an optional or top-level key with no `has` guard.

// frob:ticket 01MBASPG0AG43JNHT831WKPCW3

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A `where` reads an optional or top-level key with no `has` guard.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL017",
    slug = "optional-unguarded",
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
pub struct Decl017;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl017 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
