//! The frob join with grimble planning entities (pm-and-releases.md section 10, grmb-spec.md 17).
//!
//! A ticket's `implements design:<anchor>` link is validated against `grimble graph show --json`
//! (`grimble.graph/1`), and the ledger overlay (planned, in-progress, done, test verdict) is computed
//! onto each linked anchor. grimble never reads tickets (D28); this module only reads its graph export.

// frob:ticket 01M6BYKR12BCNQ3P3BR3J3AR58
// frob:ticket 01M4FDBDC401KMNN4C12QTA3PK
// frob:ticket 01M6BYM5XMG4WD49JAQXZR3S4S
// frob:ticket 01M69J39HA547HNNCMCAMNDCCT

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use gob_exec::{Limits, Outcome as ExecOutcome, Program, Runner, Spec};

use serde_json::Value;

use crate::id::TicketId;
use crate::model::{Category, Outcome};

/// The prefix that marks a design link target (`design:impl/web_app.checkout.system.shows_total`).
pub const LINK_PREFIX: &str = "design:";

/// A failure to read or use the grimble graph show export.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DesignError {
    /// The link is not `design:<kind>/<name>`.
    #[error(
        "`{0}` is not a design link; write `design:<kind>/<name>`, for example `design:impl/web_app.checkout.system.shows_total`"
    )]
    BadLink(String),
    /// The anchor is well formed but names no entity of the graph.
    #[error("design anchor `{anchor}` is not in the grimble graph show{hint}")]
    UnknownAnchor {
        /// The refused anchor.
        anchor: String,
        /// A ready-made `; did you mean ...` suffix (possibly empty).
        hint: String,
    },
    /// `grimble` is absent, failed, or printed something that is not a graph.
    #[error("grimble graph show is unavailable: {0}")]
    Unavailable(String),
}

/// A design status rung of grmb-spec 12.8, ordered `declared < bound < covered`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DesignStatus {
    /// Nothing binds the entity yet.
    Declared,
    /// A realization binds it.
    Bound,
    /// Its own evidence selectors resolve; nothing says the evidence ran or passed.
    Covered,
}

impl DesignStatus {
    // frob:ticket 01M9PV5XBWX60SMSS0M2781YRZ
    /// The rung named by `s`, or `None` for an unknown word.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "declared" => Some(Self::Declared),
            "bound" => Some(Self::Bound),
            "covered" | "verified" => Some(Self::Covered),
            _ => None,
        }
    }

    // frob:ticket 01M9PV5XBWX60SMSS0M2781YRZ
    /// The rung's graph-JSON word.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Declared => "declared",
            Self::Bound => "bound",
            Self::Covered => "covered",
        }
    }
}

/// One planning entity of the graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entity {
    /// The entity anchor such as `impl/web_app.checkout.system.shows_total`.
    pub anchor: String,
    /// The entity kind (`goal`, `scenario`, `impl`, ...).
    pub kind: String,
    /// Design status from `lo`; `None` for a non-planning kind.
    pub status: Option<DesignStatus>,
    /// Design status from `hi`.
    pub status_hi: Option<DesignStatus>,
    /// The entity's doc summary or name, used as a ticket title.
    pub name: String,
    /// Realization and `verified_by` files the export names for the entity; seeds a ticket scope.
    pub files: Vec<String>,
    /// A scenario's match and handle arm patterns in written order (the export's `plan.arms`); one acceptance line each.
    pub arms: Vec<String>,
    /// The `verified_by[i]` indices that are `manual` rows (the export's `plan.manual_rows`; empty when it has none or grimble predates it).
    pub manual_rows: Vec<usize>,
    /// The written `sorry` holes of the entity (the export's `plan.sorries`); empty when none or grimble predates it.
    pub sorries: Vec<Sorry>,
    /// Why the entity is critical (the export's `plan.critical`); `None` when it is not or grimble predates it.
    pub critical: Option<String>,
    /// The evidence items the entity cites (the export's `plan.evidence`); empty when none or grimble predates it.
    pub evidence: Vec<EvidenceItem>,
}

// frob:ticket 01M9X0DSEJ3WPQASHJCPFDVV8E
/// One evidence item of an entity: a cited test unit, or a non-stub case path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceItem {
    /// The cited unit's symref (`path::fn`); `None` for a case path, which names no single test.
    pub unit: Option<String>,
    /// `yes` when the item counts toward the obligation, `no` or `unknown` otherwise (a case path reads `yes`).
    pub counts: String,
    /// True for a non-stub case path.
    pub case: bool,
}

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5
/// One written `sorry` of a planning entity with its `ticket=` and `because=` keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sorry {
    /// The `ticket=` value as written; `None` when the sorry names no ticket.
    pub ticket: Option<String>,
    /// The `because=` value as written.
    pub because: Option<String>,
}

