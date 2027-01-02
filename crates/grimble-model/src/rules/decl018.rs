//! DECL018: A node lists the same interface twice.

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A node lists the same interface twice.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL018",
    slug = "implements-twice",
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
pub struct Decl018;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl018 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
