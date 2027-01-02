//! DECL002: An attr key is written that no `declare attr` names.

// frob:ticket 01MBAH824487KEMWJR9PFTD2RV

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// An attr key is written that no `declare attr` names.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL002",
    slug = "attr-undeclared",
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
pub struct Decl002;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl002 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
