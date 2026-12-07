//! SLOP029: Four or more consecutive sections whose solved heights differ by less than 1.75x. Advisory; decided at T1 (the layout solve).

// frob:ticket 01M4CXTCXCKKPRDHXEEZ2NK7PP

use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::{CrunkHost, missing_scene_doc_inputs, scene_doc_subjects};
use crate::slop_layout::{fire_scene_tells, uniform_density};

/// Four or more consecutive sections whose solved heights differ by less than 1.75x.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "SLOP029",
    slug = "uniform-density",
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
pub struct Slop029;

impl<P: ?Sized + CrunkHost> RepoRule<P> for Slop029 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        fire_scene_tells(host, out, uniform_density);
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_scene_doc_inputs(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for Slop029 {
    fn subjects(&self, host: &P) -> usize {
        scene_doc_subjects(host)
    }
}