/// One PLAN obligation of the graph (`unrealized_goal`, `unimplemented_step`, `unbound_impl`, ...).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Obligation {
    /// The PLAN rule id that reported it.
    pub rule: String,
    /// The obligation kind.
    pub kind: String,
    /// The entity it is about.
    pub anchor: String,
    /// The human detail.
    pub detail: String,
}

/// Tool failures met while loading graphs, for a caller (a land) to show as report lines.
// frob:ticket 01MA5508ATAGFPBCYW8558FC21
static TOOL_NOTES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn note_tool_failure(note: String) {
    let mut notes = TOOL_NOTES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !notes.contains(&note) {
        notes.push(note);
    }
}

/// The failures of `grimble graph show` since the last call (each a ready report line), cleared by reading.
// frob:ticket 01MA5508ATAGFPBCYW8558FC21
#[must_use]
pub fn take_tool_notes() -> Vec<String> {
    std::mem::take(
        &mut *TOOL_NOTES
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    )
}

/// The report line for a `grimble graph show` that did not exit 0, naming the tool, the bound and how to raise it.
// frob:ticket 01MA5508ATAGFPBCYW8558FC21
fn graph_failure_note(status: ExecOutcome, timeout: Duration) -> String {
    match status {
        ExecOutcome::TimedOut => format!(
            "`grimble graph show --json` timed out after {}s and was killed (bound: [check] sibling_timeout_secs); the design checks PM037 and PM038 were skipped. Raise [check] sibling_timeout_secs in frob.toml and land again",
            timeout.as_secs()
        ),
        other => format!(
            "`grimble graph show --json` ended with {other:?}; the design checks PM037 and PM038 were skipped"
        ),
    }
}

/// How long [`DesignGraph::load`] lets `grimble graph show` run.
const DEFAULT_GRAPH_TIMEOUT: Duration = Duration::from_secs(120);

// frob:ticket 01M9KP6T7ME629263NJ1B0SRBJ
/// The `grimble graph show --json` run in `root`, bounded by `timeout`.
fn graph_spec(root: &Path, timeout: Duration) -> Spec {
    // FROB_GRIMBLE pins the binary (tests, odd installs); otherwise the sibling beside frob, then PATH.
    let program = match std::env::var_os("FROB_GRIMBLE") {
        Some(path) => Program::Hook {
            path: std::path::PathBuf::from(path),
        },
        None => Program::Sibling {
            name: "grimble".to_owned(),
        },
    };
    Spec {
        program,
        args: vec!["graph".to_owned(), "show".to_owned(), "--json".to_owned()],
        cwd: Some(root.to_path_buf()),
        env: Vec::new(),
        timeout,
        capture: true,
    }
}

/// The parsed `grimble graph show --json` export: entities, obligations and the design ancestry edges.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DesignGraph {
    entities: BTreeMap<String, Entity>,
    obligations: Vec<Obligation>,
    // child anchor -> parent anchors, over `impl_for`, `realizes` and `refines` edges
    ancestors: BTreeMap<String, BTreeSet<String>>,
    // anchor -> anchors it `requires` (a goal's prerequisite goals)
    requires: BTreeMap<String, BTreeSet<String>>,
}

// frob:ticket 01M9X0DSEJ3WPQASHJCPFDVV8E
/// The `plan.evidence` items of one exported entity.
fn evidence_of(e: &Value) -> Vec<EvidenceItem> {
    e["plan"]["evidence"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|i| {
            let case = i["case"].as_bool().unwrap_or(false);
            EvidenceItem {
                unit: i["unit"].as_str().map(str::to_owned),
                counts: if case {
                    "yes".to_owned()
                } else {
                    i["counts"].as_str().unwrap_or("unknown").to_owned()
                },
                case,
            }
        })
        .collect()
}

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5
/// The `plan.sorries` rows of one exported entity.
fn sorries_of(e: &Value) -> Vec<Sorry> {
    let text = |v: &Value, k: &str| v[k].as_str().map(str::to_owned);
    e["plan"]["sorries"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|d| Sorry {
            ticket: text(d, "ticket"),
            because: text(d, "because"),
        })
        .collect()
}

