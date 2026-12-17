//! Text-on-background contrast of one scene document, read from its markup alone (T1, no browser).
//!
//! Each element that holds its own text is judged as the browser would paint it: the `color` and
//! the stack of backgrounds are resolved down the element tree (inline `style` attributes and the
//! `<style>` rules the solver applies, `var(--token)` read through the token map), an
//! unspecified `color` is the browser's black and an unspecified backdrop its white. What this
//! cannot judge it says so instead of guessing: a background image or gradient, an undefined
//! token, an unparsable colour. CONTRAST002 reports the verdicts.

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK

use crunk_layout::style::{TokenMap, element_decls_all};
use crunk_scene::SceneDoc;
use crunk_spec::catalog::{CONTRAST_AA_FLOOR, CONTRAST_AA_LARGE_FLOOR};
use crunk_values::Color;

/// Tags that hold no painted text.
const NO_TEXT_TAGS: &[&str] = &["style", "script", "title", "head", "meta", "link"];

/// A font size at or above which text is large (WCAG: 18pt), in CSS px.
const LARGE_PX: f64 = 24.0;

/// A bold font size at or above which text is large (WCAG: 14pt bold), in CSS px.
const LARGE_BOLD_PX: f64 = 18.66;

/// The browser's default font size, in CSS px.
const DEFAULT_PX: f64 = 16.0;

/// One text element's measured pair.
#[derive(Debug, Clone, PartialEq)]
pub struct TextPair {
    /// Index into [`SceneDoc::elements`].
    pub element: usize,
    /// The text colour, composited over the backdrop when it is translucent.
    pub foreground: Color,
    /// The opaque backdrop the text sits on.
    pub background: Color,
    /// The WCAG 2.x ratio of the two.
    pub ratio: f64,
    /// The floor the text must reach: 4.5, or 3.0 for large text.
    pub floor: f64,
    /// Whether the text counts as large.
    pub large: bool,
}

impl TextPair {
    /// True when the ratio is below the floor.
    #[must_use]
    pub fn fails(&self) -> bool {
        self.ratio < self.floor
    }
}

/// Every text element of a scene, judged or set aside.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneContrast {
    /// The judged pairs, in document order.
    pub pairs: Vec<TextPair>,
    /// Text elements (indices) whose colour or backdrop could not be resolved, in document order.
    pub unjudged: Vec<usize>,
}

/// What an element paints behind itself.
#[derive(Debug, Clone, Copy)]
enum Layer {
    /// Nothing declared: the parent's backdrop shows through.
    Open,
    /// A colour, possibly translucent.
    Colour(Color),
    /// An image, gradient or something unreadable: the backdrop is unknown.
    Unknown,
}

/// The inherited and resolved paint state of one element.
#[derive(Debug, Clone, Copy)]
struct State {
    /// The text colour; `None` when it could not be resolved.
    color: Option<Color>,
    /// The opaque colour behind the element; `None` when unknown.
    backdrop: Option<Color>,
    /// The font size in px.
    size: f64,
    /// Whether the font weight is bold.
    bold: bool,
    /// Whether the element or an ancestor is `display: none`; no descendant can undo it.
    hidden: bool,
    /// Whether `visibility` is `hidden`; a descendant that sets `visibility: visible` is painted.
    invisible: bool,
    /// The product of the `opacity` of the element and its ancestors (1 when none fades it).
    opacity: f64,
    /// The opaque colour under the outermost faded element, which its text and backdrop fade into.
    fade_base: Option<Color>,
}

impl State {
    /// The browser's defaults at the root: black text on a white page.
    const ROOT: Self = Self {
        color: Some(Color::new(0.0, 0.0, 0.0, 1.0)),
        backdrop: Some(Color::new(1.0, 1.0, 1.0, 1.0)),
        size: DEFAULT_PX,
        bold: false,
        hidden: false,
        invisible: false,
        opacity: 1.0,
        fade_base: Some(Color::new(1.0, 1.0, 1.0, 1.0)),
    };
}

