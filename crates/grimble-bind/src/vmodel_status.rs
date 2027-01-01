//! The vmodel v2 slice 1 report: node states over the v1 levels and the planning items, the
//! coverage rows per need, and the Advisory VMOD001 and VMOD004 findings (vmodel-v2.md 2.3, 5.1, 9.2).
//!
//! Read only. Evidence resolution comes from the binding's clause results, which are computed over
//! the whole walk: `[check] exclude` limits which `.grmb` files are scanned for nodes, never which
//! files can be cited as evidence or ref targets.

// frob:ticket 01M9TZGEY7ZJRXXGXZ6E5P92HT

use std::collections::{BTreeMap, BTreeSet};

use grimble_model::ModelFiles;
use grimble_model::ast::{ClauseKind, EntityKind, LinkKind};
use grimble_model::model::{Index, load_roots};
use grimble_model::plan_index::PlanModel;
use grimble_model::text::canonical_level;

use crate::Binding;
use crate::relation::ClauseResult;
use crate::types::Role;

/// The evidence state of one item or one node, ordered weakest first (vmodel-v2.md 2.3).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EvState {
    /// No evidence, or a target that resolves to nothing.
    Missing,
    /// The target resolves to a stub case.
    Stub,
    /// A `planned` marker is the evidence: a stated debt.
    Planned,
    /// The digest changed since it was bound (no digest source exists in slice 1).
    Stale,
    /// The target resolves to a real test unit, a non-stub case or a ref target; never recorded as run.
    Bound,
    /// Bound and a recorded passing result exists (no record source exists in slice 1).
    Verified,
}

impl EvState {
    /// The state as the design spells it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Stub => "stub",
            Self::Planned => "planned",
            Self::Stale => "stale",
            Self::Bound => "bound",
            Self::Verified => "verified",
        }
    }
}

/// The verdict of one proposition (a claim, a flow or a boundary) as the vmodel graph reads it.
///
/// A requirement that a proposition `satisfies` reads this as one evidence item (language-v2.md 11,
/// slice L8): `Holds` is `bound`, anything else is `missing`. `Holds` is never a default: a
/// proposition the caller gave no verdict for reads as `Unresolved` (unknown fails closed).
// frob:ticket 01MA5HBXZBJK5ZEJETHGRXQBD6
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PropVerdict {
    /// The proposition holds.
    Holds,
    /// The proposition is refuted; the text carries the witness.
    Refuted(String),
    /// The model cannot decide it; the text gives the reason.
    Unresolved(String),
}

impl PropVerdict {
    /// Fold two verdicts on the same proposition (a claim with several clauses): the worse one wins,
    /// `Refuted` over `Unresolved` over `Holds`.
    #[must_use]
    pub fn join(self, other: Self) -> Self {
        match (self, other) {
            (Self::Refuted(m), _) | (_, Self::Refuted(m)) => Self::Refuted(m),
            (Self::Unresolved(m), _) | (_, Self::Unresolved(m)) => Self::Unresolved(m),
            (Self::Holds, Self::Holds) => Self::Holds,
        }
    }

    /// The evidence state the vmodel graph gives this verdict: `bound` only for a proposition that
    /// holds. No passing-run source exists, so nothing here is `verified`.
    pub const fn state(&self) -> EvState {
        match self {
            Self::Holds => EvState::Bound,
            Self::Refuted(_) | Self::Unresolved(_) => EvState::Missing,
        }
    }

    /// The verdict as a word for the evidence item.
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Holds => "holds",
            Self::Refuted(_) => "refuted",
            Self::Unresolved(_) => "unresolved",
        }
    }
}

impl From<&grimble_model::claim::Verdict> for PropVerdict {
    fn from(v: &grimble_model::claim::Verdict) -> Self {
        use grimble_model::claim::Verdict;
        match v {
            Verdict::Satisfied => Self::Holds,
            Verdict::Refuted(m) => Self::Refuted(m.clone()),
            Verdict::Unresolved(m) => Self::Unresolved(m.clone()),
        }
    }
}

/// The verdicts of the propositions, keyed by item anchor (`claim/NAME`, `flow/NAME`,
/// `boundary/NAME`, the full dotted name).
pub type Verdicts = BTreeMap<String, PropVerdict>;

/// Record `verdict` for `anchor`, folding it into one already recorded (see [`PropVerdict::join`]).
pub fn record_verdict(verdicts: &mut Verdicts, anchor: &str, verdict: PropVerdict) {
    let next = match verdicts.remove(anchor) {
        Some(old) => old.join(verdict),
        None => verdict,
    };
    verdicts.insert(anchor.to_owned(), next);
}

/// The `kind/name` item anchor a finding anchor belongs to (`claim/c/never` and `claim/c|e1` are
/// `claim/c`).
fn entity_anchor(anchor: &str) -> String {
    let head = anchor.split('|').next().unwrap_or(anchor);
    head.splitn(3, '/').take(2).collect::<Vec<_>>().join("/")
}

