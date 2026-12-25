//! Design status and planning obligations (grmb-spec 12.8, 16.2): what the graph JSON adds.
//!
//! [`report`] reads the planning nodes of the model and the selector answers of the relation and
//! returns, per planning item, the `status`, `status_hi`, `level`, `plan` and `rollup` keys of the
//! sibling document, the planning edges, and the PLAN obligations. Nothing here runs tests: `covered`
//! means an evidence selector resolves, never that the evidence passed.

// frob:ticket 01M4FDBBXG990QVX35HERF5VCQ

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use grimble_model::plan_index::{ClauseFor, PlanClause, PlanEdge, PlanNode, PlanWaypoint};
use serde_json::{Map, Value, json};

mod v3;

use crate::evidence::{CallIndex, Component, Inbound, Reach, Reached, Repeat, Writes};
use crate::model::Model;
use crate::outcome::{OUTCOME_RULE, plan_outcome_map};
use crate::owner::Owners;
use crate::relation::{ClauseResult, Relation};
use crate::tier;
use crate::types::{BindFinding, Reason, Role};
use gob_ir::error_flow::{ErrorFacts, OutcomeMapClaim};
use gob_rules::Severity;
use grimble_model::ast::EntityKind;

/// The design status of an item, ordered `declared < bound < covered`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum St {
    Declared,
    Bound,
    Covered,
}

impl St {
    // frob:ticket 01M9PV5XBWX60SMSS0M2781YRZ
    fn word(self) -> &'static str {
        match self {
            St::Declared => "declared",
            St::Bound => "bound",
            St::Covered => "covered",
        }
    }
}

/// The planning facts of a run, ready to merge into the sibling document.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanReport {
    /// Per planning anchor: `status`, `status_hi`, `level`, `system`, `plan` and `rollup` keys.
    pub fields: BTreeMap<String, Map<String, Value>>,
    /// Planning edges as `{kind, from, to, anchor, contract[, scenario]}` objects.
    pub edges: Vec<Value>,
    /// `{rule, kind, anchor, detail}` objects sorted by anchor.
    pub obligations: Vec<Value>,
}

pub(crate) struct Cx<'a> {
    pub(crate) nodes: BTreeMap<&'a str, &'a PlanNode>,
    pub(crate) results: BTreeMap<&'a str, &'a ClauseResult>,
    /// Goal anchor to the leaf goals at or under it.
    leaves: BTreeMap<&'a str, Vec<&'a str>>,
    /// Impls by `(step, scenario)`.
    impls: BTreeMap<(String, Option<String>), Vec<&'a PlanNode>>,
    /// Leaf goal anchor to the scenarios that realize a goal at or above it, in anchor order.
    covering_of: BTreeMap<&'a str, Vec<&'a PlanNode>>,
    /// Statuses of finished scenario bases per `(anchor, hi)`: a diamond of includes is walked once.
    base_memo: RefCell<BTreeMap<(String, bool), St>>,
    /// The code and call graph a repeated-call check reads; `None` when the caller has neither.
    reach: Option<Reach<'a>>,
    /// The call edges of `reach`'s graph by caller, built on the first component-reach question.
    // frob:ticket 01MA229YD4XYRCH68AG3B2K7NV
    calls: std::cell::OnceCell<CallIndex>,
    /// Whether each differential runner's oracle is independent, by runner unit (`None`: undecided).
    oracle_memo: RefCell<BTreeMap<String, Option<bool>>>,
    /// The callers of every unit of `reach`'s graph, built on the first PLAN046 question.
    // frob:ticket 01MANDD60S3YV5MGEMSADX2JZT
    inbound: std::cell::OnceCell<Inbound>,
    /// Every critical planning owner with why: written or inherited (evidence-strength.md 5).
    critical: BTreeMap<String, String>,
}

/// How deep a scenario's includes are followed before the rest counts as declared.
const MAX_INCLUDE_DEPTH: usize = 1000;

impl<'a> Cx<'a> {
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    fn build(model: &'a Model, rel: &'a Relation) -> Self {
        let nodes: BTreeMap<&str, &PlanNode> = model
            .plan
            .iter()
            .map(|p| (p.node.anchor.as_str(), &p.node))
            .collect();
        let results = rel
            .clauses
            .iter()
            .map(|r| (r.clause.anchor.as_str(), r))
            .collect();
        let mut leaves: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for g in nodes.values().filter(|n| n.kind == "goal" && n.leaf) {
            let mut at = Some(g.anchor.as_str());
            while let Some(a) = at {
                leaves.entry(a).or_default().push(g.anchor.as_str());
                at = nodes.get(a).and_then(|n| n.parent.as_deref());
                if at.is_some_and(|p| !p.starts_with("goal/")) {
                    break;
                }
            }
        }
        let mut impls: BTreeMap<(String, Option<String>), Vec<&PlanNode>> = BTreeMap::new();
        for n in nodes.values().filter(|n| n.kind == "impl") {
            if let Some(step) = n.impl_step.as_ref() {
                impls
                    .entry((step.clone(), n.impl_scenario.clone()))
                    .or_default()
                    .push(n);
            }
        }
        let mut covering_of: BTreeMap<&str, Vec<&PlanNode>> = BTreeMap::new();
        for s in nodes.values().filter(|n| n.kind == "scenario") {
            for g in &s.realizes {
                for leaf in leaves.get(g.as_str()).into_iter().flatten() {
                    let list = covering_of.entry(leaf).or_default();
                    if list.last().is_none_or(|l| l.anchor != s.anchor) {
                        list.push(s);
                    }
                }
            }
        }
        let critical = tier::critical_owners(&nodes);
        Self {
            nodes,
            results,
            leaves,
            impls,
            covering_of,
            base_memo: RefCell::new(BTreeMap::new()),
            reach: None,
            calls: std::cell::OnceCell::new(),
            oracle_memo: RefCell::new(BTreeMap::new()),
            inbound: std::cell::OnceCell::new(),
            critical,
        }
    }

    /// Does the clause resolve to something (at `hi`: could it; at lo: must it)?
    fn ok(&self, anchor: &str, hi: bool) -> bool {
        self.results
            .get(anchor)
            .is_some_and(|r| if hi { !r.hi_empty() } else { r.lo() > 0 })
    }

    /// Does the evidence clause resolve to a real test unit or a non-stub case (at `hi`: could it)?
    // frob:ticket 01M9WXZ80AX255ZB5S864DVW47
    fn ok_evidence(&self, anchor: &str, hi: bool) -> bool {
        self.results
            .get(anchor)
            .is_some_and(|r| if hi { r.evidence_hi() } else { r.evidence_lo() })
    }

    fn realizations(n: &PlanNode) -> impl Iterator<Item = &str> {
        n.clauses
            .iter()
            .filter(|c| c.realization_kind.is_some())
            .map(|c| c.anchor.as_str())
    }

    fn evidence(n: &PlanNode) -> Vec<&str> {
        n.clauses
            .iter()
            .filter(|c| c.realization_kind.is_none())
            .map(|c| c.anchor.as_str())
            .collect()
    }

    // frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
    fn own_verified(&self, n: &PlanNode, hi: bool) -> bool {
        let ev = Self::evidence(n);
        counts_own_evidence(n) && ev.iter().all(|a| self.ok_evidence(a, hi))
    }

    fn bound(&self, n: &PlanNode, hi: bool) -> bool {
        let real: Vec<&str> = Self::realizations(n).collect();
        if real.is_empty() || !real.iter().all(|a| self.ok(a, hi)) {
            return false;
        }
        n.pages.iter().all(|p| {
            self.nodes
                .get(p.as_str())
                .is_none_or(|pn| self.bound(pn, hi))
        })
    }

    /// Status of an impl or page.
    // frob:ticket 01M9PV5XBWX60SMSS0M2781YRZ
    fn artifact(&self, n: &PlanNode, hi: bool) -> St {
        if !self.bound(n, hi) {
            St::Declared
        } else if self.own_verified(n, hi) {
            St::Covered
        } else {
            St::Bound
        }
    }

    /// The impls serving one step use `(step, scenario)`: the specific ones, else `for *`.
    pub(crate) fn impls_of<'s>(&'s self, step: &str, scenario: &str) -> &'s [&'a PlanNode] {
        if let Some(v) = self
            .impls
            .get(&(step.to_owned(), Some(scenario.to_owned())))
        {
            return v;
        }
        self.impls
            .get(&(step.to_owned(), None))
            .map_or(&[], Vec::as_slice)
    }

    /// Every impl of `step`, specific to a scenario or `for *`.
    fn step_impls<'s>(&'s self, step: &'s str) -> impl Iterator<Item = &'a PlanNode> + 's {
        self.impls
            .range((step.to_owned(), None)..)
            .take_while(move |((s, _), _)| s == step)
            .flat_map(|(_, v)| v.iter().copied())
    }

    fn step_status(&self, step: &str, hi: bool) -> St {
        self.step_impls(step)
            .map(|i| self.artifact(i, hi))
            .min()
            .unwrap_or(St::Declared)
    }

    fn scenario_base(&self, n: &PlanNode, hi: bool, seen: &mut BTreeSet<String>) -> St {
        if let Some(done) = self.base_memo.borrow().get(&(n.anchor.clone(), hi)) {
            return *done;
        }
        if seen.len() >= MAX_INCLUDE_DEPTH {
            tracing::warn!(anchor = %n.anchor, "scenario includes nest too deep; the rest counts as declared");
            return St::Declared;
        }
        if !seen.insert(n.anchor.clone()) {
            return St::Declared;
        }
        let mut parts: Vec<St> = Vec::new();
        for step in &n.uses {
            let impls = self.impls_of(step, &n.anchor);
            parts.push(
                impls
                    .iter()
                    .map(|i| self.artifact(i, hi))
                    .min()
                    .unwrap_or(St::Declared),
            );
        }
        for inc in &n.includes {
            if let Some(i) = self.nodes.get(inc.as_str()) {
                parts.push(self.scenario_base(i, hi, seen));
            }
        }
        seen.remove(&n.anchor);
        let base = parts.into_iter().min().unwrap_or(St::Declared);
        self.base_memo
            .borrow_mut()
            .insert((n.anchor.clone(), hi), base);
        base
    }

    /// A covered base stays covered only when `n` has its own evidence too; a goal under an actor owes
    /// none, so its base stands unless it writes optional evidence that does not count (weakest-of).
    // frob:ticket 01M9PV5XBWX60SMSS0M2781YRZ
    // frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
    fn cap(&self, n: &PlanNode, base: St, hi: bool) -> St {
        let owes = owes_own_evidence(n) || !Self::evidence(n).is_empty();
        if base == St::Covered && owes && !self.own_verified(n, hi) {
            St::Bound
        } else {
            base
        }
    }

    fn scenario(&self, n: &PlanNode, hi: bool) -> St {
        let base = self.scenario_base(n, hi, &mut BTreeSet::new());
        self.cap(n, base, hi)
    }

    /// Scenarios that cover the goal leaf `leaf`.
    fn covering(&self, leaf: &str) -> &[&'a PlanNode] {
        self.covering_of.get(leaf).map_or(&[], Vec::as_slice)
    }

    fn leaf_goal(&self, leaf: &PlanNode, hi: bool) -> St {
        let base = self
            .covering(&leaf.anchor)
            .iter()
            .map(|s| self.scenario(s, hi))
            .min()
            .unwrap_or(St::Declared);
        self.cap(leaf, base, hi)
    }

    fn goal(&self, n: &PlanNode, hi: bool) -> St {
        let ls = self
            .leaves
            .get(n.anchor.as_str())
            .map_or(&[][..], Vec::as_slice);
        if n.leaf {
            return self.leaf_goal(n, hi);
        }
        let base = ls
            .iter()
            .filter_map(|l| self.nodes.get(l))
            .map(|l| self.leaf_goal(l, hi))
            .min()
            .unwrap_or(St::Declared);
        self.cap(n, base, hi)
    }

    /// Leaf goals under an actor or system.
    fn goals_of(&self, n: &PlanNode) -> Vec<&'a PlanNode> {
        self.nodes
            .values()
            .copied()
            .filter(|g| g.kind == "goal" && g.leaf)
            .filter(|g| {
                if n.kind == "system" {
                    g.system.as_deref() == Some(n.anchor.as_str())
                } else {
                    self.root_actor(g) == Some(n.anchor.as_str())
                }
            })
            .collect()
    }

    fn root_actor<'s>(&'s self, g: &'s PlanNode) -> Option<&'s str> {
        let mut at = g.parent.as_deref()?;
        loop {
            if at.starts_with("actor/") {
                return Some(at);
            }
            at = self.nodes.get(at)?.parent.as_deref()?;
        }
    }

    fn status(&self, n: &PlanNode, hi: bool) -> St {
        match n.kind {
            "impl" | "page" => self.artifact(n, hi),
            "scenario" => self.scenario(n, hi),
            "goal" => self.goal(n, hi),
            "step" => self.step_status(&n.anchor, hi),
            _ => self
                .goals_of(n)
                .iter()
                .map(|g| self.leaf_goal(g, hi))
                .min()
                .unwrap_or(St::Declared),
        }
    }

    /// Impls reached by a scenario (through includes), deduplicated by anchor.
    fn scenario_impls(
        &self,
        n: &PlanNode,
        seen: &mut BTreeSet<String>,
        out: &mut BTreeMap<String, &'a PlanNode>,
    ) {
        let mut stack = vec![n];
        while let Some(n) = stack.pop() {
            if !seen.insert(n.anchor.clone()) {
                continue;
            }
            for step in &n.uses {
                for i in self.impls_of(step, &n.anchor) {
                    out.insert(i.anchor.clone(), i);
                }
            }
            for inc in &n.includes {
                if let Some(i) = self.nodes.get(inc.as_str()) {
                    stack.push(i);
                }
            }
        }
    }

    // frob:ticket 01M9PV5XBWX60SMSS0M2781YRZ
    fn rollup(&self, n: &PlanNode) -> Option<Value> {
        let mut found: BTreeMap<String, &PlanNode> = BTreeMap::new();
        match n.kind {
            "scenario" => self.scenario_impls(n, &mut BTreeSet::new(), &mut found),
            "goal" if n.leaf => {
                for s in self.covering(&n.anchor) {
                    self.scenario_impls(s, &mut BTreeSet::new(), &mut found);
                }
            }
            "goal" => {
                for l in self.leaves.get(n.anchor.as_str()).into_iter().flatten() {
                    for s in self.covering(l) {
                        self.scenario_impls(s, &mut BTreeSet::new(), &mut found);
                    }
                }
            }
            "system" => {
                for i in self.nodes.values().filter(|i| i.kind == "impl") {
                    if i.system.as_deref() == Some(n.anchor.as_str()) {
                        found.insert(i.anchor.clone(), i);
                    }
                }
            }
            _ => return None,
        }
        let sts: Vec<St> = found.values().map(|i| self.artifact(i, false)).collect();
        Some(json!({
            "declared": sts.len(),
            "bound": sts.iter().filter(|s| **s >= St::Bound).count(),
            "covered": sts.iter().filter(|s| **s == St::Covered).count(),
        }))
    }
}

