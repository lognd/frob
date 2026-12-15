//! `REL004`: a version literal of our products in hand-written docs is stale or unmarked.

// frob:ticket 01M9XHNSFKVP8V0MJJMJ6XEGHN

use frob_ledger::LedgerHost;
use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

/// A product version literal in a doc that is marked `current` but stale, or is unmarked and differs.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "REL004",
    slug = "doc-version-stale",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    body = relay,
    fix = Manual,
    applies = project,
    host = LedgerHost,
    version = 1,
    since = "0.533.6",
)]
pub struct Rel004;

impl<P: ?Sized + LedgerHost> RelayRule<P> for Rel004 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        crate::rel004::evaluate(host.ledger_view().root).findings
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        crate::rel004::not_applicable(host.ledger_view().root)
    }
}
