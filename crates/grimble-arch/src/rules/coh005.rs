//! COH005: A unit that uses other types' members far more than its own.

// frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV

use gob_rules::{Out, RepoRule, rule};

use crate::host::ArchHost;

/// A unit that uses other types' members far more than its own.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "COH005",
    slug = "arch-feature-envy",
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
pub struct Coh005;

impl<P: ?Sized + ArchHost> RepoRule<P> for Coh005 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
