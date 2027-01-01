//! One-off converter from the v1 ledger (`tickets/T-NNNN/ticket.md`, YAML) to
//! v2 ULID tickets (`tickets/<ulid>/ticket.md` plus `events/*.toml`), T-0025.
//!
//! Every v2 file is produced by `frob-ledger` itself: events are rendered with
//! [`Event::to_toml`], the ticket document is the [`fold`] of those events
//! rendered with [`doc::render`], so the integrity invariant holds by
//! construction and is then re-checked from the rendered text ([`verify`]).
//!
//! # Identity and time
//!
//! v1 keeps only a creation *date*. A ticket ULID is minted with the
//! timestamp of that date at 00:00:00 UTC plus the v1 ticket number as
//! milliseconds, so creation order survives and no two ids share a prefix.
//! Events of a ticket take the same time base: event `i` is at
//! `date + i` seconds with the ticket number again as milliseconds, so the
//! ULID time and `at` agree (the doctor skew check) and the `create` event
//! sorts first. These instants are synthetic: real times live in git history.

// frob:ticket 01M3WYJ80SRC0JBM9T7DFTJSB7
// frob:ticket 01M43A53W5X4PBCXWCTTM4E1PN
// frob:ticket 01M43BEAR3MSMEANKENBQ1KDT7
// frob:ticket 01M4FCZT2N5WN3VPVJ8KB92Z06
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::events::KIND_EVIDENCE;
use crate::record::{EvidenceRecord, Provider, Status};
use frob_ledger::event::{
    CommentData, CreateData, EVENT_REV, Event, EventBody, TransitionData, kind_name,
};
use frob_ledger::fold::fold;
use frob_ledger::id::compute_handles;
use frob_ledger::model::{
    Category, CommentSubtype, Link, LinkKind, Outcome, Points, Priority, Stamp, TicketType,
};
use frob_ledger::tick::{tick001, tick003};
use frob_ledger::{EventId, TicketId, doc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

mod sanitize;
mod select;

pub use sanitize::{Sanitizer, Touched};
pub use select::{
    Cluster, Decision, Disposition, OpenRow, Override, Selection, SkipRow, render_selection,
};

/// Actor recorded on every imported event that has no better attribution.
pub const IMPORT_ACTOR: &str = "import";

/// v1 keys that are carried into the v2 ticket (or into its events).
const CARRIED: &[&str] = &[
    "id",
    "title",
    "state",
    "kind",
    "origin",
    "created",
    "priority",
    "parent",
    "tier",
    "milestone",
    "sprint",
    "flavour",
    "points",
    "scope",
    "labels",
    "blocked_by",
    "component",
    "acceptance",
    "evidence",
];

/// Every v1 field that cannot be carried, with the reason; also written to `docs/migration/v1-import.md`.
pub const DROPPED_FIELDS: &[(&str, &str)] = &[
    (
        "worktree",
        "per-checkout lease state; v2 leases are local runtime state and worktrees derive from the handle",
    ),
    (
        "branch",
        "per-checkout lease state; v2 derives the branch name from the handle",
    ),
    ("due", "v2 has no due-date field"),
    ("rank", "v2 orders by priority and points; no manual rank"),
    (
        "runs_last",
        "v1 scheduling hint; v2 leases replace the run-last queue",
    ),
    (
        "runs_last_parallel_safe",
        "v1 scheduling hint with no v2 equivalent",
    ),
    (
        "runs_last_parallel_safe_reason",
        "reason for a dropped v1 scheduling hint",
    ),
    (
        "unsized_ack",
        "v1 sizing-gate waiver; v2 has no sizing gate",
    ),
    (
        "unsized_ack_reason",
        "reason for a dropped v1 sizing-gate waiver",
    ),
    (
        "tokens_in",
        "v1 cost telemetry; v2 cost events arrive in milestone 2",
    ),
    ("tokens_out", "v1 cost telemetry; see tokens_in"),
    ("tokens_cache_read", "v1 cost telemetry; see tokens_in"),
    ("usage", "v1 cost telemetry; see tokens_in"),
    (
        "scope_breadth_ack",
        "v1 scope-breadth gate waiver; v2 has no such gate",
    ),
    (
        "scope_breadth_ack_reason",
        "reason for a dropped v1 scope-breadth waiver",
    ),
    (
        "no_scope_declared",
        "v1 scope gate waiver; v2 treats an empty scope as unscoped",
    ),
    (
        "no_scope_declared_reason",
        "reason for a dropped v1 scope waiver",
    ),
    (
        "scope_changes",
        "v1 scope audit trail; v2 records changes as field events going forward, the old trail stays in git history",
    ),
    (
        "body_changes",
        "v1 body audit trail; the old trail stays in git history",
    ),
    (
        "triage_changes",
        "v1 triage audit trail; the old trail stays in git history",
    ),
    (
        "designated_repro_test",
        "v1 bug repro binding; v2 binds tests with `frob:tests`",
    ),
    (
        "threat",
        "v1 security threat text; v2 keeps threats in the body",
    ),
    ("anchor", "v1 anchor gate; no v2 equivalent"),
    ("anchor_reason", "reason for a dropped v1 anchor"),
    (
        "land_commit",
        "v1 land record; v2 derives the landing commit from git history",
    ),
    (
        "findings",
        "v1 post-land sweep findings of dropped draft tickets; v1 gate output, not ticket data",
    ),
];

/// Behaviour that is dropped without being a frontmatter key.
pub const DROPPED_BEHAVIOUR: &[(&str, &str)] = &[
    (
        "per-criterion acceptance evidence",
        "criteria are imported with bound=false; the v1 evidence lines become `evidence` events whose `accepts` lists the criteria they were offered for",
    ),
    (
        "evidence transcripts",
        "v1 stored only `cmd`, exit code and a 12-hex sha256 prefix; the digest field holds that prefix (not a blake3 hash) and no blob exists",
    ),
    (
        "state history",
        "v1 keeps only the current state, so each ticket gets one `transition` to its final state; in-progress becomes todo (leases do not carry over)",
    ),
    (
        "real timestamps",
        "v1 `created` has day granularity; all imported event times are synthetic offsets from it (see the module docs)",
    ),
];

/// Failure of an import run.
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    /// A file could not be read, written or listed.
    #[error("{path}: {message}")]
    Io {
        /// The path involved.
        path: String,
        /// The OS error text.
        message: String,
    },
    /// A v1 ticket could not be mapped.
    #[error("{ticket}: {message}")]
    Ticket {
        /// The v1 id or file label.
        ticket: String,
        /// What is wrong.
        message: String,
    },
    /// The target directory already holds files.
    #[error("{0} exists and is not empty; refusing to overwrite")]
    TargetNotEmpty(String),
    /// The ledger integrity check over the converted tree failed.
    #[error("integrity check failed:\n{0}")]
    Integrity(String),
    /// A generated ticket id or alias is already in the ledger being merged into; nothing was written.
    #[error("merge refused, nothing written:\n{0}")]
    Collision(String),
}

