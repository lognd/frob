//! The `grimble.toml` tables owned by grimble: `[compute]`, `[packs]` and `[grimble]`.
//!
//! `[check]` and `[perf]` belong to `gob-check`. The pack tables are accepted and
//! validated here (packs-and-plugins.md 3.6); repository packs load atoms only (see `packs`), and a run that enables anything else says so.

// frob:ticket 01M41H9Y7TTWDN6DAQ5C06R6B7
// frob:ticket 01M4FGXVQTN5NJ0JBGWAMVHK82
// frob:ticket 01M4H4WTSTB7X4A6STFEF8K8S3
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
// frob:ticket 01M5HJ075VJZAP88EVTCX1MH8C
// frob:ticket 01M5FSSDC7EG5QA70CRABC8SMA
// frob:ticket 01M5HMKRFRZYFQC6HVNPHC3Z2P
// frob:ticket 01MBA4S6AFX96MCK0HAEXGXK3P

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_config::{ConfigError, ConfigTable};
use gob_rules::Severity;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Product name, the stem of `grimble.toml` and of the `.grimble/` state directory.
pub const PRODUCT: &str = "grimble";

pub use gob_config::{ComputeTable, blake3_tagged, compute_digest};

/// One `[[packs.external]]` entry (packs-and-plugins.md 3.4): a pack fetched once and vendored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExternalPack {
    /// Pack id, `ext/NAME`.
    pub id: String,
    /// `https` URL the pack is fetched from.
    pub url: String,
    /// The pack digest the author expects (`blake3:...`).
    pub digest: String,
}

/// Which data packs the repository enables (packs-and-plugins.md 3.6). Only `local/` packs (atoms) load, and only PACK005 and PACK006 run; external packs, the lock and the other PACK rules do not yet.
#[derive(Debug, Clone, PartialEq, Eq, ConfigTable)]
#[config(table = "packs", materialize)]
pub struct PacksTable {
    /// Enabled pack ids in load order. Built-in packs are opt-in: add `"unity"` (`enabled = ["unity"]`) to turn on the Unity engine vocabulary pack; only the root `grimble.toml` enables it, never an adapter.
    #[config(default = Vec::new(), enforcement)]
    pub enabled: Vec<String>,
    /// Path of the pack lock, relative to the repository root.
    #[config(default = "grimble.packs.lock".to_owned(), enforcement)]
    pub lock: String,
    /// External packs (`[[packs.external]]`).
    #[config(default = Vec::new())]
    pub external: Vec<ExternalPack>,
    /// Repository severity overrides by atom then rule (`[packs.severity]`).
    #[config(default = std::collections::BTreeMap::new())]
    pub severity: std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
}

impl PacksTable {
    /// Load `[packs]` from `<root>/grimble.toml` (a missing file means defaults).
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable file, bad TOML, unknown key or mistyped value.
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        Ok(gob_config::load::<Self>(root, PRODUCT)?.value)
    }

    /// True when the repository asks for packs this build does not load: external packs and
    /// enabled ids outside the `local/` repository packs (a built-in is only partly compiled in; `grimble-websec` runs from the binary).
    pub fn requests_packs(&self) -> bool {
        !self.external.is_empty()
            || self
                .enabled
                .iter()
                .any(|id| !id.starts_with("local/") && id != crate::websec_pack::NAME)
    }
}