/// True for a goal directly under an actor: a `requirements`-level owner (evidence-strength.md 2.1).
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
pub(crate) fn is_actor_goal(n: &PlanNode) -> bool {
    n.kind == "goal" && n.parent.as_deref().is_some_and(|p| p.starts_with("actor/"))
}

/// Whether `n` owes evidence of its own: every planning owner does except a goal under an actor,
/// whose state is that of the scenarios under it (evidence-strength.md 2.1).
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn owes_own_evidence(n: &PlanNode) -> bool {
    !is_actor_goal(n)
}

/// The V-model level a planning owner reads as (evidence-strength.md 2.1, planning-binding 13.3);
/// `None` for an item that owns no obligation (system, actor, step).
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
pub(crate) fn planning_level(n: &PlanNode) -> Option<&'static str> {
    match n.kind {
        "goal" if is_actor_goal(n) => Some("requirements"),
        "goal" => Some("requirement_spec"),
        "scenario" => Some("system_spec"),
        "page" => Some("system_design"),
        "impl" => Some("component_design"),
        _ => None,
    }
}

// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn level(n: &PlanNode) -> Value {
    planning_level(n).map_or(Value::Null, |l| json!(l))
}

/// The files a node's `realization` and `verified_by` clauses name by a literal selector (`path` or `path::qual`), sorted and unique; frob seeds a ticket scope from them.
// frob:ticket 01M9PV5Y8FWR8WG61S3AQX4W3M
fn clause_files(n: &PlanNode) -> Vec<String> {
    let files: BTreeSet<String> = n
        .clauses
        .iter()
        .filter_map(|c| c.sel.parsed.as_ref().ok())
        .filter_map(|s| s.literal())
        .map(|g| g.path().to_owned())
        .filter(|p| !p.is_empty())
        .collect();
    files.into_iter().collect()
}

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5
fn plan_object(n: &PlanNode) -> Option<Value> {
    let mut object = plan_kind_object(n)?;
    // every written sorry with its debt keys: frob joins `ticket` against the ledger (PM040)
    if !n.sorries.is_empty() {
        let rows: Vec<Value> = n
            .sorries
            .iter()
            .map(|d| json!({ "ticket": d.ticket, "because": d.because }))
            .collect();
        object["sorries"] = Value::Array(rows);
    }
    // a written `sorry` on the entity: a derived sorry on it is reported once beside this one
    if n.whole_sorry {
        object["sorry"] = json!(true);
    }
    Some(object)
}

/// One sorry of `grimble status --view sorry`: a derived one bound to a skipped or `xfail` test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedSorry {
    /// The planning anchor whose cited test carries the marker.
    pub anchor: String,
    /// `skipped`, `xfail` or `skipped(conditional)`.
    pub source: String,
    /// The test's selector, `file::name`.
    pub item: String,
    /// The marker's reason text.
    pub reason: String,
    /// The obligation the clause is for (`idempotent`, a pair), when it names one.
    pub obligation: Option<String>,
    /// The anchor also carries a written `sorry`: one report, naming this test.
    pub written: bool,
}

/// The derived sorries of a planning report, read from the evidence items; none suppresses anything.
///
/// A test marker removed from the code leaves no item `skip`, so the sorry is gone with no model edit.
// frob:ticket 01M9X5TB8M96VC9EYCBTZFNR69
#[must_use]
pub fn derived_sorries(plan: &PlanReport) -> Vec<DerivedSorry> {
    let mut out: Vec<DerivedSorry> = Vec::new();
    for (anchor, fields) in &plan.fields {
        let Some(p) = fields.get("plan") else {
            continue;
        };
        let written = p.get("sorry").and_then(Value::as_bool).unwrap_or(false);
        let Some(items) = p.get("evidence").and_then(Value::as_array) else {
            continue;
        };
        for it in items {
            let Some(skip) = it.get("skip") else { continue };
            let row = DerivedSorry {
                anchor: anchor.clone(),
                source: skip["source"].as_str().unwrap_or("skipped").to_owned(),
                item: it["unit"].as_str().unwrap_or_default().to_owned(),
                reason: skip["reason"].as_str().unwrap_or_default().to_owned(),
                obligation: it["for"].as_str().map(str::to_owned),
                written,
            };
            // one test cited by two clauses of an anchor is one sorry
            if !out
                .iter()
                .any(|r| r.anchor == row.anchor && r.item == row.item)
            {
                out.push(row);
            }
        }
    }
    out
}

impl DerivedSorry {
    /// The line `explain` and `status --view sorry` print.
    // frob:ticket 01M9X5TB8M96VC9EYCBTZFNR69
    #[must_use]
    pub fn line(&self) -> String {
        let kind = self.source.strip_prefix("skipped(").map_or_else(
            || self.source.clone(),
            |_| "skipped, conditional".to_owned(),
        );
        let mut s = format!(
            "sorry (derived, {kind})  {}  \"{}\"  for {}",
            self.item, self.reason, self.anchor
        );
        if let Some(o) = &self.obligation {
            s.push_str(" (");
            s.push_str(o);
            s.push(')');
        }
        if self.written {
            s.push_str("  [also a written sorry: reported once]");
        }
        s
    }
}

fn plan_kind_object(n: &PlanNode) -> Option<Value> {
    Some(match n.kind {
        "actor" => json!({"kind": n.actor_kind, "node": n.node}),
        "goal" => json!({
            "dimension": n.dimension, "parent": n.parent, "leaf": n.leaf, "requires": n.requires,
        }),
        "step" => {
            let outcome: Vec<Value> = if n.outcomes.is_empty() {
                vec![json!({"variant": "ok", "payload": null})]
            } else {
                n.outcomes
                    .iter()
                    .map(|(v, p)| json!({"variant": v, "payload": p}))
                    .collect()
            };
            json!({"owner": n.owner, "outcome": outcome})
        }
        "scenario" => {
            let collected: Vec<Value> = n
                .collected
                .iter()
                .map(|c| json!({"step": c.step, "variant": c.variant, "handled_by": c.handled_by}))
                .collect();
            tracing::debug!(anchor = %n.anchor, errors = n.error_set.len(), collected = collected.len(), "scenario plan row");
            json!({
                "realizes": n.realizes, "fails_with": n.fails_with,
                "error_set": n.error_set, "collected": collected, "arms": n.arms,
            })
        }
        "impl" => json!({
            "step": n.impl_step, "scenario": n.impl_scenario, "node": n.node, "pages": n.pages,
        }),
        "page" => json!({"entry": n.entry, "from": n.from}),
        _ => return None,
    })
}

/// One planning obligation before it is rendered as graph JSON or lifted to a finding.
struct Ob {
    rule: &'static str,
    kind: &'static str,
    anchor: String,
    detail: String,
    /// Whether the obligation could still be met at `hi` (a May selector): Unresolved, not fired.
    undecided: bool,
    /// Whether SYS004 already reports the same fact (an empty realization selector).
    sys004_dup: bool,
    /// The Unresolved reason when it is not the rule's usual one.
    reason: Option<Reason>,
}

impl Ob {
    fn new(rule: &'static str, kind: &'static str, n: &PlanNode, detail: String) -> Self {
        Self {
            rule,
            kind,
            anchor: n.anchor.clone(),
            detail,
            undecided: false,
            sys004_dup: false,
            reason: None,
        }
    }

    fn json(&self) -> Value {
        json!({"rule": self.rule, "kind": self.kind, "anchor": self.anchor, "detail": self.detail})
    }
}

// frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
/// Whether `n` writes a `verified_by` that counts as its own evidence: for a scenario, evidence on an
/// `end err` terminal is the evidence of that path alone and does not (language-v3-exploration.md 9).
fn counts_own_evidence(n: &PlanNode) -> bool {
    n.clauses
        .iter()
        .any(|c| c.realization_kind.is_none() && !v3::on_err_leaf(n, c))
}

// frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
/// Whether a clause of the scenario `n` is written in its body, not on a terminal.
fn scenario_level_evidence(n: &PlanNode) -> bool {
    n.clauses
        .iter()
        .any(|c| c.realization_kind.is_none() && c.leaf.is_none())
}

