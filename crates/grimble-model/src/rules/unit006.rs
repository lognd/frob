//! UNIT006: A date where a duration is expected, or a duration where a date is expected.

// frob:ticket 01MA302HQCVSXD6GHY40646PX3

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A date where a duration is expected, or a duration where a date is expected.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT006",
    slug = "unit-instant-in-duration-position",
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
pub struct Unit006;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit006 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
