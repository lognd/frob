//! UNIT006: An absolute value (a date) where an amount is expected, or the reverse, or a date in a sum or product.

// frob:ticket 01MA302HQCVSXD6GHY40646PX3
// frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// An absolute value (a date) where an amount is expected, or the reverse, or a date in a sum or product.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT006",
    slug = "unit-absolute-in-delta-position",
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
