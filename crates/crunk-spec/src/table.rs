//! The TOML-shaped tables of `crunk.toml`: one struct per fixed-key table.
//!
//! These types are the single source of the file format. They deserialize the file (unknown
//! keys are rejected), are reused unchanged inside [`crate::DesignSpec`] where no resolution is
//! needed, and their doc comments and defaults become `docs/schemas/crunk.json` and
//! `docs/reference/config/crunk.md`. Cross-field rules (ascending scales, dangling references) live in
//! the `validate` module so every failure can carry a location.
// frob:ticket 01M43MPG53JR8TP0E15394FZ5T

// frob:ticket 01M43ARX764095Q4VWABWXXV5H

use gob_config::ConfigTable;
use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::dynamic::Dyn;

/// The `[project]` table: where managed CSS and generated tokens live.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "project", product = "crunk")]
pub struct ProjectConfig {
    /// Directory of the managed CSS, relative to the project root.
    #[config(required)]
    pub css_root: String,
    /// The generated tokens file, relative to `css_root`. This is the one `*_file` key that
    /// resolves against `css_root`; every other `*_file` key resolves against the project root.
    #[config(required)]
    pub tokens_file: String,
    /// Pixels per `rem`, used to compare `rem` lengths against the px scales.
    #[config(required)]
    pub root_font_size: f64,
}

/// The `[scales]` table: strictly ascending px step lists.
///
/// `spacing` and `font_sizes` are required and non-empty. `radii` and `sizes` are optional:
/// empty `radii` keeps RADIUS001 silent and empty `sizes` makes SIZE001 fall back to `spacing`.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "scales", product = "crunk")]
pub struct ScalesConfig {
    /// Allowed spacing steps in px, strictly ascending.
    #[config(required)]
    pub spacing: Vec<f64>,
    /// Allowed font sizes in px, strictly ascending.
    #[config(required)]
    pub font_sizes: Vec<f64>,
    /// Allowed border radii in px, strictly ascending; empty means no radius tokens.
    pub radii: Vec<f64>,
    /// Allowed sizes (width and height) in px, strictly ascending; empty means use `spacing`.
    pub sizes: Vec<f64>,
    /// Allowed durations in milliseconds, strictly ascending; empty means no duration tokens.
    pub durations: Vec<f64>,
}

/// The `[typography]` table: allowed font families and weights, and named stacks.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "typography", product = "crunk")]
pub struct TypographyConfig {
    /// Allowed font family names, at least one.
    #[config(required)]
    pub families: Vec<String>,
    /// Allowed font weights, at least one.
    #[config(required)]
    pub weights: Vec<i64>,
    /// Named font stacks: name to an ordered list of members, each of which must be one of
    /// `families` (compared case-insensitively).
    pub stacks: IndexMap<String, Vec<String>>,
}

/// Class-name casing enforced by ORG rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ClassCase {
    /// `my-class`.
    #[default]
    Kebab,
    /// `my_class`.
    Snake,
    /// `myClass`.
    Camel,
}

/// How style files are organized.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub enum OrgModel {
    /// Files live in the declared buckets.
    #[default]
    #[serde(rename = "buckets")]
    Buckets,
    /// Utility-first (Tailwind style) organization.
    #[serde(rename = "utility-first")]
    UtilityFirst,
}

/// The `[org]` table: file and class organization rules (ORG001 to ORG006).
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "org", product = "crunk")]
pub struct OrgConfig {
    /// Allowed bucket directory names under `css_root`, at least one.
    #[config(required)]
    pub buckets: Vec<String>,
    /// Required class-name casing.
    pub class_case: ClassCase,
    /// Whether component classes must carry the component name as a prefix.
    #[config(default = true)]
    pub component_prefix: bool,
    /// Whether custom properties may only be defined in the tokens file.
    #[config(default = true)]
    pub tokens_only_custom_props: bool,
    /// File organization model.
    pub model: OrgModel,
    /// Root-relative globs the ORG rules skip.
    pub ignore: Vec<String>,
    /// Root-relative entry stylesheet globs.
    pub entry: Vec<String>,
}

/// The `[jsx]` table: sources to ingest for style props and `className` strings.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "jsx", product = "crunk")]
pub struct JsxConfig {
    /// Root-relative globs of `.tsx` and `.jsx` sources; empty means JSX ingest is off.
    pub globs: Vec<String>,
}

/// Which Tailwind generation the `[tailwind] config` file is written for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TailwindVersion {
    /// Detect from the file content.
    #[default]
    Auto,
    /// A v3 JS config with `theme` and `theme.extend`.
    V3,
    /// A v4 CSS-first config with `@theme`.
    V4,
}

