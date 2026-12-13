//! What `crunk check` did not analyze, said out loud: an input class the run saw but no rule read
//! is reported as a warning with its reason and remedy, never skipped in silence.

// frob:ticket 01M963KZVFZHWGSBY45G8CFCYM

use gob_check::Snapshot;

use crate::Crunk;

// frob:ticket 01M9MHQ50SPN9PB6HP9YW8C588
/// Warnings naming the inputs the run saw but did not analyze.
pub fn notes(snap: &Snapshot<Crunk>) -> Vec<String> {
    let mut out = Vec::new();
    let html = snap
        .core
        .entries
        .iter()
        .filter(|e| e.language.tag() == "html")
        .count();
    // frob:ticket 01M96D340GVHZPT9MFQ89MSV0S
    // With the pack on the markup rules ran; the guide states what they do not cover.
    let pack_on = snap.inputs.spec.as_ref().is_some_and(|s| s.packs.crunk_web);
    if html > 0 && !pack_on {
        out.push(format!(
            "not analyzed: {html} HTML file(s) are not checked for contrast, target size or labels (crunk reads scene documents under design/scenes, CSS design tokens and, with `[packs] crunk_web = true`, the markup rules A11Y/SEO/LAUNCH/WEBPERF); enable the pack or run the rendered check (`crunk render`)"
        ));
    }
    if let Some(why) = snap.inputs.tailwind.as_ref().and_then(|t| t.unanswered()) {
        out.push(format!(
            "not analyzed: Tailwind utilities were not resolved ({why}); utility colours, sizes and spacing are unchecked (`crunk doctor` shows what Tailwind needs)"
        ));
    }
    // frob:ticket 01M9PTHJKKE0H25QF8VY13BP97
    // crunk has no warning level (rules.md 6.1.1): `warn` gates like `error`, so say so.
    if let Some(spec) = snap.inputs.spec.as_ref() {
        for (rule, severity) in &spec.lint.rules {
            if *severity == crunk_spec::Severity::Warn {
                out.push(format!(
                    "[lint] {rule} = \"warn\" is read as error: crunk has no warning level, so its findings still fail the run; use \"error\" or \"off\""
                ));
            }
        }
    }
    tracing::debug!(notes = out.len(), "coverage notes");
    out
}