/// The UTF-8 text of the regular file `path`, size-capped: imported ledgers are data their author shapes.
fn read_text(path: &Path) -> Result<String, ImportError> {
    gob_fs::read_regular_capped(path, gob_fs::MAX_CONFIG_BYTES)
        .map_err(|e| io_err(path, &e))?
        .ok_or_else(|| io_err(path, &std::io::Error::from(std::io::ErrorKind::NotFound)))
}

fn io_err(path: &Path, e: &std::io::Error) -> ImportError {
    ImportError::Io {
        path: gob_path::Shown::with_home(path, None).to_string(),
        message: e.to_string(),
    }
}

fn ticket_err(ticket: &str, message: impl Into<String>) -> ImportError {
    ImportError::Ticket {
        ticket: ticket.to_owned(),
        message: message.into(),
    }
}

/// Options of one import run.
#[derive(Debug, Clone)]
pub struct ImportOptions {
    /// The v1 ledger directory (`tickets`).
    pub from: PathBuf,
    /// Where to write the v2 tree.
    pub to: PathBuf,
    /// Convert and verify in memory, write nothing.
    pub dry_run: bool,
    /// The selection file (`docs/migration/v1-selection.toml`); `None` imports every v1 ticket as before.
    pub selection: Option<PathBuf>,
    /// The git common dir whose local privacy file supplies private-term rules; `None` loads none.
    pub privacy_dir: Option<PathBuf>,
    /// `to` may be an existing v2 ledger: write only new ticket directories, refusing on any id or alias collision.
    pub merge: bool,
    /// The category recorded in the create event of imported open tickets (`todo` or `triage`).
    pub open_category: Category,
    /// Namespace put before every source id to form its alias (`crunk:` gives `crunk:T-0042`); `None` keeps the bare id.
    pub alias_prefix: Option<String>,
    /// Labels added to every imported ticket (for example `component:crunk`).
    pub extra_labels: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct V1Acceptance {
    text: String,
    #[serde(default)]
    evidence: Vec<String>,
}

/// The v1 frontmatter keys the importer carries; everything else is counted as dropped.
#[derive(Debug, Deserialize)]
struct V1Front {
    id: String,
    title: String,
    state: String,
    kind: String,
    #[serde(default)]
    origin: Option<String>,
    created: String,
    #[serde(default)]
    priority: Option<String>,
    #[serde(default)]
    parent: Option<String>,
    #[serde(default)]
    tier: Option<String>,
    #[serde(default)]
    milestone: Option<String>,
    #[serde(default)]
    sprint: Option<serde_json::Value>,
    #[serde(default)]
    flavour: Option<String>,
    #[serde(default)]
    points: Option<u8>,
    #[serde(default)]
    scope: Vec<String>,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    blocked_by: Vec<String>,
    #[serde(default)]
    component: Option<String>,
    #[serde(default)]
    acceptance: Vec<V1Acceptance>,
    #[serde(default)]
    evidence: Vec<String>,
}

/// One parsed v1 ticket.
#[derive(Debug)]
struct V1Ticket {
    front: V1Front,
    body: String,
    done_report: Option<String>,
    /// Frontmatter keys present with a non-empty value.
    present: BTreeSet<String>,
}

/// A converted ticket as text: what is written to disk and what [`verify`] reads.
#[derive(Debug, Clone)]
pub struct Rendered {
    /// The v1 id (or the directory name when read back from disk).
    pub v1_id: String,
    /// The v2 id.
    pub id: TicketId,
    /// Text of `ticket.md`.
    pub ticket_md: String,
    /// Event files, `(id, toml text)`.
    pub events: Vec<(EventId, String)>,
}

/// One row of the summary table.
#[derive(Debug, Clone, Serialize)]
pub struct Row {
    /// The v1 id.
    pub v1: String,
    /// The v2 ULID.
    pub ulid: String,
    /// The v2 handle (`~suffix`).
    pub handle: String,
    /// The v2 type.
    pub ty: String,
    /// The v2 category (with outcome when done).
    pub category: String,
}

/// The outcome of an import run.
#[derive(Debug, Default)]
pub struct ImportReport {
    /// One row per ticket, in v1 id order.
    pub rows: Vec<Row>,
    /// Count of tickets per v2 type.
    pub by_type: BTreeMap<String, usize>,
    /// Count of tickets per v2 category.
    pub by_category: BTreeMap<String, usize>,
    /// Count of tickets that carried a non-empty value for each dropped v1 key.
    pub dropped: BTreeMap<String, usize>,
    /// Non-fatal oddities (unknown keys, skipped links).
    pub warnings: Vec<String>,
    /// Events written (or that would be written).
    pub events: usize,
    /// Count of v1 tickets per disposition (see [`Disposition::name`]).
    pub dispositions: BTreeMap<String, usize>,
    /// Open v1 tickets that import as open work, in v1 id order.
    pub open: Vec<OpenRow>,
    /// Open v1 tickets that do not import as open work, in v1 id order.
    pub skipped: Vec<SkipRow>,
    /// Open tickets the selection imports closed as wont-fix history, with their reason, in id order.
    pub wont_fix: Vec<SkipRow>,
    /// Tickets whose text was rewritten by redaction: `(v1 id, what)`; never the matched text.
    pub redactions: Vec<(String, String)>,
    /// Tickets whose text still holds an absolute home path after redaction (blocks a real import).
    pub blocked: Vec<String>,
    /// Whether any local private-term rule was loaded (a dry run finds only terms it knows).
    pub private_rules_loaded: bool,
}

// frob:ticket 01M92Y1FPRBCNRFV7P58GZF2WX
// frob:ticket 01M9528SF9RDQRWXXAZ9CQMD1M
/// Mint a ULID for `unix_secs` plus `millis` milliseconds with a random tail.
///
/// A time that does not fit the 48 bits of a ULID is refused, never wrapped or truncated.
fn mint(unix_secs: i64, millis: u64) -> Result<Ulid, ImportError> {
    let secs = u64::try_from(unix_secs)
        .map_err(|_| ticket_err("clock", format!("{unix_secs} is before the epoch")))?;
    let ms = secs
        .checked_mul(1000)
        .and_then(|s| s.checked_add(millis))
        .filter(|ms| *ms < 1 << Ulid::TIME_BITS)
        .ok_or_else(|| ticket_err("clock", "the ticket number does not fit a ULID time"))?;
    Ok(Ulid::from_parts(ms, Ulid::generate().random()))
}

/// Unix seconds of `YYYY-MM-DD` at 00:00:00 UTC.
fn day_start(v1: &str, day: &str) -> Result<i64, ImportError> {
    let date: jiff::civil::Date = day
        .parse()
        .map_err(|e| ticket_err(v1, format!("created `{day}` is not a date: {e}")))?;
    let zoned = date
        .at(0, 0, 0, 0)
        .to_zoned(jiff::tz::TimeZone::UTC)
        .map_err(|e| ticket_err(v1, format!("created `{day}` is out of range: {e}")))?;
    Ok(zoned.timestamp().as_second())
}

/// The number in `T-0003`.
fn ticket_number(v1: &str) -> Result<u64, ImportError> {
    v1.strip_prefix("T-")
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| ticket_err(v1, "id is not T-<number>"))
}

