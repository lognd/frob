//! SYS014: A crossing edge targets a unit outside the allowed surface of its flow.

// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A crossing edge targets a unit outside the allowed surface of its flow.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "SYS014",
    slug = "sys-outside-surface",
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
pub struct Sys014;

impl<P: ?Sized + BindHost> RepoRule<P> for Sys014 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
