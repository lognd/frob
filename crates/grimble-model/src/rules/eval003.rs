//! EVAL003: A `fail` rule written by the model's author holds.

// frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W

use gob_rules::{Out, RepoRule, rule};

use crate::host::MdlHost;

/// A `fail` rule written by the model's author holds.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "EVAL003",
    slug = "fail",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = MdlHost,
    version = 1,
    since = "0.533.0",
)]
pub struct Eval003;

impl<P: ?Sized + MdlHost> RepoRule<P> for Eval003 {
    /// The verdict is computed by the product pipeline; see the module doc.
    fn check(&self, _host: &P, _out: &mut Out<'_, Self>) {}
}
