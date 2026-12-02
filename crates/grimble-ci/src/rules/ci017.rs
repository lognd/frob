//! CI017: A SHA-pinned `uses:` whose trailing comment is missing, names no version or disagrees with another pin.

// frob:ticket 01M5F010V5GV0B7KJ7M5QQG70Q

use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::CiHost;

/// A SHA-pinned `uses:` whose trailing comment is missing, names no version or disagrees with another pin.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "CI017",
    slug = "pin-version-comment",
    severity = Error,
    polarity = Pplus,
    must_measure = true,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = CiHost,
    version = 1,
    since = "0.532.0",
)]
pub struct Ci017;

impl<P: ?Sized + CiHost> RepoRule<P> for Ci017 {
    /// The verdict is computed by the product pipeline; see the crate doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}

impl<P: ?Sized + CiHost> Measured<P> for Ci017 {
    fn subjects(&self, host: &P) -> usize {
        host.ci_subjects_of("CI017")
    }
}