/// Issues the event ids and instants of one ticket.
struct Clock {
    day: i64,
    number: u64,
    next: i64,
    v1: String,
}

impl Clock {
    fn new(v1: &str, day: i64, number: u64) -> Self {
        Self {
            day,
            number,
            next: 0,
            v1: v1.to_owned(),
        }
    }

    fn tick(&mut self) -> Result<(EventId, Stamp), ImportError> {
        let secs = self.day + self.next;
        self.next += 1;
        let id = EventId::from_ulid(
            mint(secs, self.number).map_err(|e| ticket_err(&self.v1, e.to_string()))?,
        );
        Ok((id, Stamp::from_unix(secs)))
    }
}

fn split_front<'a>(label: &str, text: &'a str) -> Result<(&'a str, &'a str), ImportError> {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
        .ok_or_else(|| ticket_err(label, "missing opening `---` fence"))?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return Ok((&rest[..offset], &rest[offset + line.len()..]));
        }
        offset += line.len();
    }
    Err(ticket_err(label, "missing closing `---` fence"))
}

/// The `sprint:<value>` label of a v1 `sprint` field (a string or a number), or `None` when it is empty.
fn sprint_label(v: Option<&serde_json::Value>) -> Option<String> {
    use serde_json::Value;
    let text = match v? {
        Value::String(s) => s.trim().to_owned(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    (!text.is_empty()).then(|| format!("sprint:{text}"))
}

fn is_empty_value(v: &serde_json::Value) -> bool {
    use serde_json::Value;
    match v {
        Value::Null | Value::Bool(false) => true,
        Value::Array(s) => s.is_empty(),
        Value::Object(m) => m.is_empty(),
        _ => false,
    }
}

fn parse_v1(label: &str, text: &str, done_report: Option<String>) -> Result<V1Ticket, ImportError> {
    let (front_text, body) = split_front(label, text)?;
    let value: serde_json::Value =
        serde_saphyr::from_str(front_text).map_err(|e| ticket_err(label, e.to_string()))?;
    let present = value
        .as_object()
        .map(|m| {
            m.iter()
                .filter(|(_, v)| !is_empty_value(v))
                .map(|(k, _)| k.clone())
                .collect()
        })
        .unwrap_or_default();
    let front: V1Front =
        serde_json::from_value(value).map_err(|e| ticket_err(label, e.to_string()))?;
    Ok(V1Ticket {
        front,
        body: body.trim_matches('\n').to_owned(),
        done_report,
        present,
    })
}

// frob:ticket 01M92Y1F7C9NCQX3J96Y707GWD
/// Read every `T-<number>/ticket.md` under `from` (drafts and other names are skipped).
fn read_v1(from: &Path) -> Result<Vec<V1Ticket>, ImportError> {
    let mut dirs: Vec<(u64, PathBuf)> = Vec::new();
    for entry in std::fs::read_dir(from).map_err(|e| io_err(from, &e))? {
        let entry = entry.map_err(|e| io_err(from, &e))?;
        let name =
            gob_path::Shown::with_home(std::path::Path::new(&entry.file_name()), None).to_string();
        match ticket_number(&name) {
            Ok(n) if entry.path().join("ticket.md").is_file() => dirs.push((n, entry.path())),
            _ => tracing::info!(%name, "skipped: not a v1 ticket directory"),
        }
    }
    dirs.sort();
    let mut out = Vec::new();
    for (_, dir) in dirs {
        let md = dir.join("ticket.md");
        let text = read_text(&md)?;
        let report_path = dir.join("done-report.md");
        let report = gob_fs::read_regular_capped(&report_path, gob_fs::MAX_CONFIG_BYTES)
            .map_err(|e| io_err(&report_path, &e))?;
        out.push(parse_v1(
            &gob_path::Shown::with_home(&md, None).to_string(),
            &text,
            report,
        )?);
    }
    tracing::info!(count = out.len(), "v1 tickets read");
    Ok(out)
}

fn map_type(v1: &V1Front) -> Result<(TicketType, Option<String>), ImportError> {
    let flavour = v1.flavour.clone();
    match v1.tier.as_deref() {
        Some("epic") => return Ok((TicketType::Epic, flavour)),
        Some("story") => return Ok((TicketType::Story, flavour)),
        _ => {}
    }
    let (ty, forced) = match v1.kind.as_str() {
        "feature" => (TicketType::Task, None),
        "ux" => (TicketType::Task, Some("ux".to_owned())),
        "bug" => (TicketType::Bug, None),
        "security" => (TicketType::Security, None),
        "docs" => (TicketType::Docs, None),
        "invariant" => (TicketType::Invariant, None),
        "incident" => (TicketType::Incident, None),
        other => return Err(ticket_err(&v1.id, format!("unknown kind `{other}`"))),
    };
    Ok((ty, forced.or(flavour)))
}

fn map_state(
    v1: &V1Front,
    decision: &Decision,
) -> Result<(Category, Option<Outcome>), ImportError> {
    if decision.disposition == Disposition::WontFixHistory {
        return Ok((Category::Done, Some(Outcome::WontFix)));
    }
    match v1.state.as_str() {
        "queued" | "planned" | "in-progress" => Ok((Category::Todo, None)),
        "done" | "archived" => Ok((Category::Done, Some(Outcome::Done))),
        "dropped" => Ok((Category::Done, Some(Outcome::WontFix))),
        other => Err(ticket_err(&v1.id, format!("unknown state `{other}`"))),
    }
}

/// Text under `## Drop reason` in a v1 body, up to the next heading.
fn drop_reason(body: &str) -> Option<String> {
    let mut lines = body.lines().skip_while(|l| l.trim() != "## Drop reason");
    lines.next()?;
    let text: Vec<&str> = lines.take_while(|l| !l.starts_with("## ")).collect();
    let text = text.join("\n").trim().to_owned();
    (!text.is_empty()).then_some(text)
}

/// A parsed v1 evidence line: `cmd:<command> exit=<n> sha256=<hex>`.
fn parse_evidence(line: &str) -> Option<(String, i32, String)> {
    let rest = line.strip_prefix("cmd:")?;
    let (rest, digest) = rest.rsplit_once(" sha256=")?;
    let (command, exit) = rest.rsplit_once(" exit=")?;
    Some((command.to_owned(), exit.parse().ok()?, digest.to_owned()))
}

fn evidence_text(
    id: EventId,
    at: Stamp,
    record: &EvidenceRecord,
) -> Result<(EventId, String), ImportError> {
    #[derive(Serialize)]
    struct Envelope<'a> {
        kind: &'a str,
        at: Stamp,
        actor: &'a str,
        rev: u32,
    }
    let envelope = Envelope {
        kind: KIND_EVIDENCE,
        at,
        actor: IMPORT_ACTOR,
        rev: EVENT_REV,
    };
    let mut text = toml::to_string(&envelope).map_err(|e| ticket_err("evidence", e.to_string()))?;
    text.push_str(&toml::to_string(record).map_err(|e| ticket_err("evidence", e.to_string()))?);
    Ok((id, text))
}

/// Evidence events of one ticket, deduplicated by command, with the criteria each was offered for.
fn evidence_events(
    v1: &V1Ticket,
    clock: &mut Clock,
    report: &mut ImportReport,
) -> Result<Vec<(EventId, String)>, ImportError> {
    let mut accepts: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for line in &v1.front.evidence {
        accepts.entry(line).or_default();
    }
    for (i, a) in v1.front.acceptance.iter().enumerate() {
        for line in &a.evidence {
            accepts.entry(line).or_default().push(i + 1);
        }
    }
    let mut out = Vec::new();
    for (line, accepted) in accepts {
        let Some((command, exit, digest)) = parse_evidence(line) else {
            report.warnings.push(format!(
                "{}: evidence `{line}` is not a cmd record; skipped",
                v1.front.id
            ));
            continue;
        };
        let (id, at) = clock.tick()?;
        let record = EvidenceRecord {
            provider: Provider::Command,
            reference: command,
            digest,
            uri: None,
            status: if exit == 0 {
                Status::Measured
            } else {
                Status::Unmeasured
            },
            captured_at: at,
            accepts: accepted,
            passed: Some(exit == 0),
            exit_code: Some(exit),
            tests: Vec::new(),
            test_count: None,
            tests_digest: None,
            failed_tests: Vec::new(),
            non_passing: crate::NonPassingCounts::default(),
            inline: None,
            size: 0,
            attestation: None,
            head: None,
            dirty: false,
            coverage: None,
            design: Vec::new(),
            commit: None,
            summary: None,
            regression: None,
            deferred: false,
        };
        out.push(evidence_text(id, at, &record)?);
    }
    Ok(out)
}

fn event_text(
    clock: &mut Clock,
    actor: &str,
    body: EventBody,
) -> Result<(EventId, String), ImportError> {
    let (id, at) = clock.tick()?;
    let ev = Event {
        id,
        at,
        actor: actor.to_owned(),
        rev: EVENT_REV,
        kind: kind_name(&body).to_owned(),
        body,
    };
    let text = ev
        .to_toml()
        .map_err(|e| ticket_err(&clock.v1, e.to_string()))?;
    Ok((id, text))
}

fn links_of(
    v1: &V1Front,
    ids: &BTreeMap<String, TicketId>,
    report: &mut ImportReport,
) -> (Option<TicketId>, Vec<Link>) {
    let mut resolve = |what: &str, target: &str| {
        let found = ids.get(target).copied();
        if found.is_none() {
            report.warnings.push(format!(
                "{}: {what} {target} is not in the v1 ledger; dropped",
                v1.id
            ));
        }
        found
    };
    let parent = v1.parent.as_deref().and_then(|p| resolve("parent", p));
    let links = v1
        .blocked_by
        .iter()
        .filter_map(|b| resolve("blocked_by", b))
        .map(|target| Link {
            kind: LinkKind::BlockedBy,
            target,
        })
        .collect();
    (parent, links)
}

fn create_data(
    v1: &V1Ticket,
    decision: &Decision,
    category: Category,
    ids: &BTreeMap<String, TicketId>,
    opts: &ImportOptions,
    report: &mut ImportReport,
) -> Result<CreateData, ImportError> {
    let f = &v1.front;
    let (ty, flavour) = map_type(f)?;
    let priority = f
        .priority
        .as_deref()
        .map_or(Ok(Priority::Medium), str::parse::<Priority>)
        .map_err(|e| ticket_err(&f.id, e.to_string()))?;
    let points = f
        .points
        .map(Points::new)
        .transpose()
        .map_err(|e| ticket_err(&f.id, e.to_string()))?;
    let (parent, links) = links_of(f, ids, report);
    let mut labels = f.labels.clone();
    labels.extend(f.milestone.iter().map(|m| format!("milestone:{m}")));
    labels.extend(sprint_label(f.sprint.as_ref()));
    labels.extend(f.component.iter().map(|c| format!("component:{c}")));
    labels.extend(decision.cluster.iter().map(|c| format!("v1-cluster:{c}")));
    labels.extend(decision.area.iter().map(|a| format!("area:{a}")));
    labels.extend(opts.extra_labels.iter().cloned());
    let mut seen = BTreeSet::new();
    labels.retain(|l| seen.insert(l.clone()));
    Ok(CreateData {
        title: f.title.clone(),
        ty,
        category,
        priority,
        class: frob_ledger::model::Class::Standard,
        due: None,
        flavour,
        points,
        parent,
        assignee: None,
        persona: None,
        capability: None,
        outcome_text: None,
        idempotency_key: None,
        aliases: vec![format!(
            "{}{}",
            opts.alias_prefix.as_deref().unwrap_or_default(),
            f.id
        )],
        labels,
        scope: f.scope.clone(),
        acceptance: f.acceptance.iter().map(|a| a.text.clone()).collect(),
        body: v1.body.clone(),
        links,
        implements: Vec::new(),
    })
}

/// Convert one v1 ticket into rendered v2 text.
fn convert(
    v1: &V1Ticket,
    decision: &Decision,
    id: TicketId,
    ids: &BTreeMap<String, TicketId>,
    opts: &ImportOptions,
    report: &mut ImportReport,
) -> Result<Rendered, ImportError> {
    let f = &v1.front;
    let mut clock = Clock::new(&f.id, day_start(&f.id, &f.created)?, ticket_number(&f.id)?);
    let actor = f.origin.as_deref().unwrap_or(IMPORT_ACTOR);
    let (category, outcome) = map_state(f, decision)?;
    // Closed tickets are created in todo and transitioned; open ones are created where the run says.
    let create_category = if category == Category::Done {
        Category::Todo
    } else {
        opts.open_category
    };
    let mut events = vec![event_text(
        &mut clock,
        actor,
        EventBody::Create(Box::new(create_data(
            v1,
            decision,
            create_category,
            ids,
            opts,
            report,
        )?)),
    )?];
    events.extend(evidence_events(v1, &mut clock, report)?);
    let dropped_reason = (f.state == "dropped")
        .then(|| drop_reason(&v1.body))
        .flatten();
    if let Some(reason) = &dropped_reason {
        let body = CommentData {
            subtype: CommentSubtype::Note,
            body: format!("v1 drop reason: {reason}"),
        };
        events.push(event_text(
            &mut clock,
            IMPORT_ACTOR,
            EventBody::Comment(body),
        )?);
    }
    if let Some(text) = &v1.done_report {
        let body = CommentData {
            subtype: CommentSubtype::Decision,
            body: format!("# v1 done-report\n\n{}", text.trim()),
        };
        events.push(event_text(
            &mut clock,
            IMPORT_ACTOR,
            EventBody::Comment(body),
        )?);
    }
    if category == Category::Done {
        let data = TransitionData {
            from: Category::Todo,
            to: category,
            outcome,
            reason: Some(match (&decision.disposition, &decision.reason) {
                (Disposition::WontFixHistory, Some(why)) => format!(
                    "imported from v1 state `{}` as history only, not open work: {why}",
                    f.state
                ),
                _ => format!("imported from v1 state `{}`", f.state),
            }),
        };
        events.push(event_text(
            &mut clock,
            IMPORT_ACTOR,
            EventBody::Transition(data),
        )?);
    }
    let parsed = parse_events(&events)?;
    let folded = fold(id, &parsed).map_err(|e| ticket_err(&f.id, e.to_string()))?;
    let ticket_md = doc::render(&folded.ticket).map_err(|e| ticket_err(&f.id, e.to_string()))?;
    Ok(Rendered {
        v1_id: f.id.clone(),
        id,
        ticket_md,
        events,
    })
}

fn parse_events(texts: &[(EventId, String)]) -> Result<Vec<Event>, ImportError> {
    texts
        .iter()
        .map(|(id, text)| Event::parse(*id, text).map_err(|e| ticket_err("events", e.to_string())))
        .collect()
}

/// Check ledger integrity over rendered tickets: fold equals frontmatter, links resolve, ids and aliases are unique.
///
/// Returns one message per problem; empty means clean.
pub fn verify(tickets: &[Rendered]) -> Vec<String> {
    let known: BTreeSet<TicketId> = tickets.iter().map(|t| t.id).collect();
    let mut problems = Vec::new();
    let mut aliases: BTreeMap<String, TicketId> = BTreeMap::new();
    for t in tickets {
        let label = format!("{} ({})", t.v1_id, t.id);
        let stored = match doc::parse(&label, &t.ticket_md) {
            Ok(s) => s,
            Err(e) => {
                problems.push(format!("{label}: {e}"));
                continue;
            }
        };
        if stored.front.id != t.id {
            problems.push(format!(
                "{label}: ticket.md id {} differs from its directory",
                stored.front.id
            ));
        }
        for alias in &stored.front.aliases {
            if let Some(prev) = aliases.insert(alias.clone(), t.id) {
                problems.push(format!("{label}: alias {alias} also on {prev}"));
            }
        }
        problems.extend(
            tick003(&stored.front, &|id| known.contains(&id))
                .into_iter()
                .map(|f| f.message),
        );
        match parse_events(&t.events)
            .and_then(|ev| fold(t.id, &ev).map_err(|e| ticket_err(&label, e.to_string())))
        {
            Ok(folded) => {
                if !folded.conflicts.is_empty() {
                    problems.push(format!(
                        "{label}: {} fold conflicts",
                        folded.conflicts.len()
                    ));
                }
                problems.extend(
                    tick001(t.id, &folded.ticket, &stored)
                        .into_iter()
                        .map(|f| f.message),
                );
            }
            Err(e) => problems.push(format!("{label}: {e}")),
        }
    }
    tracing::info!(
        tickets = tickets.len(),
        problems = problems.len(),
        "import verified"
    );
    problems
}

/// Read a written v2 tree back as [`Rendered`] tickets (directory name as the id).
///
/// # Errors
///
/// [`ImportError::Io`] for unreadable files, [`ImportError::Ticket`] for names that are not ULIDs.
pub fn load_tree(dir: &Path) -> Result<Vec<Rendered>, ImportError> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| io_err(dir, &e))? {
        let path = entry.map_err(|e| io_err(dir, &e))?.path();
        out.push(load_ticket(&path)?);
    }
    out.sort_by_key(|t| t.id);
    Ok(out)
}

