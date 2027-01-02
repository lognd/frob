//! DECL010: A node implements an interface but does not set every member.

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A node implements an interface but does not set every member.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL010",
    slug = "interface-member-missing",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = MdlHost,
    version = 1,
    since = "0.533.0",
)]
pub struct Decl010;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl010 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
