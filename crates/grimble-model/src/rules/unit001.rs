//! UNIT001: A unit that is not in the closed unit table.

// frob:ticket 01MA302EQBJCY8G5PFD76E91MQ

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A unit that is not in the closed unit table.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT001",
    slug = "unit-unknown",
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
pub struct Unit001;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit001 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