/// The `[coh]` table: project overrides for COH001 ("independent jobs"), COH002 ("decision with effects") and COH003 ("mixed abstraction levels").
///
/// The language adapter's effects capability decides by default (a call through `fs`, `os`,
/// `subprocess` is an effect, `console.log` is not). A configured list adds to it and matches on
/// the callee's last path segment in any language, so `a.b.send` is `send`: `effect_calls` marks
/// a name as an effect, `trivial` as never one, and a name in both is trivial. Both default to
/// empty. A call the capability cannot place leaves the verdict Unresolved until it is listed.
/// `max_level_spread` is the COH003 threshold: callees further apart than that many layers fire.
/// `min_slice_statements` is the COH001 floor: a component of fewer top-level statements is not a
/// job; `trivial` also adds to COH001's built-in logging vocabulary, so list only logging-like
/// names there and put plain non-effect callees in `callee_trivial`, which only COH002 reads.
/// `vocab_min_cluster_words` is the COH004 floor: a word cluster smaller than that is not a
/// vocabulary; `vocab_stop_words` adds to COH004's built-in generic words, which are dropped.
// frob:ticket 01M4TVEKR73CP9A5RGGPPK3AWW
#[derive(Debug, Clone, PartialEq, Eq, ConfigTable)]
#[config(table = "coh")]
pub struct CohTable {
    /// Extra callee names that perform an effect (IO, messaging, persistence) when called inside a decision.
    #[config(default = crate::coh002::default_effect_calls())]
    pub effect_calls: Vec<String>,
    /// Extra callee names that are trivial (logging, metrics, asserts) and never count as an effect.
    #[config(default = crate::coh002::default_trivial())]
    pub trivial: Vec<String>,
    /// Extra callee names COH002 treats as non-effects; unlike `trivial` they do not change COH001's job clustering.
    #[config(default = crate::coh002::default_trivial())]
    pub callee_trivial: Vec<String>,
    /// The largest layer distance between a unit's callees that COH003 still accepts as one level of abstraction.
    #[config(default = u64::from(crate::coh003::DEFAULT_MAX_LEVEL_SPREAD))]
    pub max_level_spread: u64,
    /// The fewest top-level statements a component needs to count as a job for COH001.
    #[config(default = crate::coh001::DEFAULT_MIN_SLICE_STATEMENTS as u64)]
    pub min_slice_statements: u64,
    /// The fewest distinct words a cluster needs to count as a vocabulary for COH004.
    #[config(default = crate::coh004::DEFAULT_MIN_CLUSTER_WORDS as u64)]
    pub vocab_min_cluster_words: u64,
    /// Extra generic words COH004 drops before clustering (std method names, test scaffolding).
    #[config(default = Vec::new())]
    pub vocab_stop_words: Vec<String>,
}

/// Append each of `extra` to `base` unless already present (how `[coh]` lists add to built-ins).
pub(crate) fn extend_unique(base: &mut Vec<String>, extra: &[String]) {
    for name in extra {
        if !base.contains(name) {
            base.push(name.clone());
        }
    }
}

impl CohTable {
    /// Load `[coh]` from `<root>/grimble.toml` (a missing file or table means no overrides).
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable file, bad TOML, unknown key or mistyped value.
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        Ok(gob_config::load::<Self>(root, PRODUCT)?.value)
    }
}

/// The `[log]` table (LOG001, LOG002): where direct output is allowed and which crates count as logging.
///
/// `modules` are the files that make up the logging layer (output is allowed inside them and
/// their logging configuration satisfies LOG002); `exempt` are files that are never judged.
// frob:ticket 01M5XMR67K19SFAWNTDJKKJPTT
#[derive(Debug, Clone, PartialEq, Eq, ConfigTable)]
#[config(table = "log")]
pub struct LogTable {
    /// Globs of the logging module(s): direct output is allowed there.
    #[config(default = default_log_modules())]
    pub modules: Vec<String>,
    /// Globs of files LOG001 and LOG002 never judge, on top of every test path (build scripts, entry shims).
    #[config(default = default_log_exempt())]
    pub exempt: Vec<String>,
    /// Extra logging crates or packages (`a.b` or `a::b`) that count as a configured logging layer.
    #[config(default = Vec::new())]
    pub extra_crates: Vec<String>,
}

/// The `[path]` table (PATH001): literals accepted as written, added to the built-in `/dev/null`.
// frob:ticket 01M7GPH1Y4XQ9RZMAV1HQG7JPX
#[derive(Debug, Clone, PartialEq, Eq, ConfigTable)]
#[config(table = "path")]
pub struct PathTable {
    /// Literals PATH001 accepts as written, on top of the built-in defaults.
    #[config(default = Vec::new())]
    pub allowed: Vec<String>,
}

