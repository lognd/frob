//! Outage claims: `GOAL survives NODE, ...;` and `GOAL survives all but NODE, ...;` (language-v2.md 9,
//! design-guarantees.md 6, slice L12).
//!
//! An outage of node `B` fails every crossing edge into `B`. For each scenario of the goal the analysis
//! finds the crossings its steps make (the call graph from each waypoint of the step's impl), the
//! variants such a crossing can raise (from the waypoint's error facts and its outcome map), and where
//! the arms of the step take each variant:
//!
//! - arms uniformly `end ok` over a decided set of variants: the scenario survives;
//! - arms uniformly failing, over a Must crossing: CLAIM001;
//! - arms that differ, an undecided set, or a crossing that is only May or hidden: CLAIM003, required.
//!   An undecided set whose arms are all `end ok` is still CLAIM003 (it is a pass on partial facts).
//! - the fault edge (an error no map names) survives only if the governing `on_fault` ends `end ok`; no
//!   policy action does, so it never survives.
//!
//! Also read: a crossing in a unit no waypoint reaches (`at-start`, every scenario with a step in that
//! node needs `B`), a scenario whose first step's actor lives in `B`, and the lean closure (a needed `X`
//! that calls `Y` synchronously needs `Y`: `leans-on X`).
//!
//! An `all but` entry that no scenario needs is FLOW008 reason `outage` (Unresolved when a possible edge
//! could need it). A goal marked `critical;` owes exactly one `survives all but` claim (FLOW012).
//!
//! Error facts are keyed by waypoint anchor. `error_facts` reads them from Rust code (a function returning
//! `Result<T, E>` with a closed enum `E` is Exact); any other waypoint has none and its variant set is
//! undecided, so the claim stays CLAIM003 unless the arms fail uniformly. An author-asserted outcome map
//! counts as decided only under a live approval of the claim, which no path reads yet, so it is undecided.

// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use gob_ir::error_flow::ErrorFacts;
use gob_rules::Severity;
use grimble_model::ast::{EntityKind, FlowVerb};
use grimble_model::plan_index::{ArmEnd, PlanNode, PlanWaypoint, StepUse};

use crate::crossing::{CrossingTable, has_blind_file};
use crate::edges::{End, end_of, is_subject};
use crate::eval::{Cx, Output};
use crate::model::{Entity, Model, SurvivesClaim};
use crate::plan::{WaypointErrors, waypoint_errors};
use crate::relation::{Resolution, resolve_symref};
use crate::types::Reason;

/// What one scenario does when one unit is out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Loss {
    /// The scenario carries on; the text says how (the arms), empty when it never crosses.
    Survives(String),
    /// The scenario fails: the step, the crossing and the path.
    Lost(String),
    /// Not known: the tag (`variant-mixed`, `variant-undecided`, `edge`) and why.
    Possible(&'static str, String),
}

impl Loss {
    fn rank(&self) -> u8 {
        match self {
            Self::Survives(_) => 0,
            Self::Possible(..) => 1,
            Self::Lost(_) => 2,
        }
    }
}

/// One scenario against one unit, for `explain outage`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutageRow {
    /// The scenario anchor.
    pub scenario: String,
    /// The unit anchor.
    pub unit: String,
    /// `survives`, `lost` or `possible`.
    pub status: &'static str,
    /// The arms or the path.
    pub text: String,
}

/// True when the model has an outage claim or a critical goal (which owes one).
pub fn has_claims(model: &Model) -> bool {
    model.entities.values().any(|e| e.survives.is_some())
        || model
            .plan
            .iter()
            .any(|p| p.node.kind == "goal" && p.node.critical)
}

/// Why FLOW012 has no subject, or `None` when a goal is `critical;`.
pub fn flow012_inapplicable(model: &Model) -> Option<&'static str> {
    let any = model
        .plan
        .iter()
        .any(|p| p.node.kind == "goal" && p.node.critical);
    (!any).then_some("no goal is marked `critical;`")
}

/// The per-scenario, per-unit analysis.
#[derive(Debug, Default)]
pub(crate) struct Analysis {
    /// Scenario anchor to unit anchor to what happens when that unit is out.
    pub by_scenario: BTreeMap<String, BTreeMap<String, Loss>>,
}