/// PLAN005 for `n` when it has no own evidence at `lo`; undecided when `hi` would have some.
// frob:ticket 01M9P4MW7DT6DD27VXKAZY03GM
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
fn unverified(cx: &Cx<'_>, n: &PlanNode) -> Option<Ob> {
    if n.whole_sorry {
        // a whole-body `sorry` stands for the body; PLAN015 is the one finding (grmb-spec 15.3)
        return None;
    }
    if cx.own_verified(n, false) {
        return None;
    }
    let hint = if n.kind == "scenario" && !Cx::evidence(n).is_empty() && !counts_own_evidence(n) {
        "; evidence on an end err terminal is that path's alone, put one on the end ok terminal"
    } else {
        ""
    };
    let mut ob = Ob::new(
        "PLAN005",
        "unverified",
        n,
        format!(
            "{} has no resolving verified_by{hint}{}",
            n.name,
            why_not_counting(cx, &Cx::evidence(n))
        ),
    );
    ob.undecided = cx.own_verified(n, true);
    Some(ob)
}

/// PLAN005 for a leaf goal: a goal under an actor owes no evidence of its own, so it is silent unless it
/// writes optional evidence that does not count; any other goal owes its own (evidence-strength.md 2.1).
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn goal_unverified(cx: &Cx<'_>, n: &PlanNode) -> Option<Ob> {
    if !owes_own_evidence(n) && Cx::evidence(n).is_empty() {
        return None;
    }
    unverified(cx, n)
}

// frob:ticket 01M9P4MW7DT6DD27VXKAZY03GM
// frob:ticket 01M9PNSX31316VCTF48967H8AN
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn typed_obligations(cx: &Cx<'_>) -> Vec<Ob> {
    let mut out: Vec<Ob> = Vec::new();
    for n in cx.nodes.values() {
        match n.kind {
            "goal" if n.leaf => {
                if cx.covering(&n.anchor).is_empty() {
                    out.push(Ob::new(
                        "PLAN001",
                        "unrealized_goal",
                        n,
                        format!("goal leaf {} is realized by no scenario", n.name),
                    ));
                }
                out.extend(goal_unverified(cx, n));
                out.extend(v3::survives_obs(n));
            }
            "scenario" => {
                for step in &n.uses {
                    if cx.impls_of(step, &n.anchor).is_empty() {
                        out.push(Ob::new(
                            "PLAN003",
                            "unimplemented_step",
                            n,
                            format!("({step}, {}) has no impl, specific or for *", n.anchor),
                        ));
                    }
                }
                out.extend(unverified(cx, n));
                out.extend(uncovered_pair_obs(cx, n));
                out.extend(unbound_pair_obs(cx, n));
                out.extend(v3::leaf_obs(cx, n));
            }
            "actor" => out.extend(v3::never_uses_obs(cx, n)),
            "impl" | "page" => {
                if n.kind == "impl" {
                    out.extend(unbound_pair_obs(cx, n));
                    out.extend(v3::impl_arm_obs(cx, n));
                }
                let real: Vec<&str> = Cx::realizations(n).collect();
                if n.whole_sorry {
                    // PLAN015 reports the `sorry` in place of PLAN004 (grmb-spec 15.3)
                } else if real.is_empty() {
                    out.push(Ob::new(
                        "PLAN004",
                        "unbound_impl",
                        n,
                        format!("{} has no realization clause", n.name),
                    ));
                } else if let Some(bad) = real.iter().find(|a| !cx.ok(a, false)) {
                    let mut ob = Ob::new(
                        "PLAN004",
                        "unbound_impl",
                        n,
                        format!("realization {bad} resolves to nothing"),
                    );
                    ob.sys004_dup = true;
                    out.push(ob);
                }
                out.extend(unverified(cx, n));
            }
            _ => {}
        }
        out.extend(not_evidence_obs(cx, n));
        if n.kind == "impl" {
            out.extend(idempotent_obs(cx, n));
            out.extend(component_obs(cx, n));
            out.extend(oracle_obs(cx, n));
            out.extend(unreached_obs(cx, n));
            out.extend(waypoint_obs(cx, n));
        }
        out.extend(critical_obs(cx, n));
    }
    out.sort_by(|a, b| (&a.anchor, a.rule, &a.detail).cmp(&(&b.anchor, b.rule, &b.detail)));
    out
}

/// PLAN005 for each boundary with no resolving `verified_by` of its own (boundaries.md 2 row 5).
///
/// Unknown fails closed: a clause that only a May selector could settle is Unresolved, never a pass.
// frob:ticket 01M9XVXBDJ6Z6XV48ZWVTTXYT7
// frob:ticket 01M9YKBZ23H73AS8SB548JJXAF
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn boundary_obligations(model: &Model, cx: &Cx<'_>) -> Vec<Ob> {
    let mut out = Vec::new();
    for e in model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Boundary)
    {
        let ev: Vec<&str> = e
            .clauses
            .iter()
            .filter(|c| c.role == Role::Evidence)
            .map(|c| c.anchor.as_str())
            .collect();
        let verified = |hi: bool| !ev.is_empty() && ev.iter().all(|a| cx.ok_evidence(a, hi));
        if verified(false) {
            out.extend(boundary_shortfall(cx, &e.anchor, &ev));
            continue;
        }
        out.push(Ob {
            rule: "PLAN005",
            kind: "unverified",
            anchor: e.anchor.clone(),
            detail: format!(
                "{} has no resolving verified_by{}",
                e.anchor,
                why_not_counting(cx, &ev)
            ),
            undecided: verified(true),
            sys004_dup: false,
            reason: None,
        });
        // a clause that surely cites only non-test units is cited, not evidence (boundaries.md 2 row 5)
        for (a, units) in cited_not_evidence(cx, ev.clone()) {
            out.push(Ob {
                rule: "VMOD014",
                kind: "not_evidence",
                anchor: e.anchor.clone(),
                detail: format!(
                    "verified_by {a} of {} cites {units}, which is not a test unit",
                    e.anchor
                ),
                undecided: false,
                sys004_dup: false,
                reason: None,
            });
        }
    }
    out
}

/// VMOD021 for a boundary whose counting evidence has fewer than two kinds: every boundary is critical.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn boundary_shortfall(cx: &Cx<'_>, anchor: &str, ev: &[&str]) -> Option<Ob> {
    let s = slots_of(cx, &results_of(cx, ev), &tier::by_verdict);
    tier::shortfall(
        anchor,
        "every boundary is critical: the only legal trust or label change",
        &s,
    )
    .map(|d| short_ob(anchor, d))
}

/// The kind slots of `clauses`, a differential runner filling `differential` when its oracle is independent.
// frob:ticket 01MB805GEJA5Q9KJHRAQXVKSHA
fn slots_of(cx: &Cx<'_>, clauses: &[&ClauseResult], judge: tier::Judge<'_>) -> tier::Slots {
    tier::slots(clauses, judge, &|run| oracle_independent(cx, run))
}

/// Whether the oracle of `run` is independent (the VMOD018 reach check passed): `Some(false)` when the check is off
/// (`reach` is not `component`) or failed, `None` when it is undecided. Memoized per runner.
// frob:ticket 01MB805GEJA5Q9KJHRAQXVKSHA
fn oracle_independent(cx: &Cx<'_>, run: &crate::runner::RunnerItem) -> Option<bool> {
    let (Some(oracle), Some(compares)) = (&run.oracle, &run.compares) else {
        return Some(false);
    };
    let Some(reach) = cx.reach.filter(|r| r.component) else {
        return Some(false);
    };
    if let Some(v) = cx.oracle_memo.borrow().get(&run.unit) {
        return *v;
    }
    let index = cx.calls.get_or_init(|| CallIndex::build(reach.graph));
    let v = match reach.oracle(index, &run.unit, oracle, compares) {
        Component::Yes => Some(true),
        Component::No(_) => Some(false),
        Component::Unknown(_) | Component::Opaque(_) => None,
    };
    cx.oracle_memo.borrow_mut().insert(run.unit.clone(), v);
    v
}

/// The clause results of `anchors`, in order; an anchor with no result is skipped.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn results_of<'r>(cx: &Cx<'r>, anchors: &[&str]) -> Vec<&'r ClauseResult> {
    anchors
        .iter()
        .filter_map(|a| cx.results.get(a).copied())
        .collect()
}

/// A VMOD021 obligation on `anchor` from a [`tier::shortfall`].
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn short_ob(anchor: &str, (detail, undecided): (String, bool)) -> Ob {
    Ob {
        rule: tier::RULE,
        kind: "insufficient_evidence",
        anchor: anchor.to_owned(),
        detail,
        undecided,
        sys004_dup: false,
        reason: None,
    }
}

/// VMOD021 for each met obligation of `n` that is critical and has counting evidence of one kind only.
///
/// An unmet obligation is PLAN005 or PLAN006 and never also VMOD021 (evidence-strength.md 7, one root cause).
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn critical_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    let mut out = Vec::new();
    if let Some(why) = cx.critical.get(&n.anchor) {
        out.extend(own_shortfall(cx, n, why));
        out.extend(arm_shortfalls(cx, n, why));
        out.extend(waypoint_shortfalls(cx, n, why));
    }
    out.extend(idempotent_shortfall(cx, n));
    out
}

/// True when `n` owes its own "it works" evidence in the check: a leaf goal not under an actor, a scenario, impl or page.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn owes_works(n: &PlanNode) -> bool {
    match n.kind {
        "goal" => n.leaf && owes_own_evidence(n),
        "scenario" | "impl" | "page" => true,
        _ => false,
    }
}

/// VMOD021 for the own evidence of a critical owner that PLAN005 finds met.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn own_shortfall(cx: &Cx<'_>, n: &PlanNode, why: &str) -> Option<Ob> {
    if !owes_works(n) || n.whole_sorry || !cx.own_verified(n, false) {
        return None;
    }
    let s = slots_of(cx, &results_of(cx, &Cx::evidence(n)), &tier::by_verdict);
    tier::shortfall(&format!("{} {}", n.kind, n.name), why, &s).map(|d| short_ob(&n.anchor, d))
}

/// VMOD021 for each covered arm of a critical scenario: the scenario passes `critical` to its arms.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn arm_shortfalls(cx: &Cx<'_>, n: &PlanNode, why: &str) -> Vec<Ob> {
    let mut out = Vec::new();
    for c in n.collected.iter().filter(|_| n.kind == "scenario") {
        let ev = covering_evidence(&n.clauses, &c.step, &c.variant);
        if !ev.iter().any(|a| cx.ok_evidence(a, false)) {
            continue;
        }
        let step = c.step.split_once('/').map_or(c.step.as_str(), |(_, f)| f);
        let subject = format!("arm {step}.{} of scenario {}", c.variant, n.name);
        let s = slots_of(cx, &results_of(cx, &ev), &tier::by_verdict);
        out.extend(tier::shortfall(&subject, why, &s).map(|d| short_ob(&n.anchor, d)));
    }
    out
}

/// VMOD021 for each covered outcome-map entry of a critical impl's waypoints: the impl passes `critical` to them.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn waypoint_shortfalls(cx: &Cx<'_>, n: &PlanNode, why: &str) -> Vec<Ob> {
    let Some(st) = n.impl_step.as_deref() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for w in &n.waypoints {
        for variant in &w.targets {
            let ev = covering_evidence(&w.clauses, st, variant);
            if !ev.iter().any(|a| cx.ok_evidence(a, false)) {
                continue;
            }
            let subject = format!("outcome-map entry => {variant} of {}", w.anchor);
            let s = slots_of(cx, &results_of(cx, &ev), &tier::by_verdict);
            out.extend(
                tier::shortfall(&subject, &format!("its impl is {why}"), &s)
                    .map(|d| short_ob(&w.anchor, d)),
            );
        }
    }
    out
}

