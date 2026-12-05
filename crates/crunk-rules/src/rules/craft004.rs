//! CRAFT004: web fonts are shipped properly. A stylesheet that names a custom family in
//! `font-family` or a `--font*` custom property (anything but a system or generic family) must
//! carry an `@font-face` for it. Each `@font-face` states `font-display` and `unicode-range`, and
//! at least one declares a metric override (`size-adjust`, `ascent-override` or
//! `descent-override`) so the fallback font does not shift the layout when the face loads. System
//! stacks need nothing, and comments and strings are ignored. Advisory.

// frob:ticket 01M5HM3WE0PDTYAJ31B2C2A8A0

use crunk_ingest::Stylesheet;
use gob_rules::{Out, RepoRule, rule};

use crate::craft::{blocks, body_props, mask};
use crate::host::{CrunkHost, missing_inputs};
use crate::sheets::site_path;
use crate::slop::judged_sheets;

/// Families that need no `@font-face`: generics, system UI stacks and the fonts every platform has.
const SYSTEM_FAMILIES: &[&str] = &[
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
    "ui-serif",
    "ui-sans-serif",
    "ui-monospace",
    "ui-rounded",
    "emoji",
    "math",
    "fangsong",
    "-apple-system",
    "blinkmacsystemfont",
    "segoe ui",
    "helvetica",
    "helvetica neue",
    "arial",
    "times new roman",
    "times",
    "georgia",
    "courier new",
    "courier",
    "menlo",
    "monaco",
    "consolas",
    "roboto",
    "inherit",
    "initial",
    "unset",
    "revert",
];

/// The properties that stand in for a metric-matched fallback.
const METRIC_OVERRIDES: &[&str] = &["size-adjust", "ascent-override", "descent-override"];

/// Name segments that mark a `--font*` custom property as holding a size, weight or other
/// non-family value, so its value is never read as a family list.
const NON_FAMILY_SEGMENTS: &[&str] = &[
    "size",
    "weight",
    "style",
    "stretch",
    "variant",
    "feature",
    "features",
    "variation",
    "settings",
    "height",
    "spacing",
    "leading",
    "tracking",
    "smoothing",
    "scale",
    "ratio",
    "kerning",
];

// frob:ticket 01M93G15FN3B396A101RPDZ9FK
/// Whether `prop` holds a family list: `font-family`, or a `--font*` custom property whose name
/// does not say it holds a size, weight or other non-family value.
fn is_family_prop(prop: &str) -> bool {
    prop == "font-family"
        || (prop.starts_with("--font")
            && !prop.split('-').any(|s| NON_FAMILY_SEGMENTS.contains(&s)))
}

// frob:ticket 01M93G15FN3B396A101RPDZ9FK
/// Whether the unquoted list entry `raw` is a number, dimension or function rather than a family.
fn is_numeric_or_call(raw: &str) -> bool {
    let mut chars = raw.chars();
    let numeric_start = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit() || c == '.');
    let first = chars.next();
    let numeric =
        numeric_start(first) || (matches!(first, Some('+' | '-')) && numeric_start(chars.next()));
    numeric || raw.contains('(')
}

// frob:ticket 01M93G15FN3B396A101RPDZ9FK
/// The custom families a `font-family` value names, lowercased and unquoted.
fn custom_families(value: &str) -> Vec<String> {
    if value.contains("var(") {
        return Vec::new();
    }
    value
        .split(',')
        .filter(|f| {
            let raw = f.trim();
            raw.starts_with(['"', '\'']) || !is_numeric_or_call(raw)
        })
        .map(|f| {
            f.trim()
                .trim_matches(['"', '\''])
                .trim()
                .to_ascii_lowercase()
        })
        .filter(|f| !f.is_empty() && !SYSTEM_FAMILIES.contains(&f.as_str()))
        .collect()
}

/// One `@font-face` block: the sheet path, its offset and the properties it declares.
struct Face {
    path: String,
    offset: usize,
    props: Vec<String>,
    /// The lowercased, unquoted `font-family` the face declares, when it declares one.
    family: Option<String>,
}