impl PathTable {
    /// Load `[path]` from `<root>/grimble.toml` (a missing file or table means defaults).
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable file, bad TOML, unknown key or mistyped value.
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        Ok(gob_config::load::<Self>(root, PRODUCT)?.value)
    }

    /// The PATH001 scan options: defaults plus the configured `allowed` literals.
    pub fn options(&self) -> grimble_lints::path::Options {
        tracing::debug!(allowed = self.allowed.len(), "PATH001 allowed literals");
        grimble_lints::path::Options::with_allowed(self.allowed.iter().cloned())
    }
}

/// The default `[log] modules` globs.
#[must_use]
pub fn default_log_modules() -> Vec<String> {
    [
        "**/log/**",
        "**/logging/**",
        "**/logger/**",
        "**/log.*",
        "**/logger.*",
        "**/logging.*",
        "**/logging_config.*",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect()
}

/// The default `[log] exempt` globs: only the non-test files LOG never judges. Test files are
/// always exempt through [`gob_symbols::is_test_path`] (see `is_exempt` in `log/pass.rs`), so no test
/// convention is repeated here to drift from it.
// frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
#[must_use]
pub fn default_log_exempt() -> Vec<String> {
    ["**/build.rs", "**/__main__.py"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
}

impl LogTable {
    /// Load `[log]` from `<root>/grimble.toml` (a missing file or table means defaults).
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable file, bad TOML, unknown key or mistyped value.
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        Ok(gob_config::load::<Self>(root, PRODUCT)?.value)
    }
}

/// The `[vmodel]` table (vmodel-v2.md 3.1): how a vmodel row with no `status` is read.
// frob:ticket 01M9TZGEY7ZJRXXGXZ6E5P92HT
// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
#[derive(Debug, Clone, PartialEq, Eq, ConfigTable)]
#[config(table = "vmodel")]
pub struct VmodelTable {
    /// The status a vmodel row that writes none is read as: `accepted` (checked), `draft` or `retired` (never reported).
    #[config(default = "accepted".to_owned())]
    pub default_status: String,
    /// A regex a whole `ticket=` value of a `// planned:` marker may match besides a ticket id (lithos cites `T10`); empty accepts ticket ids only.
    #[config(default = String::new())]
    pub task_id_pattern: String,
    /// Only a `requirements`-level owner takes its children's state; a spec or design node with no evidence of its own is `missing`. Off by default: `status --view vmodel` lists every row that would flip.
    #[config(default = false)]
    pub narrow_via_children: bool,
}

impl VmodelTable {
    /// Load `[vmodel]` from `<root>/grimble.toml` (a missing file or table means defaults).
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable file, bad TOML, unknown key or mistyped value.
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        Ok(gob_config::load::<Self>(root, PRODUCT)?.value)
    }
}

/// The `[history]` table (smell-litmus-research.md): the knobs of the git-history window HIST001 to HIST004 read.
///
/// The defaults equal the built-in [`gob_git::HistoryOpts`], so a repository without the table sees no change.
// frob:ticket 01MBA4S6AFX96MCK0HAEXGXK3P
#[derive(Debug, Clone, PartialEq, Eq, ConfigTable)]
#[config(table = "history")]
pub struct HistoryTable {
    /// Transactions read, newest first (at least 1).
    #[config(default = 2000)]
    pub window: u64,
    /// A transaction touching more files than this (after noise removal) is bulk and dropped (at least 1).
    #[config(default = 40)]
    pub max_files_per_commit: u64,
    /// A transaction touching more model nodes than this is bulk and dropped (at least 1).
    #[config(default = 10)]
    pub max_units: u64,
    /// Conventional Commits scopes whose `fix` subjects repair tooling, not the product, and are not counted by HIST004.
    #[config(default = gob_git::HistoryOpts::default().fix_scopes_ignored)]
    pub fix_scopes_ignored: Vec<String>,
}

