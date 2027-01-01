//! HIST002: Two model nodes a `never` claim keeps apart change together in git history.

// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB

use gob_rules::{Out, RepoRule, rule};

use crate::host::ArchHost;

/// Two model nodes a `never` claim keeps apart change together in git history.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "HIST002",
    slug = "arch-cochange-against-claim",
    severity = Error,
    polarity = Pn,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = ArchHost,
    version = 1,
    since = "0.533.13",
)]
pub struct Hist002;

impl<P: ?Sized + ArchHost> RepoRule<P> for Hist002 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
