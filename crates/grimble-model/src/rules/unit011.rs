//! UNIT011: A quantity whose unit has another kind than the declared one.

// frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A quantity whose unit has another kind than the declared one.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT011",
    slug = "unit-kind-mismatch",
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
pub struct Unit011;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit011 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
