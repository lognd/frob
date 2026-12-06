//! What `crunk check` did not analyze, said out loud: an input class the run saw but no rule read
//! is reported as a warning with its reason and remedy, never skipped in silence.

// frob:ticket 01M963KZVFZHWGSBY45G8CFCYM

use gob_check::Snapshot;

use crate::Crunk;

/// Warnings naming the inputs the run saw but did not analyze.
pub fn notes(snap: &Snapshot<Crunk>) -> Vec<String> {
    let mut out = Vec::new();
    let html = snap
        .core
        .entries
        .iter()
        .filter(|e| e.language.tag() == "html")
        .count();
    if html > 0 {
        out.push(format!(
            "not analyzed: {html} HTML file(s) are not checked for contrast, target size or labels (crunk reads scene documents under design/scenes, CSS design tokens and, with `[packs] crunk_web = true`, the markup rules A11Y/SEO/LAUNCH/WEBPERF); run the rendered check (`crunk render`) or enable the pack"
        ));
    }
    if let Some(why) = snap.inputs.tailwind.as_ref().and_then(|t| t.unanswered()) {
        out.push(format!(
            "not analyzed: Tailwind utilities were not resolved ({why}); install node and the project's Tailwind (`crunk doctor` shows what is missing) or accept that utility colours, sizes and spacing are unchecked"
        ));
    }
    tracing::debug!(notes = out.len(), "coverage notes");
    out
}