impl Analysis {
    fn put(&mut self, scenario: &str, unit: &str, loss: Loss) {
        let slot = self
            .by_scenario
            .entry(scenario.to_owned())
            .or_default()
            .entry(unit.to_owned())
            .or_insert_with(|| Loss::Survives(String::new()));
        if loss.rank() > slot.rank()
            || (loss.rank() == slot.rank() && matches!(slot, Loss::Survives(t) if t.is_empty()))
        {
            *slot = loss;
        }
    }

    /// The rows of `explain outage`: every unit some scenario crosses into, or loses.
    pub(crate) fn rows(&self) -> Vec<OutageRow> {
        let mut out = Vec::new();
        for (scenario, units) in &self.by_scenario {
            for (unit, loss) in units {
                let (status, text) = match loss {
                    Loss::Survives(t) => ("survives", t.clone()),
                    Loss::Lost(t) => ("lost", t.clone()),
                    Loss::Possible(tag, t) => ("possible", format!("{tag}: {t}")),
                };
                out.push(OutageRow {
                    scenario: scenario.clone(),
                    unit: unit.clone(),
                    status,
                    text,
                });
            }
        }
        out
    }
}

fn bare(anchor: &str) -> &str {
    anchor.split_once('/').map_or(anchor, |(_, n)| n)
}

/// Does the arm pattern `p` take `variant` of `step`?
fn takes(p: &str, step: &str, variant: &str) -> bool {
    p == "_"
        || p == variant
        || p == format!("{step}.{variant}")
        || p.ends_with(&format!(".{variant}"))
}

/// Where `variant` of the step used as `u` ends: the arm written on the use, else the scenario's
/// `handle`, else it propagates (`ok` carries on).
fn arm_end(u: &StepUse, handle: &[(String, ArmEnd)], step: &str, variant: &str) -> ArmEnd {
    let step = bare(step).rsplit('.').next().unwrap_or("");
    let hit = |arms: &[(String, ArmEnd)]| {
        arms.iter()
            .find(|(p, _)| takes(p, step, variant))
            .map(|(_, e)| e.clone())
    };
    hit(&u.arms).or_else(|| hit(handle)).unwrap_or_else(|| {
        if variant == "ok" {
            ArmEnd::Ok
        } else {
            ArmEnd::Fail(format!("`{variant}` has no arm and propagates"))
        }
    })
}

/// Does the map source `src` name the error member `m` (`E::Declined`): the whole name, the variant, or the enum?
fn names(m: &str, src: &str) -> bool {
    m == src || m.ends_with(&format!("::{src}")) || m.starts_with(&format!("{src}::"))
}

/// A crossing a waypoint makes: the unit, whether it is certain, and the first site.
type Crossings = BTreeMap<String, (bool, String)>;

struct Ctx<'a, 'm> {
    cx: &'a Cx<'m>,
    table: &'a CrossingTable,
    succ: BTreeMap<String, Vec<(String, bool)>>,
    nodes: BTreeMap<&'m str, &'m PlanNode>,
    errors: BTreeMap<String, WaypointErrors>,
    /// `(step, scenario or None)` to the impls serving it.
    impls: BTreeMap<(String, Option<String>), Vec<&'m PlanNode>>,
}