// frob:ticket 01M7AV37ZMX53C3NNTGFA8TB2V
/// Whether crunk may run the project's own Tailwind (repository JavaScript) to resolve facts.
///
/// Static is the default. `node` is honored only when the run itself is trusted (the user passes
/// `--trust-node-tailwind` or sets `CRUNK_TRUST_NODE_TAILWIND=1`); a `crunk.toml` alone, which a
/// pull request head can edit, never makes crunk execute repository code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TailwindEngine {
    /// Run the project's Tailwind through node (executes repository JavaScript); needs a trusted run.
    Node,
    /// Never execute repository code; read the config statically only (the default).
    #[default]
    Static,
}

/// The `[tailwind]` table: the config to cross-check and an optional generated theme mapping.
///
/// Every `*_file` key here resolves against the project root, not `css_root`.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "tailwind", product = "crunk")]
pub struct TailwindConfig {
    /// Path of the Tailwind config to cross-check; empty means Tailwind support is off.
    pub config: String,
    /// Tailwind v4 CSS entry (the file carrying `@import "tailwindcss"`); empty means detect.
    pub css_entry: String,
    /// Output path of the generated Tailwind theme mapping; empty means none.
    pub tokens_file: String,
    /// Emit prefix-qualified `theme.extend` keys (`space-4`) instead of bare steps (`4`).
    pub namespace_keys: bool,
    /// Also emit `-rgb` channel triplets so Tailwind opacity modifiers work.
    pub alpha_channels: bool,
    /// Shape of the `config` file.
    pub version: TailwindVersion,
    // frob:ticket 01M7AV37ZMX53C3NNTGFA8TB2V
    /// `static` (default) never executes repository JavaScript; `node` runs the project's Tailwind
    /// only when the run is trusted (`--trust-node-tailwind` or `CRUNK_TRUST_NODE_TAILWIND=1`).
    pub engine: TailwindEngine,
}

/// The `[tokens.prefixes]` table: custom-property name prefixes.
///
/// `color`, `layer` and `font_family` may be empty (a bare identifier name); the others must be
/// non-empty so numeric steps keep a leading letter. A non-empty prefix matches `[a-z][a-z0-9-]*`.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "tokens.prefixes", product = "crunk", inline)]
pub struct TokenPrefixes {
    /// Prefix of palette color tokens: `--color-ink`.
    #[config(default = "color".to_owned())]
    pub color: String,
    /// Prefix of spacing tokens: `--space-4`.
    #[config(default = "space".to_owned())]
    pub space: String,
    /// Prefix of font-size tokens: `--font-size-16`.
    #[config(default = "font-size".to_owned())]
    pub font_size: String,
    /// Prefix of radius tokens: `--radius-8`.
    #[config(default = "radius".to_owned())]
    pub radius: String,
    /// Prefix of layer (z-index) tokens: `--layer-toast`.
    #[config(default = "layer".to_owned())]
    pub layer: String,
    /// Prefix of font-family tokens: `--font-family-base`.
    #[config(default = "font-family".to_owned())]
    pub font_family: String,
    /// Prefix of size tokens: `--size-32`.
    #[config(default = "size".to_owned())]
    pub size: String,
    /// Prefix of duration tokens: `--duration-200`.
    #[config(default = "duration".to_owned())]
    pub duration: String,
}

/// The `[tokens]` table: prefixes, an optional verbatim CSS header and a JSON export path.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "tokens", product = "crunk")]
pub struct RawTokens {
    /// Custom-property prefixes, see `[tokens.prefixes]`.
    pub prefixes: TokenPrefixes,
    /// A complete CSS comment block emitted verbatim above the generated marker; empty means
    /// no header. Must start with `/*`, end with `*/` and hold no interior `*/`.
    pub header: String,
    /// Path of a committed flat JSON export of the tokens, relative to the project root; empty
    /// means none.
    pub json_file: String,
    /// Longest allowed duration token in milliseconds (TOKEN010); greater than zero, unset means
    /// no bound.
    pub max_duration_ms: Option<f64>,
}

/// A `[[platform]]` web viewport size in CSS pixels.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "platform.viewport", product = "crunk", inline)]
pub struct Viewport {
    /// Width in CSS pixels, greater than zero.
    #[config(required)]
    pub width: u32,
    /// Height in CSS pixels, greater than zero.
    #[config(required)]
    pub height: u32,
}

/// The `prefers-color-scheme` a platform or state emulates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub enum ColorScheme {
    /// Light mode.
    #[serde(rename = "light")]
    Light,
    /// Dark mode.
    #[serde(rename = "dark")]
    Dark,
    /// No preference.
    #[default]
    #[serde(rename = "no-preference")]
    NoPreference,
}

/// Emulated media features (`prefers-reduced-motion`, `prefers-color-scheme`).
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "platform.media", product = "crunk", inline)]
pub struct MediaFeatures {
    /// Emulate `prefers-reduced-motion: reduce`.
    pub reduced_motion: bool,
    /// Emulated `prefers-color-scheme`.
    pub color_scheme: ColorScheme,
}

