//! SYS017: Several flows carry a hop's data and the hop names none.

// frob:ticket 01MA3TE8T1PCAMVGPZVPWXZSJC

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// Several flows carry a hop's data and the hop names none.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "SYS017",
    slug = "hop-flow-ambiguous",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = MdlHost,
    version = 1,
    since = "0.532.0",
)]
pub struct Sys017;

impl<P: ?Sized + MdlHost> RepoRule<P> for Sys017 {
    /// The verdict is computed by the planning pass in `plan_check`; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
