//! UNIT010: A quantity whose dimension differs from the declared one only in count bases.

// frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A quantity whose dimension differs from the declared one only in count bases.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT010",
    slug = "unit-conversion-missing",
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
pub struct Unit010;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit010 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
