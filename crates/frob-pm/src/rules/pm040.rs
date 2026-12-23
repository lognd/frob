//! `PM040`: a `sorry` names no open work ticket.

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::host::{PmHost, relay_pm};

/// A `sorry` hole names no open work ticket, or names a closed or unknown one.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "PM040",
    slug = "sorry-ticket",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    body = relay,
    fix = Manual,
    applies = project,
    host = PmHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Pm040;

impl<P: ?Sized + PmHost> RelayRule<P> for Pm040 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        let Some(graph) = host.design_graph() else {
            return Vec::new();
        };
        relay_pm(host, "PM040", |ledger| {
            crate::eval::sorry::evaluate(ledger, &graph)
        })
    }
}