/// The anchor of a `design:<anchor>` link, or an error when the shape is wrong.
///
/// # Errors
///
/// [`DesignError::BadLink`] when the prefix or the `<kind>/<name>` shape is missing.
pub fn anchor_of(link: &str) -> Result<&str, DesignError> {
    let bad = || DesignError::BadLink(link.to_owned());
    let anchor = link.strip_prefix(LINK_PREFIX).ok_or_else(bad)?;
    match anchor.split_once('/') {
        Some((kind, name))
            if !kind.is_empty()
                && !name.is_empty()
                && kind.chars().all(|c| c.is_ascii_lowercase() || c == '_')
                && !anchor.contains(char::is_whitespace) =>
        {
            Ok(anchor)
        }
        _ => Err(bad()),
    }
}

/// The `design:` link text for `anchor`.
pub fn link_of(anchor: &str) -> String {
    format!("{LINK_PREFIX}{anchor}")
}

impl DesignGraph {
    /// Parse a `grimble graph show --json` envelope (the entities live under `data`, or at top level).
    ///
    /// # Errors
    ///
    /// [`DesignError::Unavailable`] when `json` is not a graph document.
    pub fn from_json(json: &str) -> Result<Self, DesignError> {
        let doc: Value = serde_json::from_str(json)
            .map_err(|e| DesignError::Unavailable(format!("not JSON: {e}")))?;
        let data = if doc["data"].is_object() {
            &doc["data"]
        } else {
            &doc
        };
        let Some(entities) = data["entities"].as_array() else {
            return Err(DesignError::Unavailable("no `entities` array".to_owned()));
        };
        let text = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_owned();
        let mut graph = Self::default();
        for e in entities {
            let anchor = text(e, "anchor");
            if anchor.is_empty() {
                continue;
            }
            let entity = Entity {
                kind: text(e, "kind"),
                status: e["status"].as_str().and_then(DesignStatus::parse),
                status_hi: e["status_hi"].as_str().and_then(DesignStatus::parse),
                name: text(e, "name"),
                files: e["files"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|f| f.as_str().map(str::to_owned))
                    .collect(),
                arms: e["plan"]["arms"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|a| a.as_str().map(str::to_owned))
                    .collect(),
                manual_rows: e["plan"]["manual_rows"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|i| usize::try_from(i.as_u64()?).ok())
                    .collect(),
                sorries: sorries_of(e),
                critical: e["plan"]["critical"].as_str().map(str::to_owned),
                evidence: evidence_of(e),
                anchor: anchor.clone(),
            };
            graph.entities.insert(anchor, entity);
        }
        for o in data["obligations"].as_array().into_iter().flatten() {
            graph.obligations.push(Obligation {
                rule: text(o, "rule"),
                kind: text(o, "kind"),
                anchor: text(o, "anchor"),
                detail: text(o, "detail"),
            });
        }
        for edge in data["edges"].as_array().into_iter().flatten() {
            if edge["kind"].as_str() == Some("requires")
                && let (Some(from), Some(to)) = (edge["from"].as_str(), edge["to"].as_str())
            {
                graph
                    .requires
                    .entry(from.to_owned())
                    .or_default()
                    .insert(to.to_owned());
            }
            if matches!(
                edge["kind"].as_str(),
                Some("impl_for" | "impl_of" | "realizes" | "refines")
            ) && let (Some(from), Some(to)) = (edge["from"].as_str(), edge["to"].as_str())
            {
                graph
                    .ancestors
                    .entry(from.to_owned())
                    .or_default()
                    .insert(to.to_owned());
            }
        }
        tracing::debug!(
            entities = graph.entities.len(),
            obligations = graph.obligations.len(),
            "design graph parsed"
        );
        Ok(graph)
    }

    /// Run `grimble graph show --json` in `root` and parse it; `grimble` is the sibling of the running executable, else on `PATH`.
    ///
    /// # Errors
    ///
    /// [`DesignError::Unavailable`] when grimble is absent, exits non-zero or prints no graph.
    pub fn load(root: &Path) -> Result<Self, DesignError> {
        Self::load_with_timeout(root, DEFAULT_GRAPH_TIMEOUT)
    }

