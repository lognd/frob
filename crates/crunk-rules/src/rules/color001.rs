//! COLOR001: a colour literal that is not a palette colour (port of `crunk/rules/_color.py`
//! `color001`; design: `docs/design/crunk/crunk.md` section 6, D115).
//!
//! The literals come from [`crunk_ingest`]: the colours of every declaration and custom property
//! of the CSS sheets and of the JSX style props and `className` sites, each with its own byte span.
//! The palette maths is `crunk-values` through [`crate::color::Palette`]. The rule runs once per
//! declared mode ([`crate::mode`]); the spec may declare `[palette.modes.<name>]` overlays.
//!
//! Divergences from the Python rule: the finding is located at the colour token, not at the
//! declaration line; a Tier A fix replaces the literal with the nearest token (translucent colours
//! as `color-mix(...)`) in the default mode when it is within `color_tolerance`, and the message
//! says when it is not; a literal that is not
//! a colour (`inherit`, `calc()`) is skipped by ingest, but a colour-looking one that cannot be read
//! (an unsupported `color()` space, a relative colour, a malformed hex run) is an Unresolved
//! finding, never silently clean; waivers are the pipeline's exceptions, not an in-rule lookup.

// frob:ticket 01M54H34N0CPKAZ7TP91EYXGVV
// frob:ticket 01M43ATB4X0B56W8T0G8MQFYVM
// frob:ticket 01M48R0538K77RY0W3W6AN9XJY
// frob:ticket 01M963KN0SJQF243SCQ0967T77
// frob:ticket 01M97DS0913T70GYGEK0WT6HRZ

use crunk_spec::naming::color_token;
use crunk_values::{Color, ColorError};
use gob_rules::{Measured, Out, RepoRule, rule};

use crate::color::{Palette, off_palette_message};
use crate::fixes::{SUGGESTION_ONLY, color_replacement, machine_if_safe, replace_span};
use crate::host::{CrunkHost, missing_inputs};
use crate::mode::modes;
use crate::sheets::{examined_sheets, is_tokens_sheet, site_path};

/// A colour literal that is not a palette colour (and not a translucent variant of an opaque one).
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "COLOR001",
    slug = "color-off-palette",
    severity = Error,
    polarity = Pplus,
    must_measure = true,
    scope = Repo,
    fix = Deterministic,
    applies = universal(needs = [Style], min_fidelity = F1),
    host = CrunkHost,
    version = 2,
    since = "0.532.0",
)]
pub struct Color001;

impl<P: ?Sized + CrunkHost> RepoRule<P> for Color001 {
    // frob:ticket 01M9KRRM0A3BMEF082CJQ6PAAG
    // frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let (Some(spec), Some(styles)) = (host.spec(), host.styles()) else {
            return;
        };
        // frob:ticket 01M96D36GFRFYSVCHCDCZ7B5CR
        // A literal is judged once, against the default palette: it is not off-palette when ANY
        // mode's palette holds it (a dark value in a dark block), and an off-palette one is
        // reported once, not once per mode.
        let all_modes = modes(spec);
        let every: Vec<Palette> = all_modes
            .iter()
            .map(|m| Palette::new(m.palette(spec)))
            .collect();
        for mode in all_modes.into_iter().take(1) {
            let palette = Palette::new(mode.palette(spec));
            for sheet in styles.sheets.iter().filter(|s| !is_tokens_sheet(s)) {
                let path = site_path(spec, &sheet.path);
                for span in sheet.declarations.iter().flat_map(|d| &d.unreadable_colors) {
                    tracing::debug!(%path, mode = %mode.name, "COLOR001: unreadable colour literal");
                    let literal = sheet.source.get(span.0..span.1).unwrap_or_default();
                    out.unresolved_in(
                        &path,
                        span.0,
                        format!(
                            "the colour literal `{literal}` could not be read ({}), so it was not checked against the palette{}",
                            unreadable_reason(literal),
                            mode.suffix()
                        ),
                    );
                }
                for located in sheet.declarations.iter().flat_map(|d| &d.colors) {
                    // A fully transparent colour (`transparent`, `rgba(.., 0)`) paints nothing, so it
                    // has no hue to hold to the palette.
                    if is_invisible(located.color)
                        || every.iter().any(|p| p.conforms(located.color))
                    {
                        continue;
                    }
                    let Some((name, distance)) = palette.nearest(located.color) else {
                        tracing::debug!(%path, "COLOR001: the palette is empty, nothing to suggest");
                        continue;
                    };
                    let literal = sheet
                        .source
                        .get(located.span.0..located.span.1)
                        .unwrap_or_default();
                    let token = color_token(&spec.tokens, name);
                    let near = distance <= spec.lint.color_tolerance;
                    tracing::debug!(%path, mode = %mode.name, %token, distance, "COLOR001: off-palette literal");
                    let message = format!(
                        "{}{}",
                        off_palette_message(literal, located.color, &token, distance, near),
                        mode.suffix()
                    );
                    if near && mode.is_default() {
                        let target = palette.color_of(name);
                        let keeps =
                            target.is_some_and(|t| palette.keeps_contrast(located.color, t));
                        let fix = machine_if_safe(
                            replace_span(
                                format!("use var({token})"),
                                located.span,
                                color_replacement(located.color, &token),
                            ),
                            distance,
                            keeps,
                        );
                        let message = if fix.applicability == gob_rules::Applicability::Machine {
                            message
                        } else {
                            format!("{message}{SUGGESTION_ONLY}")
                        };
                        out.fire_in_with_fix(&path, located.span.0, message, fix);
                    } else {
                        out.fire_in(&path, located.span.0, message);
                    }
                }
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_inputs(host)
    }
}

// frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S
/// Why `literal` is not a readable colour: the colour parser's own refusal, with a form that is
/// no colour syntax at all (`color-mix()` without a `var()`) named as one that is mixed at render time.
fn unreadable_reason(literal: &str) -> String {
    match Color::parse(literal) {
        Err(ColorError::Unrecognized(_)) => {
            "it is not a hex, rgb, hsl, oklch or named colour, so its value is only known at render time; \
             give it as a palette token or a colour this checker can read"
                .to_owned()
        }
        Err(other) => other.to_string(),
        Ok(_) => "it was read as a colour elsewhere".to_owned(),
    }
}

// frob:ticket 01M9P137XPNEYC3BP0NYGKMRXH
/// Whether `color` is fully transparent, so it paints nothing and is never off-palette.
fn is_invisible(color: crunk_values::Color) -> bool {
    color.a <= 0.0
}

impl<P: ?Sized + CrunkHost> Measured<P> for Color001 {
    fn subjects(&self, host: &P) -> usize {
        host.styles().map_or(0, examined_sheets)
    }
}