impl HistoryTable {
    /// Load `[history]` from `<root>/grimble.toml` (a missing file or table means defaults).
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable file, bad TOML, unknown key, mistyped value, or a
    /// number that is zero or too large, or a blank scope.
    // frob:ticket 01MBA4S6AFX96MCK0HAEXGXK3P
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        let table = gob_config::load::<Self>(root, PRODUCT)?.value;
        table.validate()?;
        Ok(table)
    }

    /// Reject a value that cannot describe a history window.
    // frob:ticket 01MBA4S6AFX96MCK0HAEXGXK3P
    fn validate(&self) -> Result<(), ConfigError> {
        let invalid = |message: String| ConfigError::Invalid {
            table: "history".to_owned(),
            message,
        };
        for (key, value) in [
            ("window", self.window),
            ("max_files_per_commit", self.max_files_per_commit),
            ("max_units", self.max_units),
        ] {
            if value == 0 {
                return Err(invalid(format!("`{key}` must be at least 1")));
            }
            if usize::try_from(value).is_err() {
                return Err(invalid(format!("`{key}` is too large")));
            }
        }
        if self.fix_scopes_ignored.iter().any(|s| s.trim().is_empty()) {
            return Err(invalid(
                "`fix_scopes_ignored` must not hold a blank scope".to_owned(),
            ));
        }
        Ok(())
    }

    /// The reader options these knobs describe; the noise and skip lists keep their built-in defaults.
    // frob:ticket 01MBA4S6AFX96MCK0HAEXGXK3P
    pub fn options(&self) -> gob_git::HistoryOpts {
        gob_git::HistoryOpts {
            window: usize::try_from(self.window).unwrap_or(usize::MAX),
            max_files: usize::try_from(self.max_files_per_commit).unwrap_or(usize::MAX),
            max_units: usize::try_from(self.max_units).unwrap_or(usize::MAX),
            fix_scopes_ignored: self
                .fix_scopes_ignored
                .iter()
                .map(|s| s.trim().to_owned())
                .collect(),
            ..gob_git::HistoryOpts::default()
        }
    }
}

/// The warning printed when packs are requested but not loaded.
pub const PACKS_NOT_LOADED: &str = "packs are enabled in grimble.toml but this build loads only local/ packs (atoms); external packs and the lock are not loaded, and only PACK005, PACK006 and the core-effects PACK001 lock drift are evaluated";

/// The conventional model root `grimble init` seeds and the `models` knob defaults to.
pub const DEFAULT_MODEL_ROOT: &str = "design/model.grmb";

