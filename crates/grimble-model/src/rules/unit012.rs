//! UNIT012: Two ends of one range name units that differ only in the case of a prefix.

// frob:ticket 01MBAVT30616ZRD5Y13CF0NG4X

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// Two ends of one range name units that differ only in the case of a prefix.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "UNIT012",
    slug = "unit-prefix-case-confusable",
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
pub struct Unit012;

impl<P: ?Sized + MdlHost> RepoRule<P> for Unit012 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
