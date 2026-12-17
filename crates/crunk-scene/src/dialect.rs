//! The dialect's allow-lists: the CSS properties the layout solver implements (plus the paint and
//! text properties that map to design tokens) and the HTML tags a scene may use.

// frob:ticket 01M4CXRDTCFVJ4VPZKAJ22BXS0

/// The CSS properties a scene may declare, lowercase and sorted.
///
/// `box-shadow` is accepted as paint: the solver ignores it for layout and the browser render keeps it.
/// `background` is accepted only as a single colour (see [`background_is_colour_only`]).
///
/// Paint and interaction properties the solver does not use for layout are accepted so a real page
/// is not rejected for them: `cursor`, `object-fit`, `outline*`, `pointer-events`, `text-overflow`,
/// `text-transform`, `transform*`, `transition*`, `user-select` and `visibility`. `white-space`
/// is read (`nowrap` and `pre` stop wrapping). `animation` and `filter` stay absent.
///
/// Layout: `display`, block, flex (wrap in both directions) and grid (tracks, cells, spans),
/// absolute positioning, `gap`, padding and margin, min and max sizes and `aspect-ratio`. Paint and
/// text: the longhands that take a token (`color`, `background-color`, `border-*`, `font-*`).
/// Shorthands that can smuggle in an unsupported feature (`background`, `font`, `transition`,
/// `animation`, `filter`) are deliberately absent; their longhands are listed instead.
pub const SUPPORTED_PROPERTIES: &[&str] = &[
    "align-content",
    "align-items",
    "align-self",
    "aspect-ratio",
    "background-color",
    "border",
    "border-bottom",
    "border-bottom-color",
    "border-bottom-left-radius",
    "border-bottom-right-radius",
    "border-bottom-width",
    "border-color",
    "border-left",
    "border-left-color",
    "border-left-width",
    "border-radius",
    "border-right",
    "border-right-color",
    "border-right-width",
    "border-style",
    "border-top",
    "border-top-color",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-top-width",
    "border-width",
    "bottom",
    "box-shadow",
    "box-sizing",
    "color",
    "column-gap",
    "cursor",
    "display",
    "flex",
    "flex-basis",
    "flex-direction",
    "flex-flow",
    "flex-grow",
    "flex-shrink",
    "flex-wrap",
    "font-family",
    "font-size",
    "font-style",
    "font-weight",
    "gap",
    "grid",
    "grid-area",
    "grid-auto-columns",
    "grid-auto-flow",
    "grid-auto-rows",
    "grid-column",
    "grid-column-end",
    "grid-column-start",
    "grid-row",
    "grid-row-end",
    "grid-row-start",
    "grid-template",
    "grid-template-areas",
    "grid-template-columns",
    "grid-template-rows",
    "height",
    "inset",
    "justify-content",
    "justify-items",
    "justify-self",
    "left",
    "letter-spacing",
    "line-height",
    "margin",
    "margin-bottom",
    "margin-left",
    "margin-right",
    "margin-top",
    "max-height",
    "max-width",
    "min-height",
    "min-width",
    "object-fit",
    "opacity",
    "order",
    "outline",
    "outline-color",
    "outline-offset",
    "outline-style",
    "outline-width",
    "overflow",
    "overflow-x",
    "overflow-y",
    "padding",
    "padding-bottom",
    "padding-left",
    "padding-right",
    "padding-top",
    "place-content",
    "place-items",
    "place-self",
    "pointer-events",
    "position",
    "right",
    "row-gap",
    "text-align",
    "text-overflow",
    "text-transform",
    "top",
    "transform",
    "transform-origin",
    "transition",
    "transition-delay",
    "transition-duration",
    "transition-property",
    "transition-timing-function",
    "user-select",
    "visibility",
    "white-space",
    "width",
    "z-index",
];

/// The lowercase HTML tags a scene may use; capitalised tags are component instances.
///
/// Inline text tags (`strong`, `em`, `b`, `br`, ...), form and table tags (`select`, `table`) and
/// media tags (`figure`, `picture`, `video`, `hr`) are accepted; the solver lays each out as a box
/// (a control gets its browser-default size), not as inline flow or a table grid.
pub const KNOWN_TAGS: &[&str] = &[
    "a", "article", "aside", "b", "body", "br", "button", "cite", "code", "div", "em", "figure",
    "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "head", "header", "hr", "html", "i",
    "img", "input", "kbd", "label", "li", "main", "mark", "nav", "ol", "option", "p", "picture",
    "q", "s", "section", "select", "small", "span", "strong", "style", "sub", "sup", "svg",
    "table", "tbody", "td", "textarea", "th", "thead", "time", "tr", "u", "ul", "video",
];

/// The one-line statement of what the dialect allows, for a message that rejects a property.
pub const PROPERTY_SUMMARY: &str = "layout: display, position, top/right/bottom/left, width/height (min-/max-), margin, padding, gap, flex-*, grid-*, align-*, justify-*, place-*, order, aspect-ratio, overflow, box-sizing; paint: color, background-color (or a single-colour `background`), border-*, box-shadow, opacity, z-index; text: font-family/size/style/weight, line-height, letter-spacing, text-align, white-space, text-transform, text-overflow; interaction (ignored by the solver): cursor, visibility, transform, transition, outline, object-fit, pointer-events";

