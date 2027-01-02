//! DECL003: An attr value is not of the type its key was declared with.

// frob:ticket 01MBAH824487KEMWJR9PFTD2RV

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// An attr value is not of the type its key was declared with.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL003",
    slug = "attr-type",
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
pub struct Decl003;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl003 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