    // frob:ticket 01M9KP6T7ME629263NJ1B0SRBJ
    /// [`DesignGraph::load`] bounded by `timeout` instead of the 120 s default.
    ///
    /// A cold `grimble graph show` binds the whole repository, which outlasts 120 s on a CI runner; the
    /// run is then killed and its work is lost, so `frob check` passes its sibling timeout.
    ///
    /// # Errors
    ///
    /// [`DesignError::Unavailable`] when grimble is absent, exits non-zero, times out or prints no graph.
    // frob:ticket 01M9QFJY82D6M52RMP6WZB5TPA
    pub fn load_with_timeout(root: &Path, timeout: Duration) -> Result<Self, DesignError> {
        let spec = graph_spec(root, timeout);
        tracing::debug!(program = ?spec.program, root = ?root, ?timeout, "running grimble graph show --json");
        let out = Runner::new(Limits::default())
            .run(&spec)
            .map_err(|e| DesignError::Unavailable(format!("cannot run grimble: {e}")))?;
        if out.status != ExecOutcome::Exited(0) {
            tracing::warn!(status = ?out.status, "grimble graph show failed");
            // frob:ticket 01MA5508ATAGFPBCYW8558FC21
            note_tool_failure(graph_failure_note(out.status, timeout));
            return Err(DesignError::Unavailable(format!(
                "grimble graph show ended with {:?}",
                out.status
            )));
        }
        Self::from_json(&out.stdout_raw)
    }

    /// The entity at `anchor`, if the graph has it.
    pub fn entity(&self, anchor: &str) -> Option<&Entity> {
        self.entities.get(anchor)
    }

    /// Every entity, ordered by anchor.
    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values()
    }

    /// Every obligation of the graph, ordered as grimble listed them.
    pub fn obligations(&self) -> &[Obligation] {
        &self.obligations
    }

    /// Validate a `design:<anchor>` link against the graph and return its entity.
    ///
    /// # Errors
    ///
    /// [`DesignError::BadLink`] for a malformed link; [`DesignError::UnknownAnchor`] when the graph lacks the anchor.
    pub fn validate(&self, link: &str) -> Result<&Entity, DesignError> {
        let anchor = anchor_of(link)?;
        self.entities.get(anchor).ok_or_else(|| {
            let prefix = anchor.rsplit_once('.').map_or(anchor, |(p, _)| p);
            let near = self
                .entities
                .keys()
                .find(|k| k.starts_with(prefix) && k.split('/').next() == anchor.split('/').next());
            tracing::debug!(anchor, "design anchor not in graph");
            DesignError::UnknownAnchor {
                anchor: anchor.to_owned(),
                hint: near.map_or_else(String::new, |n| format!("; did you mean `{n}`?")),
            }
        })
    }

    /// The anchors `anchor` directly `requires`, in order.
    pub fn requires_of(&self, anchor: &str) -> Vec<String> {
        self.requires
            .get(anchor)
            .into_iter()
            .flatten()
            .cloned()
            .collect()
    }

    /// `anchor` and every design ancestor of it (impl to scenario and step, scenario to goal, goal to parent goal).
    pub fn self_and_ancestors(&self, anchor: &str) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut stack = vec![anchor.to_owned()];
        while let Some(a) = stack.pop() {
            if !seen.insert(a.clone()) {
                continue;
            }
            stack.extend(self.ancestors.get(&a).into_iter().flatten().cloned());
        }
        seen
    }
}

/// The ledger facts about one ticket that the overlay needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TicketFacts {
    /// The ticket.
    pub id: TicketId,
    /// Its workflow category.
    pub category: Category,
    /// Its outcome, when done.
    pub outcome: Option<Outcome>,
}

impl TicketFacts {
    /// True unless the ticket ended `wont-fix`, `invalid` or `duplicate` (those do not plan anything).
    pub fn is_live(&self) -> bool {
        !matches!(
            self.outcome,
            Some(Outcome::WontFix | Outcome::Invalid | Outcome::Duplicate)
        )
    }
}

/// The overlay state of one anchor (pm-and-releases.md 10.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overlay {
    /// No live ticket implements the entity.
    Unplanned,
    /// A live ticket implements it and none has started.
    Planned,
    /// A live implementing ticket is in progress, or only some are done.
    InProgress,
    /// Every live implementing ticket is done, and there is at least one.
    Done,
}

impl Overlay {
    /// The overlay word for output.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unplanned => "unplanned",
            Self::Planned => "planned",
            Self::InProgress => "in-progress",
            Self::Done => "done",
        }
    }
}

/// The overlay of one anchor: its state, implementing tickets and the grimble test verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnchorOverlay {
    /// The anchor.
    pub anchor: String,
    /// The ledger state.
    pub state: Overlay,
    /// The live tickets implementing it.
    pub tickets: Vec<TicketId>,
    /// The graph's `status` for the entity: `covered` when its evidence selectors resolve (nothing says the tests ran).
    pub verdict: Option<DesignStatus>,
}

