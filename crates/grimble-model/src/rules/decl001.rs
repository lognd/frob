//! DECL001: A call names a fn that is not declared.

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A call names a fn that is not declared.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL001",
    slug = "name-unknown",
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
pub struct Decl001;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl001 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
