//! DUP007: a function edited while its structural clone was left alone.

// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK

use gob_rules::{Out, RepoRule, rule};

use crate::host::ArchHost;

/// A function edited against the base while its structural clone stayed as it was.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DUP007",
    slug = "arch-clone-changed-alone",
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
pub struct Dup007;

impl<P: ?Sized + ArchHost> RepoRule<P> for Dup007 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