/// Compute the overlay of every anchor in `graph` from the tickets and the anchors each implements.
///
/// `links` pairs a ticket with its `design:` link texts; a link to an anchor the graph lacks is ignored here
/// (validation refused it already).
pub fn overlay(
    graph: &DesignGraph,
    links: &[(TicketFacts, Vec<String>)],
) -> BTreeMap<String, AnchorOverlay> {
    let mut by_anchor: BTreeMap<&str, Vec<TicketFacts>> = BTreeMap::new();
    for (facts, targets) in links {
        if !facts.is_live() {
            continue;
        }
        for target in targets {
            if let Ok(anchor) = anchor_of(target) {
                by_anchor.entry(anchor).or_default().push(*facts);
            }
        }
    }
    graph
        .entities()
        .map(|e| {
            let tickets = by_anchor
                .get(e.anchor.as_str())
                .cloned()
                .unwrap_or_default();
            let done = tickets
                .iter()
                .filter(|t| t.category == Category::Done)
                .count();
            let started = tickets.iter().any(|t| t.category == Category::InProgress);
            let state = if tickets.is_empty() {
                Overlay::Unplanned
            } else if done == tickets.len() {
                Overlay::Done
            } else if started || done > 0 {
                Overlay::InProgress
            } else {
                Overlay::Planned
            };
            (
                e.anchor.clone(),
                AnchorOverlay {
                    anchor: e.anchor.clone(),
                    state,
                    tickets: tickets.iter().map(|t| t.id).collect(),
                    verdict: e.status,
                },
            )
        })
        .collect()
}

// frob:ticket 01M6BYM5XMG4WD49JAQXZR3S4S
/// The verdict of one `manual` `verified_by` row (grmb-spec 12.8, D202).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowVerdict {
    /// A passed attestation on a live implementing ticket carries the row's anchor.
    Pass,
    /// No such attestation exists.
    NotRun,
}

// frob:ticket 01M6BYM5XMG4WD49JAQXZR3S4S
/// Split a design clause anchor `KIND/NAME/verified_by[i]` into its entity anchor and clause index, or `None` when the shape is wrong.
pub fn row_anchor_parts(row: &str) -> Option<(&str, usize)> {
    let (entity, clause) = row.rsplit_once('/')?;
    let index = clause
        .strip_prefix("verified_by[")?
        .strip_suffix(']')?
        .parse::<usize>()
        .ok()?;
    let (kind, name) = entity.split_once('/')?;
    let well_formed = !kind.is_empty()
        && !name.is_empty()
        && kind.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        && !row.contains(char::is_whitespace);
    well_formed.then_some((entity, index))
}

/// True when a passed attestation carrying `row` sits on a live ticket whose design links reach `reach`.
fn row_reached(
    links: &[(TicketFacts, Vec<String>)],
    passed: &[(TicketId, Vec<String>)],
    row: &str,
    reach: &BTreeSet<String>,
) -> bool {
    passed
        .iter()
        .filter(|(_, facts)| facts.iter().any(|f| f == row))
        .any(|(ticket, _)| {
            links.iter().any(|(facts, targets)| {
                facts.id == *ticket
                    && facts.is_live()
                    && targets
                        .iter()
                        .filter_map(|t| anchor_of(t).ok())
                        .any(|a| reach.contains(a))
            })
        })
}

// frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
// frob:ticket 01M6BYM5XMG4WD49JAQXZR3S4S
/// The verdict of the `manual` row `row`: `Pass` when a passed attestation carrying `row` sits on a live ticket implementing the entity or a design ancestor.
///
/// `links` pairs each ticket with its `design:` link texts (as for [`overlay`]); `passed` pairs a ticket with the facts of each of its passed attestations. A row whose entity the graph lacks is `NotRun`.
pub fn manual_row_verdict(
    graph: &DesignGraph,
    links: &[(TicketFacts, Vec<String>)],
    passed: &[(TicketId, Vec<String>)],
    row: &str,
) -> RowVerdict {
    let Some((entity, index)) = row_anchor_parts(row) else {
        tracing::debug!(row, "not a design clause anchor");
        return RowVerdict::NotRun;
    };
    let Some(found) = graph.entity(entity) else {
        tracing::debug!(row, "manual row names an item the graph lacks");
        return RowVerdict::NotRun;
    };
    if !found.manual_rows.contains(&index) {
        tracing::debug!(row, "clause index is not a manual verified_by row");
        return RowVerdict::NotRun;
    }
    let verdict = row_reached(links, passed, row, &graph.self_and_ancestors(entity));
    tracing::debug!(row, verdict, "manual row verdict");
    if verdict {
        RowVerdict::Pass
    } else {
        RowVerdict::NotRun
    }
}