/// A web renderer's CDP network-throttling profile (chromium only).
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "platform.network_throttle", product = "crunk", inline)]
pub struct NetworkThrottle {
    /// Download throughput in bytes per second, greater than zero.
    #[config(required)]
    pub download: f64,
    /// Upload throughput in bytes per second, greater than zero.
    #[config(required)]
    pub upload: f64,
    /// Added latency in milliseconds, at least zero.
    pub latency: f64,
}

/// Browser engines the built-in `web` renderer drives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    /// Chromium.
    Chromium,
    /// Firefox.
    Firefox,
    /// `WebKit`.
    Webkit,
}

/// One `[[platform]]` entry: an id, a renderer and that renderer's parameters.
///
/// The `web` renderer takes `engine` and `viewport` (required) plus the other web keys; the
/// `command` renderer takes `command` (required), `cwd` and `env`. A key of the other renderer
/// is rejected at load. Parameters are flat in the entry, not nested.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "platform", product = "crunk", array)]
pub struct RawPlatform {
    /// Platform id, unique across `[[platform]]`.
    #[config(required)]
    pub id: String,
    /// Renderer id: `web` or `command`.
    #[config(required)]
    pub renderer: String,
    /// Tags a screen's `applies_to` may reference as `tag:<name>`.
    pub tags: Vec<String>,
    /// web: browser engine.
    pub engine: Option<Engine>,
    /// web: viewport size.
    pub viewport: Option<Viewport>,
    /// web: device scale factor, greater than zero (default 1).
    pub device_scale: Option<f64>,
    /// web: emulated media features.
    pub media: Option<MediaFeatures>,
    /// web: browser locale.
    pub locale: Option<String>,
    /// web: platform-level settle delay in ms added to the readiness wait (default 500).
    pub settle_ms: Option<u32>,
    /// web: scripts added with `add_init_script` before navigation.
    pub init_scripts: Option<Vec<String>>,
    /// web: whether JavaScript is enabled (default true).
    pub java_script_enabled: Option<bool>,
    /// web, chromium only: CPU throttling multiplier, at least 1.
    pub cpu_throttle: Option<f64>,
    /// web, chromium only: network throttling profile.
    pub network_throttle: Option<NetworkThrottle>,
    /// web: base URL renders hit for approval; use the real production edge, never a dev
    /// server whose SPA fallback masks 404s.
    pub base_url: Option<String>,
    /// command: the command line, non-empty.
    pub command: Option<String>,
    /// command: working directory.
    pub cwd: Option<String>,
    /// command: extra environment variables.
    pub env: Option<IndexMap<String, String>>,
}

/// A step of a state's interaction script, run after the entry loads and before capture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    /// Click `selector`.
    Click {
        /// CSS selector, non-empty.
        selector: String,
    },
    /// Hover `selector`.
    Hover {
        /// CSS selector, non-empty.
        selector: String,
    },
    /// Focus `selector`.
    Focus {
        /// CSS selector, non-empty.
        selector: String,
    },
    /// Type `value` into `selector`.
    Fill {
        /// CSS selector, non-empty.
        selector: String,
        /// Text to type.
        #[serde(default)]
        value: String,
    },
    /// Press `key` while `selector` is focused.
    Press {
        /// CSS selector, non-empty.
        selector: String,
        /// Key name, non-empty.
        key: String,
    },
    /// Wait for `selector` to appear.
    WaitFor {
        /// CSS selector, non-empty.
        selector: String,
        /// Renderer-enforced timeout in ms, greater than zero.
        #[serde(default)]
        timeout_ms: Option<u32>,
    },
}

/// What a network override does to the requests it matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum NetworkAction {
    /// Abort the request.
    Abort,
    /// Answer with `status`.
    Status,
    /// Delay by `delay_ms`.
    Delay,
    /// Never resolve (the loading-state primitive).
    Hold,
}

/// A state's network override for requests matching `url_pattern`.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "screen.states.network", product = "crunk", inline, array)]
pub struct NetworkOverride {
    /// URL pattern of the requests to override, non-empty.
    #[config(required)]
    pub url_pattern: String,
    /// What to do to matching requests.
    #[config(required)]
    pub action: NetworkAction,
    /// HTTP status 100 to 599, for `action = "status"`.
    pub status: Option<u32>,
    /// Delay in ms, greater than zero, for `action = "delay"`.
    pub delay_ms: Option<u32>,
}