/// VMOD021 for the met `idempotent` obligation of an impl that is critical, written or derived.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
fn idempotent_shortfall(cx: &Cx<'_>, n: &PlanNode) -> Option<Ob> {
    let targets = idempotent_targets(cx, n)?;
    if idempotent_gap(cx, n, &targets).is_some() {
        return None;
    }
    let why = idempotent_why(cx, n, &targets)?;
    idempotent_tier_shortfall(cx, n, &targets, &why)
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// Why the `idempotent` obligation of `n` is critical: recorded on the plan, else derived from its retry.
fn idempotent_why(cx: &Cx<'_>, n: &PlanNode, targets: &BTreeSet<&str>) -> Option<String> {
    cx.critical
        .get(&n.anchor)
        .cloned()
        .or_else(|| idempotent_critical(cx, n, targets))
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// The tier shortfall of the `idempotent` clauses of `n`, judged by repeated calls to `targets`.
fn idempotent_tier_shortfall(
    cx: &Cx<'_>,
    n: &PlanNode,
    targets: &BTreeSet<&str>,
    why: &str,
) -> Option<Ob> {
    let judge = |r: &ClauseResult, test: &str| repeat_judge(cx, r, test, targets);
    let s = slots_of(cx, &idempotent_clauses(cx, n), &judge);
    tier::shortfall(
        &format!("the idempotent obligation of impl {}", n.name),
        why,
        &s,
    )
    .map(|d| short_ob(&n.anchor, d))
}

/// Whether `test` counts for an `idempotent` obligation: it repeats a call to a target with a shared argument and
/// asserts on the second result; without a call graph, its counting verdict.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn repeat_judge(
    cx: &Cx<'_>,
    r: &ClauseResult,
    test: &str,
    targets: &BTreeSet<&str>,
) -> Option<bool> {
    let Some(reach) = cx.reach else {
        return tier::by_verdict(r, test);
    };
    let mut undecided = false;
    for target in targets {
        match reach.idempotent(test, target) {
            Repeat::Yes => return Some(true),
            Repeat::Unknown => undecided = true,
            Repeat::No(_) => {}
        }
    }
    (!undecided).then_some(false)
}

/// Why the `idempotent` obligation of `n` is derived critical: a `retry` repeats its step and its reach may change
/// state (evidence-strength.md 5). Undecided writes fail closed: the obligation is critical.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn idempotent_critical(cx: &Cx<'_>, n: &PlanNode, targets: &BTreeSet<&str>) -> Option<String> {
    let step = n.impl_step.as_deref().and_then(|s| cx.nodes.get(s))?;
    if !step.repeated {
        return None;
    }
    let writes = cx.reach.map_or_else(
        || Writes::Unknown("no call graph was read".to_owned()),
        |r| r.writes(targets),
    );
    retry_reason(&step.name, writes)
}

/// The sentence saying why a retry of step `name` makes its obligation critical; `None` when its impl surely does not write.
// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
fn retry_reason(name: &str, writes: Writes) -> Option<String> {
    match writes {
        Writes::No => None,
        Writes::Yes(unit) => Some(format!(
            "a retry repeats {name} and its impl reaches a state-changing use in {unit}"
        )),
        Writes::Unknown(w) => Some(format!(
            "a retry repeats {name} and whether its impl writes cannot be decided: {w}"
        )),
    }
}

/// The file and span of a boundary item, for a finding anchored on it.
fn boundary_site<'m>(model: &'m Model, anchor: &str) -> Option<(&'m str, (usize, usize))> {
    let e = model.entities.get(anchor)?;
    Some((e.file.as_str(), (e.span.start, e.span.end)))
}

/// VMOD014 for each `verified_by` clause of `n` that resolves, surely, to nothing that is a test.
///
/// A handler, a helper under `tests/` or any other non-test unit is not evidence; the item keeps
/// PLAN005 because the clause does not count.
// frob:ticket 01M9WXZ80AX255ZB5S864DVW47
// frob:ticket 01M9YKBZ23H73AS8SB548JJXAF
// frob:ticket 01MA5B1N5CF8BEX7Y01W22CQZ0
fn not_evidence_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    // an `on_fault` body's `verified_by` is evidence too (slice 7b): a handler cited there is VMOD014
    let mut anchors = Cx::evidence(n);
    anchors.extend(n.ambient_clauses.iter().map(|c| c.anchor.as_str()));
    cited_not_evidence(cx, anchors)
        .into_iter()
        .map(|(a, units)| {
            Ob::new(
                "VMOD014",
                "not_evidence",
                n,
                format!(
                    "verified_by {a} of {} cites {units}, which is not a test unit",
                    n.name
                ),
            )
        })
        .collect()
}

/// Why the cited tests of the clauses `anchors` do not count, as a suffix for a finding; empty when every one counts.
///
/// A test that asserts nothing, or whose assertions cannot be read, is cited but fills no obligation
/// (evidence-strength.md 4, slice 3); the finding names it so the fix is an assertion, not another citation.
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
fn why_not_counting(cx: &Cx<'_>, anchors: &[&str]) -> String {
    let mut why: Vec<String> = anchors
        .iter()
        .filter_map(|a| cx.results.get(a))
        .flat_map(|r| r.not_counting())
        .map(|(h, w)| format!("{} ({w})", h.symref))
        .collect();
    why.sort();
    why.dedup();
    if why.is_empty() {
        String::new()
    } else {
        format!("; cited tests that do not count: {}", why.join(", "))
    }
}

/// The clauses among `anchors` that resolve, surely, only to non-test units, each with its joined unit names.
///
/// A May or hidden match that could be a test leaves the clause out: undecided is never settled (fail closed).
// frob:ticket 01M9YKBZ23H73AS8SB548JJXAF
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
fn cited_not_evidence(cx: &Cx<'_>, anchors: Vec<&str>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for a in anchors {
        let Some(r) = cx.results.get(a) else {
            continue;
        };
        if r.matches.is_empty() || r.test_hi() {
            continue;
        }
        let units: Vec<&str> = r.matches.iter().map(|(h, _)| h.symref.as_str()).collect();
        tracing::debug!(clause = a, "verified_by resolves to no test unit");
        out.push((a.to_owned(), units.join(", ")));
    }
    out
}

/// Ok when some cited test repeats a call to a target with a shared argument; otherwise whether that is undecided, and why not.
fn unmet_repeat(
    cx: &Cx<'_>,
    clauses: &[&ClauseResult],
    targets: &BTreeSet<&str>,
) -> Result<(), (bool, Vec<String>)> {
    let mut why: Vec<String> = Vec::new();
    let mut undecided = false;
    for c in clauses {
        if c.case_ok {
            return Ok(());
        }
        let Some(reach) = cx.reach else {
            if c.evidence_lo() {
                return Ok(());
            }
            continue;
        };
        if c.tests.is_empty() {
            undecided |= c.evidence_hi();
            why.push("cites no test unit".to_owned());
            continue;
        }
        for t in c.test_hits() {
            for target in targets {
                match reach.idempotent(&t.symref, target) {
                    Repeat::Yes => return Ok(()),
                    Repeat::Unknown => undecided = true,
                    Repeat::No(w) => why.push(format!("{}: {w}", t.symref)),
                }
            }
        }
    }
    Err((undecided, why))
}

/// The symrefs the realizations of `n` surely bind.
fn must_targets<'a>(cx: &Cx<'a>, n: &PlanNode) -> BTreeSet<&'a str> {
    Cx::realizations(n)
        .filter_map(|a| cx.results.get(a))
        .flat_map(|r| r.matches.iter())
        .filter(|(h, _)| h.status == crate::types::Status::Must)
        .map(|(h, _)| h.symref.as_str())
        .collect()
}

/// VMOD018 for each test cited as evidence of impl `n` that does not reach a unit `n` binds (reach-rules.md 2, row `component`).
///
/// Decided no is an Error; a gap that could hide a path, an unreadable test or a spent budget is Unresolved, once
/// per test. Only with `[grimble] reach = "component"`; a clause `for idempotent` is judged by its own rule.
// frob:ticket 01MA229YD4XYRCH68AG3B2K7NV
fn component_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    let Some(reach) = cx.reach.filter(|r| r.component) else {
        return Vec::new();
    };
    let targets = must_targets(cx, n);
    if n.whole_sorry || targets.is_empty() {
        return Vec::new();
    }
    let index = cx.calls.get_or_init(|| CallIndex::build(reach.graph));
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut out = Vec::new();
    for c in n
        .clauses
        .iter()
        .filter(|c| c.realization_kind.is_none() && c.pair.is_none())
    {
        let Some(r) = cx.results.get(c.anchor.as_str()) else {
            continue;
        };
        for t in r.test_hits().filter(|t| seen.insert(t.symref.as_str())) {
            out.extend(component_ob(
                n,
                &c.anchor,
                &t.symref,
                reach.component(index, &t.symref, &targets),
            ));
        }
    }
    out
}

/// VMOD018 for each differential runner of impl `n` whose oracle is not independent of what it compares.
///
/// The runner must reach its `oracle` and its `compares`, and the two must share no unit outside the
/// `[evidence] shared` globs (evidence-strength.md 4.2). Decided no is an Error; a gap or a spent budget is
/// Unresolved. Only with `[grimble] reach = "component"`, once per runner.
// frob:ticket 01M9X0DR2MYFTZ6NM2JFKPF7ZV
fn oracle_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    let Some(reach) = cx.reach.filter(|r| r.component) else {
        return Vec::new();
    };
    let index = cx.calls.get_or_init(|| CallIndex::build(reach.graph));
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut out = Vec::new();
    for run in n
        .clauses
        .iter()
        .filter(|c| c.realization_kind.is_none())
        .filter_map(|c| cx.results.get(c.anchor.as_str()))
        .flat_map(|r| r.case_runners.iter())
    {
        let (Some(oracle), Some(compares)) = (&run.oracle, &run.compares) else {
            continue;
        };
        if !seen.insert(run.unit.as_str()) {
            continue;
        }
        if let Some(ob) = fit_ob(cx, n, &run.unit, compares) {
            out.push(ob);
            continue;
        }
        let verdict = reach.oracle(index, &run.unit, oracle, compares);
        out.extend(oracle_ob(n, &run.unit, verdict));
    }
    out
}

