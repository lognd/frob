//! The baseline store `<host>-baseline.toml` (docs/design/shared/rules.md section 6.1, config-consolidation.md 4.3).
//!
//! Format version 2: one top-level table per tool (`frob`, `grimble`, `crunk`), one table per rule
//! under it, `[frob.DUP005]`. A finding line is the 64-hex fingerprint, which is the only thing
//! matched, then optional subject text for the reviewer that is never read. The file only shrinks:
//! [`Baseline::adopt`] is the single writer that adds keys (and it creates a whole table),
//! [`Baseline::prune`] removes keys whose finding is gone, and [`growth`] (BASE001) and
//! [`dead_tables`] (BASE002) judge a head file against the base tip and the ticket ledger.
//! Each tool writes only its own tables; every other tool's tables are kept as parsed.

// frob:ticket 01M5XMJH35MV9Z2PFF27FDF275

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::Deserialize;

use crate::exception::{Exception, ExceptionKind};
use crate::finding::{Finding, Fingerprint};
use crate::id::RuleId;
use crate::meta::Severity;

/// File name of the baseline store of a frob-hosted repository.
pub const BASELINE_FILE: &str = "frob-baseline.toml";

/// The tools whose tables a baseline may hold, which are also its only top-level table names.
pub const TOOLS: [&str; 3] = ["frob", "grimble", "crunk"];

/// The longest subject text a finding line carries, in characters.
const SUBJECT_MAX: usize = 120;

// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
/// The baseline file name under `root`: `<host>-baseline.toml`, the host being the first of
/// `frob`, `grimble`, `crunk` whose config file exists (`frob` when none does).
#[must_use]
pub fn baseline_file_name(root: &std::path::Path) -> String {
    let host = TOOLS
        .iter()
        .find(|t| root.join(format!("{t}.toml")).is_file())
        .copied()
        .unwrap_or("frob");
    format!("{host}-baseline.toml")
}

/// File name of the superseded ratchet lock that [`migrate_ratchet_lock`] converts.
pub const RATCHET_LOCK_FILE: &str = "frob-ratchet.lock.json";

/// The only format version this code reads and writes.
pub const BASELINE_VERSION: u32 = 2;

/// Why a baseline file could not be read, written or changed.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum BaselineError {
    /// The text carries merge-conflict markers; never treated as empty.
    #[error(
        "{BASELINE_FILE} has merge-conflict markers at line {line}; resolve them and rerun `frob baseline prune`"
    )]
    Conflict {
        /// One-based line of the first marker.
        line: usize,
    },
    /// The text is not valid baseline TOML.
    #[error("{BASELINE_FILE} is not valid: {0}")]
    Parse(String),
    /// The file exists but could not be read.
    #[error("{BASELINE_FILE} is not readable: {0}")]
    Io(String),
    /// The file declares a version this code does not know.
    #[error("{BASELINE_FILE} version {0} is not supported (expected {BASELINE_VERSION})")]
    Version(u32),
    /// A rule table key is not a rule id.
    #[error("{BASELINE_FILE} table `{0}` is not a rule id")]
    BadRule(String),
    /// A top-level table is not a tool (`frob`, `grimble`, `crunk`).
    #[error("{BASELINE_FILE} table `{0}` is not a tool table (expected frob, grimble or crunk)")]
    BadTool(String),
    /// A rule has tables under two tools.
    #[error("{BASELINE_FILE} rule {0} has a table under more than one tool")]
    DuplicateRule(String),
    /// A tool's table names a rule that tool does not have.
    #[error("{BASELINE_FILE} table `{tool}.{rule}` names a rule `{tool}` does not have")]
    UnknownRule {
        /// The tool whose table it is.
        tool: String,
        /// The rule the table names.
        rule: String,
    },
    /// A table lacks a required `reason` or `ticket`.
    #[error("{BASELINE_FILE} table `{rule}` needs a non-empty `{field}`")]
    Missing {
        /// The table's rule.
        rule: String,
        /// The empty field.
        field: &'static str,
    },
    /// A key is not a 64-digit lowercase hex fingerprint.
    #[error("{BASELINE_FILE} table `{rule}` has a malformed key `{key}`")]
    BadKey {
        /// The table's rule.
        rule: String,
        /// The offending key.
        key: String,
    },
    /// `adopt` found a table already present.
    #[error("rule {0} already has a baseline table; adopt creates a table only once")]
    AlreadyAdopted(String),
    /// `adopt` had no finding to record.
    #[error("rule {0} has no findings to adopt; an empty table is not created")]
    NothingToAdopt(String),
    /// Migration found a baseline already in place.
    #[error("{BASELINE_FILE} already exists; the ratchet lock migrates once")]
    AlreadyMigrated,
    /// The ratchet lock is not the JSON shape migration reads.
    #[error("{RATCHET_LOCK_FILE} is not readable: {0}")]
    BadLock(String),
}

