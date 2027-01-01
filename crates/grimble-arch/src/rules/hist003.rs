//! HIST003: A model node whose changes co-change with four or more partner nodes in git history.

// frob:ticket 01MB9EGAQZAWRN1Q6XMPRQCD2E

use gob_rules::{Out, RepoRule, rule};

use crate::host::ArchHost;

/// A model node whose changes co-change with four or more partner nodes in git history.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "HIST003",
    slug = "arch-shotgun-surgery",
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
pub struct Hist003;

impl<P: ?Sized + ArchHost> RepoRule<P> for Hist003 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