/// The verdict of every claim, flow and boundary, from the checks the run already made (language-v2.md
/// L8): the model checker's [`grimble_model::PropFacts`] and the binding's `CLAIM*` and `FLOW*`
/// findings, folded with [`record_verdict`].
///
/// A proposition `Holds` only when it was decided and nothing refutes it: the model checker judged it
/// `Satisfied`, and when a code rule also decides it (`deferred`), that rule was evaluated on this
/// model. A finding on it makes it `Refuted` (an Unresolved finding makes it `Unresolved`); one the
/// checks never reached has no entry, which the status view reads as `Unresolved` (unknown fails
/// closed). A boundary reads the verdict of the flow it acts on.
// frob:ticket 01MA5M8VXEHXEYQ8R45PZG4K9H
// frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
#[must_use]
pub fn derive_verdicts(facts: &grimble_model::PropFacts, binding: &Binding) -> Verdicts {
    let mut out = Verdicts::new();
    for (anchor, v) in &facts.verdicts {
        record_verdict(&mut out, anchor, PropVerdict::from(v));
    }
    for (anchor, rule) in &facts.deferred {
        let evaluated = binding.subjects.get(rule).is_some_and(|n| *n > 0)
            && !binding.not_applicable.contains_key(rule);
        if !evaluated {
            let why = format!("{rule} was not evaluated on this model, so nothing decided it");
            if let Some(parent) = grimble_model::member_parent(anchor) {
                record_verdict(&mut out, parent, PropVerdict::Unresolved(why.clone()));
            }
            record_verdict(&mut out, anchor, PropVerdict::Unresolved(why));
        }
    }
    for f in &binding.findings {
        if !(f.rule.starts_with("CLAIM") || f.rule.starts_with("FLOW")) {
            continue;
        }
        let verdict = if f.severity == gob_rules::Severity::Unresolved {
            PropVerdict::Unresolved(format!("{}: {}", f.rule, f.message))
        } else {
            PropVerdict::Refuted(format!("{}: {}", f.rule, f.message))
        };
        record_verdict(&mut out, &entity_anchor(&f.anchor), verdict.clone());
        // frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
        // a member of a `where` claim speaks for the claim too: the claim is the conjunction of its members (Q2)
        if let Some(parent) = grimble_model::member_parent(&f.anchor) {
            record_verdict(&mut out, parent, verdict);
        }
    }
    for (boundary, flow) in &facts.boundary_flows {
        let v = out.get(flow).cloned().unwrap_or_else(|| {
            PropVerdict::Unresolved(format!("`{flow}` it acts on was not judged"))
        });
        record_verdict(&mut out, boundary, v);
    }
    out
}

/// The report grouping of a level (vmodel-v2.md 2.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// `requirements`, or a planning goal.
    Need,
    /// `requirement_spec`, `system_spec`, or a planning scenario.
    Requirement,
    /// `system_design`, `component_design`, or a planning impl.
    Design,
}

impl Kind {
    /// The kind word.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Need => "need",
            Self::Requirement => "requirement",
            Self::Design => "design",
        }
    }
}

/// The authored status of a node; slice 1 has no `status` clause, so every node takes the default.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeStatus {
    /// Well-formedness only: no VMOD finding.
    Draft,
    /// Checked.
    Accepted,
    /// Readable, never reported.
    Retired,
}

impl NodeStatus {
    /// Parse `[vmodel] default_status`; anything else is `None`.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "draft" => Some(Self::Draft),
            "accepted" => Some(Self::Accepted),
            "retired" => Some(Self::Retired),
            _ => None,
        }
    }

    /// The status word.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Accepted => "accepted",
            Self::Retired => "retired",
        }
    }
}

/// A `// planned:` marker on an evidence clause (vmodel-v2.md 3.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marker {
    /// The reason text after `planned:`, with any `ticket=` token removed.
    pub reason: String,
    /// The `ticket=ID` value, when written.
    pub ticket: Option<String>,
}

/// One evidence item of a node and its state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvItem {
    /// The selector or ref as written.
    pub item: String,
    /// Its state (a stale marker leaves the resolved state, see `marker`).
    pub state: EvState,
    /// The `planned` marker on the clause, if any.
    pub marker: Option<Marker>,
    /// What the target resolves to, ignoring any marker.
    pub resolved: EvState,
    /// With `[[evidence.runner]]` declared, the runners whose cases this clause covers, one counted
    /// item each (evidence-strength.md 4.2); empty for a test unit, a ref or when none is declared.
    // frob:ticket 01MB783XW4BFCTK0GFCN1678V2
    pub runners: Vec<String>,
}

/// What an owner owes: its V-model level, the paired test level and the reach level an evidence
/// item must have to count for it (evidence-strength.md 2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owed {
    /// The V-model level the owner reads as (`requirements` .. `component_design`).
    pub level: &'static str,
    /// The paired test level (`customer_test` .. `component_unit_test`).
    pub test_level: &'static str,
    /// The reach level its evidence must have: `none` (owes nothing of its own), `acceptance`,
    /// `system`, `subsystem` or `component`.
    pub reach: &'static str,
}

/// What an owner at the V-model level `level` owes; `None` for a level that is not one of the five.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
pub fn owed_at(level: &str) -> Option<Owed> {
    let (level, test_level, reach) = match canonical_level(level) {
        "requirements" => ("requirements", "customer_test", "none"),
        "requirement_spec" => ("requirement_spec", "customer_test_plan", "acceptance"),
        "system_spec" => ("system_spec", "system_integration_test_plan", "system"),
        "system_design" => (
            "system_design",
            "subsystem_integration_test_plan",
            "subsystem",
        ),
        "component_design" => ("component_design", "component_unit_test", "component"),
        _ => return None,
    };
    Some(Owed {
        level,
        test_level,
        reach,
    })
}

/// One node of the checked graph.
#[derive(Clone, Debug)]
pub struct VNode {
    /// The node id (vmodel full name, or planning anchor).
    pub id: String,
    /// `vmodel` or `planning`.
    pub origin: &'static str,
    /// The v1 level, or `goal`, `scenario`, `impl`, `page`, `waypoint`, `flow`, `contract`.
    pub level: String,
    /// What the node owes as an owner (evidence-strength.md 2.1).
    pub owed: Owed,
    /// The report grouping.
    pub kind: Kind,
    /// The status it is read as.
    pub status: NodeStatus,
    /// The nodes it satisfies (or realizes).
    pub parents: Vec<String>,
    /// The nodes that satisfy it.
    pub children: Vec<String>,
    /// Its own evidence.
    pub evidence: Vec<EvItem>,
    /// The weakest own evidence state; `None` with no own evidence.
    pub own: Option<EvState>,
    /// The weakest state among its children; `None` with no children.
    pub children_state: Option<EvState>,
    /// The node state: the weakest of own and children; `missing` with neither.
    pub state: EvState,
    /// True when it has no own evidence and takes its children's state.
    pub via_children: bool,
    /// The file declaring it.
    pub file: String,
}

/// One Advisory finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VFinding {
    /// `VMOD001`, `VMOD004`, `VMOD013` or `VMOD020`.
    pub rule: &'static str,
    /// The node.
    pub node: String,
    /// The message.
    pub message: String,
}

