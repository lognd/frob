//! `PM052`: Too many of the recent leased closes rest on `landed` evidence alone.

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::host::PmHost;

/// Too many of the recent leased closes rest on `landed` evidence alone.
///
/// Release gate only: it judges the ledger as it stands (evidence-classes.md section 8), so it adds nothing to the required CI path.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "PM052",
    slug = "landed-share",
    severity = Error,
    polarity = Pminus,
    must_measure = false,
    scope = Repo,
    body = relay,
    gates = [release],
    fix = Manual,
    applies = project,
    host = PmHost,
    version = 1,
    since = "0.533.12",
)]
pub struct Pm052;

impl<P: ?Sized + PmHost> RelayRule<P> for Pm052 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        crate::eval::shares::judge::<Self, P>(host)
    }
}