/// The `[grimble]` table: model roots and binding policy (grmb-spec 3, binding.md 6).
#[derive(Debug, Clone, PartialEq, Eq, ConfigTable)]
#[allow(clippy::struct_excessive_bools)] // one bool per config switch; the table is a flat key list
#[config(table = "grimble", materialize)]
pub struct GrimbleTable {
    /// Root `.grmb` files, one independent model each; only files reachable from them through
    /// `include` are loaded (MDL019 names the rest, MDL021 fires when none is declared).
    #[config(default = vec![DEFAULT_MODEL_ROOT.to_owned()], enforcement)]
    pub models: Vec<String>,
    /// Selectors whose public units must have an owner (SYS005); empty turns the rule off.
    #[config(default = Vec::new())]
    pub modeled: Vec<String>,
    /// Deprecated no-op: every grimble rule is an Error (rules.md 6.1.6); still accepted, logs a deprecation, removed after one release.
    #[config(default = false)]
    pub strict: bool,
    /// A Body with fewer tokens than this cannot be paired as a rename (binding.md 5.4 item 3).
    #[config(default = 12_u64)]
    pub rename_min_tokens: u64,
    /// A function, method or type longer than this many lines fires LARGE001; 0 turns the rule off.
    #[config(default = 400_u64)]
    pub large_lines: u64,
    /// Tokens a window needs to count as a DUP001 clone; 0 turns the rule off.
    #[config(default = grimble_arch::DUP_MIN_TOKENS)]
    pub dup_min_tokens: u64,
    /// Disjoint copies a block needs before DUP001 fires; below 2 turns the rule off.
    #[config(default = grimble_arch::DUP_MIN_OCCURRENCES)]
    pub dup_min_occurrences: u64,
    /// Run the whole-repo structural clone scan DUP005 (a nightly job, not a land); `GRIMBLE_DUP_SCAN=1` turns it on too.
    // frob:ticket 01M4P0SXJRVQ0ADAAH3FMYPAR6
    #[config(default = false)]
    pub dup_scan: bool,
    /// Crates whose public functions DUP006 protects from copies (`gob-path`, `gob-fs`, ...): a function elsewhere with the same statement shapes at a 30-token floor fires; empty turns the rule off.
    // frob:ticket 01M9XB2DCMCBM0CXVBFZGE8T60
    #[config(default = Vec::new())]
    pub dup_owners: Vec<String>,
    /// Tokens a function body needs before DUP006 compares it, so tiny getters do not flood findings; 0 turns DUP006 off.
    // frob:ticket 01M9XZ9KFZN6DHA4H7VSCJZ26M
    #[config(default = grimble_arch::DUP_OWNER_MIN_TOKENS)]
    pub dup_min_fn_tokens: u64,
    /// The longest an `accept` may run, in days from today: a later `until=` is MDL013. Values above 3650 are clamped to 3650. `owner=` is a free identifier or an email address and is recorded, never resolved against a directory.
    // frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD
    #[config(default = 90_u64)]
    pub accept_max_days: u64,
    /// The grant approvals ledger `grimble.grants.toml` must exist: when true its absence (deleted, never committed) is a CAP005 Error on every run, not only the run after the deletion.
    #[config(default = false)]
    pub require_ledger: bool,
    /// The active grant profile (`test`, `prod` or a build profile name) every `profile=` grant is judged against; empty judges each use as `prod`, or as `test` when its owner node is declared `kind test`. Selecting a profile here is reported on every run as policy weakened outside the model.
    // frob:ticket 01M6QD4EKJ72F7J6CGQ9AK1STA
    #[config(default = String::new())]
    pub profile: String,
    /// How a capability use the checker cannot decide (an unresolved edge or argument, a language with no detector, an argument past the fold budget, an unowned callee, a file that does not parse, an unknown dependency) is judged: `error` (default) gates the run for every atom and trust level, passing only through a covering grant with the slot open or an `accept` with `owner`, `until` and `reason=`; `warn` lists it without gating; `trusted-exempt` is a migration value that gates only nodes below `trusted`.
    // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
    #[config(default = "error".to_owned())]
    pub unknowns: String,
    /// Static reach rules (reach-rules.md): `off` (default) or `component`, where VMOD018 asks that a test cited as evidence for an impl reaches the unit the impl binds over `Must` calls, with an undecidable walk Unresolved. Spellings other than these two read as `component` (fail closed).
    // frob:ticket 01MA229YD4XYRCH68AG3B2K7NV
    #[config(default = "off".to_owned())]
    pub reach: String,
    /// Composition of path evidence (language-v3-exploration.md 9): when true (default) a failing leaf of a scenario that writes evidence on its terminals needs none of its own while every arm on it has unit evidence, except under `critical`; false makes every leaf owe its own (PLAN072).
    // frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
    #[config(default = true)]
    pub composition: bool,
}

/// The environment variable that turns the `DUP005` scan on without editing `grimble.toml`.
pub const DUP_SCAN_ENV: &str = "GRIMBLE_DUP_SCAN";

impl GrimbleTable {
    /// True when the `DUP005` whole-repo scan runs: the `dup_scan` knob, or `GRIMBLE_DUP_SCAN=1`.
    // frob:ticket 01M4P0SXJRVQ0ADAAH3FMYPAR6
    pub fn scan_enabled(&self) -> bool {
        let env = std::env::var(DUP_SCAN_ENV).is_ok_and(|v| v == "1");
        tracing::debug!(knob = self.dup_scan, env, "DUP005 scan switch");
        self.dup_scan || env
    }

    /// Load `[grimble]` from `<root>/grimble.toml` (a missing file means defaults).
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable file, bad TOML, unknown key or mistyped value.
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        Ok(gob_config::load::<Self>(root, PRODUCT)?.value)
    }
}