/// The coverage row of one need.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NeedRow {
    /// The need.
    pub need: String,
    /// Requirements under it, through nesting.
    pub reqs: usize,
    /// Requirements that are not draft.
    pub specified: usize,
    /// Requirements with a design under them.
    pub designed: usize,
    /// Requirements with a component whose own evidence is bound.
    pub built: usize,
    /// Requirements at `bound` or stronger.
    pub bound: usize,
    /// Requirements at `verified`.
    pub verified: usize,
    /// Requirements in each state, keyed by the state word.
    pub by_state: BTreeMap<&'static str, usize>,
    /// Requirements with no own evidence.
    pub via_children: usize,
}

/// The whole report.
#[derive(Clone, Debug, Default)]
pub struct VReport {
    /// Every node, by id.
    pub nodes: Vec<VNode>,
    /// One row per need.
    pub needs: Vec<NeedRow>,
    /// Advisory findings, by node.
    pub findings: Vec<VFinding>,
    /// With narrowing off: every node that would change state if `narrow_via_children` were on.
    pub flips: Vec<Flip>,
}

/// A node whose state would change under `[vmodel] narrow_via_children`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flip {
    /// The node.
    pub node: String,
    /// Its state now.
    pub from: EvState,
    /// Its state with narrowing on.
    pub to: EvState,
}

/// What the report reads from outside the model.
pub struct VInput<'a> {
    /// The scanned `.grmb` files (honouring `[check] exclude`).
    pub model: &'a ModelFiles,
    /// The binding computed over the unexcluded walk.
    pub binding: &'a Binding,
    /// Every walked path (unexcluded), for case directories.
    pub walk: &'a BTreeSet<String>,
    /// Reads a repo-relative file (an `expect.toml`).
    pub read: &'a dyn Fn(&str) -> Option<String>,
    /// `[vmodel] default_status`.
    pub default_status: NodeStatus,
    /// `[vmodel] task_id_pattern`: a regex a whole `ticket=` value may match besides a ticket id.
    pub task_id_pattern: Option<&'a str>,
    /// `[vmodel] narrow_via_children`: only a `requirements`-level owner takes its children's
    /// state; any other node with no evidence of its own is `missing` (evidence-strength.md slice 6b).
    pub narrow_via_children: bool,
    /// The verdicts of the claims, flows and boundaries that `satisfies` a requirement. A proposition
    /// with no entry reads as `Unresolved`, never as holding.
    pub verdicts: &'a Verdicts,
    /// `[[evidence.runner]]` of `grimble.toml`: `None` when none is declared, so any non-stub case
    /// counts; `Some` counts only the cases a runner selects (see [`crate::runner::load`]).
    // frob:ticket 01MB783XW4BFCTK0GFCN1678V2
    pub runners: Option<&'a [crate::runner::RunnerDecl]>,
}

/// Check a `[vmodel] task_id_pattern` value; the error names what is wrong with the regex.
///
/// # Errors
///
/// The regex error text for a pattern that does not compile.
// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
pub fn check_task_id_pattern(pattern: &str) -> Result<(), String> {
    regex::Regex::new(pattern)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// The severity of a finding rule at the check, land and release gates (vmodel-v2.md 3.2). The rule
/// macro has no entry for these ids, so `status --view vmodel` reports them as advisory and shows this.
// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
pub const fn gates(rule: &str) -> [&'static str; 3] {
    match rule.as_bytes() {
        b"VMOD001" => ["advisory", "error-if-new", "error"],
        b"VMOD004" => ["advisory", "error-if-new", "error-unless-waived"],
        b"VMOD013" => ["warn", "error-if-diff-made-it-resolve", "error"],
        _ => ["advisory", "advisory", "warn"],
    }
}

/// True when `id` has the shape of a ticket id: 26 Crockford base32 characters.
fn is_ticket_id(id: &str) -> bool {
    id.len() == 26
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b.is_ascii_uppercase() && !b"ILOU".contains(&b)))
}

fn kind_of_level(level: &str) -> Option<Kind> {
    match canonical_level(level) {
        "requirements" => Some(Kind::Need),
        "requirement_spec" | "system_spec" => Some(Kind::Requirement),
        "system_design" | "component_design" => Some(Kind::Design),
        _ => None,
    }
}

/// The `// planned:` marker on the clause's line or the line before, parsed.
// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
pub fn planned_marker(text: &str, start: usize, end: usize) -> Option<Marker> {
    let trailing = text
        .get(end.min(text.len())..)
        .and_then(|t| t.split('\n').next())
        .unwrap_or("");
    let before = text.get(..start.min(text.len()))?;
    // The clause's own line start, then the line above it.
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let (head, own) = before.split_at(line_start);
    let prev = head
        .strip_suffix('\n')
        .unwrap_or(head)
        .rsplit('\n')
        .next()
        .unwrap_or("")
        .trim_start();
    let body = after_planned(trailing)
        .or(prev.strip_prefix("// planned:"))
        .or(after_planned(own))?;
    Some(marker_of(body))
}

/// The text after the first `// planned:` in `line`, if it has one.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn after_planned(line: &str) -> Option<&str> {
    line.split_once("// planned:").map(|(_, r)| r)
}

/// A marker body read as its reason words and its `ticket=` value.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn marker_of(body: &str) -> Marker {
    let mut ticket = None;
    let mut words = Vec::new();
    for w in body.split_whitespace() {
        if let Some(v) = w.strip_prefix("ticket=") {
            ticket = Some(v.trim_end_matches([',', '.', ';']).to_owned());
        } else {
            words.push(w);
        }
    }
    Marker {
        reason: words.join(" "),
        ticket,
    }
}

/// The `expect.toml` a matched path belongs to: the file itself, or the one beside it.
// frob:ticket 01M9WV4WN6QYQ4NT1TKQBERC9K
pub(crate) fn expect_of(path: &str) -> String {
    if path == "expect.toml" || path.ends_with("/expect.toml") {
        return path.to_owned();
    }
    match path.rsplit_once('/') {
        Some((dir, _)) if !dir.is_empty() => format!("{dir}/expect.toml"),
        _ => "expect.toml".to_owned(),
    }
}

