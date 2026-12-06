//! LAYOUT005: an interactive scene node smaller than the WCAG 2.2 AA minimum target size of 24x24 CSS px, read from the crunk-layout solve of each `design/scenes/*.scene.html` (and the older `*.scene.json`, where the node is flagged `interactive`). Disabled controls, hidden inputs, `tabindex="-1"` elements and links inside a sentence (WCAG 2.5.8 inline exception) are exempt. Off when the project has no scene files.

// frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
// frob:ticket 01M963N7EB4DC6XKTGGA6Q3VNV

use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::{CrunkHost, any_scene_subjects, missing_any_scene_inputs};
use crate::scene_docs::SceneDocFile;

/// The WCAG 2.2 AA (2.5.8) minimum target size in CSS px; the Apple 44 and Android 48 minimums
/// are per-profile follow-ups.
const MIN_TARGET: f32 = 24.0;

/// An interactive target below the minimum size.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "LAYOUT005",
    slug = "target-below-minimum-size",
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
pub struct Layout005;

impl<P: ?Sized + CrunkHost> RepoRule<P> for Layout005 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        if let Some(facts) = host.scene_docs() {
            for file in &facts.files {
                let solve = match file.solve() {
                    Ok(solve) => solve,
                    Err(why) => {
                        tracing::debug!(path = %file.path, %why, "LAYOUT005: scene does not solve");
                        out.unresolved_in(&file.path, 0, SceneDocFile::unsolved_message(why));
                        continue;
                    }
                };
                let targets: std::collections::HashSet<&str> = file
                    .doc
                    .elements
                    .iter()
                    .enumerate()
                    .filter(|(i, el)| {
                        crunk_layout::is_target(el)
                            && !crunk_layout::is_inline_in_text(&file.doc, *i)
                    })
                    .map(|(_, el)| el)
                    .filter_map(|el| el.data_id.as_deref())
                    .collect();
                for node in solve
                    .nodes
                    .iter()
                    .filter(|n| targets.contains(n.id.as_str()))
                {
                    let size = (node.width, node.height);
                    fire_if_small(out, &file.path, &node.id, size, file.offset_of(&node.id));
                }
            }
        }
        if let Some(scenes) = host.scenes() {
            for file in &scenes.files {
                for node in file
                    .solve
                    .nodes
                    .iter()
                    .filter(|n| file.is_interactive(&n.id))
                {
                    let size = (node.width, node.height);
                    fire_if_small(out, &file.path, &node.id, size, file.offset_of(&node.id));
                }
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_any_scene_inputs(host)
    }
}

/// Fire when `node` is under the minimum size on either side.
fn fire_if_small(
    out: &mut Out<'_, Layout005>,
    path: &str,
    id: &str,
    (width, height): (f32, f32),
    offset: usize,
) {
    if width < MIN_TARGET || height < MIN_TARGET {
        tracing::debug!(path, id, "LAYOUT005: target too small");
        out.fire_in(
            path,
            offset,
            format!(
                "interactive '{id}' is {width}x{height} px, below the {MIN_TARGET}x{MIN_TARGET} px minimum target size"
            ),
        );
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for Layout005 {
    fn subjects(&self, host: &P) -> usize {
        any_scene_subjects(host)
    }
}
