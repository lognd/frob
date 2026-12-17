//! UNIT002: A quantity whose dimension is not the one its clause or bound metric requires.

// frob:ticket 01MA302EQBJCY8G5PFD76E91MQ

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A quantity whose dimension is not the one its clause or bound metric requires.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT002",
    slug = "unit-dimension-mismatch",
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
pub struct Unit002;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit002 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