/// One named state of a `[[screen]]`.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "screen.states", product = "crunk", inline, array)]
pub struct ScreenState {
    /// State id, unique within its screen.
    #[config(required)]
    pub id: String,
    /// Fixture path used to reach the state.
    pub fixture: Option<String>,
    /// Setup data used to reach the state.
    pub setup: Option<String>,
    /// Narrower platform set than the screen's: platform ids and `tag:<name>` entries.
    pub applies_to: Option<Vec<String>>,
    /// Media features overlaid on the platform's.
    pub media: Option<MediaFeatures>,
    /// Ordered interaction script.
    pub actions: Vec<Action>,
    /// Network overrides.
    pub network: Vec<NetworkOverride>,
    /// Id of a declared `[[session]]`.
    pub session: Option<String>,
    /// Id of a declared `[[mock_set]]`.
    pub mock: Option<String>,
    /// URL the page must end on.
    pub expect_url: Option<String>,
    /// Id of a sibling state this one is diffed against.
    pub diff_against: Option<String>,
    /// Per-state settle delay in ms overriding the platform's.
    pub settle_ms: Option<u32>,
}

/// One `[[screen]]` entry: a route, page or activity with named states.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "screen", product = "crunk", array)]
pub struct ScreenConfig {
    /// Screen id, unique across `[[screen]]`.
    #[config(required)]
    pub id: String,
    /// Entry route, page or activity.
    #[config(required)]
    pub entry: String,
    /// Named states, at least one.
    #[config(required)]
    pub states: Vec<ScreenState>,
    /// Platform ids and `tag:<name>` entries the screen applies to; absent means every platform.
    pub applies_to: Option<Vec<String>>,
    // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
    /// Who made the screen: `human` or `agent`; an agent screen needs a human review by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance: Option<Provenance>,
    /// `human` requires a recorded human review (HUMAN001); `skip` waives it for an agent screen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review: Option<ReviewRequirement>,
    /// Source files or directories (relative to the project root) whose bytes and token uses the
    /// review digest covers; absent means only the spec and every token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<String>>,
    // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
    /// Which STATE coverage families apply (interactive, data bound, form, game); absent means none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<ScreenKind>,
    // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
    /// Landmark roles the rendered screen is expected to expose.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub landmarks: Vec<String>,
    // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
    /// Headings the rendered screen is expected to show.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub headings: Vec<String>,
    // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
    /// Copy keys the screen's text comes from.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub copy_keys: Vec<String>,
    // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
    /// Lifecycle status; `ready` and `completed` screens must carry a matching `content_hash`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ScreenStatus>,
    // frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
    /// Hash of the screen's content when its status was last set (STATE007).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
}

// frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
/// What a screen is, which decides the states it must declare (STATE001, 002, 003, 006).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ScreenKind {
    /// Has interactive components: default, hover, focus-visible, active, disabled.
    Interactive,
    /// Shows fetched data: loading, empty, error, partial.
    DataBound,
    /// Hosts a form: error, success, validation.
    Form,
    /// A game screen: menu-default, pause, disconnect, low-hull, death.
    Game,
}

// frob:ticket 01M4CXR89ERNB60CEDG60E2DXH
/// Lifecycle status of a screen spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ScreenStatus {
    /// Being written.
    Draft,
    /// Ready for review; the content hash is locked.
    Ready,
    /// Edited after being ready or completed.
    Changed,
    /// Built and accepted; the content hash is locked.
    Completed,
}

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4
/// Who authored a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    /// Written by a person.
    Human,
    /// Written by an agent; a human review is required unless `review = "skip"`.
    Agent,
}

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4
/// Whether a screen needs a recorded human review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReviewRequirement {
    /// A human review is required.
    Human,
    /// No human review is required, even for an agent screen.
    Skip,
}

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4
/// One `[[review.reviewers]]` entry: who may ack, and the signing keys their acks may carry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ConfigTable)]
#[config(table = "review.reviewers", product = "crunk", inline, array)]
pub struct Reviewer {
    /// The reviewer identity, matched against the git `user.email` (or `user.name`) at ack time.
    #[config(required)]
    pub id: String,
    /// Signing key ids or fingerprints the reviewer's signed commits may carry.
    pub keys: Vec<String>,
}

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4
/// The `[review]` table: the human review lock policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ConfigTable)]
#[config(table = "review", product = "crunk")]
pub struct ReviewConfig {
    /// Allow-list of reviewers; empty means any identity may ack.
    pub reviewers: Vec<Reviewer>,
    /// When true, the commit that introduced an ack must carry a good signature from a key
    /// listed for a reviewer, else HUMAN001 fires.
    pub require_signed: bool,
}

