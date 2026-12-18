//! UNIT004: A quantity too large for exact arithmetic.

// frob:ticket 01MA302FRPP5933YJJK8P6DJ1F

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A quantity too large for exact arithmetic.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT004",
    slug = "unit-inexact-or-overflow",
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
pub struct Unit004;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit004 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