/// One rule's pool of tolerated findings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleTable {
    /// The tool whose table this is (`frob`, `grimble` or `crunk`).
    pub tool: String,
    /// Why the rule was adopted.
    pub reason: String,
    /// The burn-down ticket (BASE002 needs it live).
    pub ticket: String,
    /// Finding fingerprints (lowercase hex), kept sorted and unique.
    pub findings: Vec<String>,
    /// Subject text per key, written for the reviewer; never matched and never required.
    pub subjects: BTreeMap<String, String>,
}

/// The raw shape of one rule table in the file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTable {
    reason: String,
    ticket: String,
    findings: Vec<String>,
}

// frob:doc docs/design/shared/rules.md#6-ratchet-baseline-quarantine
/// The parsed baseline file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Baseline {
    /// Format version, always [`BASELINE_VERSION`].
    pub version: u32,
    /// One table per rule id across every tool (a rule has one tool), sorted by id.
    pub rules: BTreeMap<String, RuleTable>,
}

impl Default for Baseline {
    fn default() -> Self {
        Self {
            version: BASELINE_VERSION,
            rules: BTreeMap::new(),
        }
    }
}

/// One baselined key with the text that says which finding it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaselineRow {
    /// The rule whose table holds the key.
    pub rule: String,
    /// The tool that owns the table.
    pub tool: String,
    /// The burn-down ticket of the table.
    pub ticket: String,
    /// The fingerprint, 64 lowercase hex digits.
    pub key: String,
    /// The subject text recorded at adopt or prune time; empty for a row written before subjects existed.
    pub subject: String,
}

/// What a prune removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PruneReport {
    /// `(rule, key)` pairs removed because the finding no longer occurs.
    pub removed: Vec<(String, String)>,
    /// Rules whose table became empty and was deleted.
    pub tables_deleted: Vec<String>,
}

/// The evidence a prune needs from one full, unscoped run.
#[derive(Debug, Clone, Default)]
pub struct PruneInput {
    /// Fingerprints (hex) of every finding of the run, Unresolved ones included.
    pub live: BTreeSet<String>,
    /// Subject text per live fingerprint, rewritten into the file by the prune.
    pub subjects: BTreeMap<String, String>,
    /// Rule ids that evaluated (not skipped, not a version bump).
    pub evaluated: BTreeSet<String>,
    /// True only for a full, unscoped run; anything else prunes nothing.
    pub full_run: bool,
}

/// One BASE001 violation: a table that gained keys or changed ticket against the base tip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Growth {
    /// The tool whose table grew.
    pub tool: String,
    /// The rule whose table grew.
    pub rule: String,
    /// Keys present at head and absent from the base table.
    pub added: Vec<String>,
    /// `(base, head)` when the ticket changed.
    pub ticket_changed: Option<(String, String)>,
}

