//! DECL008: A word would read the clock, files, the network, the environment or randomness.

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A word would read the clock, files, the network, the environment or randomness.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "DECL008",
    slug = "not-hermetic",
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
pub struct Decl008;

impl<P: ?Sized + MdlHost> RepoRule<P> for Decl008 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