/// The family an `@font-face` body declares: its `font-family` value, lowercased and unquoted.
fn face_family(body: &str) -> Option<String> {
    body.trim_matches(|c: char| c == '{' || c == '}' || c.is_whitespace())
        .split(';')
        .filter_map(|part| part.split_once(':'))
        .find(|(prop, _)| prop.trim().eq_ignore_ascii_case("font-family"))
        .map(|(_, value)| {
            value
                .trim()
                .trim_matches(['"', '\''])
                .trim()
                .to_ascii_lowercase()
        })
}

/// Every `@font-face` block of `sheet`, comments and strings masked out.
fn faces(spec: &crunk_spec::DesignSpec, sheet: &Stylesheet) -> Vec<Face> {
    let masked = mask(&sheet.source);
    blocks(&masked)
        .into_iter()
        .filter(|b| {
            b.selector_text(&masked)
                .to_ascii_lowercase()
                .starts_with("@font-face")
        })
        .map(|b| Face {
            path: site_path(spec, &sheet.path),
            offset: b.selector.0,
            props: body_props(b.body_text(&masked)),
            family: face_family(b.body_text(&sheet.source)),
        })
        .collect()
}

/// A custom font family that is not shipped through a complete `@font-face`.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "CRAFT004",
    slug = "fonts-shipped",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = universal(needs = [Style], min_fidelity = F1),
    host = CrunkHost,
    version = 1,
    since = "0.532.0",
)]
pub struct Craft004;

impl<P: ?Sized + CrunkHost> RepoRule<P> for Craft004 {
    // frob:ticket 01M93G15FN3B396A101RPDZ9FK
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let (Some(spec), Some(styles)) = (host.spec(), host.styles()) else {
            return;
        };
        let mut used: Vec<(&Stylesheet, usize, String)> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for sheet in judged_sheets(styles) {
            for decl in sheet
                .declarations
                .iter()
                .filter(|d| is_family_prop(&d.prop))
            {
                if let Some(family) = custom_families(&decl.value).into_iter().next()
                    && seen.insert(family.clone())
                {
                    used.push((sheet, decl.span.0, family));
                }
            }
        }
        let Some((sheet, offset, family)) = used.first() else {
            tracing::debug!("CRAFT004: only system fonts in use");
            return;
        };
        let faces: Vec<Face> = styles.sheets.iter().flat_map(|s| faces(spec, s)).collect();
        if faces.is_empty() {
            tracing::debug!(family, "CRAFT004: no @font-face");
            out.fire_in(
                &site_path(spec, &sheet.path),
                *offset,
                format!(
                    "font family `{family}` has no `@font-face`: ship the font file with an \
                     `@font-face` rule (with `font-display` and `unicode-range`)"
                ),
            );
            return;
        }
        let named: std::collections::HashSet<&str> =
            faces.iter().filter_map(|f| f.family.as_deref()).collect();
        for (sheet, offset, family) in &used {
            if !named.contains(family.as_str()) {
                tracing::debug!(family, "CRAFT004: family has no @font-face of its own");
                out.fire_in(
                    &site_path(spec, &sheet.path),
                    *offset,
                    format!("font family `{family}` has no `@font-face` naming it"),
                );
            }
        }
        for face in &faces {
            let missing: Vec<&str> = ["font-display", "unicode-range"]
                .into_iter()
                .filter(|need| !face.props.iter().any(|p| p == need))
                .collect();
            if !missing.is_empty() {
                tracing::debug!(path = %face.path, ?missing, "CRAFT004: incomplete @font-face");
                out.fire_in(
                    &face.path,
                    face.offset,
                    format!("`@font-face` declares no {}", missing.join(" and ")),
                );
            }
        }
        if !faces.iter().any(|f| {
            f.props
                .iter()
                .any(|p| METRIC_OVERRIDES.contains(&p.as_str()))
        }) {
            let first = &faces[0];
            tracing::debug!("CRAFT004: no metric-matched fallback");
            out.fire_in(
                &first.path,
                first.offset,
                "no `@font-face` declares `size-adjust`, `ascent-override` or `descent-override`: \
                 add a metric-matched fallback so the layout does not shift when the font loads",
            );
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_inputs(host)
    }
}