impl<'m> Ctx<'_, 'm> {
    /// Units reached from `start` over Must edges, and over every edge.
    fn reach(&self, start: &[String]) -> (BTreeSet<String>, BTreeSet<String>) {
        let walk = |must_only: bool| {
            let mut seen: BTreeSet<String> = start.iter().cloned().collect();
            let mut queue: VecDeque<String> = start.iter().cloned().collect();
            while let Some(u) = queue.pop_front() {
                for (to, must) in self.succ.get(&u).into_iter().flatten() {
                    if (*must || !must_only) && seen.insert(to.clone()) {
                        queue.push_back(to.clone());
                    }
                }
            }
            // a unit's file is read when the unit runs, so the file's own edges (its imports) belong to the step
            let files: Vec<String> = seen
                .iter()
                .filter_map(|u| u.split_once("::").map(|(f, _)| f.to_owned()))
                .collect();
            seen.extend(files);
            seen
        };
        (walk(true), walk(false))
    }

    /// The units a waypoint selector names.
    fn units(&self, w: &PlanWaypoint) -> Vec<String> {
        match resolve_symref(self.cx.code, w.sel.text.trim().trim_matches('"')) {
            Resolution::One(h) => vec![h.symref],
            Resolution::Ambiguous(hs) => hs.into_iter().map(|h| h.symref).collect(),
            Resolution::NotFound { .. } => Vec::new(),
        }
    }

    /// The crossings into other nodes the code of `start` makes.
    fn crossings(&self, start: &[String]) -> Crossings {
        let (must, may) = self.reach(start);
        let mut out = Crossings::new();
        for e in &self.table.edges {
            let certain = e.must && must.contains(&e.from);
            if certain || may.contains(&e.from) {
                let slot = out
                    .entry(e.to_owner.clone())
                    .or_insert((certain, e.site.clone()));
                if certain && !slot.0 {
                    *slot = (true, e.site.clone());
                }
            }
        }
        out
    }

    fn impls_of(&self, step: &str, scenario: &str) -> &[&'m PlanNode] {
        self.impls
            .get(&(step.to_owned(), Some(scenario.to_owned())))
            .or_else(|| self.impls.get(&(step.to_owned(), None)))
            .map_or(&[], Vec::as_slice)
    }

    /// The `on_fault` policy governing a scenario: its own, else its system's.
    fn on_fault(&self, sc: &PlanNode) -> String {
        sc.on_fault
            .clone()
            .or_else(|| {
                sc.system
                    .as_deref()
                    .and_then(|s| self.nodes.get(s))
                    .and_then(|s| s.on_fault.clone())
            })
            .unwrap_or_else(|| "none declared".to_owned())
    }

    /// The step uses of a scenario and of the scenarios it includes, each with the scenario it is written in.
    fn uses(&self, sc: &'m PlanNode) -> Vec<(&'m PlanNode, &'m StepUse)> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut stack = vec![sc];
        while let Some(s) = stack.pop() {
            if !seen.insert(s.anchor.as_str()) {
                continue;
            }
            out.extend(s.step_uses.iter().map(|u| (s, u)));
            stack.extend(
                s.includes
                    .iter()
                    .filter_map(|i| self.nodes.get(i.as_str()).copied()),
            );
        }
        out
    }

    /// Judge one crossing of the step used as `u` into an out unit.
    // frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
    fn judge(&self, sc: &PlanNode, u: &StepUse, wp: &PlanWaypoint, certain: bool) -> Loss {
        let step = self.nodes.get(u.step.as_str());
        let handle = &sc.handle_arms;
        let fault = ArmEnd::Fail(format!(
            "the fault edge: `on_fault` is {}, and no policy action ends `end ok`",
            self.on_fault(sc)
        ));
        let we = self.errors.get(&wp.anchor);
        let decided = we.and_then(|e| e.decided.as_ref());
        let mut ends: Vec<(String, ArmEnd)> = Vec::new();
        match decided {
            Some(members) if members.is_empty() => ends.push(("fault edge".to_owned(), fault)),
            Some(members) => {
                for m in members {
                    match wp.maps.iter().find(|(s, _)| names(m, s)) {
                        Some((_, v)) => ends.push((v.clone(), arm_end(u, handle, &u.step, v))),
                        None => ends.push(("fault edge".to_owned(), fault.clone())),
                    }
                }
            }
            None => {
                for (v, _) in step.iter().flat_map(|s| s.outcomes.iter()) {
                    if v != "ok" {
                        ends.push((v.clone(), arm_end(u, handle, &u.step, v)));
                    }
                }
                if step.is_some_and(|s| s.open_outcomes) {
                    ends.push((
                        "open outcome".to_owned(),
                        ArmEnd::Unknown("the step's outcome set is open".to_owned()),
                    ));
                }
                ends.push(("fault edge".to_owned(), fault));
            }
        }
        ends.sort_by(|a, b| a.0.cmp(&b.0));
        ends.dedup_by(|a, b| a.0 == b.0);
        let arms = ends
            .iter()
            .map(|(v, e)| {
                let to = match e {
                    ArmEnd::Ok => "end ok".to_owned(),
                    ArmEnd::Fail(t) | ArmEnd::Unknown(t) => t.clone(),
                };
                format!("{v}: {to}")
            })
            .collect::<Vec<_>>()
            .join("; ");
        let what = format!(
            "step `{}` ({}), {}",
            bare(&u.step),
            bare(&wp.anchor),
            if decided.is_some() {
                "variants decided"
            } else {
                "variants undecided"
            }
        );
        let any = |f: fn(&ArmEnd) -> bool| ends.iter().any(|(_, e)| f(e));
        let tag = if decided.is_some() {
            "variant-mixed"
        } else {
            "variant-undecided"
        };
        if any(|e| matches!(e, ArmEnd::Unknown(_))) {
            return Loss::Possible("variant-undecided", format!("{what}; {arms}"));
        }
        if !any(|e| !matches!(e, ArmEnd::Ok)) {
            return if decided.is_some() {
                Loss::Survives(format!("{what}; {arms}"))
            } else {
                Loss::Possible(
                    "variant-undecided",
                    format!(
                        "{what}; every arm ends ok, but the variant set is not decided: {arms}. Decide it: return `Result<T, E>` with `E` a closed enum from the waypoint function (Rust)"
                    ),
                )
            };
        }
        if any(|e| matches!(e, ArmEnd::Ok)) {
            return Loss::Possible(tag, format!("{what}; {arms}"));
        }
        if certain {
            Loss::Lost(format!("{what}; {arms}"))
        } else {
            Loss::Possible(
                "edge",
                format!("{what}; every arm fails, but the crossing is only possible: {arms}"),
            )
        }
    }
}