impl ReviewConfig {
    /// True when nothing is configured (used to keep the spec dump unchanged).
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

// frob:ticket 01M50AQ6XHV6Z8GS0V8J66M9GD
/// The `[packs]` table: which std packs are on (all opt-in, off by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ConfigTable)]
#[config(table = "packs", product = "crunk")]
pub struct PacksConfig {
    /// Run the crunk-web pack (A11Y, SEO, LAUNCH and WEBPERF rules in GRL).
    pub crunk_web: bool,
    /// Run the design-cycle pack (UX001 route has a screen, UX002 flow dead end, UX003 flow unreachable, UX004 flow motion, UX005 QA evidence, UX006 flow error path, UX007 flow branches, UX008 research evidence, UX009 research staleness, UX010 metric step events, UX011 experiment guardrails, UX012 experiment age).
    pub design_cycle: bool,
}

impl PacksConfig {
    /// True when nothing is switched on (used to keep the spec dump unchanged).
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

// frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
/// The Figma plan tiers `[figma] plan` accepts, with the modes per collection each allows
/// (`None` is unlimited, through extended collections on Enterprise).
pub const FIGMA_PLANS: &[(&str, Option<u32>)] = &[
    ("starter", Some(1)),
    ("professional", Some(10)),
    ("organization", Some(20)),
    ("enterprise", None),
];

// frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
/// Variables one Figma collection holds, on every plan.
pub const FIGMA_MAX_VARIABLES: u32 = 5000;

// frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
/// The `[figma]` table: the Figma plan the variables export is checked against.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ConfigTable)]
#[config(table = "figma", product = "crunk")]
pub struct FigmaConfig {
    /// The Figma plan tier (`starter`, `professional`, `organization`, `enterprise`); sets the
    /// modes allowed per collection.
    pub plan: Option<String>,
    /// Override of the modes allowed per collection, for a plan whose limit has changed.
    pub max_modes: Option<u32>,
    /// Override of the variables allowed per collection (default 5000).
    pub max_variables: Option<u32>,
}

impl FigmaConfig {
    /// The modes allowed per collection: the override, else the plan's limit; `None` is unlimited.
    pub fn modes_limit(&self) -> Option<u32> {
        self.max_modes.or_else(|| {
            let plan = self.plan.as_deref()?;
            FIGMA_PLANS
                .iter()
                .find(|(n, _)| *n == plan)
                .and_then(|(_, m)| *m)
        })
    }

