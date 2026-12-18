//! WORK002: A page says its plan is planned and every deliverable is found.

// frob:ticket 01MA57MR6CG7JMT33JF374814W

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A page says its plan is planned and every deliverable is found.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "WORK002",
    slug = "built-still-planned",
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
pub struct Work002;

impl<P: ?Sized + MdlHost> RepoRule<P> for Work002 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