/// Read one written ticket directory (its name is the id) back as a [`Rendered`].
fn load_ticket(path: &Path) -> Result<Rendered, ImportError> {
    let name = path
        .file_name()
        .map(|n| gob_path::Shown::with_home(std::path::Path::new(&n), None).to_string())
        .unwrap_or_default();
    let id: TicketId = name
        .parse()
        .map_err(|_| ticket_err(&name, "directory is not a ULID"))?;
    let md = path.join("ticket.md");
    let ticket_md = read_text(&md)?;
    let mut events = Vec::new();
    let events_dir = path.join("events");
    for ev in std::fs::read_dir(&events_dir).map_err(|e| io_err(&events_dir, &e))? {
        let ev_path = ev.map_err(|e| io_err(&events_dir, &e))?.path();
        let stem = ev_path
            .file_stem()
            .map(|s| gob_path::Shown::with_home(std::path::Path::new(&s), None).to_string())
            .unwrap_or_default();
        let ev_id: EventId = stem
            .parse()
            .map_err(|_| ticket_err(&name, format!("event file {stem} is not a ULID")))?;
        events.push((ev_id, read_text(&ev_path)?));
    }
    events.sort_by_key(|(id, _)| *id);
    Ok(Rendered {
        v1_id: name,
        id,
        ticket_md,
        events,
    })
}