/// The node of the actor owning `step` (`step/a.b.name` is owned by actor `a.b`).
fn actor_node<'m>(nodes: &BTreeMap<&'m str, &'m PlanNode>, step: &str) -> Option<&'m str> {
    let actor = step.strip_prefix("step/")?.rsplit_once('.')?.0;
    let tail = format!(".{actor}");
    let want = format!("actor/{actor}");
    nodes
        .values()
        .find(|n| n.kind == "actor" && (n.anchor == want || n.anchor.ends_with(&tail)))?
        .node
        .as_deref()
}

/// Each subject edge's target by source, with whether the edge must be taken.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn successors(cx: &Cx<'_>) -> BTreeMap<String, Vec<(String, bool)>> {
    let mut succ: BTreeMap<String, Vec<(String, bool)>> = BTreeMap::new();
    for e in cx
        .graph
        .edges_with_status()
        .iter()
        .filter(|e| is_subject(e))
    {
        if let Some(to) = &e.to {
            succ.entry(e.from.to_string())
                .or_default()
                .push((to.to_string(), e.status == gob_symbols::Status::Must));
        }
    }
    succ
}

/// The `impl` plan nodes by the step and scenario they implement.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn impls_by_step<'n>(
    nodes: &BTreeMap<&str, &'n PlanNode>,
) -> BTreeMap<(String, Option<String>), Vec<&'n PlanNode>> {
    let mut impls: BTreeMap<(String, Option<String>), Vec<&PlanNode>> = BTreeMap::new();
    for n in nodes.values().filter(|n| n.kind == "impl") {
        if let Some(step) = &n.impl_step {
            impls
                .entry((step.clone(), n.impl_scenario.clone()))
                .or_default()
                .push(*n);
        }
    }
    impls
}

/// The adjacency, the plan nodes, the waypoint error facts and the impls of `cx`.
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn context<'a, 'm>(
    cx: &'a Cx<'m>,
    table: &'a CrossingTable,
    facts: &BTreeMap<String, ErrorFacts>,
) -> Ctx<'a, 'm> {
    let succ = successors(cx);
    let nodes: BTreeMap<&str, &PlanNode> = cx
        .model
        .plan
        .iter()
        .map(|p| (p.node.anchor.as_str(), &p.node))
        .collect();
    let impls = impls_by_step(&nodes);
    Ctx {
        cx,
        table,
        succ,
        nodes,
        errors: waypoint_errors(cx.model, facts)
            .into_iter()
            .map(|w| (w.anchor.clone(), w))
            .collect(),
        impls,
    }
}

