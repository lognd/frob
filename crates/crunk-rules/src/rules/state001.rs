//! STATE001: a screen declared `interactive` that lacks one of the states default, hover, focus-visible, active and disabled. Judges component files the same way. Off when the project has no screen or component files.

// frob:ticket 01M4CXR89ERNB60CEDG60E2DXH

use crunk_spec::table::ScreenKind;
use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::{
    CrunkHost, fire_component_states, fire_screen_states, missing_screen_inputs, state_subjects,
};

/// An interactive screen without its component states.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "STATE001",
    slug = "interactive-states-missing",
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
pub struct State001;

impl<P: ?Sized + CrunkHost> RepoRule<P> for State001 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let kind = (ScreenKind::Interactive, "interactive");
        fire_screen_states(host, out, kind);
        fire_component_states(host, out, kind);
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_screen_inputs(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for State001 {
    fn subjects(&self, host: &P) -> usize {
        state_subjects(host)
    }
}