/// The case directory a selector names as a bare literal path (`cases/a`, `cases/a/`), as the
/// `expect.toml` inside it. A glob or a `::` selector is never read as a directory.
// frob:ticket 01M9WV4WN6QYQ4NT1TKQBERC9K
pub(crate) fn bare_dir_expect(cr: &ClauseResult) -> Option<String> {
    let text = cr.clause.selector_text.as_deref()?.trim().trim_matches('"');
    let dir = text.trim_end_matches('/');
    if dir.is_empty() || dir.contains(|c| "*?[]{}!&|()".contains(c)) || dir.contains("::") {
        return None;
    }
    Some(format!("{dir}/expect.toml"))
}

/// Whether the `expect.toml` at `expect` marks a stub case: `Some(true)` for a stub, `Some(false)`
/// for a real case, `None` when no such file is in the walk.
// frob:ticket 01M9WV4WN6QYQ4NT1TKQBERC9K
fn expect_is_stub(expect: &str, input: &VInput<'_>) -> Option<bool> {
    if !input.walk.contains(expect) {
        return None;
    }
    let text = (input.read)(expect)?;
    let stub = toml::from_str::<toml::Table>(&text)
        .ok()
        .and_then(|t| {
            t.get("status")
                .and_then(|s| s.as_str())
                .map(|s| s == "stub")
        })
        .unwrap_or(false);
    Some(stub)
}

/// The resolution state of one clause result, before any `planned` marker.
// frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
fn resolved_state(cr: &ClauseResult, input: &VInput<'_>) -> EvState {
    if cr.clause.selector.is_none() {
        return ref_state(cr);
    }
    selector_state(cr, input)
}

/// A ref or evidence ref: a document anchor or a code unit.
// frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
fn ref_state(cr: &ClauseResult) -> EvState {
    if cr.lo() >= 1 {
        EvState::Bound
    } else {
        EvState::Missing
    }
}

/// A selector clause: bound by a test unit, or by a real (non-stub) case path.
// frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
fn selector_state(cr: &ClauseResult, input: &VInput<'_>) -> EvState {
    if has_test_unit(cr) {
        return EvState::Bound;
    }
    case_path_state(cr, input)
}

/// True when a test unit that counts (it asserts; evidence-strength.md 4) is among the clause's must-matches.
// frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
fn has_test_unit(cr: &ClauseResult) -> bool {
    cr.counting_hits().next().is_some()
}

/// The cases a clause covers as evidence: the distinct `expect.toml` files found in the walk, with
/// their stub flag, judged against the declared runners.
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
fn clause_cases(cr: &ClauseResult, input: &VInput<'_>) -> crate::runner::CaseEvidence {
    let expects: BTreeSet<String> = cr
        .paths
        .iter()
        .map(|p| expect_of(p))
        .chain(bare_dir_expect(cr))
        .collect();
    let cases: Vec<(String, bool)> = expects
        .into_iter()
        .filter_map(|e| expect_is_stub(&e, input).map(|stub| (e, stub)))
        .collect();
    crate::runner::judge(input.runners, &cases)
}

/// The state a clause's cases give: `missing` when it covers none or, with runners declared, one no
/// runner selects (uncounted); else the weakest of the distinct case directories it covers (`stub`
/// when any is a stub, `bound` when all are real). A bare directory path (`cases/a`) is a case when
/// `cases/a/expect.toml` exists.
// frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
// frob:ticket 01M9WV4WN6QYQ4NT1TKQBERC9K
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
fn case_path_state(cr: &ClauseResult, input: &VInput<'_>) -> EvState {
    let ev = clause_cases(cr, input);
    if ev.none || ev.unselected {
        EvState::Missing
    } else if ev.stubbed {
        EvState::Stub
    } else {
        EvState::Bound
    }
}

fn clause_label(cr: &ClauseResult) -> String {
    cr.clause
        .selector_text
        .clone()
        .or_else(|| cr.clause.symref.clone())
        .unwrap_or_else(|| cr.clause.anchor.clone())
}

fn weakest(states: impl Iterator<Item = EvState>) -> Option<EvState> {
    states.min()
}

struct Builder<'a> {
    input: &'a VInput<'a>,
    nodes: BTreeMap<String, VNode>,
    by_entity: BTreeMap<&'a str, Vec<&'a ClauseResult>>,
}

impl Builder<'_> {
    // frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
    // frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
    fn evidence_of(&self, entity: &str, roles: &[Role]) -> Vec<EvItem> {
        self.evidence_where(entity, roles, &|_| true)
    }

    /// The evidence of `entity` in `roles` whose clause anchor `keep` accepts: an impl and its
    /// waypoints share one bound item, and each owner reads only its own clauses.
    // frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
    // frob:ticket 01MB783XW4BFCTK0GFCN1678V2
    fn evidence_where(
        &self,
        entity: &str,
        roles: &[Role],
        keep: &dyn Fn(&str) -> bool,
    ) -> Vec<EvItem> {
        let mut out = Vec::new();
        for cr in self.by_entity.get(entity).into_iter().flatten() {
            if !roles.contains(&cr.clause.role) || !keep(&cr.clause.anchor) {
                continue;
            }
            let resolved = resolved_state(cr, self.input);
            let text = self.input.model.files.get(&cr.clause.file);
            let marker = text.and_then(|b| {
                std::str::from_utf8(b)
                    .ok()
                    .and_then(|t| planned_marker(t, cr.clause.span.start, cr.clause.span.end))
            });
            // A marker on a target that now resolves to `bound` is stale: the evidence is real
            // (VMOD013). On a stub or a missing target it is the stated debt, `planned`.
            let state = if marker.is_some() && resolved != EvState::Bound {
                EvState::Planned
            } else {
                resolved
            };
            let runners = if cr.clause.selector.is_some() && !has_test_unit(cr) {
                let ev = clause_cases(cr, self.input);
                if ev.counts() {
                    ev.items.into_iter().map(|i| i.unit).collect()
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            };
            out.push(EvItem {
                item: clause_label(cr),
                state,
                marker,
                resolved,
                runners,
            });
        }
        out
    }

    fn add(&mut self, node: VNode) {
        self.nodes.entry(node.id.clone()).or_insert(node);
    }

    fn link(&mut self, child: &str, parent: &str) {
        if child == parent || !self.nodes.contains_key(child) || !self.nodes.contains_key(parent) {
            return;
        }
        let c = self.nodes.get_mut(child).expect("checked");
        if !c.parents.iter().any(|p| p == parent) {
            c.parents.push(parent.to_owned());
        }
        let p = self.nodes.get_mut(parent).expect("checked");
        if !p.children.iter().any(|x| x == child) {
            p.children.push(child.to_owned());
        }
    }
}

