//! SCENE006: a scene element carries `data-copy` but no text and no child elements, so the solver measures it as zero size. Off when the project has no scene documents.

// frob:ticket 01M8MMBFXP04QWEKR3JGBQGHRY

use gob_rules::{Measured, Out, RepoRule, rule};

use crate::content_files::COPY_ATTR;
use crate::host::{CrunkHost, missing_scene_doc_inputs, scene_doc_subjects};

// frob:ticket 01M8MRHBBA28ZWPCP8D5NQ7YBA
/// HTML void elements: they cannot hold text, so an empty one is correct.
const VOID_TAGS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// A `data-copy` element with nothing inside it.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "SCENE006",
    slug = "scene-copy-element-empty",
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
pub struct Scene006;

impl<P: ?Sized + CrunkHost> RepoRule<P> for Scene006 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let Some(facts) = host.scene_docs() else {
            return;
        };
        for file in &facts.files {
            let elements = &file.doc.elements;
            let parents: std::collections::BTreeSet<usize> =
                elements.iter().filter_map(|e| e.parent).collect();
            for (index, el) in elements.iter().enumerate() {
                let Some((_, key)) = el.attributes.iter().find(|(name, _)| name == COPY_ATTR)
                else {
                    continue;
                };
                if VOID_TAGS.contains(&el.tag.to_ascii_lowercase().as_str()) {
                    continue;
                }
                let has_child = parents.contains(&index);
                if !el.text.is_empty() || has_child {
                    continue;
                }
                let key = key.trim();
                let label = file.element_label(el.offset);
                let message = format!(
                    "{label} (line {}) carries data-copy '{key}' but has no text inside, so the solver measures it as 0x0 and its layout is not judged; write the copy between the tags (data-copy only names the content key, it is not substituted into the scene)",
                    el.line
                );
                tracing::debug!(path = %file.path, key, "SCENE006: empty data-copy element");
                out.fire_in(&file.path, el.offset, message);
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_scene_doc_inputs(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for Scene006 {
    fn subjects(&self, host: &P) -> usize {
        scene_doc_subjects(host)
    }
}