/// Whether a burn-down ticket can still carry its debt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketLife {
    /// Open, or closed/dropped with a live successor.
    Live,
    /// Closed or dropped with no successor.
    Dead,
    /// The ledger could not say; BASE002 reports Unresolved, never clean.
    Unknown,
}

fn conflict_line(text: &str) -> Option<usize> {
    text.lines()
        .position(|l| l.starts_with("<<<<<<<") || l.starts_with(">>>>>>>") || l == "=======")
        .map(|i| i + 1)
}

fn is_key(k: &str) -> bool {
    k.len() == 64 && k.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn quote(s: &str) -> String {
    toml::Value::String(s.to_owned()).to_string()
}

/// Split a finding line into its key and its subject text; the key is the first token.
fn split_line(line: &str) -> (&str, &str) {
    let line = line.trim();
    line.split_once(char::is_whitespace)
        .map_or((line, ""), |(k, rest)| (k, rest.trim()))
}

/// A subject text on one line, with control characters blanked and a bounded length.
fn clean_subject(text: &str) -> String {
    let one: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let one = one.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() <= SUBJECT_MAX {
        return one;
    }
    let cut: String = one.chars().take(SUBJECT_MAX - 3).collect();
    format!("{cut}...")
}

/// The subject text recorded for `f`: its message, on one line, bounded.
#[must_use]
pub fn subject_of(f: &Finding) -> String {
    clean_subject(&f.message)
}

/// Read one rule table of `tool` from its raw TOML value.
fn read_table(tool: &str, rule: &str, value: toml::Value) -> Result<RuleTable, BaselineError> {
    if rule.parse::<RuleId>().is_err() {
        return Err(BaselineError::BadRule(rule.to_owned()));
    }
    let raw = RawTable::deserialize(value)
        .map_err(|e| BaselineError::Parse(format!("[{tool}.{rule}]: {}", e.message())))?;
    for (field, value) in [("reason", &raw.reason), ("ticket", &raw.ticket)] {
        if value.trim().is_empty() {
            return Err(BaselineError::Missing {
                rule: rule.to_owned(),
                field,
            });
        }
    }
    let mut findings = Vec::new();
    let mut subjects = BTreeMap::new();
    for line in &raw.findings {
        let (key, subject) = split_line(line);
        if !is_key(key) {
            return Err(BaselineError::BadKey {
                rule: rule.to_owned(),
                key: key.to_owned(),
            });
        }
        if !findings.iter().any(|k| k == key) {
            findings.push(key.to_owned());
            if !subject.is_empty() {
                subjects.insert(key.to_owned(), clean_subject(subject));
            }
        }
    }
    findings.sort();
    Ok(RuleTable {
        tool: tool.to_owned(),
        reason: raw.reason,
        ticket: raw.ticket,
        findings,
        subjects,
    })
}

impl Baseline {
    /// Parse and validate `text`; a conflicted or malformed file is an error, never empty.
    ///
    /// # Errors
    /// Conflict markers, invalid TOML, a version other than [`BASELINE_VERSION`], a top-level
    /// table that is not a tool, a bad rule id, key or empty field, or a rule under two tools.
    // frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
    pub fn parse(text: &str) -> Result<Self, BaselineError> {
        if let Some(line) = conflict_line(text) {
            tracing::error!(line, "baseline has merge-conflict markers");
            return Err(BaselineError::Conflict { line });
        }
        let mut top: toml::Table =
            toml::from_str(text).map_err(|e| BaselineError::Parse(e.message().to_owned()))?;
        let version = match top.remove("version") {
            Some(toml::Value::Integer(v)) => u32::try_from(v).unwrap_or(u32::MAX),
            _ => return Err(BaselineError::Parse("`version` must be an integer".into())),
        };
        if version != BASELINE_VERSION {
            return Err(BaselineError::Version(version));
        }
        let mut rules = BTreeMap::new();
        for (tool, value) in top {
            if !TOOLS.contains(&tool.as_str()) {
                return Err(BaselineError::BadTool(tool));
            }
            let toml::Value::Table(by_rule) = value else {
                return Err(BaselineError::BadTool(tool));
            };
            for (rule, table) in by_rule {
                let read = read_table(&tool, &rule, table)?;
                if rules.insert(rule.clone(), read).is_some() {
                    return Err(BaselineError::DuplicateRule(rule));
                }
            }
        }
        let b = Self { version, rules };
        tracing::debug!(tables = b.rules.len(), "baseline parsed");
        Ok(b)
    }

    /// Fail when a table of `tool` names a rule `known` does not accept.
    ///
    /// Each product calls this with its own rule set, so a table filed under the wrong tool, or for
    /// a rule that no longer exists, stops the run instead of muting nothing.
    ///
    /// # Errors
    /// [`BaselineError::UnknownRule`] for the first such table.
    // frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
    pub fn check_known(
        &self,
        tool: &str,
        known: impl Fn(&str) -> bool,
    ) -> Result<(), BaselineError> {
        match self
            .rules
            .iter()
            .find(|(rule, t)| t.tool == tool && !known(rule))
        {
            Some((rule, _)) => Err(BaselineError::UnknownRule {
                tool: tool.to_owned(),
                rule: rule.clone(),
            }),
            None => Ok(()),
        }
    }

    /// The canonical text: sorted tool tables, one key per line, so diffs and merges are line-local.
    pub fn render(&self) -> String {
        let mut out = format!(
            "# Generated by `baseline adopt` and `baseline prune`. A line may be deleted by hand, never added.\nversion = {}\n",
            self.version
        );
        let mut tables: Vec<(&String, &RuleTable)> = self.rules.iter().collect();
        tables.sort_by(|a, b| (&a.1.tool, a.0).cmp(&(&b.1.tool, b.0)));
        for (rule, t) in tables {
            write!(
                out,
                "\n[{}.{rule}]\nreason = {}\nticket = {}\nfindings = [\n",
                t.tool,
                quote(&t.reason),
                quote(&t.ticket)
            )
            .ok();
            let mut keys: Vec<&String> = t.findings.iter().collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                let line = match t.subjects.get(k.as_str()).filter(|s| !s.is_empty()) {
                    Some(subject) => format!("{k}  {subject}"),
                    None => k.clone(),
                };
                writeln!(out, "  {},", quote(&line)).ok();
            }
            out.push_str("]\n");
        }
        out
    }

    /// Every baselined key as a row, optionally only those of `rule`; a key without subject text has an empty `subject`.
    // frob:ticket 01MB9BMQGT6TEDTRJCRVA073VG
    pub fn rows(&self, rule: Option<&str>) -> Vec<BaselineRow> {
        let mut rows = Vec::new();
        for (id, t) in self
            .rules
            .iter()
            .filter(|(id, _)| rule.is_none_or(|r| r == id.as_str()))
        {
            for key in &t.findings {
                rows.push(BaselineRow {
                    rule: id.clone(),
                    tool: t.tool.clone(),
                    ticket: t.ticket.clone(),
                    key: key.clone(),
                    subject: t.subjects.get(key).cloned().unwrap_or_default(),
                });
            }
        }
        rows
    }

    /// Total number of baselined keys.
    pub fn key_count(&self) -> usize {
        self.rules.values().map(|t| t.findings.len()).sum()
    }

    /// Create the table for `rule` from `findings` (the only writer that adds keys).
    ///
    /// Refuses when the rule already has a table or no Error finding of the rule is given.
    ///
    /// # Errors
    /// `AlreadyAdopted`, `NothingToAdopt`, or `Missing` for a blank reason or ticket.
    pub fn adopt(
        &mut self,
        tool: &str,
        rule: &RuleId,
        reason: &str,
        ticket: &str,
        findings: &[Finding],
    ) -> Result<usize, BaselineError> {
        let id = rule.as_str().to_owned();
        if !TOOLS.contains(&tool) {
            return Err(BaselineError::BadTool(tool.to_owned()));
        }
        if self.rules.contains_key(&id) {
            return Err(BaselineError::AlreadyAdopted(id));
        }
        for (field, value) in [("reason", reason), ("ticket", ticket)] {
            if value.trim().is_empty() {
                return Err(BaselineError::Missing { rule: id, field });
            }
        }
        let mut keys: BTreeMap<String, String> = BTreeMap::new();
        for f in findings
            .iter()
            .filter(|f| f.rule == *rule && f.severity == Severity::Error)
        {
            keys.entry(f.fingerprint.to_hex())
                .or_insert_with(|| subject_of(f));
        }
        if keys.is_empty() {
            return Err(BaselineError::NothingToAdopt(id));
        }
        let n = keys.len();
        tracing::info!(rule = %id, keys = n, ticket, "baseline adopted");
        self.rules.insert(
            id,
            RuleTable {
                tool: tool.to_owned(),
                reason: reason.to_owned(),
                ticket: ticket.to_owned(),
                subjects: keys.clone(),
                findings: keys.into_keys().collect(),
            },
        );
        Ok(n)
    }

    /// True when `f` is an Error whose fingerprint is in its rule's list (Unresolved never is).
    pub fn covers(&self, f: &Finding) -> bool {
        f.severity == Severity::Error
            && self
                .rules
                .get(f.rule.as_str())
                .is_some_and(|t| t.findings.binary_search(&f.fingerprint.to_hex()).is_ok())
    }

    /// True when `rule`'s table lists `key` (a fingerprint in reported hex form).
    pub fn covers_key(&self, rule: &str, key: &str) -> bool {
        self.rules
            .get(rule)
            .is_some_and(|t| t.findings.binary_search(&key.to_owned()).is_ok())
    }

    /// Split `findings` into `(live, baselined)`; baselined ones are muted but never dropped.
    pub fn partition(&self, findings: Vec<Finding>) -> (Vec<Finding>, Vec<Finding>) {
        let (base, live): (Vec<_>, Vec<_>) = findings.into_iter().partition(|f| self.covers(f));
        tracing::debug!(
            live = live.len(),
            baselined = base.len(),
            "baseline applied"
        );
        (live, base)
    }

    #[allow(
        clippy::disallowed_methods,
        reason = "frob-baseline.toml is the product's own store, not walked content"
    )]
    /// Read `<root>/<host>-baseline.toml` (see [`baseline_file_name`]); a missing file is an empty baseline, anything else unreadable is an error.
    ///
    /// # Errors
    /// [`BaselineError::Io`] for an unreadable file, else as [`Baseline::parse`].
    pub fn load(root: &std::path::Path) -> Result<Self, BaselineError> {
        match std::fs::read_to_string(root.join(baseline_file_name(root))) {
            Ok(text) => Self::parse(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                tracing::debug!("no baseline file; nothing is baselined");
                Ok(Self::default())
            }
            Err(e) => Err(BaselineError::Io(e.to_string())),
        }
    }

    /// Split `findings` into `(live, muted)`, each muted finding paired with the `Baseline` exception of its rule table.
    ///
    /// A key is the REPORTED fingerprint (rule, file path, message), which the pipeline assigns after exceptions
    /// resolve; `anchor_of` names the file path so the key is recomputed the same way here.
    pub fn mute(
        &self,
        findings: Vec<Finding>,
        anchor_of: impl Fn(&Finding) -> String,
    ) -> (Vec<Finding>, Vec<(Finding, Exception)>) {
        let mut live = Vec::new();
        let mut muted = Vec::new();
        for f in findings {
            let mut probe = f.clone();
            probe.fingerprint = Fingerprint::compute(&f.rule, &anchor_of(&f), &f.message);
            match self
                .rules
                .get(f.rule.as_str())
                .filter(|_| self.covers(&probe))
            {
                Some(table) => {
                    let exception = Exception {
                        kind: ExceptionKind::Baseline,
                        rule: f.rule.clone(),
                        reason: table.reason.clone(),
                        ticket: Some(table.ticket.clone()),
                        until: None,
                    };
                    muted.push((f, exception));
                }
                None => live.push(f),
            }
        }
        tracing::debug!(
            live = live.len(),
            baselined = muted.len(),
            "baseline applied"
        );
        (live, muted)
    }

    /// Remaining baselined keys per rule, for the per-rule total in the report.
    pub fn remaining(&self) -> BTreeMap<&str, usize> {
        self.rules
            .iter()
            .map(|(r, t)| (r.as_str(), t.findings.len()))
            .collect()
    }

    /// Remove keys whose finding is gone and rewrite the subject text of the rest; never adds.
    ///
    /// Only a full run on an evaluated rule prunes, and only the tables of `tool`: every other
    /// tool's tables are left exactly as they were.
    // frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
    pub fn prune(&mut self, tool: &str, input: &PruneInput) -> PruneReport {
        let mut report = PruneReport::default();
        if !input.full_run {
            tracing::debug!("prune skipped: not a full unscoped run");
            return report;
        }
        for (rule, table) in &mut self.rules {
            if table.tool != tool || !input.evaluated.contains(rule) {
                continue;
            }
            table.findings.retain(|k| {
                let keep = input.live.contains(k);
                if !keep {
                    report.removed.push((rule.clone(), k.clone()));
                }
                keep
            });
            table.subjects.retain(|k, _| table.findings.contains(k));
            for k in &table.findings {
                if let Some(subject) = input.subjects.get(k).filter(|s| !s.is_empty()) {
                    table.subjects.insert(k.clone(), clean_subject(subject));
                }
            }
        }
        self.rules.retain(|rule, t| {
            let keep = t.tool != tool || !t.findings.is_empty();
            if !keep {
                report.tables_deleted.push(rule.clone());
            }
            keep
        });
        tracing::info!(
            removed = report.removed.len(),
            tables = report.tables_deleted.len(),
            "baseline pruned"
        );
        report
    }

    /// Drop from `self` the keys the `base` tip no longer lists (shrinking is monotone), so a
    /// branch that still lists a key the base already pruned loses it silently.
    pub fn intersect_base(&mut self, base: &Self) {
        for (rule, t) in &mut self.rules {
            if let Some(b) = base.rules.get(rule) {
                t.findings.retain(|k| b.findings.contains(k));
                t.subjects.retain(|k, _| t.findings.contains(k));
            }
        }
    }
}