/// Ids and aliases already in the ledger at `to` (ticket directories only; other entries are ignored).
///
/// A missing `to` is an empty ledger.
fn existing_keys(
    to: &Path,
) -> Result<(BTreeSet<TicketId>, BTreeMap<String, TicketId>), ImportError> {
    let mut ids = BTreeSet::new();
    let mut aliases = BTreeMap::new();
    let entries = match std::fs::read_dir(to) {
        Ok(it) => it,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((ids, aliases)),
        Err(e) => return Err(io_err(to, &e)),
    };
    for entry in entries {
        let path = entry.map_err(|e| io_err(to, &e))?.path();
        let name = path
            .file_name()
            .map(|n| gob_path::Shown::with_home(std::path::Path::new(&n), None).to_string())
            .unwrap_or_default();
        let Ok(id) = name.parse::<TicketId>() else {
            tracing::debug!(entry = %name, "merge: not a ticket directory, ignored");
            continue;
        };
        let md = path.join("ticket.md");
        let text = read_text(&md)?;
        let stored = doc::parse(&name, &text).map_err(|e| ticket_err(&name, e.to_string()))?;
        ids.insert(id);
        for alias in stored.front.aliases {
            aliases.insert(alias, id);
        }
    }
    tracing::info!(
        tickets = ids.len(),
        aliases = aliases.len(),
        "merge: existing ledger scanned"
    );
    Ok((ids, aliases))
}

