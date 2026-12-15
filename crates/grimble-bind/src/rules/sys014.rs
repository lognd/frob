//! SYS014: A public symbol reached from another node that its node surface does not select.

// frob:ticket 01M9XQJ65K88WZ7AKDAZHVPZ1Y

use gob_rules::{Out, RepoRule, rule};

use crate::host::BindHost;

/// A public symbol reached from another node that its node surface does not select.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "SYS014",
    slug = "public-outside-surface",
    severity = Error,
    polarity = Pminus,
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