/// The crossings every step of every scenario makes; returns the units on a Must path and, per scenario,
/// the nodes it has code in.
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
fn step_crossings<'k>(
    k: &Ctx<'_, '_>,
    scenarios: &[&'k PlanNode],
    a: &mut Analysis,
) -> (BTreeSet<String>, BTreeMap<&'k str, BTreeSet<String>>) {
    let (cx, table) = (k.cx, k.table);
    // every unit some waypoint reaches over Must edges (a crossing outside them runs at start)
    let mut on_path: BTreeSet<String> = BTreeSet::new();
    // the nodes each scenario has code in, for `at-start`
    let mut in_nodes: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for sc in scenarios {
        for (home, u) in k.uses(sc) {
            for imp in k.impls_of(&u.step, &home.anchor) {
                for wp in &imp.waypoints {
                    let units = k.units(wp);
                    let (must, _) = k.reach(&units);
                    on_path.extend(must);
                    for unit in &units {
                        if let End::Node(n) = end_of(cx, unit) {
                            in_nodes
                                .entry(sc.anchor.as_str())
                                .or_default()
                                .insert(n.clone());
                            if table.may_hide_from(&n) || has_blind_file(cx, &n) {
                                for to in declared_objects(cx.model, &n) {
                                    a.put(&sc.anchor, &to, Loss::Possible("edge", format!("an edge or a file of `{}` cannot be placed and could cross into `{}`", bare(&n), bare(&to))));
                                }
                            }
                        }
                    }
                    for (b, (certain, site)) in k.crossings(&units) {
                        let loss = match k.judge(sc, u, wp, certain) {
                            Loss::Lost(t) => Loss::Lost(format!("{t}; crossing at {site}")),
                            other => other,
                        };
                        a.put(&sc.anchor, &b, loss);
                    }
                }
            }
        }
    }
    (on_path, in_nodes)
}

/// Analyse every scenario of the model against every unit it crosses into.
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
pub(crate) fn analyze(
    cx: &Cx<'_>,
    table: &CrossingTable,
    facts: &BTreeMap<String, ErrorFacts>,
) -> Analysis {
    let k = context(cx, table, facts);
    let mut a = Analysis::default();
    let scenarios: Vec<&PlanNode> = k
        .nodes
        .values()
        .filter(|n| n.kind == "scenario")
        .copied()
        .collect();
    let (on_path, in_nodes) = step_crossings(&k, &scenarios, &mut a);
    for sc in &scenarios {
        // at-start: a crossing no waypoint reaches runs when its unit loads
        for e in &table.edges {
            let test = cx
                .model
                .entities
                .get(&e.from_owner)
                .is_some_and(|n| n.test_node);
            if test
                || on_path.contains(&e.from)
                || !in_nodes
                    .get(sc.anchor.as_str())
                    .is_some_and(|s| s.contains(&e.from_owner))
            {
                continue;
            }
            let loss = if e.must {
                Loss::Lost(format!(
                    "at-start: `{}` crosses into `{}` outside every step path, so the scenario cannot start; crossing at {}",
                    bare(&e.from_owner),
                    bare(&e.to_owner),
                    e.site
                ))
            } else {
                Loss::Possible(
                    "edge",
                    format!("at-start: a possible crossing at {}", e.site),
                )
            };
            a.put(&sc.anchor, &e.to_owner, loss);
        }
        // the first step's actor lives in a node: the scenario does not start without it
        if let Some(first) = sc.first.as_deref()
            && let Some(b) = actor_node(&k.nodes, first)
        {
            a.put(
                &sc.anchor,
                b,
                Loss::Lost(format!(
                    "the first step `{}` belongs to an actor that lives in `{}`: the scenario does not start",
                    bare(first),
                    bare(b)
                )),
            );
        }
        merge_shipmates(cx.model, &mut a, &sc.anchor);
        lean(cx.model, &mut a, &sc.anchor);
        merge_shipmates(cx.model, &mut a, &sc.anchor);
    }
    a
}

/// The nodes joined by `ships with`, as groups of two or more (the word is symmetric and transitive).
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn ship_groups(model: &Model) -> Vec<BTreeSet<String>> {
    let mut groups: Vec<BTreeSet<String>> = Vec::new();
    for n in model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
    {
        for other in n.ships_with.iter().filter_map(|(_, a)| a.as_ref()) {
            let hit: Vec<usize> = (0..groups.len())
                .filter(|&i| groups[i].contains(&n.anchor) || groups[i].contains(other))
                .collect();
            let mut merged: BTreeSet<String> = [n.anchor.clone(), other.clone()].into();
            for &i in hit.iter().rev() {
                merged.extend(groups.remove(i));
            }
            groups.push(merged);
        }
    }
    groups
}

