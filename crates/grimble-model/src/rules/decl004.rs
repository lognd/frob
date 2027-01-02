//! DECL004: An attr value has the right type but breaks the constraint of its declaration.

// frob:ticket 01MBAH824487KEMWJR9PFTD2RV

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// An attr value has the right type but breaks the constraint of its declaration.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL004",
    slug = "attr-constraint",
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
pub struct Decl004;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl004 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