/// PLAN046 for each unit a `handler` realization of impl `n` binds that no product unit calls (D32).
///
/// Decided only when the graph shows no caller, no spelled-alike unresolved call and no decorator; any of those
/// is Unresolved. A whole-body `sorry` is the honest word for an impl that is not wired yet and is not judged.
/// A realization of a file, or of another kind (`api`, `cli`, `ui`: their starts need framework tables), is
/// not judged yet.
// frob:ticket 01MANDD60S3YV5MGEMSADX2JZT
fn unreached_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    let Some(reach) = cx.reach else {
        return Vec::new();
    };
    if n.whole_sorry {
        return Vec::new();
    }
    let inbound = cx.inbound.get_or_init(|| Inbound::build(reach.graph));
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut out = Vec::new();
    for c in n
        .clauses
        .iter()
        .filter(|c| c.realization_kind.as_deref() == Some("handler"))
        .filter(|c| c.sel.text.contains("::") && !c.sel.text.contains('*'))
    {
        let Some(r) = cx.results.get(c.anchor.as_str()) else {
            continue;
        };
        for (h, _) in r
            .matches
            .iter()
            .filter(|(h, _)| h.status == crate::types::Status::Must && h.symref.contains("::"))
        {
            if !seen.insert(h.symref.as_str()) {
                continue;
            }
            let (why, undecided) = match inbound.reached(reach.graph, reach.code, &h.symref) {
                Reached::Yes => continue,
                Reached::No(0) => ("nothing calls it".to_owned(), false),
                Reached::No(t) => (
                    format!(
                        "only tests call it ({t} test unit{})",
                        if t == 1 { "" } else { "s" }
                    ),
                    false,
                ),
                Reached::Unknown(w) => (w, true),
            };
            let mut ob = Ob::new(
                "PLAN046",
                "unreached",
                n,
                format!(
                    "{} binds {}, which {} reached by a route, command or timer: {why}. Call it from one, or write `sorry ticket=\"...\" because=\"not wired yet\";` in the impl until it is wired; an `accept` is refused",
                    n.name,
                    h.symref,
                    if undecided { "may not be" } else { "is not" },
                ),
            );
            ob.undecided = undecided;
            ob.reason = undecided.then_some(Reason::UnresolvedEdge);
            out.push(ob);
        }
    }
    out
}

/// Whether `unit` lies under `compares`: the same unit, a member of it, or (`compares` a file) a unit of it.
fn under(unit: &str, compares: &str) -> bool {
    let c = compares.trim_end_matches('/');
    unit == c
        || unit.strip_prefix(c).is_some_and(|r| r.starts_with("::"))
        || (!c.contains("::") && crate::eval::path_of(unit) == c)
        || unit.strip_prefix(c).is_some_and(|r| r.starts_with('/'))
}

/// VMOD018 when the differential runner compares something the impl `n` does not bind (evidence-strength.md 4.2:
/// the item fits only an obligation whose reach target lies under `compares`); `None` when it fits.
///
/// A Must bound unit under `compares` fits; only a May one is Unresolved; none is decided no. An impl that binds
/// nothing is PLAN004's, not judged here.
// frob:ticket 01MB7WEV3X2WGCKND55BYETGBD
fn fit_ob(cx: &Cx<'_>, n: &PlanNode, runner: &str, compares: &str) -> Option<Ob> {
    if n.whole_sorry {
        return None;
    }
    let bound: Vec<&crate::types::Status> = Cx::realizations(n)
        .filter_map(|a| cx.results.get(a))
        .flat_map(|r| r.matches.iter())
        .filter(|(h, _)| under(&h.symref, compares))
        .map(|(h, _)| &h.status)
        .collect();
    if bound.iter().any(|s| **s == crate::types::Status::Must) {
        return None;
    }
    if bound.is_empty() && must_targets(cx, n).is_empty() {
        return None;
    }
    let undecided = !bound.is_empty();
    let mut ob = Ob::new(
        "VMOD018",
        "reach",
        n,
        format!(
            "the differential runner {runner} cited for {} {} fit: it compares {compares}, which {}",
            n.name,
            if undecided { "may not" } else { "does not" },
            if undecided {
                "the impl only possibly binds"
            } else {
                "is not a unit the impl binds"
            },
        ),
    );
    ob.undecided = undecided;
    Some(ob)
}

/// The VMOD018 obligation for one differential runner and its oracle verdict; `None` when it is independent.
// frob:ticket 01M9X0DR2MYFTZ6NM2JFKPF7ZV
fn oracle_ob(n: &PlanNode, runner: &str, verdict: Component) -> Option<Ob> {
    let (why, undecided) = match verdict {
        Component::Yes => return None,
        Component::No(w) => (w, false),
        Component::Unknown(w) | Component::Opaque(w) => (w, true),
    };
    let mut ob = Ob::new(
        "VMOD018",
        "reach",
        n,
        format!(
            "the differential runner {runner} cited for {} {} an independent oracle: {why}",
            n.name,
            if undecided {
                "may not have"
            } else {
                "does not have"
            },
        ),
    );
    ob.undecided = undecided;
    Some(ob)
}

/// The VMOD018 obligation for one cited test and its walk verdict; `None` when the test reaches the unit.
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn component_ob(n: &PlanNode, clause: &str, test: &str, verdict: Component) -> Option<Ob> {
    let (why, undecided, reason) = match verdict {
        Component::Yes => return None,
        Component::No(w) => (w, false, None),
        Component::Unknown(w) => (w, true, None),
        Component::Opaque(w) => (w, true, Some(Reason::PatchOpaque)),
    };
    let mut ob = Ob::new(
        "VMOD018",
        "reach",
        n,
        format!(
            "verified_by {clause} of {} cites {test}, which {} reach a unit {} binds: {why}",
            n.name,
            if undecided { "may not" } else { "does not" },
            n.name
        ),
    );
    ob.undecided = undecided;
    ob.reason = reason;
    Some(ob)
}

/// The resolved `verified_by ... for idempotent` clauses of `n`.
fn idempotent_clauses<'a>(cx: &Cx<'a>, n: &'a PlanNode) -> Vec<&'a ClauseResult> {
    n.clauses
        .iter()
        .filter(|c| c.realization_kind.is_none() && c.pair == Some(ClauseFor::Idempotent))
        .filter_map(|c| cx.results.get(c.anchor.as_str()).copied())
        .collect()
}

/// PLAN006 for an impl of an `idempotent` step: it owes a test that calls its unit twice with a shared argument.
///
/// The test repeats the call with a shared unmodified argument and asserts on the second result or a later state read
/// (evidence-strength.md slice 3, step-properties.md 3.1).
// frob:ticket 01M9WXZ80AX255ZB5S864DVW47
fn idempotent_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    idempotent_targets(cx, n)
        .and_then(|targets| idempotent_gap(cx, n, &targets))
        .map(|(detail, undecided)| idempotent_ob(n, detail, undecided))
        .into_iter()
        .collect()
}

/// The symrefs `n` must repeat-test, or `None` when `n` owes no idempotence evidence.
fn idempotent_targets<'a>(cx: &Cx<'a>, n: &PlanNode) -> Option<BTreeSet<&'a str>> {
    let step_idem = n
        .impl_step
        .as_deref()
        .and_then(|s| cx.nodes.get(s))
        .is_some_and(|s| s.idempotent);
    if !step_idem || n.whole_sorry {
        return None;
    }
    // PLAN004 / SYS004 already report an impl that binds nothing
    Some(must_targets(cx, n)).filter(|t| !t.is_empty())
}

/// The PLAN006 obligation for `n`.
fn idempotent_ob(n: &PlanNode, detail: String, undecided: bool) -> Ob {
    let mut ob = Ob::new("PLAN006", "uncovered_fact", n, detail);
    ob.undecided = undecided;
    ob
}

/// What `n` still owes for its idempotent step, as its detail and whether the verdict is undecided; `None` when covered.
fn idempotent_gap(cx: &Cx<'_>, n: &PlanNode, targets: &BTreeSet<&str>) -> Option<(String, bool)> {
    let clauses = idempotent_clauses(cx, n);
    if clauses.is_empty() {
        return Some((
            format!(
                "{} implements an idempotent step but has no verified_by ... for idempotent",
                n.name
            ),
            false,
        ));
    }
    let (undecided, mut why) = match unmet_repeat(cx, &clauses, targets) {
        Ok(()) => return None,
        Err(unmet) => unmet,
    };
    if cx.reach.is_none() {
        return Some((
            format!("{}: the idempotent evidence cites no test unit", n.name),
            false,
        ));
    }
    why.sort();
    why.dedup();
    Some((
        format!(
            "{} implements an idempotent step but no cited test calls it twice with a shared argument and asserts on the second result ({})",
            n.name,
            why.join("; ")
        ),
        undecided,
    ))
}

/// How a scenario is started, from its first main-chain element (grmb-spec 12.6, D199).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trigger {
    /// A `timer` or `device` actor starts it.
    Timed,
    /// Another actor, or the system, starts it.
    Other,
    /// The first element does not resolve to a known owner.
    Unknown,
}

impl<'a> Cx<'a> {
    /// The kind word of a step owner: `system`, an actor kind word, or `None` when unknown.
    fn owner_kind(&self, step: &str) -> Option<&str> {
        let owner = self.nodes.get(step)?.owner.as_str();
        if owner == "system" {
            return Some("system");
        }
        self.nodes.get(owner)?.actor_kind.as_deref()
    }

    /// How the scenario `sc` starts, following leading includes.
    fn trigger(&self, sc: &str, seen: &mut BTreeSet<String>) -> Trigger {
        let mut at = sc;
        loop {
            if !seen.insert(at.to_owned()) {
                return Trigger::Unknown;
            }
            let Some(first) = self.nodes.get(at).and_then(|n| n.first.as_deref()) else {
                return Trigger::Unknown;
            };
            if first.starts_with("scenario/") {
                at = first;
                continue;
            }
            return match self.owner_kind(first) {
                Some("timer" | "device") => Trigger::Timed,
                Some(_) => Trigger::Other,
                None => Trigger::Unknown,
            };
        }
    }

    /// Scenarios an impl serves: its own, or every scenario using the step for `for *`.
    fn served(&self, i: &PlanNode, step: &str) -> Vec<&'a PlanNode> {
        match i.impl_scenario.as_deref() {
            Some(sc) => self.nodes.get(sc).copied().into_iter().collect(),
            None => self
                .nodes
                .values()
                .copied()
                .filter(|s| s.kind == "scenario" && s.uses.iter().any(|u| u == step))
                .collect(),
        }
    }

    /// Pages reachable from an entry page along `from` edges (grmb-spec 12.7).
    fn reach(&self) -> BTreeSet<&'a str> {
        let mut children: BTreeMap<&str, Vec<&'a str>> = BTreeMap::new();
        for n in self.nodes.values().filter(|n| n.kind == "page") {
            for f in &n.from {
                children
                    .entry(f.as_str())
                    .or_default()
                    .push(n.anchor.as_str());
            }
        }
        let mut reach: BTreeSet<&str> = BTreeSet::new();
        let mut work: Vec<&str> = self
            .nodes
            .values()
            .filter(|n| n.kind == "page" && n.entry)
            .map(|n| n.anchor.as_str())
            .collect();
        while let Some(page) = work.pop() {
            if !reach.insert(page) {
                continue;
            }
            work.extend(children.get(page).into_iter().flatten().copied());
        }
        reach
    }
}

/// True when any of `kinds` is one of `want`.
fn any_kind(kinds: &BTreeSet<&str>, want: &[&str]) -> bool {
    kinds.iter().any(|k| want.contains(k))
}

// frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
/// PLAN007 for an impl: its realization kinds against the affordance rule of the step owner.
fn affordance_ob(cx: &Cx<'_>, i: &PlanNode) -> Option<Ob> {
    let step = i.impl_step.as_deref()?;
    let kinds: BTreeSet<&str> = i
        .clauses
        .iter()
        .filter_map(|c| c.realization_kind.as_deref())
        .collect();
    if kinds.is_empty() {
        return None;
    }
    let owner = cx.owner_kind(step)?;
    let list = kinds.iter().copied().collect::<Vec<_>>().join(", ");
    let mut ob = Ob::new(
        "PLAN007",
        "",
        i,
        format!("realization kinds [{list}] do not satisfy the affordance rule of a {owner} step"),
    );
    if owner == "system" {
        if any_kind(&kinds, &["handler"]) {
            return None;
        }
        if !any_kind(&kinds, &["isr", "driver"]) {
            return Some(ob);
        }
        let served = cx.served(i, step);
        let triggers: Vec<Trigger> = served
            .iter()
            .map(|s| cx.trigger(&s.anchor, &mut BTreeSet::new()))
            .collect();
        tracing::debug!(impl_ = %i.anchor, ?triggers, "system step isr/driver needs timed triggers");
        if triggers.is_empty() || triggers.contains(&Trigger::Other) {
            return Some(ob);
        }
        if triggers.contains(&Trigger::Unknown) {
            ob.undecided = true;
            return Some(ob);
        }
        return None;
    }
    // an actor's own `channel` clause replaces the class row; V3-C01 judges it instead
    if cx
        .nodes
        .get(cx.nodes.get(step)?.owner.as_str())?
        .channels
        .is_some()
    {
        return None;
    }
    let want = grimble_model::channels::builtin().channels(owner)?;
    (!kinds.iter().any(|k| want.iter().any(|w| w == k))).then_some(ob)
}

