//! CLAIM006: The `except via` of a `never NODE uses ATOM` claim that no use needs.

// frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// The `except via` of a `never NODE uses ATOM` claim that no use needs.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "CLAIM006",
    slug = "claim-carve-unused",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Claim006;

impl<P: ?Sized + BindHost> RepoRule<P> for Claim006 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
