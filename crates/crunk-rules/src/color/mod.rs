//! Colour judgments shared by COLOR001 and the rules that follow it: palette conformance and the
//! nearest palette entry (port of `crunk/rules/_color.py`).
//!
//! A literal conforms when its `to_hex()` matches a palette entry, or when it is translucent and
//! its `rgb_hex()` matches an opaque palette entry (a translucent variant of an opaque palette
//! colour is not a new colour).

// frob:ticket 01M43ATB4X0B56W8T0G8MQFYVM
// frob:ticket 01M48NF9E0WTVHPA4XQ3200J6N

use std::collections::BTreeSet;

use crunk_values::Color;

pub mod defs;

/// `deltaE_OK` is 0-1; messages and `[lint] color_tolerance` read it times this scale.
pub const DELTA_SCALE: f64 = 100.0;

/// A mode's palette with the hex sets conformance needs, kept with the entries for nearest lookups.
#[derive(Debug)]
pub struct Palette<'a> {
    entries: Vec<(&'a str, Color)>,
    exact: BTreeSet<String>,
    opaque_rgb: BTreeSet<String>,
}

impl<'a> Palette<'a> {
    /// The palette over `entries`, `(name, colour)` in declaration order.
    pub fn new(entries: Vec<(&'a str, Color)>) -> Self {
        Self {
            exact: entries.iter().map(|(_, c)| c.to_hex()).collect(),
            opaque_rgb: entries
                .iter()
                .filter(|(_, c)| c.is_opaque())
                .map(|(_, c)| c.rgb_hex())
                .collect(),
            entries,
        }
    }

    /// True when `color` needs no violation (exact hex, or translucent over an opaque entry).
    pub fn conforms(&self, color: Color) -> bool {
        self.exact.contains(&color.to_hex())
            || (!color.is_opaque() && self.opaque_rgb.contains(&color.rgb_hex()))
    }

    /// The colour of palette entry `name`.
    pub fn color_of(&self, name: &str) -> Option<Color> {
        self.entries
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, c)| *c)
    }

    // frob:ticket 01M963KN0SJQF243SCQ0967T77
    /// True when swapping `from` for `to` leaves its WCAG pass or fail against every palette entry
    /// unchanged at the 3 and 4.5 floors: the rewrite cannot turn a passing pair into a failing one.
    pub fn keeps_contrast(&self, from: Color, to: Color) -> bool {
        self.entries.iter().all(|(_, other)| {
            [3.0, 4.5].into_iter().all(|floor| {
                (from.contrast_ratio(*other) >= floor) == (to.contrast_ratio(*other) >= floor)
            })
        })
    }

    /// The closest palette entry by `deltaE_OK` and that distance (scaled by 100, so 2 is about one
    /// just-noticeable difference), first on ties; `None` for an empty palette. A colour with a
    /// non-finite channel has no distance, so it ranks after every entry that has one.
    pub fn nearest(&self, color: Color) -> Option<(&'a str, f64)> {
        self.entries
            .iter()
            .map(|(n, c)| (*n, finite_or_far(color.delta_e_ok(*c) * DELTA_SCALE)))
            .fold(None, |best: Option<(&str, f64)>, cur| match best {
                Some(b) if b.1 <= cur.1 => Some(b),
                _ => Some(cur),
            })
    }
}

/// `distance`, or infinity when it is not a number (a non-finite channel), so it sorts last.
fn finite_or_far(distance: f64) -> f64 {
    if distance.is_nan() {
        f64::INFINITY
    } else {
        distance
    }
}

// frob:ticket 01M9KRRM0A3BMEF082CJQ6PAAG
/// The COLOR001 message, alpha-aware: a translucent literal names the rgb distance and says the
/// fix preserves alpha. `within_tolerance` states whether the nearest entry is close enough to
/// replace automatically (`[lint] color_tolerance`). `literal` is the colour as the source wrote it.
pub fn off_palette_message(
    literal: &str,
    color: Color,
    token: &str,
    distance: f64,
    within_tolerance: bool,
) -> String {
    let hexed = literal;
    let mut message = if color.is_opaque() {
        format!("color {hexed} is not a palette color; nearest is {token} (distance {distance:.2})")
    } else {
        format!(
            "color {hexed} is not a palette color; nearest is {token} (rgb distance {distance:.2}); the fix preserves alpha"
        )
    };
    if !within_tolerance {
        message.push_str("; beyond color_tolerance, so no automatic replacement");
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-rules/src/color/mod.rs::Palette.nearest
    #[test]
    fn a_non_finite_colour_ranks_after_every_measurable_entry() {
        let bad = Color {
            r: f64::NAN,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        let palette = Palette::new(vec![("--a", Color::new(0.0, 0.0, 0.0, 1.0)), ("--b", bad)]);
        let (name, _) = palette
            .nearest(Color::new(0.1, 0.1, 0.1, 1.0))
            .expect("entry");
        assert_eq!(name, "--a");
        let (_, far) = palette.nearest(bad).expect("entry");
        assert!(far.is_infinite(), "{far}");
    }
}
