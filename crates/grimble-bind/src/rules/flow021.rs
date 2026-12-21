//! FLOW021: A flow whose crossing units changed their signatures since the flow was acked.

// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A flow whose crossing units changed their signatures since the flow was acked.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW021",
    slug = "flow-seam-drift",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Flow021;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow021 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
