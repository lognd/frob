//! `PM051`: a critical obligation whose counting test has no passing recorded run at the release commit.

// frob:ticket 01M9X0DSEJ3WPQASHJCPFDVV8E

use gob_rules::{Finding, RelayRule, rule};
use gob_text::FileInterner;

use crate::host::PmHost;

/// A critical obligation is `bound` but never `verified`: no passing frob evidence event names its test at the release commit.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "PM051",
    slug = "critical-not-verified",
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
    since = "0.533.8",
)]
pub struct Pm051;

impl<P: ?Sized + PmHost> RelayRule<P> for Pm051 {
    fn relay(&self, host: &P, _files: &mut FileInterner) -> Vec<Finding> {
        let Some(graph) = host.design_graph() else {
            return Vec::new();
        };
        crate::eval::critical::pm051(&graph, host.passing_runs().as_ref())
    }
}