/// Nodes that `ships with` each other are one outage unit (design-guarantees.md 8.2): what the scenario
/// loses when one is out it loses when any of them is, so each member takes the worst loss of the group.
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn merge_shipmates(model: &Model, a: &mut Analysis, scenario: &str) {
    for group in ship_groups(model) {
        let worst = a.by_scenario.get(scenario).and_then(|units| {
            group
                .iter()
                .filter_map(|m| units.get(m).map(|l| (m, l)))
                .filter(|(_, l)| l.rank() > 0)
                .max_by_key(|(_, l)| l.rank())
                .map(|(m, l)| (m.clone(), l.clone()))
        });
        let Some((from, loss)) = worst else { continue };
        for m in group.iter().filter(|m| **m != from) {
            let text = |t: &str| format!("ships with `{}`: {t}", bare(&from));
            let copy = match &loss {
                Loss::Lost(t) => Loss::Lost(text(t)),
                Loss::Possible(tag, t) => Loss::Possible(tag, text(t)),
                Loss::Survives(t) => Loss::Survives(t.clone()),
            };
            a.put(scenario, m, copy);
        }
    }
}

/// The nodes `n` has a declared flow into.
fn declared_objects(model: &Model, n: &str) -> Vec<String> {
    model
        .entities
        .values()
        .filter(|f| f.kind == EntityKind::Flow)
        .filter_map(|f| match &f.ends {
            Some((Some(a), Some(b))) if a == n => Some(b.clone()),
            _ => None,
        })
        .collect()
}

/// The lean closure (D17): a needed `X` that calls `Y` over a flow that is not provably async needs `Y`.
fn lean(model: &Model, a: &mut Analysis, scenario: &str) {
    let mut queue: VecDeque<String> = a
        .by_scenario
        .get(scenario)
        .into_iter()
        .flatten()
        .filter(|(_, l)| matches!(l, Loss::Lost(_)))
        .map(|(b, _)| b.clone())
        .collect();
    let mut seen: BTreeSet<String> = queue.iter().cloned().collect();
    while let Some(x) = queue.pop_front() {
        for f in model
            .entities
            .values()
            .filter(|f| f.kind == EntityKind::Flow)
        {
            let Some((Some(from), Some(to))) = &f.ends else {
                continue;
            };
            let queued = model
                .entities
                .get(to)
                .is_some_and(|n| n.node_kind.as_deref() == Some("queue"));
            let provably_async = f.verb == Some(FlowVerb::Writes) && queued;
            if *from != x || provably_async || !seen.insert(to.clone()) {
                continue;
            }
            a.put(
                scenario,
                to,
                Loss::Lost(format!(
                    "leans-on {}: `{}` needs `{}` ({})",
                    bare(&x),
                    bare(&x),
                    bare(to),
                    f.anchor
                )),
            );
            queue.push_back(to.clone());
        }
    }
}

/// The anchor of the goal or scenario a claim names, when it resolves.
fn subject_of<'m>(model: &'m Model, c: &SurvivesClaim) -> Option<&'m PlanNode> {
    c.subjects
        .iter()
        .find_map(|s| model.plan.iter().find(|p| p.node.anchor == *s))
        .map(|p| &p.node)
        .or_else(|| {
            // a goal written without its system (`customer.buy` for `s.customer.buy`): the one that ends so
            let want = c.subjects.last()?.split_once('/')?.1.to_owned();
            let hits: Vec<&PlanNode> = model
                .plan
                .iter()
                .map(|p| &p.node)
                .filter(|n| {
                    (n.kind == "goal" || n.kind == "scenario")
                        && n.anchor.ends_with(&format!(".{want}"))
                })
                .collect();
            (hits.len() == 1).then(|| hits[0])
        })
}