/// PLAN009 for an impl: the Must owner of a bound realization differs from its `in node`.
fn node_mismatch_ob(cx: &Cx<'_>, owners: &Owners, i: &PlanNode) -> Option<Ob> {
    let want = i.node.as_deref()?.trim_start_matches("node/");
    for c in i.clauses.iter().filter(|c| c.realization_kind.is_some()) {
        let Some(res) = cx.results.get(c.anchor.as_str()) else {
            continue;
        };
        for (hit, _) in &res.matches {
            let Some(uo) = owners.units.get(&hit.symref) else {
                continue;
            };
            if let gob_walk::Owner::Must(n) = &uo.merged.owner
                && n.as_str().trim_start_matches("node/") != want
            {
                return Some(Ob::new(
                    "PLAN009",
                    "",
                    i,
                    format!(
                        "{} is declared in node {want} but {} is owned by {}",
                        i.name,
                        hit.symref,
                        n.as_str()
                    ),
                ));
            }
        }
    }
    None
}

/// Does the written `for` pair of a `verified_by` name the collected `(step, variant)` pair?
pub(crate) fn pair_names(written: &str, step: &str, variant: &str) -> bool {
    let full = step.split_once('/').map_or(step, |(_, f)| f);
    let Some(head) = written
        .strip_suffix(variant)
        .and_then(|h| h.strip_suffix('.'))
    else {
        return false;
    };
    full == head || full.ends_with(&format!(".{head}"))
}

/// Anchors of the `verified_by ... for` clauses among `clauses` that name the pair `(step, variant)`.
///
/// Evidence is split by owner (evidence-strength.md 2.1): a scenario arm is covered only by the
/// scenario's own clauses, an outcome-map entry only by its waypoint's. A clause on an impl or a
/// waypoint never discharges a scenario arm, and the reverse.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn covering_evidence<'s>(clauses: &'s [PlanClause], step: &str, variant: &str) -> Vec<&'s str> {
    clauses
        .iter()
        .filter(|c| c.realization_kind.is_none())
        .filter(|c| {
            c.pair
                .as_ref()
                .and_then(ClauseFor::pair_text)
                .is_some_and(|w| pair_names(w, step, variant))
        })
        .map(|c| c.anchor.as_str())
        .collect()
}

/// The obligations of the waypoints of the impl `n`: each outcome-map entry is owed a counting
/// `verified_by ... for STEP.VARIANT` in that waypoint's body (PLAN006); a waypoint's `for` must name
/// one of its own entries (PLAN006); and its clauses must cite test units (VMOD014).
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn waypoint_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    let mut out = Vec::new();
    for w in &n.waypoints {
        if !n.whole_sorry {
            out.extend(uncovered_map_entries(cx, n, w));
        }
        out.extend(unowed_waypoint_pairs(n, w));
        out.extend(waypoint_not_evidence(cx, w));
    }
    out
}

/// An obligation anchored on the waypoint `w`.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn waypoint_ob(rule: &'static str, kind: &'static str, w: &PlanWaypoint, detail: String) -> Ob {
    Ob {
        rule,
        kind,
        anchor: w.anchor.clone(),
        detail,
        undecided: false,
        sys004_dup: false,
        reason: None,
    }
}

/// PLAN006 for each map target of `w` that no counting clause of the waypoint covers.
///
/// An impl whose step does not resolve can name no pair, so each entry stays owed (fail closed).
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn uncovered_map_entries(cx: &Cx<'_>, n: &PlanNode, w: &PlanWaypoint) -> Vec<Ob> {
    let mut out = Vec::new();
    for variant in &w.targets {
        let ev = n
            .impl_step
            .as_deref()
            .map(|st| covering_evidence(&w.clauses, st, variant))
            .unwrap_or_default();
        if ev.iter().any(|a| cx.ok_evidence(a, false)) {
            continue;
        }
        let step = n
            .impl_step
            .as_deref()
            .map_or("?", |s| s.split_once('/').map_or(s, |(_, f)| f));
        let mut ob = waypoint_ob(
            "PLAN006",
            "uncovered_map_entry",
            w,
            format!(
                "outcome-map entry => {variant} of {} has no covering verified_by ... for {step}.{variant} in the waypoint{}",
                w.anchor,
                why_not_counting(cx, &ev)
            ),
        );
        ob.undecided = ev.iter().any(|a| cx.ok_evidence(a, true));
        tracing::debug!(waypoint = %w.anchor, variant = %variant, undecided = ob.undecided, "uncovered outcome-map entry");
        out.push(ob);
    }
    out
}

/// PLAN006 for each `verified_by ... for` of `w` that names nothing the waypoint owes: a pair other than
/// one of its map entries, or a step fact (the impl owns `idempotent`).
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn unowed_waypoint_pairs(n: &PlanNode, w: &PlanWaypoint) -> Vec<Ob> {
    let mut out = Vec::new();
    for c in &w.clauses {
        let Some(pair) = c.pair.as_ref() else {
            continue;
        };
        let written = pair.pair_text().unwrap_or("idempotent");
        let owed = pair.pair_text().is_some_and(|p| {
            n.impl_step
                .as_deref()
                .is_some_and(|st| w.targets.iter().any(|v| pair_names(p, st, v)))
        });
        if owed {
            continue;
        }
        out.push(waypoint_ob(
            "PLAN006",
            "unbound_evidence",
            w,
            format!(
                "verified_by ... for {written} on {} names no outcome-map entry of the waypoint",
                w.anchor
            ),
        ));
    }
    out
}

/// VMOD014 for each clause of `w` that surely cites no test unit.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn waypoint_not_evidence(cx: &Cx<'_>, w: &PlanWaypoint) -> Vec<Ob> {
    let anchors: Vec<&str> = w.clauses.iter().map(|c| c.anchor.as_str()).collect();
    cited_not_evidence(cx, anchors)
        .into_iter()
        .map(|(a, units)| {
            waypoint_ob(
                "VMOD014",
                "not_evidence",
                w,
                format!(
                    "verified_by {a} of {} cites {units}, which is not a test unit",
                    w.anchor
                ),
            )
        })
        .collect()
}

/// PLAN006 for a scenario: one obligation per collected pair no resolving `verified_by ... for` covers.
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn uncovered_pair_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    let mut out = Vec::new();
    for c in &n.collected {
        // an impl that writes per-arm evidence owns the arms of its step: the obligation moved there
        if v3::arms_owned_by_impl(cx, &c.step) {
            continue;
        }
        let ev = covering_evidence(&n.clauses, &c.step, &c.variant);
        if ev.iter().any(|a| cx.ok_evidence(a, false)) {
            continue;
        }
        let step = c.step.split_once('/').map_or(c.step.as_str(), |(_, f)| f);
        let arm = c.handled_by.as_deref().unwrap_or("none (propagates)");
        let mut ob = Ob::new(
            "PLAN006",
            "uncovered_arm",
            n,
            format!(
                "pair {}.{} of {} has no covering verified_by ... for; arm: {arm}{}",
                step,
                c.variant,
                n.name,
                why_not_counting(cx, &ev)
            ),
        );
        ob.undecided = ev.iter().any(|a| cx.ok_evidence(a, true));
        tracing::debug!(anchor = %n.anchor, step = %c.step, variant = %c.variant, undecided = ob.undecided, "uncovered collected pair");
        out.push(ob);
    }
    out
}

/// PLAN006 for the `verified_by ... for PAIR` clauses of a scenario or an impl that name no pair they can cover:
/// a scenario covers only outcomes of the steps it uses, an impl only outcomes of its own step.
// frob:ticket 01M9PNSX31316VCTF48967H8AN
fn unbound_pair_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    let mut out = Vec::new();
    for c in n.clauses.iter().filter(|c| c.realization_kind.is_none()) {
        let Some(pair) = c.pair.as_ref() else {
            continue;
        };
        let Some(written) = pair.pair_text() else {
            // `for idempotent` is bound only on an impl of a step that is declared idempotent
            let step_idem = n
                .impl_step
                .as_deref()
                .and_then(|s| cx.nodes.get(s))
                .is_some_and(|s| s.idempotent);
            if n.kind != "impl" || !step_idem {
                out.push(Ob::new(
                    "PLAN006",
                    "unbound_evidence",
                    n,
                    format!(
                        "verified_by ... for idempotent on {} is not on an impl of an idempotent step",
                        n.name
                    ),
                ));
            }
            continue;
        };
        let steps: Vec<&str> = if n.kind == "scenario" {
            n.uses.iter().map(String::as_str).collect()
        } else {
            n.impl_step.as_deref().into_iter().collect()
        };
        let bound = steps.iter().any(|st| {
            cx.nodes
                .get(*st)
                .is_some_and(|sn| sn.outcomes.iter().any(|(v, _)| pair_names(written, st, v)))
        });
        if bound {
            continue;
        }
        tracing::debug!(anchor = %n.anchor, pair = written, "verified_by for names no pair it can cover");
        out.push(Ob::new(
            "PLAN006",
            "unbound_evidence",
            n,
            format!(
                "verified_by ... for {written} on {} names no pair it can cover",
                n.name
            ),
        ));
    }
    out
}

/// PLAN002, PLAN007, PLAN008, PLAN009 and PLAN010: the rules that are findings only, never graph JSON.
fn finding_obligations(cx: &Cx<'_>, owners: &Owners) -> Vec<Ob> {
    let mut out: Vec<Ob> = Vec::new();
    let included: BTreeSet<&str> = cx
        .nodes
        .values()
        .filter(|n| n.kind == "scenario")
        .flat_map(|n| n.includes.iter().map(String::as_str))
        .collect();
    let reach = cx.reach();
    for n in cx.nodes.values() {
        match n.kind {
            "scenario" => {
                let coarse = n.realizes.iter().find(|g| {
                    cx.nodes
                        .get(g.as_str())
                        .is_some_and(|g| g.kind == "goal" && !g.leaf)
                });
                if let Some(g) = coarse {
                    out.push(Ob::new(
                        "PLAN002",
                        "",
                        n,
                        format!("{} realizes {g}, a goal with children", n.name),
                    ));
                }
                if n.realizes.is_empty() && !included.contains(n.anchor.as_str()) {
                    out.push(Ob::new(
                        "PLAN010",
                        "",
                        n,
                        format!("{} realizes no goal and no scenario includes it", n.name),
                    ));
                }
            }
            "impl" => {
                out.extend(affordance_ob(cx, n));
                out.extend(v3::channel_ob(cx, n));
                out.extend(node_mismatch_ob(cx, owners, n));
                if let Some(p) = n.pages.iter().find(|p| !reach.contains(p.as_str())) {
                    out.push(Ob::new(
                        "PLAN008",
                        "",
                        n,
                        format!("{} requires page {p}, which no entry reaches", n.name),
                    ));
                }
            }
            "page" if !reach.contains(n.anchor.as_str()) => {
                out.push(Ob::new(
                    "PLAN008",
                    "",
                    n,
                    format!("page {} is not reachable from an entry page", n.name),
                ));
            }
            _ => {}
        }
    }
    out.sort_by(|a, b| (&a.anchor, a.rule, &a.detail).cmp(&(&b.anchor, b.rule, &b.detail)));
    out
}

