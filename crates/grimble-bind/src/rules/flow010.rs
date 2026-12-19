//! FLOW010: A mediator's surface unit names a type the mediated node owns.

// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A mediator's surface unit names a type the mediated node owns.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW010",
    slug = "flow-mediator-leak",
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
pub struct Flow010;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow010 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