/// The scenarios a goal (or a scenario) covers: those realizing it or a goal that refines it.
fn scenarios_of<'m>(model: &'m Model, subject: &PlanNode) -> Vec<&'m PlanNode> {
    if subject.kind == "scenario" {
        return model
            .plan
            .iter()
            .map(|p| &p.node)
            .filter(|n| n.anchor == subject.anchor)
            .collect();
    }
    let parents: BTreeMap<&str, Option<&str>> = model
        .plan
        .iter()
        .filter(|p| p.node.kind == "goal")
        .map(|p| (p.node.anchor.as_str(), p.node.parent.as_deref()))
        .collect();
    let under = |g: &str| {
        let mut at = Some(g);
        let mut guard = 0;
        while let Some(a) = at {
            if a == subject.anchor {
                return true;
            }
            at = parents.get(a).copied().flatten();
            guard += 1;
            if guard > 64 {
                break;
            }
        }
        false
    };
    model
        .plan
        .iter()
        .map(|p| &p.node)
        .filter(|n| n.kind == "scenario" && n.realizes.iter().any(|g| under(g)))
        .collect()
}

/// The units `scenarios` need (certainly) and might need, with the first reason for each.
fn needs(
    a: &Analysis,
    scenarios: &[&PlanNode],
) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let (mut lost, mut maybe) = (BTreeMap::new(), BTreeMap::new());
    for sc in scenarios {
        for (b, l) in a.by_scenario.get(&sc.anchor).into_iter().flatten() {
            match l {
                Loss::Lost(t) => {
                    lost.entry(b.clone())
                        .or_insert_with(|| format!("scenario `{}`: {t}", bare(&sc.anchor)));
                }
                Loss::Possible(tag, t) => {
                    maybe
                        .entry(b.clone())
                        .or_insert_with(|| format!("scenario `{}`, {tag}: {t}", bare(&sc.anchor)));
                }
                Loss::Survives(_) => {}
            }
        }
    }
    maybe.retain(|b, _| !lost.contains_key(b));
    (lost, maybe)
}

/// Judge one `survives` claim against the analysis: refuted, not known, or slack.
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
fn judge_claim(
    cx: &Cx<'_>,
    a: &Analysis,
    claim: &Entity,
    c: &SurvivesClaim,
    owed: &mut BTreeMap<&str, (&PlanNode, usize)>,
    out: &mut Output,
) {
    out.count("CLAIM001", 1);
    out.count("CLAIM003", 1);
    let at = Some((claim.file.as_str(), (claim.span.start, claim.span.end)));
    let anchor = |b: &str| format!("{}|outage|{b}", claim.anchor);
    let Some(subject) = subject_of(cx.model, c) else {
        out.unresolved_required(
            "CLAIM003",
            Reason::UnseenRemainder,
            &format!("`{}`: the subject names no goal or scenario, so nothing is known about what it survives", c.text),
            &anchor("subject"),
            at,
        );
        return;
    };
    if let Some(o) = owed.get_mut(subject.anchor.as_str()) {
        o.1 += usize::from(c.all_but);
    }
    let scenarios = scenarios_of(cx.model, subject);
    if scenarios.is_empty() {
        out.unresolved_required(
            "CLAIM003",
            Reason::UnseenRemainder,
            &format!(
                "`{}`: no scenario realizes `{}`, so no path is known",
                c.text,
                bare(&subject.anchor)
            ),
            &anchor("scenarios"),
            at,
        );
        return;
    }
    let (lost, maybe) = needs(a, &scenarios);
    let listed: BTreeSet<&str> = c.units.iter().filter_map(|(_, u)| u.as_deref()).collect();
    let unresolved_entry = c.units.iter().any(|(_, u)| u.is_none());
    let judged: Vec<&String> = if c.all_but {
        lost.keys()
            .filter(|b| !listed.contains(b.as_str()))
            .collect()
    } else {
        lost.keys()
            .filter(|b| listed.contains(b.as_str()))
            .collect()
    };
    for b in judged {
        out.fire(
            "CLAIM001",
            Severity::Error,
            format!(
                "`{}` is refuted: an outage of `{}` is not survived. {}",
                c.text,
                bare(b),
                lost[b]
            ),
            &anchor(b),
            at,
        );
    }
    let possible: Vec<&String> = if c.all_but {
        maybe
            .keys()
            .filter(|b| !listed.contains(b.as_str()))
            .collect()
    } else {
        maybe
            .keys()
            .filter(|b| listed.contains(b.as_str()))
            .collect()
    };
    for b in possible {
        out.unresolved_required(
            "CLAIM003",
            Reason::UnseenRemainder,
            &format!(
                "`{}`: an outage of `{}` is not known to be survived. {}",
                c.text,
                bare(b),
                maybe[b]
            ),
            &anchor(b),
            at,
        );
    }
    if unresolved_entry {
        out.unresolved_required(
            "CLAIM003",
            Reason::UnseenRemainder,
            &format!("`{}`: a named unit resolves to no node", c.text),
            &anchor("unit"),
            at,
        );
    }
    if c.all_but {
        slack_entries(claim, c, &subject.anchor, (&lost, &maybe), at, out);
    }
}

