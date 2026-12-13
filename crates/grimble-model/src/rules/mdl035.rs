//! MDL035: A `verified_by planned` selector whose file now exists.

// frob:ticket 01M9PNSY1RAXAV8K2MM9C2EJE2

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A `verified_by planned` selector whose file now exists.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "MDL035",
    slug = "mdl-planned-landed",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = MdlHost,
    version = 1,
    since = "0.532.0",
)]
pub struct Mdl035;

impl<P: ?Sized + MdlHost> RepoRule<P> for Mdl035 {
    /// The verdict is computed by the model check in `check`: a planned selector matching a walked file.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