/// Refuse (before anything is written) when a new ticket id or alias is already in the ledger at `to`.
///
/// # Errors
///
/// [`ImportError::Collision`] listing every collision; [`ImportError::Io`] when the ledger is unreadable.
fn check_merge(to: &Path, rendered: &[Rendered]) -> Result<(), ImportError> {
    let (ids, aliases) = existing_keys(to)?;
    let mut clashes = Vec::new();
    for t in rendered {
        if ids.contains(&t.id) {
            clashes.push(format!("{}: id {} already exists", t.v1_id, t.id));
        }
        let stored =
            doc::parse(&t.v1_id, &t.ticket_md).map_err(|e| ticket_err(&t.v1_id, e.to_string()))?;
        for alias in &stored.front.aliases {
            if let Some(owner) = aliases.get(alias) {
                clashes.push(format!("{}: alias {alias} already on {owner}", t.v1_id));
            }
        }
    }
    if clashes.is_empty() {
        Ok(())
    } else {
        tracing::error!(count = clashes.len(), "merge refused: collisions");
        Err(ImportError::Collision(clashes.join("\n")))
    }
}

/// Create the directory `dir` under an already-vetted parent, refusing a symlink or a non-directory in its place.
///
/// The import writes into a ledger directory other people may share: a symlinked
/// component would redirect the writes outside the target, so it is refused
/// rather than followed.
// frob:ticket 01MB99PBY3RCXY6YXMTWCB48ZT
fn ensure_plain_dir(dir: &Path) -> Result<(), ImportError> {
    let made = std::fs::create_dir(dir);
    let outcome = dir_outcome(made);
    settle_dir(dir, outcome)
}

/// What `create_dir` found at the path.
enum DirOutcome {
    /// Created just now.
    New,
    /// Something was already there and must be verified.
    Existing,
    /// Could not be created.
    Failed(std::io::Error),
}

/// Classify the result of `create_dir`; pure.
// frob:ticket 01MB99PBY3RCXY6YXMTWCB48ZT
fn dir_outcome(made: std::io::Result<()>) -> DirOutcome {
    match made {
        Ok(()) => DirOutcome::New,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => DirOutcome::Existing,
        Err(e) => DirOutcome::Failed(e),
    }
}

/// Act on the outcome: verify an existing directory, report a failure.
// frob:ticket 01MB99PBY3RCXY6YXMTWCB48ZT
fn settle_dir(dir: &Path, outcome: DirOutcome) -> Result<(), ImportError> {
    match outcome {
        DirOutcome::New => Ok(()),
        DirOutcome::Existing => verify_plain_dir(dir),
        DirOutcome::Failed(e) => Err(io_err(dir, &e)),
    }
}

/// Confirm `dir` is a real directory, not a symlink or a file in its place.
fn verify_plain_dir(dir: &Path) -> Result<(), ImportError> {
    let meta = std::fs::symlink_metadata(dir).map_err(|e| io_err(dir, &e))?;
    if meta.file_type().is_dir() {
        return Ok(());
    }
    let what = if meta.file_type().is_symlink() {
        "a symlink"
    } else {
        "not a directory"
    };
    Err(ImportError::Io {
        path: gob_path::Shown::with_home(dir, None).to_string(),
        message: format!("{what}; refusing to write through it"),
    })
}

/// Refuse `path` when it is already a symlink; a missing path is fine.
fn refuse_symlink(path: &Path) -> Result<(), ImportError> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err(ImportError::Io {
            path: gob_path::Shown::with_home(path, None).to_string(),
            message: "a symlink; refusing to write through it".to_owned(),
        }),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_err(path, &e)),
    }
}

/// Write `text` to the file `path`, refusing to follow a symlink already there.
fn write_plain_file(path: &Path, text: &str) -> Result<(), ImportError> {
    refuse_symlink(path)?;
    std::fs::write(path, text).map_err(|e| io_err(path, &e))
}

fn write_tree(to: &Path, tickets: &[Rendered]) -> Result<(), ImportError> {
    std::fs::create_dir_all(to).map_err(|e| io_err(to, &e))?;
    for t in tickets {
        let dir = to.join(t.id.to_string());
        let events = dir.join("events");
        ensure_plain_dir(&dir)?;
        ensure_plain_dir(&events)?;
        write_plain_file(&dir.join("ticket.md"), &t.ticket_md)?;
        for (id, text) in &t.events {
            write_plain_file(&events.join(format!("{id}.toml")), text)?;
        }
    }
    tracing::info!(tickets = tickets.len(), to = ?to, "v2 tree written");
    Ok(())
}

fn target_is_free(to: &Path) -> Result<(), ImportError> {
    match std::fs::read_dir(to) {
        Ok(it) => {
            if it.count() > 0 {
                return Err(ImportError::TargetNotEmpty(
                    gob_path::Shown::with_home(to, None).to_string(),
                ));
            }
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_err(to, &e)),
    }
}

/// Decide every v1 ticket: closed ones import as history, open ones follow the selection (or all import when there is none).
///
/// Fills the disposition counts and the skip list of `report`; returns the tickets to import.
///
/// # Errors
///
/// [`ImportError::Ticket`] listing every open ticket that the selection does not name.
fn decide_all(
    opts: &ImportOptions,
    v1s: Vec<V1Ticket>,
    report: &mut ImportReport,
) -> Result<Vec<(V1Ticket, Decision)>, ImportError> {
    let selection = match &opts.selection {
        Some(path) => {
            let text = read_text(path)?;
            Some(Selection::parse(&text)?)
        }
        None => None,
    };
    let is_open = |v: &V1Ticket| !matches!(v.front.state.as_str(), "done" | "archived" | "dropped");
    let open_ids: BTreeSet<String> = v1s
        .iter()
        .filter(|v| is_open(v))
        .map(|v| v.front.id.clone())
        .collect();
    let mut unmapped = Vec::new();
    let mut kept = Vec::new();
    for v in v1s {
        let id = v.front.id.clone();
        let decision = if is_open(&v) {
            match &selection {
                Some(sel) => {
                    let Some(d) = sel.decide(&id) else {
                        unmapped.push(id);
                        continue;
                    };
                    d
                }
                None => Decision {
                    disposition: Disposition::ImportOpen,
                    cluster: None,
                    area: None,
                    reason: None,
                },
            }
        } else {
            select::closed_decision(v.front.state == "dropped")
        };
        *report
            .dispositions
            .entry(decision.disposition.name().to_owned())
            .or_default() += 1;
        if decision.disposition == Disposition::WontFixHistory {
            report.wont_fix.push(SkipRow {
                v1: id.clone(),
                disposition: decision.disposition.name().to_owned(),
                cluster: decision.cluster.clone().unwrap_or_default(),
                reason: decision.reason.clone().unwrap_or_default(),
            });
        }
        if decision.disposition.imports() {
            kept.push((v, decision));
        } else {
            tracing::info!(ticket = %id, disposition = decision.disposition.name(), "not imported");
            report.skipped.push(SkipRow {
                v1: id,
                disposition: decision.disposition.name().to_owned(),
                cluster: decision.cluster.unwrap_or_default(),
                reason: decision.reason.unwrap_or_default(),
            });
        }
    }
    if !unmapped.is_empty() {
        return Err(ticket_err(
            "selection",
            format!(
                "{} open v1 tickets are not named by the selection: {}",
                unmapped.len(),
                unmapped.join(" ")
            ),
        ));
    }
    if let Some(sel) = &selection {
        for id in sel.stale(&open_ids) {
            report.warnings.push(format!(
                "selection names {id}, which is not an open v1 ticket"
            ));
        }
    }
    Ok(kept)
}