/// Nested project roots under `root`: directories listed in the root `[workspace] members` that hold their own `grimble.toml`.
///
/// Each is a separate project (own root, no merging); the tree is never walked, so vendored,
/// ignored and submodule paths cannot trigger loading (security.md 2.9, SEC-29).
///
/// # Errors
///
/// The [`ConfigError`] for an unreadable root file or invalid `[workspace] members`.
pub fn nested_roots(root: &Path) -> Result<Vec<std::path::PathBuf>, ConfigError> {
    // A nested `grimble.toml` beside a host `frob.toml` is `E-CONFIG-OLD-FILE`, so the host form has no nested roots.
    if gob_config::config_path(root, PRODUCT).ends_with("frob.toml") {
        return Ok(Vec::new());
    }
    let dirs = gob_config::nested_config_dirs(root, &format!("{PRODUCT}.toml"))?;
    tracing::debug!(count = dirs.len(), "nested grimble roots resolved");
    Ok(dirs)
}

/// The ledger directory of `frob.toml` (`[tickets] dir`), the one frob-owned path that is configurable.
///
/// Read straight from the shared file (grimble links no frob crate); a missing or unreadable
/// file, table or key, or a non-string value, gives [`grimble_bind::frob_owned::DEFAULT_LEDGER_DIR`].
pub fn ledger_dir(root: &Path) -> String {
    gob_config::ledger_dir(root)
}

/// The retired severity tokens, rejected with the replacement (rules.md 6.1.1).
const RETIRED_TOKENS: [&str; 2] = ["advisory", "warn"];

/// The `[rules.<id>]` severity overrides of `grimble.toml`, by rule id.
///
/// `[rules]` is shared with the other products reading the same file, so it is not a
/// `ConfigTable`: an id grimble does not register and a key other than `severity` are ignored
/// here (the first is logged), while a `severity` that is not `error` or `off` is a hard error
/// (`warn` and `advisory` name their replacement, `error` plus a baseline, or `off`). An override replaces the rule default, and never
/// turns an `Unresolved` finding into a decided one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuleOverrides {
    /// Severity by rule id.
    pub severity: BTreeMap<String, Severity>,
    /// Rule ids switched off with `severity = "off"`; their findings are dropped.
    pub off: BTreeSet<String>,
}