fn obligations(cx: &Cx<'_>) -> Vec<Value> {
    typed_obligations(cx).iter().map(Ob::json).collect()
}

/// The planning obligations as binding findings, with the subjects each PLAN rule examined.
#[derive(Debug, Default)]
pub struct PlanFindings {
    /// PLAN001 to PLAN010 findings (Error when decided, Unresolved on a May selector or unknown trigger).
    pub findings: Vec<BindFinding>,
    /// Subjects examined per rule.
    pub subjects: BTreeMap<&'static str, usize>,
}

// frob:ticket 01M69AXE9FSCASMNDSMA1A7YMH
// frob:ticket 01M69AXECHS0CVMJ58HWR05MGF
// frob:ticket 01M4FDBERB4M7E9RG2HD4J3YZ2
/// Lift the PLAN001 to PLAN010 obligations of the planning graph to findings.
pub fn findings(model: &Model, rel: &Relation, owners: &Owners) -> PlanFindings {
    findings_with_facts(model, rel, owners, &BTreeMap::new())
}

// frob:ticket 01M69BW9J521P25FVVAK6GAMTK
/// [`findings`] plus the outcome-map planning (PLAN041) of every waypoint with error `facts`.
///
/// `facts` is keyed by waypoint anchor (`impl/.../wp[NAME]`); a waypoint with no entry has no
/// code-level error facts to judge and yields nothing.
pub fn findings_with_facts(
    model: &Model,
    rel: &Relation,
    owners: &Owners,
    facts: &BTreeMap<String, ErrorFacts>,
) -> PlanFindings {
    findings_with_evidence(model, rel, owners, facts, None)
}

// frob:ticket 01M9WXZ80AX255ZB5S864DVW47
/// [`findings_with_facts`] plus the repeated-call check of `for idempotent` evidence, read from `reach`.
///
/// Without `reach` a `for idempotent` clause that cites a test unit counts as met.
pub fn findings_with_evidence(
    model: &Model,
    rel: &Relation,
    owners: &Owners,
    facts: &BTreeMap<String, ErrorFacts>,
    reach: Option<Reach<'_>>,
) -> PlanFindings {
    let mut out = PlanFindings::default();
    let boundaries = model
        .entities
        .values()
        .any(|e| e.kind == EntityKind::Boundary);
    if model.plan.is_empty() && !boundaries {
        return out;
    }
    let mut cx = Cx::build(model, rel);
    cx.reach = reach;
    count_subjects(model, &cx, &mut out);
    lift_obligations(model, &cx, owners, &mut out);
    out.findings
        .extend(crate::behaviour::lift(model, &cx, owners));
    lift_outcome_maps(model, facts, &mut out);
    tracing::info!(
        findings = out.findings.len(),
        "plan obligations lifted to findings"
    );
    out
}

/// Plan the outcome map of every waypoint that has error `facts`, lifting the Unresolved findings.
///
/// A waypoint that declares `=>` mappings carries an outcome-map claim naming its sources, which
/// resolves a non-Exact set to Conditional (D121); one without stays Unresolved (PLAN041).
fn lift_outcome_maps(model: &Model, facts: &BTreeMap<String, ErrorFacts>, out: &mut PlanFindings) {
    for p in &model.plan {
        for w in &p.node.waypoints {
            let Some(f) = facts.get(&w.anchor) else {
                continue;
            };
            *out.subjects.entry(OUTCOME_RULE).or_default() += 1;
            let claim = (!w.mapped.is_empty()).then(|| OutcomeMapClaim {
                label: format!("outcome map of {}", w.anchor),
                errors: w.mapped.iter().cloned().collect(),
            });
            let plan = plan_outcome_map(&p.node.anchor, &w.anchor, f.clone(), claim.as_ref());
            tracing::debug!(anchor = %w.anchor, findings = plan.findings.len(), "waypoint outcome map planned");
            out.findings.extend(plan.findings);
        }
    }
}

/// What the error facts of one waypoint say, for the outage claims (language-v2 L12, step 0).
///
/// The crossing targets of the waypoint are not here: they come from the symbol graph, read by `outage`.
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
#[derive(Clone, Debug)]
pub struct WaypointErrors {
    /// `impl/.../wp[NAME]`.
    pub anchor: String,
    /// The anchor of the step the impl realizes.
    pub step: Option<String>,
    /// The raw facts of the waypoint.
    pub facts: ErrorFacts,
    /// The members of the error set when it is decided: Exact, closed and conditional on no claim.
    /// `None` is undecided: Bounds, Unknown, open, or only Conditional (an author-asserted outcome map
    /// counts as decided only under a live approval, and no approval hook exists yet, so it fails closed).
    pub decided: Option<BTreeSet<String>>,
    /// The outcome-map claims the answer is conditional on.
    pub assumed: Vec<String>,
    /// The written outcome map: error member to step variant.
    pub mapped: BTreeMap<String, String>,
}

/// The error facts of every waypoint that has some, with its outcome map and what is decided.
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
pub fn waypoint_errors(model: &Model, facts: &BTreeMap<String, ErrorFacts>) -> Vec<WaypointErrors> {
    let mut out = Vec::new();
    for p in &model.plan {
        for w in &p.node.waypoints {
            let Some(f) = facts.get(&w.anchor) else {
                continue;
            };
            let decided = match &f.errors {
                gob_ir::Answer::Exact(s) if !s.open && f.assumed.is_empty() => {
                    Some(s.members.clone())
                }
                _ => None,
            };
            out.push(WaypointErrors {
                anchor: w.anchor.clone(),
                step: p.node.impl_step.clone(),
                facts: f.clone(),
                decided,
                assumed: f.assumed.clone(),
                mapped: w.maps.iter().cloned().collect(),
            });
        }
    }
    out
}

/// Count the outcome-map entries (PLAN006) of `n`'s waypoints.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn count_map_entries(n: &PlanNode, out: &mut PlanFindings) {
    let entries: usize = n.waypoints.iter().map(|w| w.targets.len()).sum();
    if entries > 0 {
        *out.subjects.entry("PLAN006").or_default() += entries;
    }
}

/// Count the waypoint evidence clauses (VMOD014) of `n`'s chain.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn count_waypoint_clauses(n: &PlanNode, out: &mut PlanFindings) {
    let clauses: usize = n.waypoints.iter().map(|w| w.clauses.len()).sum();
    if clauses > 0 {
        *out.subjects.entry("VMOD014").or_default() += clauses;
    }
}

/// Count the subjects each PLAN rule examines over the graph nodes of `cx`.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn count_subjects(model: &Model, cx: &Cx<'_>, out: &mut PlanFindings) {
    let boundaries = model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Boundary)
        .count();
    if boundaries > 0 {
        *out.subjects.entry("PLAN005").or_default() += boundaries;
    }
    let critical = critical_subjects(cx) + boundaries;
    if critical > 0 {
        *out.subjects.entry(tier::RULE).or_default() += critical;
    }
    for n in cx.nodes.values() {
        count_node_subjects(n, cx, out);
    }
}

/// Count the subjects each PLAN rule examines for the one graph node `n`.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn count_node_subjects(n: &PlanNode, cx: &Cx<'_>, out: &mut PlanFindings) {
    let evidence = Cx::evidence(n).len();
    if evidence > 0 {
        *out.subjects.entry("VMOD014").or_default() += evidence;
    }
    count_map_entries(n, out);
    count_waypoint_clauses(n, out);
    match n.kind {
        "goal" if n.leaf => {
            *out.subjects.entry("PLAN001").or_default() += 1;
            if !n.survives.is_empty() || !n.survives_unresolved.is_empty() {
                *out.subjects.entry("PLAN073").or_default() +=
                    n.survives.len() + n.survives_unresolved.len();
            }
            if owes_own_evidence(n) || evidence > 0 {
                *out.subjects.entry("PLAN005").or_default() += 1;
            }
        }
        "actor" if !n.never_uses.is_empty() || !n.never_uses_unresolved.is_empty() => {
            *out.subjects.entry("PLAN071").or_default() += n.never_uses.len();
            *out.subjects.entry("PLAN073").or_default() +=
                n.never_uses.len() + n.never_uses_unresolved.len();
        }
        "scenario" => {
            *out.subjects.entry("PLAN003").or_default() += n.uses.len();
            if n.leaves.iter().any(|l| !l.evidence.is_empty()) {
                *out.subjects.entry("PLAN072").or_default() += n.leaves.len();
            }
            *out.subjects.entry("PLAN006").or_default() += n.collected.len();
            *out.subjects.entry("PLAN005").or_default() += 1;
            *out.subjects.entry("PLAN002").or_default() += 1;
            *out.subjects.entry("PLAN010").or_default() += 1;
        }
        "impl" | "page" => {
            *out.subjects.entry("PLAN004").or_default() += 1;
            *out.subjects.entry("PLAN005").or_default() += 1;
            if n.kind == "impl"
                && n.impl_step
                    .as_deref()
                    .and_then(|s| cx.nodes.get(s))
                    .is_some_and(|s| s.idempotent)
            {
                *out.subjects.entry("PLAN006").or_default() += 1;
            }
            if n.kind == "page" || !n.pages.is_empty() {
                *out.subjects.entry("PLAN008").or_default() += 1;
            }
            if n.kind == "impl" {
                if n.clauses.iter().any(|c| c.realization_kind.is_some()) {
                    *out.subjects.entry("PLAN007").or_default() += 1;
                    if n.impl_step
                        .as_deref()
                        .and_then(|s| cx.nodes.get(s))
                        .and_then(|s| cx.nodes.get(s.owner.as_str()))
                        .is_some_and(|a| a.channels.is_some())
                    {
                        *out.subjects.entry("PLAN074").or_default() += 1;
                    }
                }
                if n.node.is_some() {
                    *out.subjects.entry("PLAN009").or_default() += 1;
                }
            }
        }
        _ => {}
    }
}

/// How many critical planning obligations VMOD021 examines: each critical owner's own evidence, arms and outcome-map
/// entries, and each critical `idempotent` obligation.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn critical_subjects(cx: &Cx<'_>) -> usize {
    let mut n = 0;
    for node in cx.nodes.values() {
        if cx.critical.contains_key(&node.anchor) {
            n += usize::from(owes_works(node))
                + node.collected.len()
                + node
                    .waypoints
                    .iter()
                    .map(|w| w.targets.len())
                    .sum::<usize>();
        }
        let idem = idempotent_targets(cx, node).is_some_and(|t| {
            cx.critical.contains_key(&node.anchor) || idempotent_critical(cx, node, &t).is_some()
        });
        n += usize::from(idem);
    }
    n
}

/// The file and span of every planning node and of every waypoint of an impl chain, by anchor.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn plan_sites(model: &Model) -> BTreeMap<&str, (&str, (usize, usize))> {
    let mut site = BTreeMap::new();
    for p in &model.plan {
        let file = p.file.as_str();
        site.insert(
            p.node.anchor.as_str(),
            (file, (p.node.span.start, p.node.span.end)),
        );
        for w in &p.node.waypoints {
            site.insert(w.anchor.as_str(), (file, (w.span.start, w.span.end)));
        }
    }
    site
}