/// Convert the v1 ledger at `opts.from` into v2 tickets, verify them and (unless dry-run) write them.
///
/// # Errors
///
/// [`ImportError`] for unreadable or unmappable v1 tickets, a non-empty target, or a failed integrity check.
pub fn run(opts: &ImportOptions) -> Result<ImportReport, ImportError> {
    let v1s = read_v1(&opts.from)?;
    let mut report = ImportReport::default();
    let sanitizer = Sanitizer::new(&opts.from, opts.privacy_dir.as_deref())?;
    report.private_rules_loaded = sanitizer.has_private_rules();
    let mut kept = decide_all(opts, v1s, &mut report)?;
    for (v, decision) in &mut kept {
        let touched = sanitizer.ticket(v);
        let id = v.front.id.clone();
        if touched.paths {
            report
                .redactions
                .push((id.clone(), "home or checkout path rewritten".to_owned()));
        }
        for hit in &touched.private {
            report
                .redactions
                .push((id.clone(), format!("private term rule {hit} applied")));
        }
        let residual = Sanitizer::residual(&v.front.title)
            || Sanitizer::residual(&v.body)
            || v.done_report.as_deref().is_some_and(Sanitizer::residual);
        if residual {
            tracing::error!(ticket = %id, "absolute home path survived redaction");
            report.blocked.push(id.clone());
        }
        if decision.disposition == Disposition::ImportOpen {
            report.open.push(OpenRow {
                v1: id,
                cluster: decision.cluster.clone().unwrap_or_else(|| "-".to_owned()),
                area: decision.area.clone(),
                priority: v
                    .front
                    .priority
                    .clone()
                    .unwrap_or_else(|| "medium".to_owned()),
                title: v.front.title.clone(),
                reason: decision.reason.clone(),
            });
        }
    }
    if !opts.dry_run && !report.blocked.is_empty() {
        return Err(ticket_err(
            "redaction",
            format!(
                "absolute home paths remain in: {}",
                report.blocked.join(", ")
            ),
        ));
    }
    let mut ids = BTreeMap::new();
    for (v, _) in &kept {
        let f = &v.front;
        let ulid = mint(day_start(&f.id, &f.created)?, ticket_number(&f.id)?)?;
        ids.insert(f.id.clone(), TicketId::from_ulid(ulid));
    }
    let mut rendered = Vec::new();
    for (v, decision) in &kept {
        for key in &v.present {
            if DROPPED_FIELDS.iter().any(|(k, _)| k == key) {
                *report.dropped.entry(key.clone()).or_default() += 1;
            } else if !CARRIED.contains(&key.as_str()) {
                report
                    .warnings
                    .push(format!("{}: unmapped v1 key `{key}`", v.front.id));
            }
        }
        rendered.push(convert(
            v,
            decision,
            ids[&v.front.id],
            &ids,
            opts,
            &mut report,
        )?);
    }
    let problems = verify(&rendered);
    if !problems.is_empty() {
        return Err(ImportError::Integrity(problems.join("\n")));
    }
    if opts.merge {
        check_merge(&opts.to, &rendered)?;
    }
    if !opts.dry_run {
        if !opts.merge {
            target_is_free(&opts.to)?;
        }
        write_tree(&opts.to, &rendered)?;
        let written = rendered
            .iter()
            .map(|r| load_ticket(&opts.to.join(r.id.to_string())))
            .collect::<Result<Vec<_>, _>>()?;
        let problems = verify(&written);
        if !problems.is_empty() {
            return Err(ImportError::Integrity(problems.join("\n")));
        }
    }
    summarize(&rendered, &mut report)?;
    Ok(report)
}

fn summarize(rendered: &[Rendered], report: &mut ImportReport) -> Result<(), ImportError> {
    let all: Vec<TicketId> = rendered.iter().map(|r| r.id).collect();
    let handles = compute_handles(&all, frob_ledger::id::DEFAULT_HANDLE_MIN_LEN);
    for (r, handle) in rendered.iter().zip(handles) {
        let stored =
            doc::parse(&r.v1_id, &r.ticket_md).map_err(|e| ticket_err(&r.v1_id, e.to_string()))?;
        let f = &stored.front;
        let category = f
            .outcome
            .map_or_else(|| f.category.to_string(), |o| format!("{}/{o}", f.category));
        *report.by_type.entry(f.ty.to_string()).or_default() += 1;
        *report.by_category.entry(category.clone()).or_default() += 1;
        report.events += r.events.len();
        report.rows.push(Row {
            v1: r.v1_id.clone(),
            ulid: r.id.to_string(),
            handle: format!("~{handle}"),
            ty: f.ty.to_string(),
            category,
        });
    }
    Ok(())
}

/// Render the summary table (v1 id, ulid, handle, type, category) as aligned text lines.
pub fn render_table(rows: &[Row]) -> Vec<String> {
    let mut lines = vec![format!(
        "{:<8} {:<26} {:<9} {:<10} {}",
        "v1", "ulid", "handle", "type", "category"
    )];
    lines.extend(rows.iter().map(|r| {
        format!(
            "{:<8} {:<26} {:<9} {:<10} {}",
            r.v1, r.ulid, r.handle, r.ty, r.category
        )
    }));
    lines
}

/// Render the v1 id to ULID map, one `T-0003<TAB>ulid` line per ticket.
pub fn render_id_map(rows: &[Row]) -> String {
    rows.iter().fold(String::new(), |mut out, r| {
        out.push_str(&r.v1);
        out.push('\t');
        out.push_str(&r.ulid);
        out.push('\n');
        out
    })
}