/// BASE001: tables of `head` that gained a key or changed `ticket` against the `base` tip.
///
/// A table absent from `base` is the `adopt` creation event and is not growth.
pub fn growth(base: &Baseline, head: &Baseline) -> Vec<Growth> {
    let mut out = Vec::new();
    for (rule, h) in &head.rules {
        let Some(b) = base.rules.get(rule) else {
            continue;
        };
        let known: BTreeSet<&String> = b.findings.iter().collect();
        let added: Vec<String> = h
            .findings
            .iter()
            .filter(|k| !known.contains(k))
            .cloned()
            .collect();
        let ticket_changed = (b.ticket != h.ticket).then(|| (b.ticket.clone(), h.ticket.clone()));
        if !added.is_empty() || ticket_changed.is_some() {
            out.push(Growth {
                tool: h.tool.clone(),
                rule: rule.clone(),
                added,
                ticket_changed,
            });
        }
    }
    out
}

/// BASE002: `(rule, ticket, life)` for every table whose ticket is not [`TicketLife::Live`].
pub fn dead_tables(
    head: &Baseline,
    life: impl Fn(&str) -> TicketLife,
) -> Vec<(String, String, TicketLife)> {
    head.rules
        .iter()
        .filter_map(|(rule, t)| match life(&t.ticket) {
            TicketLife::Live => None,
            other => Some((rule.clone(), t.ticket.clone(), other)),
        })
        .collect()
}

