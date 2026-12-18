//! UNIT005: A compound unit written bare where it needs the bracket form.

// frob:ticket 01MA302JQ19H270KM894ZBTHW0

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A compound unit written bare where it needs the bracket form.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT005",
    slug = "unit-compound-bare",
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
pub struct Unit005;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit005 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
