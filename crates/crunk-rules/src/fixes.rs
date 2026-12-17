//! Tier A fix payloads shared by COLOR001, SPACE001, TYPE001, RADIUS001 and SIZE001: replace the
//! off-scale token with its design token, only when the nearest candidate is inside the spec's
//! tolerance (design: `docs/design/crunk/crunk.md` section 6).
//!
//! A fix is a single machine-applicable edit of the literal's own byte span. An opaque colour
//! becomes `var(--token)`; a translucent one becomes `color-mix(in srgb, var(--token) N%,
//! transparent)` so its alpha survives. A negative length gets no fix (`var()` cannot carry the
//! sign), and nothing outside the tolerance is ever rewritten.

// frob:ticket 01M54H34N0CPKAZ7TP91EYXGVV

use crunk_values::Color;
use gob_rules::{Applicability, EmittedEdit, EmittedFix};

/// The fix replacing the literal at `span` with `replacement`, applied without review.
pub fn replace_span(title: String, span: (usize, usize), replacement: String) -> EmittedFix {
    tracing::debug!(?span, %replacement, "attaching a Tier A replace fix");
    EmittedFix {
        title,
        applicability: Applicability::Machine,
        edits: vec![EmittedEdit {
            start: span.0,
            end: span.1,
            replacement,
        }],
    }
}

/// The tail of a finding whose fix is only a suggestion: `crunk check --fix` applies machine fixes only, and
/// there is no verb that applies suggestions, so the author edits the line by hand.
pub const SUGGESTION_ONLY: &str =
    " (suggestion only: `crunk check --fix` does not apply it, edit it by hand)";

// frob:ticket 01M963KN0SJQF243SCQ0967T77
/// The largest `deltaE_OK` (times 100) at which a colour rewrite is applied without review: about
/// one just-noticeable difference, so the rendered colour does not visibly change.
pub const MACHINE_COLOR_DELTA: f64 = 2.0;

// frob:ticket 01M963KN0SJQF243SCQ0967T77
/// The same fix, downgraded to a suggestion a human must accept unless the replacement is within
/// [`MACHINE_COLOR_DELTA`] of the literal and `keeps_contrast` (verified against the palette).
pub fn machine_if_safe(mut fix: EmittedFix, distance: f64, keeps_contrast: bool) -> EmittedFix {
    if distance > MACHINE_COLOR_DELTA || !keeps_contrast {
        tracing::debug!(
            distance,
            keeps_contrast,
            "colour fix downgraded to a suggestion"
        );
        fix.applicability = Applicability::MaybeIncorrect;
    }
    fix
}

/// The CSS that stands for `color` re-expressed over the custom property `token`.
pub fn color_replacement(color: Color, token: &str) -> String {
    if color.is_opaque() {
        return format!("var({token})");
    }
    let percent = format!("{:.2}", color.a * 100.0);
    let percent = percent.trim_end_matches('0').trim_end_matches('.');
    format!("color-mix(in srgb, var({token}) {percent}%, transparent)")
}