/// Render `docs/migration/v1-import.md`: the mapping rules, counts and every dropped v1 field with its reason.
///
/// The page names no ULIDs (they are random per run); resolve ids with `frob ticket show T-0003`.
pub fn render_report_md(report: &ImportReport) -> String {
    let mut out = String::from(
        "# v1 ticket import\n\n\
         Written by `cargo run -p frob-evidence --example import_v1` (T-0025). Every v1 ticket became a v2 ULID \
         ticket whose `aliases` hold the v1 id, so `frob ticket show T-0003` resolves. The v1 \
         ledger itself stays in git history before the import commit.\n\n\
         ## Identity and time\n\n\
         v1 keeps only a creation date. A ticket ULID carries that date at 00:00:00 UTC plus \
         the v1 ticket number as milliseconds, so creation order is preserved and ids never \
         share a prefix. Event `i` of a ticket sits `i` seconds after the date (ULID time and \
         `at` agree). These instants are synthetic; real times are in git history.\n\n\
         ## Selection\n\n\
         Closed v1 tickets import as closed history. Open v1 tickets import as open work only when \
         `docs/migration/v1-selection.toml` marks their cluster (or the ticket) `import-open`; the \
         ticket then carries `v1-cluster:<id>` (and `area:crunk` or `area:grimble` for the moved web-app and \
         system-design families, D88 and D89). Text is redacted (home paths, private terms) before it is written. See \
         `docs/design/frob/migration.md` section 1.1.\n\n\
         ## Field mapping\n\n\
         | v1 | v2 |\n|---|---|\n\
         | `kind` feature, ux | type `task` (ux also sets flavour `ux`) |\n\
         | `kind` bug, security, docs, invariant, incident | the same type |\n\
         | `tier` epic, story | type `epic`, `story` (wins over `kind`) |\n\
         | `state` queued, planned, in-progress | category `todo` (leases do not carry over) |\n\
         | `state` done, archived | category `done`, outcome `done` |\n\
         | `state` dropped | category `done`, outcome `wont-fix`, drop reason kept as a comment event |\n\
         | `blocked_by`, `parent` | `blocked-by` links, `parent` (mapped through the id map) |\n\
         | `milestone`, `sprint`, `component` | labels `milestone:<v>`, `sprint:<v>`, `component:<v>` |\n\
         | `origin` | actor of the `create` event and reporter |\n\
         | `acceptance` | acceptance criteria with `bound = false` |\n\
         | `evidence` (`cmd:` lines) | `evidence` events, provider `command`, status measured when exit is 0 |\n\
         | `done-report.md` | `decision` comment event titled `v1 done-report` |\n\
         | body | the markdown body |\n\n",
    );
    write!(
        out,
        "## Result\n\n{} tickets and {} events. By type: {}. By category: {}.\n\n",
        report.rows.len(),
        report.events,
        counts_text(&report.by_type),
        counts_text(&report.by_category),
    )
    .ok();
    out.push_str("## Dropped v1 fields\n\n| v1 field | Tickets with a value | Why it is not carried |\n|---|---|---|\n");
    for (field, reason) in DROPPED_FIELDS {
        let n = report.dropped.get(*field).copied().unwrap_or(0);
        writeln!(out, "| `{field}` | {n} | {reason} |").ok();
    }
    out.push_str("\n## Dropped behaviour\n\n| What | Why |\n|---|---|\n");
    for (what, reason) in DROPPED_BEHAVIOUR {
        writeln!(out, "| {what} | {reason} |").ok();
    }
    out
}

fn counts_text(counts: &BTreeMap<String, usize>) -> String {
    counts
        .iter()
        .map(|(k, v)| format!("{k} {v}"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One rendered ticket with one event, ids minted from fixed seconds.
    fn rendered() -> Rendered {
        let id = TicketId::from_ulid(mint(1_700_000_000, 1).expect("ticket ulid"));
        let event = EventId::from_ulid(mint(1_700_000_001, 1).expect("event ulid"));
        Rendered {
            v1_id: "T-1".to_owned(),
            id,
            ticket_md: "ticket text
"
            .to_owned(),
            events: vec![(
                event,
                "event text
"
                .to_owned(),
            )],
        }
    }

    // frob:tests crates/frob-evidence/src/import_v1.rs::write_tree
    #[test]
    fn a_plain_target_receives_the_ticket_and_its_events() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let to = tmp.path().join("ledger");
        let r = rendered();
        write_tree(&to, std::slice::from_ref(&r)).expect("write");
        let dir = to.join(r.id.to_string());
        assert_eq!(
            std::fs::read_to_string(dir.join("ticket.md")).expect("ticket"),
            "ticket text
"
        );
        let event = dir.join("events").join(format!("{}.toml", r.events[0].0));
        assert_eq!(
            std::fs::read_to_string(event).expect("event"),
            "event text
"
        );
    }

    // frob:tests crates/frob-evidence/src/import_v1.rs::ensure_plain_dir
    #[test]
    fn a_file_in_place_of_a_directory_is_refused() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("events");
        std::fs::write(&path, "x").expect("file");
        let err = ensure_plain_dir(&path).expect_err("a file is not a directory");
        assert!(err.to_string().contains("not a directory"), "{err}");
    }

    #[cfg(unix)]
    // frob:tests crates/frob-evidence/src/import_v1.rs::write_tree
    #[test]
    fn a_symlinked_ticket_directory_is_not_written_through() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let to = tmp.path().join("ledger");
        let outside = tmp.path().join("outside");
        std::fs::create_dir_all(&to).expect("to");
        std::fs::create_dir_all(&outside).expect("outside");
        let r = rendered();
        std::os::unix::fs::symlink(&outside, to.join(r.id.to_string())).expect("symlink");
        let err = write_tree(&to, std::slice::from_ref(&r)).expect_err("symlink refused");
        assert!(err.to_string().contains("a symlink"), "{err}");
        assert_eq!(
            std::fs::read_dir(&outside).expect("outside").count(),
            0,
            "nothing landed outside the target"
        );
    }

    #[cfg(unix)]
    // frob:tests crates/frob-evidence/src/import_v1.rs::write_plain_file
    #[test]
    fn a_symlinked_event_file_is_not_written_through() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let victim = tmp.path().join("victim.txt");
        std::fs::write(
            &victim, "keep
",
        )
        .expect("victim");
        let link = tmp.path().join("ticket.md");
        std::os::unix::fs::symlink(&victim, &link).expect("symlink");
        let err = write_plain_file(
            &link,
            "overwritten
",
        )
        .expect_err("symlink refused");
        assert!(err.to_string().contains("a symlink"), "{err}");
        assert_eq!(
            std::fs::read_to_string(&victim).expect("read"),
            "keep
"
        );
    }

    // frob:tests crates/frob-evidence/src/import_v1.rs::mint
    // frob:ticket 01M92Y1FPRBCNRFV7P58GZF2WX
    #[test]
    fn a_ticket_number_past_the_ulid_time_range_is_refused() {
        let err = mint(1_700_000_000, u64::MAX).expect_err("overflow is an error, not a panic");
        assert!(err.to_string().contains("does not fit"), "{err}");
        let err = mint(1_700_000_000, 1 << 48).expect_err("past 48 bits");
        assert!(err.to_string().contains("does not fit"), "{err}");
        assert!(mint(1_700_000_000, 42).is_ok());
    }

    // frob:tests crates/frob-evidence/src/import_v1.rs::read_v1
    // frob:ticket 01M92Y1F7C9NCQX3J96Y707GWD
    #[test]
    fn an_oversized_done_report_is_refused_not_read() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dir = tmp.path().join("T-0001");
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(
            dir.join("ticket.md"),
            "---
---
",
        )
        .expect("ticket");
        let big = std::fs::File::create(dir.join("done-report.md")).expect("report");
        big.set_len(gob_fs::MAX_CONFIG_BYTES + 1).expect("sparse");
        let err = read_v1(tmp.path()).expect_err("over the cap");
        assert!(matches!(err, ImportError::Io { .. }), "{err}");
    }
}
