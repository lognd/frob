//! STAB001: A crate depends on a crate that is less stable than itself.

// frob:ticket 01MB9EG7NZ769G7WM67N43JYD5

use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::ArchHost;

/// A crate depends on a crate that is less stable than itself.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "STAB001",
    slug = "arch-unstable-dependency",
    severity = Error,
    polarity = Pn,
    must_measure = true,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = ArchHost,
    version = 1,
    since = "0.532.0",
)]
pub struct Stab001;

impl<P: ?Sized + ArchHost> RepoRule<P> for Stab001 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}

impl<P: ?Sized + ArchHost> Measured<P> for Stab001 {
    fn subjects(&self, host: &P) -> usize {
        host.arch_subjects_of("STAB001")
    }
}