    /// The variables allowed per collection: the override, else [`FIGMA_MAX_VARIABLES`].
    pub fn variables_limit(&self) -> u32 {
        self.max_variables.unwrap_or(FIGMA_MAX_VARIABLES)
    }
}

// frob:ticket 01M4D95WWXAWJF1M9ST8RX5YZG
/// The game accessibility coverage keys a `[game]` profile declares, each with the guideline it
/// answers (GAG = Game Accessibility Guidelines, XAG = Xbox Accessibility Guidelines, IGDA = IGDA
/// GA-SIG). GX001 requires every one.
pub const GAME_COVERAGE_KEYS: &[(&str, &str)] = &[
    (
        "volume_channels",
        "separate volume channels for music, effects and speech (GAG, XAG 112)",
    ),
    (
        "haptics_toggle",
        "a toggle that turns haptics and vibration off (GAG, XAG 107)",
    ),
    (
        "time_limits",
        "time limits adjustable or removable, to at least 10x (GAG, IGDA)",
    ),
    (
        "subtitle_format",
        "subtitles of at most 2 lines and 38 to 40 characters per line (GAG, XAG 104)",
    ),
    (
        "text_in_images",
        "no essential text baked into images, or a text equivalent (GAG, IGDA)",
    ),
    (
        "glyph_icons",
        "Unicode glyph icons carry a text label or alternative (GAG, XAG)",
    ),
];

// frob:ticket 01M4D95WWXAWJF1M9ST8RX5YZG
/// The `[game]` table: a game profile and the accessibility coverage keys it has declared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ConfigTable)]
#[config(table = "game", product = "crunk")]
pub struct GameConfig {
    /// Coverage keys the project declares handled; each must be one of [`GAME_COVERAGE_KEYS`].
    pub coverage: Vec<String>,
    // frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
    /// Target profiles (`[[game.profile]]`) the HUD safe area and text size are judged at.
    #[config(rename = "profile")]
    #[serde(rename = "profile")]
    pub profiles: Vec<GameProfile>,
    // frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
    /// Input device families the game supports (`xbox`, `playstation`, `keyboard`, ...); each
    /// action needs a glyph for every one.
    pub devices: Vec<String>,
    // frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
    /// Input actions (`[[game.action]]`) with their remap, glyph and hold declarations.
    #[config(rename = "action")]
    #[serde(rename = "action")]
    pub actions: Vec<GameAction>,
    // frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
    /// Palette modes (`[palette.modes.<name>]`) that serve as colour-blind modes.
    pub colour_blind_modes: Vec<String>,
    // frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
    /// Measured glyph height of the game's body typeface as a percent of its font size (1 to
    /// 100); without it a text size that passes on the font size alone cannot be judged.
    pub glyph_height_pct: Option<u32>,
    // frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
    /// Subtitle settings (`[game.subtitles]`).
    pub subtitles: Option<GameSubtitles>,
}

// frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
/// The profile kinds a `[[game.profile]]` may name.
pub const GAME_PROFILE_KINDS: [&str; 3] = ["console", "pc", "mobile"];

// frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
/// One `[[game.profile]]`: a target screen with its safe area and minimum text size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ConfigTable)]
#[config(table = "game.profile", product = "crunk", inline, array)]
pub struct GameProfile {
    /// Profile id, unique within the game.
    #[config(required)]
    pub id: String,
    /// `console`, `pc` or `mobile`.
    #[config(required)]
    pub kind: String,
    /// Screen width in pixels.
    #[config(required)]
    pub width: u32,
    /// Screen height in pixels.
    #[config(required)]
    pub height: u32,
    /// Percent of each edge kept clear of the HUD; absent means 5 for a console and 0 otherwise.
    pub safe_area_pct: Option<u32>,
    /// Minimum body text height in pixels at 1080p; absent means 26 for a console, 18 for a pc
    /// and no known minimum for mobile.
    pub min_text_px: Option<u32>,
}

// frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
/// One `[[game.action]]`: an input action and how the game treats remapping, glyphs and holding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ConfigTable)]
#[config(table = "game.action", product = "crunk", inline, array)]
pub struct GameAction {
    /// Action id, unique within the game.
    #[config(required)]
    pub id: String,
    /// Whether the player can rebind the action; absent means undeclared.
    pub remappable: Option<bool>,
    /// Whether the action needs a held press; absent means undeclared.
    pub hold: Option<bool>,
    /// What replaces the hold (`toggle`, `tap`, ...) for a player who cannot hold.
    pub hold_alternative: Option<String>,
    /// Device families that have a glyph for the action.
    pub glyphs: Vec<String>,
}

// frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
/// `[game.subtitles]`: subtitle size and the options the player gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ConfigTable)]
#[config(table = "game.subtitles", product = "crunk", inline)]
pub struct GameSubtitles {
    /// Default subtitle text height in pixels at 1080p.
    pub size_px: Option<u32>,
    /// Whether a background behind the subtitles is offered; absent means undeclared.
    pub background: Option<bool>,
    /// Whether speaker names are shown; absent means undeclared.
    pub speaker_labels: Option<bool>,
}

impl GameConfig {
    /// The `(key, guideline)` rows of [`GAME_COVERAGE_KEYS`] this profile has not declared.
    pub fn missing(&self) -> Vec<(&'static str, &'static str)> {
        GAME_COVERAGE_KEYS
            .iter()
            .filter(|(k, _)| !self.coverage.iter().any(|c| c == k))
            .copied()
            .collect()
    }
}

/// One `[[session]]` or `[[mock_set]]` roster entry: an id plus opaque renderer-consumed data.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "session", product = "crunk", array)]
pub struct RosterEntry {
    /// Entry id, unique within its roster.
    #[config(required)]
    pub id: String,
    /// Opaque data the renderer reads.
    pub data: IndexMap<String, Dyn>,
}

/// One `[[mock_set]]` roster entry; same shape as a `[[session]]` entry.
#[derive(Debug, Clone, PartialEq, Serialize, ConfigTable)]
#[config(table = "mock_set", product = "crunk", array)]
pub struct MockSetEntry {
    /// Entry id, unique within its roster.
    #[config(required)]
    pub id: String,
    /// Opaque data the renderer reads.
    pub data: IndexMap<String, Dyn>,
}

impl From<MockSetEntry> for RosterEntry {
    /// A mock-set entry is a roster entry; the loader merges both rosters.
    fn from(e: MockSetEntry) -> Self {
        Self {
            id: e.id,
            data: e.data,
        }
    }
}

/// The `[palette]` table: named colors plus the `roles` and `modes` subtables.
#[derive(Debug, Clone, PartialEq, ConfigTable)]
#[config(table = "palette", product = "crunk", rest)]
pub struct PaletteTable {
    /// The `[palette]` table: named colors plus the `roles` and `modes` subtables.
    #[config(schema_with = palette_schema)]
    pub entries: IndexMap<String, Dyn>,
}

/// The `[lint]` table: per-rule severities, `fix_tolerance` and `color_tolerance`.
#[derive(Debug, Clone, PartialEq, ConfigTable)]
#[config(table = "lint", product = "crunk", rest)]
pub struct LintTable {
    /// The `[lint]` table: per-rule severities, `fix_tolerance` and `color_tolerance`.
    #[config(schema_with = lint_schema)]
    pub entries: IndexMap<String, Dyn>,
}

/// The `[breakpoints]` table: viewport name to px, plus `base_required`.
#[derive(Debug, Clone, PartialEq, ConfigTable)]
#[config(table = "breakpoints", product = "crunk", rest)]
pub struct BreakpointsTable {
    /// The `[breakpoints]` table: viewport name to px, plus `base_required`.
    #[config(schema_with = breakpoints_schema)]
    pub entries: IndexMap<String, Dyn>,
}

/// The `[decisions]` table: declared design decisions, `key = "reason"`.
#[derive(Debug, Clone, PartialEq, ConfigTable)]
#[config(table = "decisions", product = "crunk", rest)]
pub struct DecisionsTable {
    /// The `[decisions]` table: declared design decisions, `key = "reason"`.
    #[config(schema_with = decisions_schema)]
    pub entries: IndexMap<String, String>,
}

/// The `[rules]` table: a `[rules.<ID>]` settings table per rule.
#[derive(Debug, Clone, PartialEq, ConfigTable)]
#[config(table = "rules", product = "crunk", rest)]
pub struct RulesTable {
    /// The `[rules]` table: a `[rules.<ID>]` settings table per rule.
    #[config(schema_with = rules_schema)]
    pub entries: IndexMap<String, serde_json::Value>,
}

/// The `[layers]` table: named z-index layers, `name = <integer>`.
#[derive(Debug, Clone, PartialEq, ConfigTable)]
#[config(table = "layers", product = "crunk", rest)]
pub struct LayersTable {
    /// The `[layers]` table: named z-index layers, `name = <integer>`.
    pub entries: IndexMap<String, i64>,
}

/// The whole `crunk.toml`, as written. Tables owned by shared crates (`[check]`, `[perf]`, ...)
/// are validated by their owners and ignored here.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct RawSpec {
    /// Where managed CSS and generated tokens live. Required.
    pub project: Option<ProjectConfig>,
    /// Named colors (`name = "<css color>"`), plus the `[palette.roles]` and `[palette.modes.<name>]` subtables. Required.
    pub palette: Option<PaletteTable>,
    /// Allowed px scales. Required.
    pub scales: Option<ScalesConfig>,
    /// Allowed font families and weights. Required.
    pub typography: Option<TypographyConfig>,
    /// Named z-index layers (`name = <integer>`); optional, absent means LAYER001 is silent.
    pub layers: Option<LayersTable>,
    /// File and class organization. Required.
    pub org: Option<OrgConfig>,
    /// Per-rule severities (`RULE001 = "error" | "warn" | "off"`), `fix_tolerance` and
    /// `color_tolerance`; optional.
    pub lint: Option<LintTable>,
    /// Token naming and export; optional.
    pub tokens: Option<RawTokens>,
    /// JSX ingest; optional.
    pub jsx: Option<JsxConfig>,
    /// Tailwind cross-check; optional.
    pub tailwind: Option<TailwindConfig>,
    /// Viewport name to px, plus `base_required`; optional. Absent with a `[tailwind]` config
    /// declared means the Tailwind v3 defaults; absent entirely means the BP rules are off.
    pub breakpoints: Option<BreakpointsTable>,
    /// Gallery platforms; optional.
    pub platform: Option<Vec<RawPlatform>>,
    /// Gallery screens; optional.
    pub screen: Option<Vec<ScreenConfig>>,
    /// Gallery session roster; optional.
    pub session: Option<Vec<RosterEntry>>,
    /// Gallery mock-set roster; optional.
    pub mock_set: Option<Vec<MockSetEntry>>,
    // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
    /// Human review lock policy; optional.
    pub review: Option<ReviewConfig>,
    // frob:ticket 01M50AQ6XHV6Z8GS0V8J66M9GD
    /// Std pack switches (`crunk_web`); optional, absent means every pack is off.
    pub packs: Option<PacksConfig>,
    // frob:ticket 01M5XCVZFESE41V1GVEYC5VP5X
    /// Figma plan the variables export is checked against; optional.
    pub figma: Option<FigmaConfig>,
    // frob:ticket 01M4D95WWXAWJF1M9ST8RX5YZG
    /// Game accessibility profile (GX rules); optional, absent means the GX rules are off.
    pub game: Option<GameConfig>,
    // frob:ticket 01M4CXT4Z45GR5QE71B10FRR8N
    /// Declared design decisions (`key = "reason"`) that silence the SLOP rules built on an
    /// unchosen default; optional.
    pub decisions: Option<DecisionsTable>,
    // frob:ticket 01M5WAN9GG0E1M9PM16B3EMY2Z
    /// Rule settings read by `gob_rules::RuleSettings` (`[rules.<ID>]`; a retired `ramp` key is ignored); optional.
    pub rules: Option<RulesTable>,
}

// frob:ticket 01M5WAN9GG0E1M9PM16B3EMY2Z
/// Schema of `[rules]`: a `[rules.<ID>]` table per rule.
fn rules_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "description": "Rule settings. `[rules.<ID>]` sets `severity` (advisory, warn, error) or `disabled = true` for one rule.",
        "properties": {
            "ramp": {"type": "boolean", "default": true, "description": "Deprecated and ignored: ramp-in is retired, a new rule reports at its declared severity."}
        },
        "additionalProperties": {
            "type": "object",
            "properties": {
                "severity": {"enum": ["advisory", "warn", "error"]},
                "disabled": {"type": "boolean"}
            },
            "additionalProperties": false
        }
    })
}

