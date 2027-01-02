//! DECL014: A key has two `declare attr` rows.

// frob:ticket 01MBAH824487KEMWJR9PFTD2RV

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A key has two `declare attr` rows.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL014",
    slug = "attr-declared-twice",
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
pub struct Decl014;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl014 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
