//! STATE003: a screen declared `form` that lacks one of the states error, success and validation. Judges component files the same way. Off when the project has no screen or component files.

// frob:ticket 01M4CXR89ERNB60CEDG60E2DXH

use crunk_spec::table::ScreenKind;
use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::{
    CrunkHost, fire_component_states, fire_screen_states, missing_screen_inputs, state_subjects,
};

/// A form screen without its form states.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "STATE003",
    slug = "form-states-missing",
    severity = Error,
    polarity = Pplus,
    must_measure = true,
    scope = Repo,
    fix = Manual,
    applies = universal(needs = [Style], min_fidelity = F1),
    host = CrunkHost,
    version = 1,
    since = "0.532.0",
)]
pub struct State003;

impl<P: ?Sized + CrunkHost> RepoRule<P> for State003 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let kind = (ScreenKind::Form, "form");
        fire_screen_states(host, out, kind);
        fire_component_states(host, out, kind);
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_screen_inputs(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for State003 {
    fn subjects(&self, host: &P) -> usize {
        state_subjects(host)
    }
}