/// Whether the `background` shorthand `value` is one plain colour (a hex, a name, `transparent`,
/// `currentColor`, `rgb()`/`hsl()` or a `var()` token): paint the solver ignores, never an image,
/// gradient or multi-layer value that would smuggle in an unsupported feature.
pub fn background_is_colour_only(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() {
        return false;
    }
    let lower = v.to_ascii_lowercase();
    if lower.contains("url(") || lower.contains("gradient") || lower.contains("image") {
        return false;
    }
    let mut depth = 0usize;
    for c in v.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            c if c.is_whitespace() && depth == 0 => return false,
            ',' | '/' if depth == 0 => return false,
            _ => {}
        }
    }
    true
}

/// The supported property to use instead of `property`, or what to do when there is none.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
pub fn property_alternative(property: &str) -> String {
    let lower = property.to_ascii_lowercase();
    known_alternative(&lower).unwrap_or_else(|| family_alternative(&lower))
}

/// The written advice for a lowercase property the scene names an alternative for.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn known_alternative(lower: &str) -> Option<String> {
    match lower {
        "background" => Some(
            "use `background-color` (a `background` of one plain colour is accepted; images and gradients are not)"
                .to_owned(),
        ),
        "background-image" | "background-size" | "background-position" | "background-repeat" => {
            Some("use `background-color`; images belong in an <img> with a data-provenance".to_owned())
        }
        "font" => Some("use `font-size`, `font-weight`, `font-family` and `line-height`".to_owned()),
        "animation" | "filter" | "backdrop-filter" | "text-shadow" => Some(format!(
            "`{lower}` is motion, effect or interaction styling the scene does not model; remove it"
        )),
        "text-decoration" | "word-break" => {
            Some(format!("`{lower}` is not modelled; remove it or write the text as it should appear"))
        }
        "grid-gap" => Some("use `gap`".to_owned()),
        "float" | "clear" => Some("use `display:flex` or `display:grid`".to_owned()),
        _ => None,
    }
}

/// The supported properties sharing the lowercase property's first `-` segment, or the
/// supported set when none does.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn family_alternative(lower: &str) -> String {
    let family = lower.split('-').next().unwrap_or(lower);
    let near: Vec<&str> = SUPPORTED_PROPERTIES
        .iter()
        .copied()
        .filter(|p| p.split('-').next() == Some(family))
        .take(8)
        .collect();
    if near.is_empty() {
        format!("supported properties are {PROPERTY_SUMMARY}")
    } else {
        format!("nearest supported: {}", near.join(", "))
    }
}

/// The tag to use instead of the lowercase tag `tag`, or the allowed set when there is no better one.
pub fn tag_alternative(tag: &str) -> String {
    let lower = tag.to_ascii_lowercase();
    let note = match lower.as_str() {
        "select" | "option" | "optgroup" | "datalist" => {
            "model a dropdown as a <button> that opens a <ul> of <li> items, or a <div> row"
        }
        "table" | "thead" | "tbody" | "tfoot" | "tr" | "td" | "th" | "caption" | "colgroup"
        | "col" => {
            "use <div> elements with `display:grid` (grid-template-columns) for the rows and columns, or <ul>/<li>"
        }
        "strong" | "em" | "b" | "i" | "small" | "mark" | "code" | "kbd" | "abbr" | "time"
        | "sup" | "sub" | "u" | "s" | "del" | "ins" | "cite" | "q" | "pre" | "br" | "wbr" => {
            "use <span> (or <p> for a block of text)"
        }
        "hr" => "use a <div> with a height and `background-color`",
        "video" | "audio" | "canvas" | "picture" | "figure" | "iframe" | "object" | "embed" => {
            "use an <img> (with data-provenance) or a sized <div>"
        }
        "fieldset" | "legend" | "details" | "summary" | "dialog" | "menu" | "dl" | "dt" | "dd"
        | "figcaption" | "address" | "blockquote" | "center" => "use <div> or <section>",
        _ => "",
    };
    if note.is_empty() {
        format!("allowed tags are {}", KNOWN_TAGS.join(", "))
    } else {
        format!("{note}; allowed tags are {}", KNOWN_TAGS.join(", "))
    }
}

/// Whether `property` (any case, no surrounding whitespace) is in the dialect.
///
/// Custom properties (`--x`) are token definitions, not styling, and are always allowed. A vendor
/// prefix is never stripped, so `-webkit-box-shadow` is judged as itself and is unsupported.
pub fn is_supported_property(property: &str) -> bool {
    if property.starts_with("--") {
        return true;
    }
    let lower = property.to_ascii_lowercase();
    SUPPORTED_PROPERTIES.binary_search(&lower.as_str()).is_ok()
}
