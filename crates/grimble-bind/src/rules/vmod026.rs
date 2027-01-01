//! VMOD026: A refused `[[evidence.runner]]` table in grimble.toml

// frob:ticket 01MB7AE8EMH8QYGFBM347AVS0A

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A refused `[[evidence.runner]]` table counts no case as evidence
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "VMOD026",
    slug = "runner-declaration-refused",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.12",
)]
pub struct Vmod026;

impl<P: ?Sized + BindHost> RepoRule<P> for Vmod026 {
    /// The verdict is computed by the product pipeline; see `runner::evaluate`.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