impl RuleOverrides {
    /// Read `[rules.<id>]` from the walked `grimble.toml` content `read` (a missing file means no overrides).
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable file, bad TOML, a non-table `[rules]` entry or an
    /// invalid severity.
    pub fn load(root: &Path, read: std::io::Result<String>) -> Result<Self, ConfigError> {
        match read {
            Ok(text) => Self::parse(&text, &gob_config::config_path(root, PRODUCT)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(source) => Err(ConfigError::Io {
                path: gob_config::config_path(root, PRODUCT),
                source,
            }),
        }
    }

    /// Parse the `[rules]` table of TOML `text` labelled `label`.
    ///
    /// # Errors
    ///
    /// As [`RuleOverrides::load`], minus the file read.
    pub fn parse(text: &str, label: &Path) -> Result<Self, ConfigError> {
        let doc = text
            .parse::<toml::Table>()
            .map_err(|e| ConfigError::Parse {
                path: label.to_owned(),
                message: e.to_string(),
            })?;
        let mut out = Self::default();
        let Some(rules) = doc.get("rules") else {
            return Ok(out);
        };
        let invalid = |message: String| ConfigError::Invalid {
            table: "rules".to_owned(),
            message,
        };
        let toml::Value::Table(rules) = rules else {
            return Err(invalid("expected a table of `[rules.<id>]`".to_owned()));
        };
        for (id, entry) in rules {
            if id == "ramp" {
                // `[rules] ramp = bool` is a retired ramp-in switch (gob-rules ignores it), not a rule.
                continue;
            }
            let toml::Value::Table(entry) = entry else {
                return Err(invalid(format!("`{id}` must be a table `[rules.{id}]`")));
            };
            let Some(value) = entry.get("severity") else {
                continue;
            };
            let token = value
                .as_str()
                .ok_or_else(|| invalid(format!("`{id}.severity` must be a string")))?;
            match token {
                "error" => {
                    tracing::debug!(rule = %id, "rule severity override read");
                    out.severity.insert(id.clone(), Severity::Error);
                }
                "off" if id.starts_with("CAP") => {
                    // frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
                    return Err(invalid(format!(
                        "`{id}.severity` = `off` is refused: a capability rule cannot be lowered below Error by config; narrow the grant in the model instead"
                    )));
                }
                // frob:ticket 01M8MRTDGQ0B11WWQ45XJB9SY4
                "off"
                    if grimble_model::check::GUARD_RULES
                        .iter()
                        .any(|(r, _)| r == id) =>
                {
                    return Err(invalid(format!(
                        "`{id}.severity` = `off` is refused: `{id}` is a guard rule that polices the policy itself and cannot be switched off by config"
                    )));
                }
                "off" => {
                    tracing::debug!(rule = %id, "rule switched off");
                    out.off.insert(id.clone());
                }
                t if RETIRED_TOKENS.contains(&t) => {
                    return Err(invalid(format!(
                        "`{id}.severity` = `{t}` is no longer supported: use `error` plus a baseline in frob-baseline.toml, or `off`"
                    )));
                }
                t => {
                    return Err(invalid(format!(
                        "`{id}.severity` is `{t}`; expected `error` or `off`"
                    )));
                }
            }
        }
        Ok(out)
    }

    /// Drop the findings of every `off` rule and rewrite the severity of every decided finding whose rule is overridden; returns how many changed or were dropped.
    pub fn apply(&self, findings: &mut Vec<gob_rules::Finding>) -> usize {
        if self.severity.is_empty() && self.off.is_empty() {
            return 0;
        }
        let before = findings.len();
        findings.retain(|f| !self.off.contains(f.rule.as_str()));
        let mut changed = before - findings.len();
        for f in findings {
            if f.severity == Severity::Unresolved {
                continue;
            }
            if let Some(&to) = self.severity.get(f.rule.as_str())
                && f.severity != to
            {
                f.severity = to;
                changed += 1;
            }
        }
        tracing::info!(changed, "rule severity overrides applied");
        changed
    }

    /// Ids of overrides that name no rule in `known`, for a log line (the file is shared across products).
    pub fn unknown_ids(&self, known: impl Fn(&str) -> bool) -> Vec<&str> {
        self.severity
            .keys()
            .chain(self.off.iter())
            .map(String::as_str)
            .filter(|id| !known(id))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<RuleOverrides, ConfigError> {
        RuleOverrides::parse(text, Path::new("grimble.toml"))
    }

    // frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
    // frob:tests RuleOverrides.parse
    /// A capability rule cannot be switched off by config.
    #[test]
    fn a_capability_rule_cannot_be_switched_off() {
        let err = parse(
            "[rules.CAP001]
severity = \"off\"
",
        )
        .expect_err("refused");
        assert!(err.to_string().contains("CAP001"), "{err}");
        assert!(
            parse(
                "[rules.CAP001]
severity = \"error\"
"
            )
            .is_ok()
        );
    }

    // frob:tests RuleOverrides.parse
    /// Every guard rule refuses `off`; an ordinary rule still takes it.
    #[test]
    fn a_guard_rule_cannot_be_switched_off() {
        for (id, _) in grimble_model::check::GUARD_RULES {
            let err = parse(&format!(
                "[rules.{id}]
severity = \"off\"
"
            ))
            .expect_err("refused");
            assert!(err.to_string().contains(id), "{err}");
        }
        assert!(
            parse(
                "[rules.NEAT001]
severity = \"off\"
"
            )
            .is_ok()
        );
    }

    // frob:tests RuleOverrides.parse
    #[test]
    fn parse_reads_error_and_off_and_skips_entries_without_severity() {
        let got = parse(
            "[rules.A001]\nseverity = \"error\"\n[rules.B001]\nseverity = \"off\"\n[rules.D001]\ndisabled = true\n",
        )
        .unwrap();
        assert_eq!(got.severity.len(), 1);
        assert_eq!(got.severity["A001"], Severity::Error);
        assert!(got.off.contains("B001"));
    }

    // frob:tests RuleOverrides.parse
    #[test]
    fn warn_and_advisory_are_config_errors_naming_the_replacement() {
        for word in ["warn", "advisory"] {
            let err = parse(&format!("[rules.A001]\nseverity = \"{word}\"\n"))
                .unwrap_err()
                .to_string();
            assert!(err.contains("error` plus a baseline"), "{err}");
            assert!(err.contains("`off`"), "{err}");
        }
    }

    // frob:tests RuleOverrides.parse
    #[test]
    fn parse_rejects_bad_tokens_and_shapes() {
        for bad in [
            "[rules.A001]\nseverity = \"unresolved\"\n",
            "[rules.A001]\nseverity = 3\n",
            "[rules]\nA001 = \"error\"\n",
            "rules = 1\n",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert_eq!(parse("[check]\n").unwrap(), RuleOverrides::default());
    }

    // frob:tests RuleOverrides.unknown_ids
    #[test]
    fn unknown_ids_names_only_unregistered_overrides() {
        let o = parse("[rules.A001]\nseverity = \"error\"\n[rules.Z999]\nseverity = \"error\"\n")
            .unwrap();
        assert_eq!(o.unknown_ids(|id| id == "A001"), ["Z999"]);
    }

    // frob:tests RuleOverrides.load
    #[test]
    fn load_treats_a_missing_file_as_no_overrides() {
        let missing = Err(std::io::ErrorKind::NotFound.into());
        let got = RuleOverrides::load(Path::new("."), missing).unwrap();
        assert_eq!(got, RuleOverrides::default());
        let denied = Err(std::io::ErrorKind::PermissionDenied.into());
        assert!(RuleOverrides::load(Path::new("."), denied).is_err());
    }

    #[test]
    fn nested_roots_loads_only_listed_members_with_a_config() {
        let dir = tempfile::tempdir().unwrap();
        let r = dir.path();
        std::fs::write(r.join("grimble.toml"), "[workspace]\nmembers = [\"a\"]\n").unwrap();
        for d in ["a", "vendor"] {
            std::fs::create_dir_all(r.join(d)).unwrap();
            std::fs::write(r.join(d).join("grimble.toml"), "").unwrap();
        }
        assert_eq!(nested_roots(r).unwrap(), vec![r.join("a")]);
    }

    // frob:tests PathTable.options
    #[test]
    fn path_table_allowed_reaches_the_path001_options() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("grimble.toml"),
            "[path]\nallowed = [\"/srv/cache\"]\n",
        )
        .unwrap();
        let opts = PathTable::load(dir.path()).unwrap().options();
        assert!(opts.allowed.contains(&"/srv/cache".to_owned()));
        assert!(opts.allowed.contains(&"/dev/null".to_owned()));
    }

    /// Write `text` as the `grimble.toml` of a fresh root and load `[history]` from it.
    fn history(text: &str) -> Result<HistoryTable, ConfigError> {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("grimble.toml"), text).unwrap();
        HistoryTable::load(dir.path())
    }

