//! DUP006: a function outside an owner crate has the same statement shapes as a public function of that owner.

// frob:ticket 01M9XB2DCMCBM0CXVBFZGE8T60

use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::ArchHost;

/// A function outside an owner crate copies a public function of that owner.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DUP006",
    slug = "arch-owner-clone",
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
pub struct Dup006;

impl<P: ?Sized + ArchHost> RepoRule<P> for Dup006 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}

impl<P: ?Sized + ArchHost> Measured<P> for Dup006 {
    fn subjects(&self, host: &P) -> usize {
        host.arch_subjects_of("DUP006")
    }
}
