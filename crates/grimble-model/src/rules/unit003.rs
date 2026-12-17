//! UNIT003: A bare number where a quantity with a unit is required.

// frob:ticket 01MA302EQBJCY8G5PFD76E91MQ

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A bare number where a quantity with a unit is required.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT003",
    slug = "unit-bare-number",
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
pub struct Unit003;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit003 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
