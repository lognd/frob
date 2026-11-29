//! CAP009: An `accept` of CAP001 or CAP002 silenced nothing.

// frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// An `accept` of CAP001 or CAP002 silenced nothing.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "CAP009",
    slug = "cap-accept-unused",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.532.0",
)]
pub struct Cap009;

impl<P: ?Sized + BindHost> RepoRule<P> for Cap009 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