// frob:ticket 01M4CXT4Z45GR5QE71B10FRR8N
/// The decisions a `[decisions]` table may declare; each silences the SLOP rules named beside it.
pub const DECISION_KEYS: &[&str] = &[
    "accent",
    "fonts",
    "radius",
    "gradients",
    "glows",
    "emoji",
    "eyebrows",
    "voice",
];

fn decisions_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "description": "Declared design decisions, `key = \"reason\"`. A declared decision silences the SLOP rule that flags the unchosen default: accent (SLOP001), gradients (SLOP003), glows (SLOP004), fonts (SLOP010, SLOP011), eyebrows (SLOP014), radius (SLOP022), emoji (SLOP040), voice (SLOP060).",
        "properties": {
            "accent": {"type": "string", "minLength": 1},
            "fonts": {"type": "string", "minLength": 1},
            "radius": {"type": "string", "minLength": 1},
            "gradients": {"type": "string", "minLength": 1},
            "glows": {"type": "string", "minLength": 1},
            "emoji": {"type": "string", "minLength": 1},
            "eyebrows": {"type": "string", "minLength": 1},
            "voice": {"type": "string", "minLength": 1}
        },
        "additionalProperties": false
    })
}

fn palette_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "description": "Named colors (`name = \"<css color>\"`), plus the `[palette.roles]` and `[palette.modes.<name>]` subtables. Required.",
        "properties": {
            "modes": {
                "type": "object",
                "description": "Mode name (`dark`, `cb-safe`, ...) to a table recolouring declared palette names; COLOR and CONTRAST rules run once per mode.",
                "additionalProperties": {
                    "type": "object",
                    "additionalProperties": {"type": "string", "description": "A CSS color literal replacing the palette entry in this mode."}
                }
            },
            "roles": {
                "type": "object",
                "description": "Role name to a `[foreground, background]` palette-name pair, or a `{ pair = [fg, bg], floor = <n> }` table overriding the contrast floor (default 4.5).",
                "additionalProperties": {
                    "oneOf": [
                        {"type": "array", "items": {"type": "string"}, "minItems": 2, "maxItems": 2},
                        {
                            "type": "object",
                            "properties": {
                                "pair": {"type": "array", "items": {"type": "string"}, "minItems": 2, "maxItems": 2},
                                "floor": {"type": "number", "exclusiveMinimum": 0, "default": 4.5}
                            },
                            "required": ["pair"],
                            "additionalProperties": false
                        }
                    ]
                }
            }
        },
        "additionalProperties": {"type": "string", "description": "A CSS color literal: hex, rgb(), hsl() or a named color."}
    })
}

