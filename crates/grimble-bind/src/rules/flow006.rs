//! FLOW006: A flow between two nodes that own code has no edge to carry.

// frob:ticket 01MA2PM9096HBD96RX665J64MK

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A flow between two nodes that own code has no edge to carry.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "FLOW006",
    slug = "flow-unearned",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BindHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Flow006;

impl<P: ?Sized + BindHost> RepoRule<P> for Flow006 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
