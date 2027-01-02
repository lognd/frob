//! UNIT015: A log unit (`dB`, `dBm`, ...) is written before log views are built.

// frob:ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A log unit (`dB`, `dBm`, ...) is written before log views are built.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT015",
    slug = "unit-log-not-built",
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
pub struct Unit015;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit015 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
