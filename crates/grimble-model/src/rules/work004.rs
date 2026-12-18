//! WORK004: Two plan items claim the same deliverable.

// frob:ticket 01MA4Z976JVZTWG66JETDH9PBC

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// Two plan items claim the same deliverable.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "WORK004",
    slug = "two-claims",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = MdlHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Work004;

impl<P: ?Sized + MdlHost> RepoRule<P> for Work004 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
