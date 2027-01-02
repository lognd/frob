//! UNIT014: A half-open range is written on a quantity.

// frob:ticket 01MBAVT30616ZRD5Y13CF0NG4X

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A half-open range is written on a quantity.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT014",
    slug = "unit-interval-half-open",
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
pub struct Unit014;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit014 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
