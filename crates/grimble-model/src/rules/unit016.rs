//! UNIT016: A quantity type takes no representation.

// frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A quantity type takes no representation.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT016",
    slug = "unit-representation",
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
pub struct Unit016;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit016 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
