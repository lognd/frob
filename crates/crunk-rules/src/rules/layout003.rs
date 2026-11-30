//! LAYOUT003: a solved scene node whose rectangle extends beyond the viewport, so part of it is clipped, read from the crunk-layout solve of each `design/scenes/*.scene.html` (and the older `*.scene.json`). A node inside a clipping ancestor is not judged. Off when the project has no scene files.

// frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK

use gob_rules::{Measured, Out, RepoRule, rule};

use crunk_layout::findings::{EPSILON, clipped_by_viewport, rect};

use crate::host::{CrunkHost, any_scene_subjects, missing_any_scene_inputs};
use crate::scene_docs::SceneDocFile;
use crate::scene_files;

/// A scene node clipped by the viewport edge.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "LAYOUT003",
    slug = "node-clipped-by-viewport",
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
pub struct Layout003;

impl<P: ?Sized + CrunkHost> RepoRule<P> for Layout003 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        if let Some(facts) = host.scene_docs() {
            for file in &facts.files {
                match file.solve() {
                    Ok(solve) => fire_clipped(out, &file.path, solve, |id| file.offset_of(id)),
                    Err(why) => {
                        tracing::debug!(path = %file.path, %why, "LAYOUT003: scene does not solve");
                        out.unresolved_in(&file.path, 0, SceneDocFile::unsolved_message(why));
                    }
                }
            }
        }
        if let Some(scenes) = host.scenes() {
            for file in &scenes.files {
                let view = (file.solve.viewport_width, file.solve.viewport_height);
                for node in &file.solve.nodes {
                    let (left, top, right, bottom) = scene_files::rect(node);
                    if left < -EPSILON
                        || top < -EPSILON
                        || right > view.0 + EPSILON
                        || bottom > view.1 + EPSILON
                    {
                        let at = file.offset_of(&node.id);
                        let sides = (left, top, right, bottom);
                        fire_one(out, &file.path, &node.id, sides, view, at);
                    }
                }
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_any_scene_inputs(host)
    }
}

/// Fire one finding per node of `solve` the viewport clips.
fn fire_clipped(
    out: &mut Out<'_, Layout003>,
    path: &str,
    solve: &crunk_layout::output::LayoutSolve,
    offset_of: impl Fn(&str) -> usize,
) {
    let view = (solve.viewport_width, solve.viewport_height);
    for node in clipped_by_viewport(solve) {
        fire_one(out, path, &node.id, rect(node), view, offset_of(&node.id));
    }
}

/// Fire the finding for node `id` whose `(left, top, right, bottom)` the `view` clips.
fn fire_one(
    out: &mut Out<'_, Layout003>,
    path: &str,
    id: &str,
    (left, top, right, bottom): (f32, f32, f32, f32),
    (vw, vh): (f32, f32),
    offset: usize,
) {
    tracing::debug!(path, id, "LAYOUT003: clipped by viewport");
    out.fire_in(
        path,
        offset,
        format!("'{id}' ({left}, {top}, {right}, {bottom}) is clipped by the {vw}x{vh} viewport"),
    );
}

impl<P: ?Sized + CrunkHost> Measured<P> for Layout003 {
    fn subjects(&self, host: &P) -> usize {
        any_scene_subjects(host)
    }
}
