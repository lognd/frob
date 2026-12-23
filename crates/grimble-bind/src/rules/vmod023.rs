//! VMOD023: A declared link is unapproved or invalid

// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A declared link is unapproved or invalid
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "VMOD023",
    slug = "link-invalid",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Vmod023;

impl<P: ?Sized + BindHost> RepoRule<P> for Vmod023 {
    /// The verdict is computed by the product pipeline; see the module doc of `link_approval`.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
