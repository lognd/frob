//! HIST001: Two model nodes change together in git history and the model declares no relation between them.

// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB

use gob_rules::{Out, RepoRule, rule};

use crate::host::ArchHost;

/// Two model nodes change together in git history and the model declares no relation between them.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "HIST001",
    slug = "arch-hidden-cochange",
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
pub struct Hist001;

impl<P: ?Sized + ArchHost> RepoRule<P> for Hist001 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