    // frob:tests HistoryTable.options
    #[test]
    fn history_defaults_equal_the_built_in_reader_options() {
        assert_eq!(
            history("").unwrap().options(),
            gob_git::HistoryOpts::default()
        );
        assert_eq!(
            history("[history]\n").unwrap().options(),
            gob_git::HistoryOpts::default()
        );
    }

    // frob:tests HistoryTable.options
    #[test]
    fn history_keys_reach_the_reader_options() {
        let opts = history(
            "[history]\nwindow = 500\nmax_files_per_commit = 7\nmax_units = 3\nfix_scopes_ignored = [\" ci \", \"docs\"]\n",
        )
        .unwrap()
        .options();
        assert_eq!(opts.window, 500);
        assert_eq!(opts.max_files, 7);
        assert_eq!(opts.max_units, 3);
        assert_eq!(opts.fix_scopes_ignored, ["ci", "docs"]);
    }

    // frob:tests HistoryTable.validate
    #[test]
    fn history_rejects_nonsense_and_unknown_keys() {
        for bad in [
            "[history]\nwindow = 0\n",
            "[history]\nmax_files_per_commit = 0\n",
            "[history]\nmax_units = 0\n",
            "[history]\nwindow = -1\n",
            "[history]\nwindow = \"many\"\n",
            "[history]\nfix_scopes_ignored = [\" \"]\n",
            "[history]\nwindw = 5\n",
        ] {
            assert!(history(bad).is_err(), "{bad:?} must be refused");
        }
    }
}