fn lint_schema() -> serde_json::Value {
    let mut properties = serde_json::Map::new();
    properties.insert(
        "fix_tolerance".to_owned(),
        serde_json::json!({
            "type": "number", "exclusiveMinimum": 0, "exclusiveMaximum": 1, "default": 0.15,
            "description": "Largest relative distance a fix may move a value to snap it to a token."
        }),
    );
    properties.insert(
        "color_tolerance".to_owned(),
        serde_json::json!({
            "type": "number", "exclusiveMinimum": 0, "default": 8.0,
            "description": "Largest palette distance at which a color literal is treated as a palette color."
        }),
    );
    for row in crate::catalog::CATALOG {
        properties.insert(
            row.id(),
            serde_json::json!({
                "enum": ["error", "warn", "off"], "default": row.default.as_str(),
                "description": "Severity override for this rule."
            }),
        );
    }
    let schema = serde_json::json!({
        "type": "object",
        "description": "Per-rule severities (`RULE001 = \"error\" | \"warn\" | \"off\"`), `fix_tolerance` and `color_tolerance`; optional.",
        "properties": properties,
        "patternProperties": {
            "^[A-Z]+[0-9]{3}$|^[A-Z]+$": {
                "enum": ["error", "warn", "off"],
                "description": "Severity override for a rule with no catalog row (`GX002`) or for a whole family (`GX`)."
            }
        },
        "additionalProperties": false
    });
    schema
}

fn breakpoints_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "description": "Viewport name to px, plus `base_required`; optional.",
        "properties": {
            "base_required": {
                "type": "array", "items": {"type": "string"},
                "default": crate::catalog::DEFAULT_BASE_REQUIRED,
                "description": "Layout-critical utility families whose responsive variants demand an unprefixed mobile base (BP002)."
            }
        },
        "additionalProperties": {"type": "integer", "description": "Breakpoint width in px."}
    })
}