/// Lift the PLAN obligations of `cx` to findings in `out`, located by the plan sites of `model`.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn lift_obligations(model: &Model, cx: &Cx<'_>, owners: &Owners, out: &mut PlanFindings) {
    let site = plan_sites(model);
    let mut obs = typed_obligations(cx);
    obs.extend(boundary_obligations(model, cx));
    obs.extend(finding_obligations(cx, owners));
    // One root cause, one finding: an unrealized goal or a dangling scenario is
    // trivially unverified too, so PLAN005 yields to PLAN001/PLAN010 on the anchor.
    let rooted: BTreeSet<String> = obs
        .iter()
        .filter(|o| matches!(o.rule, "PLAN001" | "PLAN010"))
        .map(|o| o.anchor.clone())
        .collect();
    for ob in obs {
        if ob.rule == "PLAN005" && rooted.contains(&ob.anchor) {
            tracing::debug!(anchor = %ob.anchor, "PLAN005 suppressed; a root-cause planning finding covers the anchor");
            continue;
        }
        if ob.sys004_dup {
            tracing::debug!(anchor = %ob.anchor, "PLAN004 on an empty selector is SYS004; not reported twice");
            continue;
        }
        let at = site
            .get(ob.anchor.as_str())
            .copied()
            .or_else(|| boundary_site(model, &ob.anchor));
        tracing::debug!(rule = ob.rule, anchor = %ob.anchor, undecided = ob.undecided, "plan obligation lifted");
        out.findings.push(if ob.undecided {
            let why = if let Some(r) = ob.reason {
                r
            } else if ob.rule == "VMOD018" {
                Reason::UnresolvedEdge
            } else {
                Reason::MayOnlyOwner
            };
            BindFinding::unresolved(ob.rule, why, &ob.detail, &ob.anchor, at)
        } else {
            BindFinding {
                rule: ob.rule,
                severity: Severity::Error,
                file: at.map(|(f, _)| f.to_owned()),
                range: at.map(|(_, r)| r),
                message: ob.detail,
                reason: None,
                required: false,
                anchor: ob.anchor,
            }
        });
    }
}

fn edge_json(e: &PlanEdge) -> Value {
    let mut v = json!({
        "kind": e.kind, "from": e.from, "to": e.to, "anchor": null, "contract": null,
    });
    if let Some(s) = &e.scenario {
        v["scenario"] = json!(s);
    }
    v
}

/// The evidence items of every planning item for the plan graph (evidence-strength.md 5.1, slice 3).
///
/// Per anchor, one object per cited test unit of each `verified_by` clause: `{clause, for, unit, kind,
/// asserts, assertion_sites, via_helper, counts, why}`; a clause that cites only non-stub cases gives one
/// `{clause, for, case: true, kind: "test"}` object, or with `[[evidence.runner]]` declared one object per
/// runner that runs its cases, which adds `{runner, cases}`. `kind` is `test`, `property` or `static`; a case runner whose
/// `oracle` check passes is `differential`. `counts` is `yes`, `no` or `unknown` from the assertion
/// and generated-input rules (slice 3); the level follows with slices 5 and 6.
// frob:ticket 01M9X0DNS8YE3DKM6SFW2G4ECA
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
pub fn evidence_items(
    model: &Model,
    rel: &Relation,
    reach: Reach<'_>,
) -> BTreeMap<String, Vec<Value>> {
    let mut out: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    if model.plan.is_empty() {
        return out;
    }
    let mut cx = Cx::build(model, rel);
    cx.reach = Some(reach);
    for n in cx.nodes.values() {
        for c in n.clauses.iter().filter(|c| c.realization_kind.is_none()) {
            let Some(r) = cx.results.get(c.anchor.as_str()) else {
                continue;
            };
            let target = match &c.pair {
                Some(ClauseFor::Pair(p)) => json!(p),
                Some(ClauseFor::Idempotent) => json!("idempotent"),
                None => Value::Null,
            };
            let list = out.entry(n.anchor.clone()).or_default();
            for hit in r.test_hits() {
                let item = reach.item(&hit.symref);
                let verdict = r.verdicts.get(&hit.symref);
                list.push(json!({
                    "clause": c.anchor,
                    "for": target,
                    "unit": item.unit,
                    "kind": item.kind.word(),
                    "asserts": item.asserts.word(),
                    "assertion_sites": item.sites,
                    "via_helper": item.via_helper,
                    "counts": verdict.map_or("unknown", |v| v.word()),
                    "why": verdict.and_then(|v| v.why()),
                }));
                if let (Some(m), Some(last)) = (&item.skip, list.last_mut()) {
                    last["skip"] = json!({"source": m.source, "reason": m.reason});
                }
            }
            if r.case_ok && r.case_runners.is_empty() {
                list.push(json!({
                    "clause": c.anchor, "for": target, "case": true, "kind": "test",
                }));
            }
            for run in &r.case_runners {
                let kind = if oracle_independent(&cx, run) == Some(true) {
                    "differential"
                } else {
                    "test"
                };
                list.push(json!({
                    "clause": c.anchor, "for": target, "case": true, "kind": kind,
                    "runner": run.unit, "cases": run.cases.len(),
                }));
            }
        }
    }
    out.retain(|_, v| !v.is_empty());
    out
}

/// Compute statuses, roll-ups, edges and obligations of the planning graph.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
pub fn report(model: &Model, rel: &Relation) -> PlanReport {
    if model.plan.is_empty() {
        return PlanReport::default();
    }
    let cx = Cx::build(model, rel);
    let mut fields = BTreeMap::new();
    for n in cx.nodes.values() {
        let mut m = Map::new();
        m.insert("status".into(), json!(cx.status(n, false).word()));
        m.insert("status_hi".into(), json!(cx.status(n, true).word()));
        m.insert("level".into(), level(n));
        m.insert("system".into(), json!(n.system));
        if let Some(mut p) = plan_object(n) {
            if let Some(why) = cx.critical.get(&n.anchor) {
                p["critical"] = json!(why);
            }
            m.insert("plan".into(), p);
        }
        if let Some(r) = cx.rollup(n) {
            m.insert("rollup".into(), r);
        }
        let files = clause_files(n);
        if !files.is_empty() {
            m.insert("files".into(), json!(files));
        }
        fields.insert(n.anchor.clone(), m);
    }
    let out = PlanReport {
        fields,
        edges: model.plan_edges.iter().map(edge_json).collect(),
        obligations: obligations(&cx),
    };
    tracing::info!(
        entities = out.fields.len(),
        edges = out.edges.len(),
        obligations = out.obligations.len(),
        "plan report built"
    );
    out
}

/// The impls of every step `n` uses, directly or through included scenarios.
// frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
fn scenario_impls<'a>(cx: &Cx<'a>, n: &'a PlanNode) -> Vec<&'a PlanNode> {
    let mut out: Vec<&PlanNode> = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut stack = vec![n];
    while let Some(n) = stack.pop() {
        if !seen.insert(n.anchor.as_str()) {
            continue;
        }
        for step in &n.uses {
            out.extend(cx.impls_of(step, &n.anchor).iter().copied());
        }
        stack.extend(
            n.includes
                .iter()
                .filter_map(|i| cx.nodes.get(i.as_str()).copied()),
        );
    }
    out
}

/// The tables a Must delete answers in the units reached from `starts`, and why the walk is open.
// frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
fn deleted_in(
    reach: Reach<'_>,
    deletes: &BTreeMap<String, Vec<crate::eval::Deleted>>,
    starts: &BTreeSet<&str>,
) -> crate::rest::ScenarioErase {
    let (units, unknown) = reach.reached(starts);
    let mut out = crate::rest::ScenarioErase::default();
    out.open.extend(unknown);
    for d in units.iter().filter_map(|u| deletes.get(u)).flatten() {
        match (&d.table, d.must) {
            (Some(t), true) => {
                out.answered
                    .insert(t.rsplit('.').next().unwrap_or(t).to_lowercase());
            }
            (None, true) => out.open.push(
                "a file removal or a delete of a table the model cannot name, which it cannot tie to a node".to_owned(),
            ),
            _ => out
                .open
                .push("a delete that is not surely this unit's own".to_owned()),
        }
    }
    out
}

/// What the units bound under each erasing scenario delete (design-guarantees.md 7, slice L16).
///
/// Only the units a Must-bound impl of a step the scenario uses reaches over Must calls count; a delete in an
/// unbound unit answers nothing. Keyed by the scenario's bare name.
// frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
pub fn erase_facts(
    model: &Model,
    rel: &Relation,
    reach: Reach<'_>,
    deletes: &BTreeMap<String, Vec<crate::eval::Deleted>>,
) -> BTreeMap<String, crate::rest::ScenarioErase> {
    let mut out = BTreeMap::new();
    let scenarios: Vec<&PlanNode> = model
        .plan
        .iter()
        .map(|p| &p.node)
        .filter(|n| n.kind == "scenario" && !n.erases.is_empty())
        .collect();
    if scenarios.is_empty() {
        return out;
    }
    let cx = Cx::build(model, rel);
    for n in scenarios {
        let starts: BTreeSet<&str> = scenario_impls(&cx, n)
            .into_iter()
            .flat_map(|i| must_targets(&cx, i))
            .collect();
        let name = n
            .anchor
            .split_once('/')
            .map_or(n.anchor.as_str(), |(_, b)| b);
        out.insert(name.to_owned(), deleted_in(reach, deletes, &starts));
    }
    out
}

#[cfg(test)]
mod derived_sorry_tests {
    use super::*;

    fn evidence_json(skip: Option<Value>) -> Value {
        let mut ev = json!({"clause": "c", "for": "idempotent", "unit": "t/test_a.py::test_x"});
        if let Some(s) = skip {
            ev["skip"] = s;
        }
        ev
    }

    fn plan_json(written: bool, skip: Option<Value>) -> Value {
        let ev = evidence_json(skip);
        let mut plan = json!({"evidence": [ev, ev.clone()]});
        if written {
            plan["sorry"] = json!(true);
        }
        plan
    }

    fn report(written: bool, skip: Option<Value>) -> PlanReport {
        let plan = plan_json(written, skip);
        let mut m = Map::new();
        m.insert("plan".into(), plan);
        let mut r = PlanReport::default();
        r.fields.insert("impl/a".into(), m);
        r
    }

    // frob:tests crates/grimble-bind/src/plan.rs::derived_sorries
    #[test]
    fn a_marked_test_is_one_derived_sorry_and_an_unmarked_one_is_none() {
        let s = json!({"source": "xfail", "reason": "flaky"});
        let got = derived_sorries(&report(false, Some(s)));
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].item, "t/test_a.py::test_x");
        assert_eq!(got[0].reason, "flaky");
        assert!(!got[0].written);
        assert!(derived_sorries(&report(false, None)).is_empty());
    }

    // frob:tests crates/grimble-bind/src/plan.rs::derived_sorries
    #[test]
    fn a_written_sorry_on_the_anchor_is_flagged_so_it_is_reported_once() {
        let s = json!({"source": "skipped", "reason": "later"});
        let got = derived_sorries(&report(true, Some(s)));
        assert_eq!(got.len(), 1);
        assert!(got[0].written);
        assert!(got[0].line().contains("reported once"));
    }

    // frob:tests crates/grimble-bind/src/plan.rs::DerivedSorry.line
    #[test]
    fn the_line_names_selector_reason_and_obligation() {
        let s = json!({"source": "xfail", "reason": "flaky on CI"});
        let line = derived_sorries(&report(false, Some(s)))[0].line();
        assert_eq!(
            line,
            "sorry (derived, xfail)  t/test_a.py::test_x  \"flaky on CI\"  for impl/a (idempotent)"
        );
    }
}
