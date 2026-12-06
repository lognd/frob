//! The rule catalog rows, severities and the other design constants the spec owns.
//!
//! The spec depends on nothing downstream, so the catalog lives here as `(prefix, number,
//! default severity)` rows; the rules crate reads it instead of keeping a drifting copy.

// frob:ticket 01M43ARX764095Q4VWABWXXV5H

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A rule's enforcement level: `error` fails the run, `warn` reports, `off` is silent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Fails the run.
    Error,
    /// Reported, does not fail the run.
    Warn,
    /// Silent.
    Off,
}

impl Severity {
    /// Parse `error`, `warn` or `off`.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "error" => Some(Self::Error),
            "warn" => Some(Self::Warn),
            "off" => Some(Self::Off),
            _ => None,
        }
    }

    /// The lowercase spelling used in `crunk.toml`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Off => "off",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One catalog row: rule family prefix, number and default severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogRow {
    /// Family prefix, e.g. `COLOR`.
    pub prefix: &'static str,
    /// Number within the family, e.g. `1` for `COLOR001`.
    pub number: u32,
    /// Severity when `[lint]` does not override it.
    pub default: Severity,
}

impl CatalogRow {
    /// The rule id, e.g. `COLOR001`.
    pub fn id(&self) -> String {
        format!("{}{:03}", self.prefix, self.number)
    }
}

const fn row(prefix: &'static str, number: u32, default: Severity) -> CatalogRow {
    CatalogRow {
        prefix,
        number,
        default,
    }
}

/// Every rule the Python catalog declares, in catalog order.
///
/// Gallery defaults follow the owner decision of 2026-09-26: missing render, unapproved,
/// expired and rejected default to error; a discovered-but-undeclared screen to warn.
pub const CATALOG: &[CatalogRow] = &[
    row("COLOR", 1, Severity::Error),
    row("COLOR", 2, Severity::Error),
    row("SPACE", 1, Severity::Error),
    row("TYPE", 1, Severity::Error),
    row("TYPE", 2, Severity::Error),
    row("TYPE", 3, Severity::Warn),
    row("RADIUS", 1, Severity::Warn),
    row("LAYER", 1, Severity::Error),
    row("CONTRAST", 1, Severity::Error),
    row("CONTRAST", 2, Severity::Error),
    row("ORG", 1, Severity::Error),
    row("ORG", 2, Severity::Error),
    row("ORG", 3, Severity::Error),
    row("ORG", 4, Severity::Error),
    row("ORG", 5, Severity::Error),
    row("TW", 1, Severity::Error),
    row("TW", 2, Severity::Error),
    row("TW", 3, Severity::Warn),
    row("TW", 4, Severity::Error),
    row("TW", 5, Severity::Error),
    row("TOKENS", 1, Severity::Error),
    row("TOKEN", 2, Severity::Error),
    row("TOKEN", 3, Severity::Error),
    row("TOKEN", 4, Severity::Warn),
    row("TOKEN", 5, Severity::Warn),
    row("TOKEN", 6, Severity::Error),
    row("TOKEN", 7, Severity::Error),
    row("TOKEN", 8, Severity::Warn),
    row("TOKEN", 9, Severity::Warn),
    row("EXPORT", 1, Severity::Error),
    row("EXPORT", 2, Severity::Error),
    row("WAIVE", 1, Severity::Error),
    row("SIZE", 1, Severity::Warn),
    row("BP", 1, Severity::Error),
    row("BP", 2, Severity::Error),
    row("BP", 3, Severity::Error),
    row("GALLERY", 1, Severity::Error),
    row("GALLERY", 2, Severity::Error),
    row("GALLERY", 3, Severity::Error),
    row("GALLERY", 4, Severity::Error),
    row("GALLERY", 5, Severity::Warn),
];

/// The WCAG AA contrast floor CONTRAST001 and the contrast report share.
pub const CONTRAST_AA_FLOOR: f64 = 4.5;

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
/// The WCAG AA contrast floor for large text (18pt, or 14pt bold), which CONTRAST002 applies.
pub const CONTRAST_AA_LARGE_FLOOR: f64 = 3.0;

/// The Tailwind v3 default breakpoints, applied when `[breakpoints]` is absent but a
/// `[tailwind]` config is declared.
pub const TAILWIND_V3_BREAKPOINTS: &[(&str, i64)] = &[
    ("sm", 640),
    ("md", 768),
    ("lg", 1024),
    ("xl", 1280),
    ("2xl", 1536),
];

/// The default `base_required` utility families (BP002), applied whenever `[breakpoints]`
/// resolves to non-empty without an explicit `base_required`.
pub const DEFAULT_BASE_REQUIRED: &[&str] = &[
    "flex", "grid", "block", "hidden", "w-", "h-", "col-", "row-",
];

/// Renderer ids a `[[platform]]` may name (the gallery's built-in registry).
pub const RENDERER_IDS: &[&str] = &["command", "web"];

/// Browser engines the built-in `web` renderer drives.
pub const ENGINE_IDS: &[&str] = &["chromium", "firefox", "webkit"];

/// The `prefers-color-scheme` values a platform's media features may emulate.
pub const COLOR_SCHEMES: &[&str] = &["dark", "light", "no-preference"];

// frob:ticket 01M8MMBWYDB4VEVTWET7T6962H
/// The rule families that have no [`CATALOG`] row: their rules default to `error`, and `[lint]`
/// may still name any of them (`GX002 = "off"`) or the whole family (`GX = "off"`). The rules crate
/// checks this list against its family table, so a new family cannot be forgotten.
pub const OTHER_FAMILIES: &[&str] = &[
    "SLOP", "LAYOUT", "RESP", "COMP", "SPEC", "STATE", "A11Y", "CRAFT", "MOTION", "CONTENT",
    "I18N", "VIS", "THEME", "GX", "UX", "PROC", "SCENE", "PORT", "HUMAN", "SEO", "LAUNCH",
    "WEBPERF",
];

/// The family prefix of a rule id: the id without its trailing digits (`GX002` is `GX`).
pub fn family_of(id: &str) -> &str {
    id.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// True when `prefix` names a rule family of crunk, catalogued or not.
pub fn is_family(prefix: &str) -> bool {
    CATALOG.iter().any(|r| r.prefix == prefix) || OTHER_FAMILIES.contains(&prefix)
}

/// True when `id` is a row of the [`CATALOG`] (a rule whose default severity `[lint]` replaces).
pub fn in_catalog(id: &str) -> bool {
    CATALOG.iter().any(|r| r.id() == id)
}

/// True when `id` is a rule id `[lint]` may name: a catalog rule such as `COLOR001`, or a
/// three-digit id of a family that has no catalog rows (`GX002`, `CRAFT003`).
pub fn is_rule_id(id: &str) -> bool {
    if in_catalog(id) {
        return true;
    }
    let family = family_of(id);
    let digits = &id[family.len()..];
    OTHER_FAMILIES.contains(&family)
        && digits.len() == 3
        && digits.bytes().all(|b| b.is_ascii_digit())
}

/// Every catalog rule id, in catalog order.
pub fn rule_ids() -> Vec<String> {
    CATALOG.iter().map(CatalogRow::id).collect()
}

/// The catalog default severity of `id`, if it is a catalog rule.
pub fn default_severity(id: &str) -> Option<Severity> {
    CATALOG.iter().find(|r| r.id() == id).map(|r| r.default)
}