use super::blend;

// frob:ticket 01M963MBKZR1WT5HS9PEYTJMV3
/// The CSS `opacity` value as a fraction (a number or a percentage), clamped to 0..=1.
fn opacity_of(value: &str) -> Option<f64> {
    let value = value.trim();
    let fraction = match value.strip_suffix('%') {
        Some(percent) => percent.trim().parse::<f64>().ok()? / 100.0,
        None => value.parse::<f64>().ok()?,
    };
    fraction.is_finite().then(|| fraction.clamp(0.0, 1.0))
}

/// The value with a trailing `!important` removed, trimmed, and every `var()` substituted; `None`
/// when a `var()` cannot be resolved.
fn resolved(tokens: &TokenMap, raw: &str) -> Option<String> {
    let value = raw.trim();
    let value = value
        .strip_suffix("!important")
        .map_or(value, str::trim_end)
        .trim();
    if value.contains("var(") {
        tokens.substitute(value)
    } else {
        Some(value.to_owned())
    }
}

/// A CSS font size in px, given the parent's size for relative units.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn font_px(value: &str, parent: f64) -> Option<f64> {
    let value = value.trim().to_ascii_lowercase();
    named_font_px(&value).or_else(|| unit_font_px(&value, parent))
}

/// The px size of an absolute-size keyword (`small`, `x-large`), lowercase.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn named_font_px(value: &str) -> Option<f64> {
    let named = [
        ("xx-small", 9.0),
        ("x-small", 10.0),
        ("small", 13.0),
        ("medium", 16.0),
        ("large", 18.0),
        ("x-large", 24.0),
        ("xx-large", 32.0),
    ];
    named
        .iter()
        .find(|(name, _)| *name == value)
        .map(|(_, px)| *px)
}

/// The px size of a number with a unit (`px`, `rem`, `em`, `pt`, `%`), lowercase; `em` and `%`
/// scale `parent`. A non-positive or non-finite size is `None`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn unit_font_px(value: &str, parent: f64) -> Option<f64> {
    let units = [
        ("px", 1.0),
        ("rem", DEFAULT_PX),
        ("em", parent),
        ("pt", 4.0 / 3.0),
        ("%", parent / 100.0),
    ];
    let (number, scale) = units
        .iter()
        .find_map(|(unit, scale)| value.strip_suffix(unit).map(|n| (n, *scale)))?;
    let px = number.trim().parse::<f64>().ok()? * scale;
    (px.is_finite() && px > 0.0).then_some(px)
}

