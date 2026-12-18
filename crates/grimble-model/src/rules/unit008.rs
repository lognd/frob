//! UNIT008: A unit alias that collides with a table symbol, repeats, or never resolves.

// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A unit alias that collides with a table symbol, repeats, or never resolves.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT008",
    slug = "unit-alias-collision",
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
pub struct Unit008;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit008 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
