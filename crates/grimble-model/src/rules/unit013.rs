//! UNIT013: A space separates a number from its unit.

// frob:ticket 01MBAJ4NDGAH2G26F48E8951J9

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A space separates a number from its unit.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT013",
    slug = "unit-detached",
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
pub struct Unit013;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit013 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
