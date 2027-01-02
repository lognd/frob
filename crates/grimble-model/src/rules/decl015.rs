//! DECL015: A quantified claim variable is not bound to an interface.

// frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A quantified claim variable is not bound to an interface.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL015",
    slug = "variable-unbound",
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
pub struct Decl015;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl015 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
