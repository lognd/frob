//! Contrast judgments shared by CONTRAST001 and the later contrast rules (port of
//! `crunk/rules/_contrast.py`): the WCAG 2.2 ratio is the gate.
//!
//! APCA is advisory and opt-in through `contrast_model` (docs/design/crunk/crunk.md section 6); the spec does not
//! declare that key yet, so only the WCAG ratio is measured here.

// frob:ticket 01M43ATB4X0B56W8T0G8MQFYVM

pub mod scene;

use crunk_values::Color;

// frob:ticket 01M963MQ8717X5ZZ96SB14GG3R
/// `top` painted over the opaque `under`: the colour the eye sees, always opaque.
pub fn blend(top: Color, under: Color) -> Color {
    let mix = |t: f64, u: f64| t * top.a + u * (1.0 - top.a);
    Color::new(
        mix(top.r, under.r),
        mix(top.g, under.g),
        mix(top.b, under.b),
        1.0,
    )
}

// frob:ticket 01M963MQ8717X5ZZ96SB14GG3R
/// The WCAG ratio of `fg` on `bg` as painted: a translucent background lies over the white page
/// and a translucent foreground over that background, so `#00000066` on white is about 2.9, not 21.
pub fn painted_ratio(fg: Color, bg: Color) -> f64 {
    let page = Color::new(1.0, 1.0, 1.0, 1.0);
    let bg = if bg.is_opaque() { bg } else { blend(bg, page) };
    let fg = if fg.is_opaque() { fg } else { blend(fg, bg) };
    fg.contrast_ratio(bg)
}

use crunk_spec::DesignSpec;

use crate::mode::Mode;

// frob:ticket 01M963KN0SJQF243SCQ0967T77
/// `ratio` for a message about `floor`: two decimals, unless rounding would show a failing ratio
/// as at or above its floor (4.49999958 is not "4.50"), then enough digits to be self-consistent.
pub fn ratio_text(ratio: f64, floor: f64) -> String {
    let short = format!("{ratio:.2}");
    let rounds_up = short.parse::<f64>().is_ok_and(|r| r >= floor);
    if ratio >= floor || !rounds_up {
        return short;
    }
    format!("{ratio:.7}").trim_end_matches('0').to_owned()
}

/// One declared role pair measured in one mode.
#[derive(Debug, Clone, PartialEq)]
pub struct Measured {
    /// The role name from `[palette.roles]`.
    pub role: String,
    /// Palette name of the foreground.
    pub foreground: String,
    /// Palette name of the background.
    pub background: String,
    /// The WCAG 2.x contrast ratio of the pair.
    pub ratio: f64,
    /// The role's own floor (4.5 by default, lower for the large-text exception).
    pub floor: f64,
}

impl Measured {
    /// True when the ratio is below the role's floor.
    pub fn fails(&self) -> bool {
        self.ratio < self.floor
    }
}

/// Every `[palette.roles]` pair measured in `mode`, in declaration order.
///
/// A role naming a palette entry the mode lacks is skipped with a warning: the spec validates
/// role names at load, so it only happens for a mode palette that omits an entry.
pub fn measure_roles(spec: &DesignSpec, mode: &Mode) -> Vec<Measured> {
    let palette = mode.palette(spec);
    let colour = |name: &str| palette.iter().find(|(n, _)| *n == name).map(|(_, c)| *c);
    spec.roles
        .iter()
        .filter_map(|(role, pair)| {
            let (Some(fg), Some(bg)) = (colour(&pair.foreground), colour(&pair.background)) else {
                tracing::warn!(role, mode = %mode.name, "role names a colour the mode lacks");
                return None;
            };
            Some(Measured {
                role: role.clone(),
                foreground: pair.foreground.clone(),
                background: pair.background.clone(),
                ratio: painted_ratio(fg, bg),
                floor: pair.floor,
            })
        })
        .collect()
}
