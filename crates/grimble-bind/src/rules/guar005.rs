//! GUAR005: The infrastructure permits what the model does not declare, or denies what it does.

// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// The infrastructure permits what the model does not declare, or denies what it does.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "GUAR005",
    slug = "infra-graph-mismatch",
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
pub struct Guar005;

impl<P: ?Sized + BindHost> RepoRule<P> for Guar005 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