/// The first whitespace-separated part of a `background` shorthand (outside parentheses) that is
/// a colour.
fn shorthand_colour(value: &str) -> Option<Color> {
    let (mut depth, mut start) = (0usize, 0usize);
    let mut parts = Vec::new();
    for (i, c) in value.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            c if c.is_whitespace() && depth == 0 => {
                parts.push(&value[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(&value[start..]);
    parts
        .into_iter()
        .filter(|p| !p.is_empty())
        .find_map(|p| Color::parse(p).ok())
}

/// The layer a `background` or `background-color` declaration paints.
fn layer_of(property: &str, value: &str) -> Layer {
    let lowered = value.to_ascii_lowercase();
    if lowered == "none" || lowered == "transparent" {
        return Layer::Open;
    }
    if property == "background" {
        if lowered.contains("url(")
            || lowered.contains("gradient(")
            || lowered.contains("image-set(")
        {
            return Layer::Unknown;
        }
        return shorthand_colour(&lowered).map_or(Layer::Unknown, colour_layer);
    }
    Color::parse(&lowered).map_or(Layer::Unknown, colour_layer)
}

/// A colour as a layer: a fully transparent one paints nothing.
fn colour_layer(colour: Color) -> Layer {
    if colour.a <= 0.0 {
        Layer::Open
    } else {
        Layer::Colour(colour)
    }
}

// frob:ticket 01M92Y5QEQVGQH5ZS5703Z698C
// frob:ticket 01M97DRX8EA3309BMHCW1BZ1H1
/// An element's own `disabled` or `aria-disabled`: inactive controls are exempt from contrast. In
/// HTML the mere presence of `disabled` disables a control, whatever its value; `aria-disabled`
/// follows ARIA, where only `true` counts.
fn is_inactive(el: &crunk_scene::SceneElement) -> bool {
    el.attributes.iter().any(|(name, value)| {
        name == "disabled" || (name == "aria-disabled" && value.trim().eq_ignore_ascii_case("true"))
    })
}

/// Judge every text element of `doc`, reading `var()` through `tokens`.
#[must_use]
pub fn measure_scene(doc: &SceneDoc, tokens: &TokenMap) -> SceneContrast {
    let mut out = SceneContrast::default();
    let mut states: Vec<State> = Vec::with_capacity(doc.elements.len());
    let table = element_decls_all(doc);
    for (index, el) in doc.elements.iter().enumerate() {
        let parent = el
            .parent
            .filter(|p| *p < index)
            .map_or(State::ROOT, |p| states[p]);
        let state = element_state(&table[index], tokens, parent);
        states.push(state);
        let holds_text =
            !el.text.is_empty() && !NO_TEXT_TAGS.contains(&el.tag.to_ascii_lowercase().as_str());
        if !holds_text || state.hidden || state.invisible || is_inactive(el) {
            continue;
        }
        let (Some(color), Some(backdrop)) = (state.color, state.backdrop) else {
            tracing::debug!(
                element = index,
                "text colour or backdrop cannot be resolved"
            );
            out.unjudged.push(index);
            continue;
        };
        let foreground = if color.is_opaque() {
            color
        } else {
            blend(color, backdrop)
        };
        // frob:ticket 01M963MBKZR1WT5HS9PEYTJMV3
        let (foreground, backdrop) = if state.opacity < 1.0 {
            let Some(base) = state.fade_base else {
                out.unjudged.push(index);
                continue;
            };
            let fade = |c: Color| blend(Color::new(c.r, c.g, c.b, state.opacity), base);
            (fade(foreground), fade(backdrop))
        } else {
            (foreground, backdrop)
        };
        let large = state.size >= LARGE_PX || (state.bold && state.size >= LARGE_BOLD_PX);
        out.pairs.push(TextPair {
            element: index,
            foreground,
            background: backdrop,
            ratio: foreground.contrast_ratio(backdrop),
            floor: if large {
                CONTRAST_AA_LARGE_FLOOR
            } else {
                CONTRAST_AA_FLOOR
            },
            large,
        });
    }
    out
}

/// The paint state of an element with declarations `decls` given its parent's.
fn element_state(decls: &[(String, String)], tokens: &TokenMap, parent: State) -> State {
    // The backdrop is rebuilt below from this element's own layer.
    let mut state = parent;
    let mut layer = Layer::Open;
    let mut image = false;
    for (property, raw) in decls {
        let property = property.to_ascii_lowercase();
        let value = resolved(tokens, raw);
        match property.as_str() {
            "color" => {
                state.color = match value.as_deref().map(str::to_ascii_lowercase).as_deref() {
                    None => None,
                    Some("inherit" | "currentcolor" | "unset") => parent.color,
                    Some(v) => Color::parse(v).ok(),
                };
            }
            "background" | "background-color" => {
                layer = match value.as_deref() {
                    Some(v) => layer_of(&property, v),
                    None => Layer::Unknown,
                };
            }
            "background-image" => {
                image = value
                    .as_deref()
                    .is_none_or(|v| !v.eq_ignore_ascii_case("none"));
            }
            "font-size" => {
                state.size = value
                    .as_deref()
                    .and_then(|v| font_px(v, parent.size))
                    .unwrap_or(parent.size);
            }
            "font-weight" => {
                if let Some(v) = value.as_deref().map(str::to_ascii_lowercase) {
                    match v.as_str() {
                        "bold" | "bolder" => state.bold = true,
                        "normal" | "lighter" => state.bold = false,
                        n => {
                            if let Ok(weight) = n.parse::<u32>() {
                                state.bold = weight >= 700;
                            }
                        }
                    }
                }
            }
            "display"
                if value
                    .as_deref()
                    .is_some_and(|v| v.eq_ignore_ascii_case("none")) =>
            {
                state.hidden = true;
            }
            // frob:ticket 01M963MBKZR1WT5HS9PEYTJMV3
            "opacity" => {
                if let Some(o) = value.as_deref().and_then(opacity_of) {
                    if parent.opacity >= 1.0 {
                        state.fade_base = parent.backdrop;
                    }
                    state.opacity = parent.opacity * o;
                }
            }
            "visibility" => {
                if let Some(v) = value.as_deref() {
                    if v.eq_ignore_ascii_case("hidden") || v.eq_ignore_ascii_case("collapse") {
                        state.invisible = true;
                    } else if v.eq_ignore_ascii_case("visible") {
                        state.invisible = false;
                    }
                }
            }
            _ => {}
        }
    }
    if image {
        layer = Layer::Unknown;
    }
    state.backdrop = match layer {
        Layer::Open => parent.backdrop,
        Layer::Colour(c) if c.is_opaque() => Some(c),
        Layer::Colour(c) => parent.backdrop.map(|under| blend(c, under)),
        Layer::Unknown => None,
    };
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element_with(attributes: &[(&str, &str)]) -> crunk_scene::SceneElement {
        crunk_scene::SceneElement {
            tag: "button".to_owned(),
            kind: crunk_scene::ElementKind::Html,
            data_id: None,
            attributes: attributes
                .iter()
                .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()))
                .collect(),
            parent: None,
            text: vec!["Go".to_owned()],
            offset: 0,
            line: 1,
        }
    }

    // frob:ticket 01M92Y5QEQVGQH5ZS5703Z698C
    // frob:tests crates/crunk-rules/src/contrast/scene.rs::is_inactive
    #[test]
    fn any_disabled_attribute_is_inactive_whatever_its_value() {
        for value in ["true", "", "false", "disabled"] {
            assert!(
                is_inactive(&element_with(&[("disabled", value)])),
                "{value}"
            );
        }
    }

    // frob:ticket 01M92Y5QEQVGQH5ZS5703Z698C
    // frob:tests crates/crunk-rules/src/contrast/scene.rs::is_inactive
    #[test]
    fn aria_disabled_is_inactive_only_when_true() {
        assert!(is_inactive(&element_with(&[("aria-disabled", "true")])));
        assert!(!is_inactive(&element_with(&[("aria-disabled", "false")])));
        assert!(!is_inactive(&element_with(&[])));
    }

    // frob:ticket 01M97DRX8EA3309BMHCW1BZ1H1
    // frob:tests crates/crunk-rules/src/contrast/scene.rs::is_inactive
    #[test]
    fn aria_disabled_true_is_matched_in_any_letter_case() {
        assert!(is_inactive(&element_with(&[("aria-disabled", "True")])));
        assert!(is_inactive(&element_with(&[("aria-disabled", " TRUE ")])));
    }

    // frob:tests crates/crunk-rules/src/contrast/scene.rs::shorthand_colour
    #[test]
    fn a_multibyte_space_in_a_background_shorthand_does_not_split_a_character() {
        let found = shorthand_colour("no-repeat\u{a0}#ff0000 center");
        assert_eq!(found, Color::parse("#ff0000").ok());
    }

    // frob:tests crates/crunk-rules/src/contrast/scene.rs::shorthand_colour
    #[test]
    fn an_ideographic_space_after_a_colour_function_does_not_split_a_character() {
        let wide = shorthand_colour("rgb(1,2,3)\u{3000}");
        assert_eq!(wide, Color::parse("rgb(1,2,3)").ok());
    }
}