/// Prune `head_text` for `tool` against the optional base-tip copy and `input`; `None` when nothing changed.
///
/// Keys the base tip no longer lists go first (a merge must not resurrect them), then keys whose
/// finding is gone. Returns the new file text and what the live-run prune removed.
///
/// # Errors
/// [`BaselineError`] when either text is not a readable baseline (conflict markers included).
// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
pub fn pruned_text(
    tool: &str,
    head_text: &str,
    base_text: Option<&str>,
    input: &PruneInput,
) -> Result<Option<(String, PruneReport)>, BaselineError> {
    let mut baseline = Baseline::parse(head_text)?;
    if let Some(base) = base_text {
        baseline.intersect_base(&Baseline::parse(base)?);
    }
    let report = baseline.prune(tool, input);
    let text = baseline.render();
    if text == Baseline::parse(head_text)?.render() {
        return Ok(None);
    }
    Ok(Some((text, report)))
}

/// Convert the old ratchet lock once, keeping its keys.
///
/// Reads `{"<RULE>": ["<key>", ..]}` at the top level or under `"pools"`/`"rules"`. Refuses when
/// a baseline `existing` is already in place; the caller deletes the lock after writing.
///
/// # Errors
/// `AlreadyMigrated` when a baseline exists, `BadLock` when the lock is not recognisable.
pub fn migrate_ratchet_lock(
    lock_json: &str,
    existing: Option<&Baseline>,
    reason: &str,
    ticket: &str,
) -> Result<Baseline, BaselineError> {
    if existing.is_some() {
        return Err(BaselineError::AlreadyMigrated);
    }
    let v: serde_json::Value =
        serde_json::from_str(lock_json).map_err(|e| BaselineError::BadLock(e.to_string()))?;
    let root = ["pools", "rules"]
        .iter()
        .find_map(|k| v.get(*k))
        .unwrap_or(&v);
    let obj = root
        .as_object()
        .ok_or_else(|| BaselineError::BadLock("expected a JSON object".into()))?;
    let mut b = Baseline::default();
    for (rule, keys) in obj {
        let Some(arr) = keys.as_array() else {
            continue;
        };
        let mut set = BTreeSet::new();
        for k in arr {
            let s = k
                .as_str()
                .ok_or_else(|| BaselineError::BadLock(format!("non-string key in {rule}")))?;
            set.insert(s.to_owned());
        }
        if set.is_empty() {
            continue;
        }
        b.rules.insert(
            rule.clone(),
            RuleTable {
                tool: "frob".to_owned(),
                reason: reason.to_owned(),
                ticket: ticket.to_owned(),
                findings: set.into_iter().collect(),
                subjects: BTreeMap::new(),
            },
        );
    }
    // Round-trip through the validator so a malformed lock fails here, not at the next check.
    let b = Baseline::parse(&b.render())?;
    tracing::info!(
        tables = b.rules.len(),
        keys = b.key_count(),
        "ratchet lock migrated"
    );
    Ok(b)
}

/// What BASE001 and BASE002 read from the product host: both baselines and ticket liveness.
pub trait BaselineHost {
    /// The baseline in the working tree, `None` when the file is absent.
    fn baseline_head(&self) -> Option<&Baseline>;
    /// The baseline at the base tip, `None` when the base has no file.
    fn baseline_base(&self) -> Option<&Baseline>;
    /// Whether `ticket` names a live (open) ticket.
    fn ticket_life(&self, ticket: &str) -> TicketLife;
    /// Whether `ticket` is closed or dropped, successor or not; `None` when the ledger cannot say.
    // frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
    fn ticket_closed(&self, ticket: &str) -> Option<bool>;
}
