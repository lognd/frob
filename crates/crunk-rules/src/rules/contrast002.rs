//! CONTRAST002: text in a scene document whose colour against its background is below the WCAG floor (4.5, or 3.0 for large text), judged in every palette mode. Off when the project has no scene documents.

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK

use gob_rules::{Measured, Out, RepoRule, rule};

use crate::contrast::scene::measure_scene;
use crate::host::{CrunkHost, missing_scene_doc_inputs, scene_doc_subjects};
use crate::mode::modes;

/// A scene text element whose colour pair is below its floor.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "CONTRAST002",
    slug = "scene-text-contrast-below-floor",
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
pub struct Contrast002;

impl<P: ?Sized + CrunkHost> RepoRule<P> for Contrast002 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let (Some(spec), Some(facts)) = (host.spec(), host.scene_docs()) else {
            return;
        };
        for mode in modes(spec) {
            for file in &facts.files {
                let tokens = facts.tokens_in(file, &mode);
                // A mode that changes no token reads the same colours: the default pass judged it.
                if !mode.is_default() && tokens == file.tokens() {
                    continue;
                }
                let verdict = measure_scene(&file.doc, tokens);
                for pair in verdict.pairs.iter().filter(|p| p.fails()) {
                    let el = &file.doc.elements[pair.element];
                    tracing::debug!(path = %file.path, ratio = pair.ratio, mode = %mode.name, "CONTRAST002: below floor");
                    out.fire_in(
                        &file.path,
                        el.offset,
                        format!(
                            "{} (line {}) text {} on {} has contrast {}, below the {:.1} floor for {} text{}; pick a text or background colour that clears it",
                            file.element_label(el.offset),
                            el.line,
                            pair.foreground.rgb_hex(),
                            pair.background.rgb_hex(),
                            crate::contrast::ratio_text(pair.ratio, pair.floor),
                            pair.floor,
                            if pair.large { "large" } else { "normal" },
                            mode.suffix(),
                        ),
                    );
                }
                if let Some(&first) = verdict.unjudged.first() {
                    let el = &file.doc.elements[first];
                    out.unresolved_in(
                        &file.path,
                        el.offset,
                        format!(
                            "{} text element(s), the first {} (line {}), have a colour or background this check cannot resolve (an image, gradient, undefined token or unparsable colour){}; the rendered contrast check judges them",
                            verdict.unjudged.len(),
                            file.element_label(el.offset),
                            el.line,
                            mode.suffix(),
                        ),
                    );
                }
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_scene_doc_inputs(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for Contrast002 {
    fn subjects(&self, host: &P) -> usize {
        scene_doc_subjects(host)
    }
}
