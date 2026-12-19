//! FLOW020: An `offers ... via` provider lies outside the node's own `surface`.

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// An `offers ... via` provider lies outside the node's own `surface`.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW020",
    slug = "offer-outside-surface",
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
pub struct Flow020;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow020 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