/// True when `n` may take its children's state with no evidence of its own under narrowing: only a
/// `requirements`-level owner does (evidence-strength.md slice 6b).
// frob:ticket 01MA546EEC2WNJP572DX5JAHSV
fn takes_children(n: &VNode) -> bool {
    n.owed.level == "requirements"
}

/// Resolve the state of `id`, memoised; a cycle contributes nothing on its second visit.
fn settle(
    id: &str,
    nodes: &BTreeMap<String, VNode>,
    memo: &mut BTreeMap<String, EvState>,
    open: &mut BTreeSet<String>,
    narrow: bool,
) -> EvState {
    if let Some(s) = memo.get(id) {
        return *s;
    }
    let n = &nodes[id];
    open.insert(id.to_owned());
    let mut kids: Vec<EvState> = Vec::new();
    for c in &n.children {
        if !open.contains(c) {
            kids.push(settle(c, nodes, memo, open, narrow));
        }
    }
    open.remove(id);
    let own = weakest(n.evidence.iter().map(|e| e.state));
    let state = match (own, weakest(kids.into_iter())) {
        (Some(a), Some(b)) => a.min(b),
        (None, Some(_)) if narrow && !takes_children(n) => EvState::Missing,
        (Some(a), None) | (None, Some(a)) => a,
        (None, None) => EvState::Missing,
    };
    memo.insert(id.to_owned(), state);
    state
}

/// Every node reachable below `id` through children.
fn descendants<'n>(id: &str, nodes: &'n BTreeMap<String, VNode>) -> Vec<&'n VNode> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![id.to_owned()];
    let mut out = Vec::new();
    while let Some(at) = stack.pop() {
        for c in &nodes[&at].children {
            if seen.insert(c.clone()) {
                out.push(&nodes[c]);
                stack.push(c.clone());
            }
        }
    }
    out
}

/// Build the report: nodes and edges from the scanned model, evidence from the binding.
// frob:ticket 01M9TZGEY7ZJRXXGXZ6E5P92HT
// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
pub fn report(input: &VInput<'_>) -> VReport {
    let mut by_entity: BTreeMap<&str, Vec<&ClauseResult>> = BTreeMap::new();
    for cr in &input.binding.clauses {
        by_entity.entry(cr.entity.as_str()).or_default().push(cr);
    }
    let mut b = Builder {
        input,
        nodes: BTreeMap::new(),
        by_entity,
    };
    let roots = load_roots(input.model);
    let mut satisfies: Vec<(String, String)> = Vec::new();
    for root in &roots {
        let idx = Index::build(root);
        collect_vmodel(&mut b, root, &idx, &mut satisfies);
        collect_planning(&mut b, root, &idx, &mut satisfies);
        collect_architecture(&mut b, root, &idx);
        collect_propositions(&mut b, root, &idx, &mut satisfies);
    }
    for (child, parent) in &satisfies {
        b.link(child, parent);
    }
    let nodes = b.nodes;
    let mut memo = BTreeMap::new();
    let ids: Vec<String> = nodes.keys().cloned().collect();
    for id in &ids {
        settle(
            id,
            &nodes,
            &mut memo,
            &mut BTreeSet::new(),
            input.narrow_via_children,
        );
    }
    let flips = if input.narrow_via_children {
        Vec::new()
    } else {
        let mut narrowed = BTreeMap::new();
        for id in &ids {
            settle(id, &nodes, &mut narrowed, &mut BTreeSet::new(), true);
        }
        ids.iter()
            .filter(|id| memo[*id] != narrowed[*id])
            .map(|id| Flip {
                node: id.clone(),
                from: memo[id],
                to: narrowed[id],
            })
            .collect()
    };
    let mut nodes = nodes;
    for (id, n) in &mut nodes {
        n.own = weakest(n.evidence.iter().map(|e| e.state));
        n.state = memo[id];
    }
    let states: BTreeMap<String, EvState> =
        nodes.iter().map(|(k, n)| (k.clone(), n.state)).collect();
    for n in nodes.values_mut() {
        n.children_state = weakest(n.children.iter().filter_map(|c| states.get(c).copied()));
        n.via_children = n.own.is_none()
            && n.children_state.is_some()
            && (!input.narrow_via_children || takes_children(n));
        n.parents.sort();
        n.children.sort();
    }
    let findings = findings(&nodes, input.task_id_pattern);
    let needs = need_rows(&nodes);
    VReport {
        nodes: nodes.into_values().collect(),
        needs,
        findings,
        flips,
    }
}

// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn collect_vmodel(
    b: &mut Builder<'_>,
    root: &grimble_model::model::LoadedRoot,
    idx: &Index<'_>,
    satisfies: &mut Vec<(String, String)>,
) {
    // Group by full name so an `extend` part adds to its entity.
    type Slot = (Option<Kind>, Option<String>, bool, usize);
    let mut kinds: BTreeMap<&str, Slot> = BTreeMap::new();
    for rec in &idx.entities {
        if rec.entity.kind != EntityKind::Vmodel {
            continue;
        }
        let slot = kinds
            .entry(rec.full.as_str())
            .or_insert((None, None, false, rec.file));
        slot.2 |= rec.entity.vmodel_kind() == Some("artifact");
        if let Some(l) = rec.entity.vmodel_level() {
            slot.0 = kind_of_level(&l.text);
            slot.1 = Some(canonical_level(&l.text).to_owned());
        }
    }
    for (full, (kind, level, artifact, file)) in &kinds {
        let (Some(kind), Some(level), true) = (kind, level, artifact) else {
            continue;
        };
        let anchor = format!("vmodel/{full}");
        let evidence = b.evidence_of(&anchor, &[Role::Evidence, Role::Ref]);
        let Some(owed) = owed_at(level) else {
            continue;
        };
        b.add(VNode {
            id: (*full).to_owned(),
            origin: "vmodel",
            level: level.clone(),
            owed,
            kind: *kind,
            status: b.input.default_status,
            parents: Vec::new(),
            children: Vec::new(),
            evidence,
            own: None,
            children_state: None,
            state: EvState::Missing,
            via_children: false,
            file: root.files[*file].parsed.path.clone(),
        });
    }
    for rec in &idx.entities {
        if rec.entity.kind != EntityKind::Vmodel {
            continue;
        }
        for c in &rec.entity.clauses {
            if let ClauseKind::Link(l) = &c.kind
                && l.kind == LinkKind::Satisfies
                && let Some(r) = idx.resolve(&rec.ctx, &l.target)
            {
                satisfies.push((rec.full.clone(), idx.entities[r.rec].full.clone()));
            }
        }
    }
}

/// A planning-origin node with no edges yet and no settled state.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn planning_node(
    b: &Builder<'_>,
    id: String,
    level: &str,
    (kind, owed): (Kind, Owed),
    evidence: Vec<EvItem>,
    file: String,
) -> VNode {
    VNode {
        id,
        origin: "planning",
        level: level.to_owned(),
        owed,
        kind,
        status: b.input.default_status,
        parents: Vec::new(),
        children: Vec::new(),
        evidence,
        own: None,
        children_state: None,
        state: EvState::Missing,
        via_children: false,
        file,
    }
}

/// The report kind and the owed level of a planning node; `None` for an item that owns nothing.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn planning_owner(n: &grimble_model::plan_index::PlanNode) -> Option<(Kind, Owed)> {
    let kind = match n.kind {
        "goal" => Kind::Need,
        "scenario" => Kind::Requirement,
        "impl" | "page" => Kind::Design,
        _ => return None,
    };
    Some((kind, owed_at(crate::plan::planning_level(n)?)?))
}

/// True when a bound clause anchor belongs to a waypoint of a chain, not to the impl itself.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn is_waypoint_clause(anchor: &str) -> bool {
    anchor.contains("/wp[")
}

// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn collect_planning(
    b: &mut Builder<'_>,
    root: &grimble_model::model::LoadedRoot,
    idx: &Index<'_>,
    satisfies: &mut Vec<(String, String)>,
) {
    let plan = PlanModel::build(idx);
    for n in &plan.nodes {
        let Some(owner) = planning_owner(n) else {
            continue;
        };
        let mut evidence =
            b.evidence_where(&n.anchor, &[Role::VerifiedBy], &|a| !is_waypoint_clause(a));
        evidence.extend(n.planned_rows.iter().map(|r| EvItem {
            item: r.sel.text.trim().to_owned(),
            state: EvState::Planned,
            marker: None,
            resolved: EvState::Missing,
            runners: Vec::new(),
        }));
        let file = root.files[n.file].parsed.path.clone();
        let node = planning_node(b, n.anchor.clone(), n.kind, owner, evidence, file.clone());
        b.add(node);
        collect_waypoints(b, n, &file, satisfies);
    }
    for e in &plan.edges {
        // A nested goal refines its parent, an impl serves the page it is on: both read as nesting.
        if matches!(e.kind, "realizes" | "impl_of" | "refines" | "on_page") {
            satisfies.push((e.from.clone(), e.to.clone()));
        }
    }
}

/// The waypoints of the impl `n` that own an obligation or carry evidence, each a component-level
/// node under its impl. An outcome-map entry no clause of the waypoint names is a `missing` item, so
/// the waypoint, and the impl through it, cannot read stronger than its weakest entry.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn collect_waypoints(
    b: &mut Builder<'_>,
    n: &grimble_model::plan_index::PlanNode,
    file: &str,
    satisfies: &mut Vec<(String, String)>,
) {
    let Some(owed) = owed_at("component_design") else {
        return;
    };
    for w in &n.waypoints {
        if w.targets.is_empty() && w.clauses.is_empty() {
            continue;
        }
        let prefix = format!("{}/", w.anchor);
        let mut evidence =
            b.evidence_where(&n.anchor, &[Role::VerifiedBy], &|a| a.starts_with(&prefix));
        evidence.extend(unnamed_entries(n, w));
        let node = planning_node(
            b,
            w.anchor.clone(),
            "waypoint",
            (Kind::Design, owed),
            evidence,
            file.to_owned(),
        );
        b.add(node);
        satisfies.push((w.anchor.clone(), n.anchor.clone()));
    }
}

/// One `missing` item per outcome-map entry of `w` that no `verified_by ... for` of the waypoint names.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn unnamed_entries(
    n: &grimble_model::plan_index::PlanNode,
    w: &grimble_model::plan_index::PlanWaypoint,
) -> Vec<EvItem> {
    let step = n.impl_step.as_deref().unwrap_or("");
    let named = |v: &str| {
        w.clauses.iter().any(|c| {
            c.pair
                .as_ref()
                .and_then(grimble_model::plan_index::ClauseFor::pair_text)
                .is_some_and(|p| !step.is_empty() && crate::plan::pair_names(p, step, v))
        })
    };
    let short = step.split_once('/').map_or(step, |(_, f)| f);
    w.targets
        .iter()
        .filter(|v| !named(v))
        .map(|v| EvItem {
            item: format!("for {short}.{v}"),
            state: EvState::Missing,
            marker: None,
            resolved: EvState::Missing,
            runners: Vec::new(),
        })
        .collect()
}

