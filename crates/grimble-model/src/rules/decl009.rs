//! DECL009: An argument does not meet its parameter's declared type, interface or `key<T>` bound.

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// An argument does not meet its parameter's declared type, interface or `key<T>` bound.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL009",
    slug = "bound-unsatisfied",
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
pub struct Decl009;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl009 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