/// FLOW008 `outage`: a `survives all but` entry no scenario needs is slack.
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
fn slack_entries(
    claim: &Entity,
    c: &SurvivesClaim,
    subject: &str,
    (lost, maybe): (&BTreeMap<String, String>, &BTreeMap<String, String>),
    at: Option<(&str, (usize, usize))>,
    out: &mut Output,
) {
    for (written, unit) in &c.units {
        let Some(b) = unit.as_deref() else { continue };
        if lost.contains_key(b) {
            continue;
        }
        if let Some(why) = maybe.get(b) {
            out.unresolved(
                "FLOW008",
                Reason::UnresolvedEdge,
                &format!("`{}` lists `{written}` (outage): no scenario is known to need it, but a possible edge could. {why}", c.text),
                &format!("{}|outage-slack|{b}", claim.anchor),
                at,
            );
        } else {
            out.fire(
                "FLOW008",
                Severity::Error,
                format!(
                    "`{}` lists `{written}`, but no scenario of `{}` needs it (outage): the list is slack; remove `{written}`",
                    c.text,
                    bare(subject)
                ),
                &format!("{}|outage-slack|{b}", claim.anchor),
                at,
            );
        }
    }
}

/// FLOW012: a critical goal owes exactly one `survives all but` claim.
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
fn owed_claims(
    cx: &Cx<'_>,
    a: &Analysis,
    owed: BTreeMap<&str, (&PlanNode, usize)>,
    out: &mut Output,
) {
    for (anchor, (goal, claims)) in owed {
        out.count("FLOW012", 1);
        if claims == 1 {
            continue;
        }
        let scenarios = scenarios_of(cx.model, goal);
        let (lost, _) = needs(a, &scenarios);
        let names = lost.keys().map(|b| bare(b)).collect::<Vec<_>>().join(", ");
        let (file, span) = cx
            .model
            .plan
            .iter()
            .find(|p| p.node.anchor == anchor)
            .map_or((None, None), |p| {
                (
                    Some(p.file.as_str()),
                    Some((p.node.span.start, p.node.span.end)),
                )
            });
        let sentence = if names.is_empty() {
            format!("{} survives all but ;", bare(anchor))
        } else {
            format!("{} survives all but {names};", bare(anchor))
        };
        out.fire(
            "FLOW012",
            Severity::Error,
            format!(
                "goal `{}` is `critical;` and owes exactly one `survives all but` claim, found {claims}; write `{sentence}`",
                bare(anchor)
            ),
            anchor,
            file.zip(span),
        );
    }
}

/// Judge every outage claim and every critical goal of the model; returns the rows of `explain outage`.
// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
pub(crate) fn evaluate(
    cx: &Cx<'_>,
    table: &CrossingTable,
    facts: &BTreeMap<String, ErrorFacts>,
    out: &mut Output,
) -> Vec<OutageRow> {
    let a = analyze(cx, table, facts);
    let mut owed: BTreeMap<&str, (&PlanNode, usize)> = cx
        .model
        .plan
        .iter()
        .filter(|p| p.node.kind == "goal" && p.node.critical)
        .map(|p| (p.node.anchor.as_str(), (&p.node, 0)))
        .collect();
    for claim in cx.model.entities.values() {
        if let Some(c) = &claim.survives {
            judge_claim(cx, &a, claim, c, &mut owed, out);
        }
    }
    owed_claims(cx, &a, owed, out);
    a.rows()
}