/// Flows and contracts: `system_design`-level owners whose evidence must reach both ends (slice 6).
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn collect_architecture(
    b: &mut Builder<'_>,
    root: &grimble_model::model::LoadedRoot,
    idx: &Index<'_>,
) {
    let Some(owed) = owed_at("system_design") else {
        return;
    };
    for rec in &idx.entities {
        let word = match rec.entity.kind {
            EntityKind::Flow => "flow",
            EntityKind::Contract => "contract",
            _ => continue,
        };
        let anchor = format!("{word}/{}", rec.full);
        let evidence = b.evidence_of(&anchor, &[Role::Evidence]);
        let file = root.files[rec.file].parsed.path.clone();
        let node = planning_node(b, anchor, word, (Kind::Design, owed), evidence, file);
        b.add(node);
    }
}

/// The claims, flows and boundaries that `satisfies` a requirement artifact: each is a node under
/// that artifact whose one evidence item is the proposition's verdict. The node id is
/// `proof/ANCHOR`, so a flow's own evidence node (`flow/NAME`) is not touched.
// frob:ticket 01MA5HBXZBJK5ZEJETHGRXQBD6
fn collect_propositions(
    b: &mut Builder<'_>,
    root: &grimble_model::model::LoadedRoot,
    idx: &Index<'_>,
    satisfies: &mut Vec<(String, String)>,
) {
    let Some(owed) = owed_at("component_design") else {
        return;
    };
    for rec in &idx.entities {
        let word = match rec.entity.kind {
            EntityKind::Claim => "claim",
            EntityKind::Flow => "flow",
            EntityKind::Boundary => "boundary",
            _ => continue,
        };
        let anchor = format!("{word}/{}", rec.full);
        let id = format!("proof/{anchor}");
        for c in &rec.entity.clauses {
            let ClauseKind::Link(l) = &c.kind else {
                continue;
            };
            let Some(r) = idx.resolve(&rec.ctx, &l.target) else {
                continue;
            };
            if l.kind != LinkKind::Satisfies
                || idx.entities[r.rec].entity.kind != EntityKind::Vmodel
            {
                continue;
            }
            if !b.nodes.contains_key(&id) {
                let verdict = b.input.verdicts.get(&anchor).cloned().unwrap_or_else(|| {
                    PropVerdict::Unresolved("no verdict was supplied for it".to_owned())
                });
                let evidence = vec![EvItem {
                    item: format!("{word} {} {}", rec.full, verdict.word()),
                    state: verdict.state(),
                    marker: None,
                    resolved: verdict.state(),
                    runners: Vec::new(),
                }];
                let file = root.files[rec.file].parsed.path.clone();
                let mut node =
                    planning_node(b, id.clone(), word, (Kind::Design, owed), evidence, file);
                node.origin = "proof";
                b.add(node);
            }
            satisfies.push((id.clone(), idx.entities[r.rec].full.clone()));
        }
    }
}

/// VMOD013 (a marker whose target now resolves to `bound`) and VMOD020 (a marker that names no
/// ticket id or configured task id), over vmodel-origin nodes that are not retired. Both are
/// well-formedness checks, so a `draft` node is included.
// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
fn marker_findings(nodes: &BTreeMap<String, VNode>, task_ids: Option<&str>) -> Vec<VFinding> {
    let task = task_ids.and_then(|p| regex::Regex::new(&format!("^(?:{p})$")).ok());
    let names_a_task = |t: &str| is_ticket_id(t) || task.as_ref().is_some_and(|r| r.is_match(t));
    let mut out = Vec::new();
    for n in nodes.values() {
        if n.origin != "vmodel" || n.status == NodeStatus::Retired {
            continue;
        }
        for e in &n.evidence {
            let Some(m) = &e.marker else { continue };
            if e.resolved == EvState::Bound {
                out.push(VFinding {
                    rule: "VMOD013",
                    node: n.id.clone(),
                    message: format!(
                        "planned marker on `{}` of `{}` is stale: the target now resolves to bound evidence; remove the marker",
                        e.item, n.id
                    ),
                });
            } else if !m.ticket.as_deref().is_some_and(names_a_task) {
                out.push(VFinding {
                    rule: "VMOD020",
                    node: n.id.clone(),
                    message: format!(
                        "planned marker on `{}` of `{}` names no ticket id or configured task id (write `ticket=ID`)",
                        e.item, n.id
                    ),
                });
            }
        }
    }
    out
}

