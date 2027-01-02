//! HIST004: A model node whose share of bug-fix transactions in git history is at least 1.5 times the workspace median (off by default).

// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP

use gob_rules::{Out, RepoRule, rule};

use crate::host::ArchHost;

/// A model node whose share of bug-fix transactions in git history is at least 1.5 times the workspace median (off by default).
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "HIST004",
    slug = "arch-bug-hotspot",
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
pub struct Hist004;

impl<P: ?Sized + ArchHost> RepoRule<P> for Hist004 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