// frob:ticket 01M69J39HA547HNNCMCAMNDCCT
/// The verdict of every `manual` `verified_by` row of `graph`, as `(row anchor, verdict)` ordered by anchor then clause index.
///
/// This is the overlay's reading of grmb-spec 12.8 (D202): `links` and `passed` are as for [`manual_row_verdict`].
pub fn manual_row_verdicts(
    graph: &DesignGraph,
    links: &[(TicketFacts, Vec<String>)],
    passed: &[(TicketId, Vec<String>)],
) -> Vec<(String, RowVerdict)> {
    graph
        .entities()
        .flat_map(|e| {
            e.manual_rows
                .iter()
                .map(|i| format!("{}/verified_by[{i}]", e.anchor))
        })
        .map(|row| {
            let verdict = manual_row_verdict(graph, links, passed, &row);
            (row, verdict)
        })
        .collect()
}

/// PM038: a task whose implemented entity is still `declared` at `status_hi` may not close as done.
#[derive(Debug, Clone)]
pub struct DesignBoundGuard {
    root: std::path::PathBuf,
}

impl DesignBoundGuard {
    /// A guard that loads the grimble graph show from `root` only when the closing ticket implements a design anchor.
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }
}

impl crate::guards::CloseGuard for DesignBoundGuard {
    fn name(&self) -> &'static str {
        "design_bound"
    }

    fn check(
        &self,
        cx: &crate::guards::CloseContext<'_>,
    ) -> Result<(), crate::guards::GuardFailure> {
        let links = &cx.ticket.front.implements;
        if links.is_empty() || cx.outcome != Some(Outcome::Done) {
            return Ok(());
        }
        let fail = |message: String, remedy: &str| crate::guards::GuardFailure {
            code: "PM038".to_owned(),
            message,
            remedy: Some(remedy.to_owned()),
        };
        let graph = DesignGraph::load(&self.root).map_err(|e| {
            tracing::warn!(ticket = cx.handle, error = %e, "design_bound cannot read the graph");
            fail(
                format!(
                    "PM038: {} implements design anchors but the graph is unavailable ({e})",
                    cx.handle
                ),
                "install grimble and fix the model, then retry the close",
            )
        })?;
        judge(&graph, cx)
    }
}

// frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
/// Apply PM038 to one closing ticket against an already loaded graph.
///
/// # Errors
///
/// A [`crate::guards::GuardFailure`] (PM038) when an implemented anchor is still declared at `status_hi`.
pub fn judge(
    graph: &DesignGraph,
    cx: &crate::guards::CloseContext<'_>,
) -> Result<(), crate::guards::GuardFailure> {
    let links = &cx.ticket.front.implements;
    let fail = |message: String, remedy: &str| crate::guards::GuardFailure {
        code: "PM038".to_owned(),
        message,
        remedy: Some(remedy.to_owned()),
    };
    for link in links {
        let entity = graph.validate(link).map_err(|e| {
            fail(
                format!("PM038: {} implements `{link}`: {e}", cx.handle),
                "frob ticket new --implements <valid anchor>",
            )
        })?;
        if entity.status_hi == Some(DesignStatus::Declared) {
            tracing::info!(ticket = cx.handle, anchor = %entity.anchor, "design_bound refused: still declared");
            return Err(fail(
                format!(
                    "PM038: {} implements `{link}` whose status_hi is still declared; closing as done would leave the design unbound",
                    cx.handle
                ),
                "bind the item (realize it with a frob:ticket directive and evidence), or close with --outcome wont-fix",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MA5508ATAGFPBCYW8558FC21
    #[test]
    fn a_timed_out_graph_is_a_report_line_naming_the_tool_the_bound_and_the_key() {
        let note = graph_failure_note(ExecOutcome::TimedOut, Duration::from_secs(300));
        assert!(note.contains("grimble graph show"), "{note}");
        assert!(note.contains("300s"), "{note}");
        assert!(note.contains("sibling_timeout_secs"), "{note}");
        note_tool_failure(note.clone());
        note_tool_failure(note.clone());
        let taken = take_tool_notes();
        assert!(
            taken.iter().filter(|n| **n == note).count() == 1,
            "{taken:?}"
        );
        assert!(
            !take_tool_notes().contains(&note),
            "reading clears the notes"
        );
    }

    const GRAPH: &str = r#"{"data":{"entities":[
      {"anchor":"goal/w.c.place","kind":"goal","name":"place","status":"declared","status_hi":"declared"},
      {"anchor":"scenario/w.checkout","kind":"scenario","name":"checkout","status":"declared","status_hi":"declared"},
      {"anchor":"impl/w.checkout.system.shows","kind":"impl","name":"shows","status":"declared","status_hi":"declared","plan":{"manual_rows":[0]}},
      {"anchor":"impl/w.checkout.system.pays","kind":"impl","name":"pays","status":"bound","status_hi":"verified"}],
     "obligations":[{"rule":"PLAN009","kind":"unbound_impl","anchor":"impl/w.checkout.system.shows","detail":"d"}],
     "edges":[{"from":"impl/w.checkout.system.shows","kind":"impl_for","to":"scenario/w.checkout"},
              {"from":"scenario/w.checkout","kind":"realizes","to":"goal/w.c.place"}]}}"#;

    fn id() -> TicketId {
        TicketId::mint()
    }

    // frob:ticket 01M9QFJY82D6M52RMP6WZB5TPA
    // frob:tests crates/frob-ledger/src/design.rs::DesignGraph.load_with_timeout
    #[test]
    fn a_run_in_a_missing_directory_is_unavailable_not_a_panic() {
        let dir = tempfile::tempdir().expect("tempdir");
        let missing = dir.path().join("absent");
        let err = DesignGraph::load_with_timeout(&missing, Duration::from_secs(5))
            .expect_err("no graph without a directory to run in");
        assert!(matches!(err, DesignError::Unavailable(_)), "{err:?}");
    }

    // frob:ticket 01M9KP6T7ME629263NJ1B0SRBJ
    // frob:tests graph_spec
    #[test]
    fn graph_run_takes_the_given_timeout_and_the_default_keeps_120_seconds() {
        let spec = graph_spec(Path::new("."), Duration::from_mins(25));
        assert_eq!(spec.timeout, Duration::from_mins(25));
        assert_eq!(spec.args, ["graph", "show", "--json"]);
        assert_eq!(DEFAULT_GRAPH_TIMEOUT, Duration::from_secs(120));
    }

    // frob:tests crates/frob-ledger/src/design.rs::DesignGraph.from_json
    // frob:tests crates/frob-ledger/src/design.rs::DesignGraph.validate
    // frob:tests crates/frob-ledger/src/design.rs::anchor_of
    #[test]
    fn an_unknown_or_malformed_anchor_is_refused_and_a_known_one_resolves() {
        let g = DesignGraph::from_json(GRAPH).expect("graph");
        assert_eq!(g.entities().count(), 4);
        assert!(g.validate("design:impl/w.checkout.system.shows").is_ok());
        assert!(matches!(
            g.validate("design:impl/w.checkout.system.nope"),
            Err(DesignError::UnknownAnchor { .. })
        ));
        assert!(matches!(
            g.validate("impl/w.checkout"),
            Err(DesignError::BadLink(_))
        ));
        assert!(matches!(
            anchor_of("design:nokind"),
            Err(DesignError::BadLink(_))
        ));
        assert!(matches!(
            DesignGraph::from_json("{}"),
            Err(DesignError::Unavailable(_))
        ));
    }

    // frob:tests crates/frob-ledger/src/design.rs::DesignGraph.self_and_ancestors
    #[test]
    fn ancestry_walks_impl_scenario_goal() {
        let g = DesignGraph::from_json(GRAPH).expect("graph");
        let up = g.self_and_ancestors("impl/w.checkout.system.shows");
        assert!(up.contains("scenario/w.checkout") && up.contains("goal/w.c.place"));
    }

    // frob:tests crates/frob-ledger/src/design.rs::overlay
    // frob:tests crates/frob-ledger/src/design.rs::TicketFacts.is_live
    #[test]
    fn the_overlay_folds_live_tickets_onto_the_anchor() {
        let g = DesignGraph::from_json(GRAPH).expect("graph");
        let a = "design:impl/w.checkout.system.shows".to_owned();
        let facts = |category, outcome| TicketFacts {
            id: id(),
            category,
            outcome,
        };
        let state = |links: Vec<(TicketFacts, Vec<String>)>| {
            overlay(&g, &links)["impl/w.checkout.system.shows"].state
        };
        assert_eq!(state(vec![]), Overlay::Unplanned);
        let todo = (facts(Category::Todo, None), vec![a.clone()]);
        let prog = (facts(Category::InProgress, None), vec![a.clone()]);
        let done = (facts(Category::Done, Some(Outcome::Done)), vec![a.clone()]);
        let dead = (
            facts(Category::Done, Some(Outcome::WontFix)),
            vec![a.clone()],
        );
        assert_eq!(state(vec![todo.clone()]), Overlay::Planned);
        assert_eq!(state(vec![prog]), Overlay::InProgress);
        assert_eq!(state(vec![done.clone(), todo]), Overlay::InProgress);
        assert_eq!(state(vec![done.clone(), dead.clone()]), Overlay::Done);
        assert_eq!(state(vec![dead]), Overlay::Unplanned);
        let o = overlay(&g, &[done]);
        assert_eq!(
            o["impl/w.checkout.system.pays"].verdict,
            Some(DesignStatus::Bound)
        );
    }

    // frob:tests crates/frob-ledger/src/design.rs::manual_row_verdict
    // frob:tests crates/frob-ledger/src/design.rs::row_anchor_parts
    // frob:tests crates/frob-ledger/src/design.rs::manual_row_verdicts
    #[test]
    fn a_passed_attestation_on_an_implementing_or_ancestor_ticket_passes_the_manual_row() {
        let g = DesignGraph::from_json(GRAPH).expect("graph");
        let row = "impl/w.checkout.system.shows/verified_by[0]";
        assert_eq!(
            row_anchor_parts(row),
            Some(("impl/w.checkout.system.shows", 0))
        );
        assert_eq!(row_anchor_parts("impl/x/verified_by[a]"), None);
        assert_eq!(row_anchor_parts("impl/x"), None);
        let tid = id();
        let facts = |outcome| TicketFacts {
            id: tid,
            category: Category::Done,
            outcome,
        };
        let on = |link: &str, outcome| vec![(facts(outcome), vec![link.to_owned()])];
        let passed = vec![(tid, vec![row.to_owned()])];
        let verdict =
            |links: &[(TicketFacts, Vec<String>)], p, r| manual_row_verdict(&g, links, p, r);
        let own = on("design:impl/w.checkout.system.shows", Some(Outcome::Done));
        let ancestor = on("design:goal/w.c.place", Some(Outcome::Done));
        let dead = on(
            "design:impl/w.checkout.system.shows",
            Some(Outcome::WontFix),
        );
        let sibling = on("design:impl/w.checkout.system.pays", Some(Outcome::Done));
        assert_eq!(verdict(&own, &passed, row), RowVerdict::Pass);
        assert_eq!(verdict(&ancestor, &passed, row), RowVerdict::Pass);
        assert_eq!(verdict(&dead, &passed, row), RowVerdict::NotRun);
        assert_eq!(verdict(&sibling, &passed, row), RowVerdict::NotRun);
        assert_eq!(verdict(&own, &[], row), RowVerdict::NotRun);
        let other = vec![(
            tid,
            vec!["impl/w.checkout.system.shows/verified_by[1]".to_owned()],
        )];
        assert_eq!(verdict(&own, &other, row), RowVerdict::NotRun);
        // a clause index the entity lacks, or one that is a test row, is never a manual row
        for not_manual in [
            "impl/w.checkout.system.shows/verified_by[1]",
            "impl/w.checkout.system.pays/verified_by[0]",
        ] {
            let p = vec![(tid, vec![not_manual.to_owned()])];
            assert_eq!(
                manual_row_verdict(&g, &own, &p, not_manual),
                RowVerdict::NotRun
            );
        }
        let all = manual_row_verdicts(&g, &own, &passed);
        assert_eq!(all, vec![(row.to_owned(), RowVerdict::Pass)]);
        assert_eq!(
            manual_row_verdicts(&g, &own, &[]),
            vec![(row.to_owned(), RowVerdict::NotRun)]
        );
        let unknown = "impl/w.nope/verified_by[0]";
        let p2 = vec![(tid, vec![unknown.to_owned()])];
        assert_eq!(verdict(&own, &p2, unknown), RowVerdict::NotRun);
    }

    // frob:tests crates/frob-ledger/src/design.rs::DesignStatus.as_str
    // frob:tests crates/frob-ledger/src/design.rs::Overlay.as_str
    // frob:tests crates/frob-ledger/src/design.rs::link_of
    // frob:tests crates/frob-ledger/src/design.rs::DesignGraph.requires_of
    #[test]
    fn words_and_links_render() {
        assert_eq!(DesignStatus::Declared.as_str(), "declared");
        assert_eq!(DesignStatus::Bound.as_str(), "bound");
        assert_eq!(DesignStatus::Covered.as_str(), "covered");
        assert_eq!(Overlay::Unplanned.as_str(), "unplanned");
        assert_eq!(Overlay::Planned.as_str(), "planned");
        assert_eq!(Overlay::InProgress.as_str(), "in-progress");
        assert_eq!(Overlay::Done.as_str(), "done");
        assert_eq!(link_of("goal/x"), format!("{LINK_PREFIX}goal/x"));
        let g = DesignGraph::from_json(GRAPH).unwrap();
        assert!(g.requires_of("goal/none").is_empty());
    }
}
