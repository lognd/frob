//! LAYOUT005: an interactive scene node smaller than the WCAG 2.2 AA minimum target size of 24x24 CSS px, read from the crunk-layout solve of each `design/scenes/*.scene.html` (and the older `*.scene.json`, where the node is flagged `interactive`). Disabled controls, hidden inputs, `tabindex="-1"` elements and links inside a sentence (WCAG 2.5.8 inline exception) are exempt, as is an undersized target with a 24 px circle of clear space around its centre (the spacing exception). Off when the project has no scene files.

// frob:ticket 01M4CXRHCPXFBNQDX85QY70Q62
// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
// frob:ticket 01M963N7EB4DC6XKTGGA6Q3VNV
// frob:ticket 01M97DRZW5BQCXSHPSS5E5YTZ1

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
                let rects: Vec<Rect> = solve
                    .nodes
                    .iter()
                    .filter(|n| targets.contains(n.id.as_str()))
                    .map(|n| Rect::new(&n.id, (n.x, n.y), (n.width, n.height)))
                    .collect();
                for rect in &rects {
                    fire_if_small(out, &file.path, rect, &rects, file.offset_of(rect.id));
                }
            }
        }
        if let Some(scenes) = host.scenes() {
            for file in &scenes.files {
                let rects: Vec<Rect> = file
                    .solve
                    .nodes
                    .iter()
                    .filter(|n| file.is_interactive(&n.id))
                    .map(|n| Rect::new(&n.id, (n.x, n.y), (n.width, n.height)))
                    .collect();
                for rect in &rects {
                    fire_if_small(out, &file.path, rect, &rects, file.offset_of(rect.id));
                }
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_any_scene_inputs(host)
    }
}

/// One target's solved box.
#[derive(Debug, Clone, Copy)]
struct Rect<'a> {
    id: &'a str,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl<'a> Rect<'a> {
    fn new(id: &'a str, (x, y): (f32, f32), (width, height): (f32, f32)) -> Self {
        Self {
            id,
            x,
            y,
            width,
            height,
        }
    }

    fn undersized(&self) -> bool {
        self.width < MIN_TARGET || self.height < MIN_TARGET
    }

    fn centre(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
}

// frob:ticket 01M97DRZW5BQCXSHPSS5E5YTZ1
/// WCAG 2.5.8 spacing exception: an undersized target passes when a 24 px circle centred on it
/// meets no other target and no other undersized target's circle.
fn spaced_apart(me: &Rect, all: &[Rect]) -> bool {
    let (cx, cy) = me.centre();
    let radius = MIN_TARGET / 2.0;
    all.iter().filter(|o| o.id != me.id).all(|o| {
        let (ox, oy) = o.centre();
        let apart = (cx - ox).hypot(cy - oy) >= MIN_TARGET || !o.undersized();
        let nx = cx.clamp(o.x, o.x + o.width);
        let ny = cy.clamp(o.y, o.y + o.height);
        apart && (cx - nx).hypot(cy - ny) >= radius
    })
}

// frob:ticket 01M97DRZW5BQCXSHPSS5E5YTZ1
/// Fire when `rect` is under the minimum size on either side and the spacing exception does not
/// apply.
fn fire_if_small(
    out: &mut Out<'_, Layout005>,
    path: &str,
    rect: &Rect,
    all: &[Rect],
    offset: usize,
) {
    if rect.undersized() && !spaced_apart(rect, all) {
        let (id, width, height) = (rect.id, rect.width, rect.height);
        tracing::debug!(path, id, "LAYOUT005: target too small");
        out.fire_in(
            path,
            offset,
            format!(
                "interactive '{id}' is {width}x{height} px, below the {MIN_TARGET}x{MIN_TARGET} px minimum target size (WCAG 2.5.8 spacing exception: keep a 24 px circle centred on it clear of other targets)"
            ),
        );
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for Layout005 {
    fn subjects(&self, host: &P) -> usize {
        any_scene_subjects(host)
    }
}