/// The findings over vmodel-origin nodes. Planning nodes are never reported here: an arm with no
/// `verified_by` is PLAN006's finding.
// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
fn findings(nodes: &BTreeMap<String, VNode>, task_ids: Option<&str>) -> Vec<VFinding> {
    let mut out = marker_findings(nodes, task_ids);
    let mut unmet_parents: BTreeSet<&str> = BTreeSet::new();
    let mut unmet: Vec<(&VNode, String)> = Vec::new();
    for n in nodes.values() {
        if n.origin != "vmodel" || n.status != NodeStatus::Accepted {
            continue;
        }
        let below = descendants(&n.id, nodes);
        let why = match n.kind {
            Kind::Need if !below.iter().any(|d| d.kind == Kind::Requirement) => {
                Some(format!("need `{}` has no requirement under it", n.id))
            }
            Kind::Requirement if n.evidence.is_empty() => {
                if !below.iter().any(|d| d.kind == Kind::Design) {
                    Some(format!(
                        "requirement `{}` has no design and no evidence of its own",
                        n.id
                    ))
                } else if !n.children.is_empty()
                    && n.children
                        .iter()
                        .all(|c| matches!(nodes[c].state, EvState::Missing | EvState::Stub))
                {
                    Some(format!(
                        "requirement `{}` has no evidence of its own and every child is stub or missing",
                        n.id
                    ))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(m) = why {
            unmet_parents.insert(n.id.as_str());
            unmet.push((n, m));
        }
    }
    for (n, m) in unmet {
        // A parent reported once covers its children.
        if n.parents.iter().any(|p| unmet_parents.contains(p.as_str())) {
            continue;
        }
        out.push(VFinding {
            rule: "VMOD001",
            node: n.id.clone(),
            message: m,
        });
    }
    for n in nodes.values() {
        if n.origin == "vmodel"
            && n.status == NodeStatus::Accepted
            && n.kind == Kind::Requirement
            && matches!(n.state, EvState::Missing | EvState::Stub | EvState::Stale)
        {
            out.push(VFinding {
                rule: "VMOD004",
                node: n.id.clone(),
                message: format!(
                    "requirement `{}` is {} (own: {}, children: {}){}",
                    n.id,
                    n.state.as_str(),
                    n.own.map_or("none", EvState::as_str),
                    n.children_state.map_or("none", EvState::as_str),
                    unmet_propositions(n, nodes),
                ),
            });
        }
    }
    out.sort_by(|a, b| (&a.node, a.rule).cmp(&(&b.node, b.rule)));
    out
}

/// The propositions under `n` that do not hold, as a message tail (`; claim x is unresolved`).
// frob:ticket 01MA5HBXZBJK5ZEJETHGRXQBD6
fn unmet_propositions(n: &VNode, nodes: &BTreeMap<String, VNode>) -> String {
    let named: Vec<String> = n
        .children
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|c| c.origin == "proof" && c.state < EvState::Bound)
        .filter_map(|c| c.evidence.first().map(|e| format!("`{}`", e.item)))
        .collect();
    if named.is_empty() {
        String::new()
    } else {
        format!("; satisfied by {}", named.join(", "))
    }
}

fn need_rows(nodes: &BTreeMap<String, VNode>) -> Vec<NeedRow> {
    let mut rows = Vec::new();
    for n in nodes.values().filter(|n| n.kind == Kind::Need) {
        let below = descendants(&n.id, nodes);
        let mut row = NeedRow {
            need: n.id.clone(),
            ..NeedRow::default()
        };
        for r in below.iter().filter(|d| d.kind == Kind::Requirement) {
            row.reqs += 1;
            if r.status != NodeStatus::Draft {
                row.specified += 1;
            }
            let under = descendants(&r.id, nodes);
            // A satisfying proposition is a verdict, not a component: it adds neither a design nor a build.
            let under: Vec<&VNode> = under.into_iter().filter(|d| d.origin != "proof").collect();
            if under.iter().any(|d| d.kind == Kind::Design) {
                row.designed += 1;
            }
            if under.iter().any(|d| {
                d.kind == Kind::Design
                    && d.level != "system_design"
                    && d.own.is_some_and(|s| s >= EvState::Bound)
            }) {
                row.built += 1;
            }
            if r.state >= EvState::Bound {
                row.bound += 1;
            }
            if r.state == EvState::Verified {
                row.verified += 1;
            }
            *row.by_state.entry(r.state.as_str()).or_default() += 1;
            if r.via_children {
                row.via_children += 1;
            }
        }
        rows.push(row);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/vmodel_status.rs::EvState.as_str
    #[test]
    fn each_evidence_state_has_its_design_spelling() {
        assert_eq!(EvState::as_str(EvState::Missing), "missing");
        assert_eq!(EvState::as_str(EvState::Stub), "stub");
        assert_eq!(EvState::as_str(EvState::Planned), "planned");
        assert_eq!(EvState::as_str(EvState::Stale), "stale");
        assert_eq!(EvState::as_str(EvState::Bound), "bound");
        assert_eq!(EvState::as_str(EvState::Verified), "verified");
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/vmodel_status.rs::Kind.as_str
    #[test]
    fn each_report_kind_has_its_word() {
        assert_eq!(Kind::as_str(Kind::Need), "need");
        assert_eq!(Kind::as_str(Kind::Requirement), "requirement");
        assert_eq!(Kind::as_str(Kind::Design), "design");
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/vmodel_status.rs::NodeStatus.as_str
    #[test]
    fn each_node_status_round_trips_its_word() {
        for s in [NodeStatus::Draft, NodeStatus::Accepted, NodeStatus::Retired] {
            assert_eq!(NodeStatus::parse(NodeStatus::as_str(s)), Some(s));
        }
        assert_eq!(NodeStatus::as_str(NodeStatus::Accepted), "accepted");
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/vmodel_status.rs::check_task_id_pattern
    #[test]
    fn a_task_id_pattern_must_compile() {
        assert_eq!(check_task_id_pattern(r"T-\d+"), Ok(()));
        let err = check_task_id_pattern("T-(").expect_err("unclosed group");
        assert!(!err.is_empty());
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/vmodel_status.rs::gates
    #[test]
    fn gates_name_the_check_land_and_release_severity() {
        assert_eq!(gates("VMOD001"), ["advisory", "error-if-new", "error"]);
        assert_eq!(
            gates("VMOD004"),
            ["advisory", "error-if-new", "error-unless-waived"]
        );
        assert_eq!(
            gates("VMOD013"),
            ["warn", "error-if-diff-made-it-resolve", "error"]
        );
        assert_eq!(gates("VMOD020"), ["advisory", "advisory", "warn"]);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/vmodel_status.rs::planned_marker
    #[test]
    fn a_trailing_planned_marker_is_read_with_its_ticket() {
        let trailing = "evidence tests \"a\" // planned: later ticket=01ABC.\n";
        let at = trailing.find("tests").expect("clause");
        let end = trailing.find(" //").expect("comment");
        let m = planned_marker(trailing, at, end).expect("marker");
        assert_eq!(m.reason, "later");
        assert_eq!(m.ticket.as_deref(), Some("01ABC"));
        assert_eq!(planned_marker("evidence tests \"c\"\n", 0, 18), None);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/vmodel_status.rs::planned_marker
    #[test]
    fn a_planned_marker_on_the_line_above_is_read() {
        let above = "  // planned: needs a rig\n  evidence tests \"b\"\n";
        let at = above.find("evidence").expect("clause");
        let m = planned_marker(above, at, above.len() - 1).expect("marker");
        assert_eq!(m.reason, "needs a rig");
        assert_eq!(m.ticket, None);
    }
}
