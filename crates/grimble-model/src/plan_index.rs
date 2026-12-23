//! The resolved planning graph of one model root (grmb-spec 11, 17.1): nodes, clauses and edges.
//!
//! [`PlanModel::build`] walks the parsed planning items in path order, builds the name tables
//! (systems, actors, goal variants, steps, scenarios, pages), and resolves every reference to the
//! anchor of its target. The result is plain data: binding computes statuses and obligations on it,
//! and the sibling document renders it.

// frob:ticket 01M4FDBBXG990QVX35HERF5VCQ

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{EntityKind, FileStatus, Item, RefPath, Sel};
use crate::model::Index;
use crate::plan::{Chain, Elem, ImplTarget, PClauseKind, PlanItem, ScMember, Tail, Variant};
use crate::plan_check::{CollectedPair, PlanFacts, file_system, find, join, plan_facts};
use crate::span::Span;

/// A `realization` or `verified_by` clause of a planning node.
#[derive(Clone, Debug)]
pub struct PlanClause {
    /// `kind/full/key[n]` (`impl/S.sc.o.step/realization[0]`).
    pub anchor: String,
    /// The realization kind; `None` marks a `verified_by` clause.
    pub realization_kind: Option<String>,
    /// The realization name, if written.
    pub name: Option<String>,
    /// The selector as written.
    pub sel: Sel,
    /// What a `verified_by ... for` names, as written.
    pub pair: Option<ClauseFor>,
    /// The whole clause span.
    pub span: Span,
    // frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
    /// Scenario: the index into [`PlanNode::leaves`] of the terminal this clause is written on (`end ok verified_by ...`); `None` for a clause of the scenario body.
    pub leaf: Option<usize>,
}

/// One terminal of a scenario: a leaf of the arm tree, which is one path (language-v3-exploration.md 9).
// frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanLeaf {
    /// `ok` or `err(variant)`.
    pub terminal: String,
    /// The terminal is `end ok`.
    pub ok: bool,
    /// The span of the chain that ends here.
    pub span: Span,
    /// Anchors of the `verified_by` clauses written on this terminal (planned rows excluded).
    pub evidence: Vec<String>,
}

/// What the `for` of a `verified_by` names (evidence-strength.md 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClauseFor {
    /// `for step.variant`, as written.
    Pair(String),
    /// `for idempotent`: the evidence owed by the `idempotent` fact of the impl's step.
    Idempotent,
}

impl ClauseFor {
    /// The written `step.variant` of a pair; `None` for a step fact.
    pub fn pair_text(&self) -> Option<&str> {
        match self {
            Self::Pair(p) => Some(p),
            Self::Idempotent => None,
        }
    }
}

// frob:ticket 01M69BW9J521P25FVVAK6GAMTK
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
/// One waypoint of an impl `chain`, with the outcome-map sources it declares.
#[derive(Clone, Debug)]
pub struct PlanWaypoint {
    /// `impl/.../wp[NAME]` or `impl/.../wp[K]` (spec 9.4).
    pub anchor: String,
    /// The outcome-map sources as written (`=>` left sides); empty when no map is declared.
    pub mapped: Vec<String>,
    /// The step variants the map entries name (`=>` right sides), in written order, each once.
    /// Each is an outcome-map obligation the waypoint owns (evidence-strength.md 2.1).
    pub targets: Vec<String>,
    /// The `verified_by` clauses of the waypoint body, anchored `{anchor}/verified_by[n]`.
    pub clauses: Vec<PlanClause>,
    /// The whole waypoint span.
    pub span: Span,
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    /// The code selector the waypoint is realized by.
    pub sel: Sel,
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    /// The outcome-map entries as `(source, step variant)`, in written order.
    pub maps: Vec<(String, String)>,
}

// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
/// What the path of one failing variant of a step reaches (design-guarantees.md 6.2 item 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArmEnd {
    /// The arm ends `end ok`: the scenario survives this variant.
    Ok,
    /// The arm ends `end err` or propagates: the text names where.
    Fail(String),
    /// The arm ends in `sorry` or an open chain: not known.
    Unknown(String),
}

// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
/// One use of a step in a scenario chain and the arms written on it: patterns as written
/// (`variant`, `step.variant`, `_`), the first match winning; an unmatched variant is taken by the
/// scenario's `handle` arms, else it propagates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepUse {
    /// The step anchor.
    pub step: String,
    /// `(pattern, end)` of the arms written on this use.
    pub arms: Vec<(String, ArmEnd)>,
}

/// One edge of the planning graph.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PlanEdge {
    /// `realizes`, `requires`, `refines`, `succ`, `invokes`, `impl_of`, `impl_for`,
    /// `on_page`, `navigates` or `in_node`.
    pub kind: &'static str,
    /// Source anchor.
    pub from: String,
    /// Target anchor.
    pub to: String,
    /// The scenario a `succ` edge belongs to.
    pub scenario: Option<String>,
}

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5
/// The debt keys of one written `sorry` that frob joins against the ledger (`ticket=` names the open work ticket).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SorryDebt {
    /// The `ticket=` value as written, `None` when the sorry names none.
    pub ticket: Option<String>,
    /// The `because=` value as written, `None` when absent.
    pub because: Option<String>,
}

impl SorryDebt {
    // frob:ticket 01MAG8DEG4B1JG4752900JWZB5
    /// The debt keys of `d`.
    #[must_use]
    pub fn of(d: &crate::plan::Debt) -> Self {
        let key = |k: &str| {
            d.keys
                .iter()
                .find(|e| e.key.text == k)
                .map(|e| e.value.value.clone())
        };
        Self {
            ticket: key("ticket"),
            because: key("because"),
        }
    }
}

/// One planning entity with the facts of its kind filled in.
#[derive(Clone, Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // one flag per planning fact of the entity kinds
pub struct PlanNode {
    /// `kind/full`.
    pub anchor: String,
    /// `system`, `actor`, `goal`, `step`, `scenario`, `impl` or `page`.
    pub kind: &'static str,
    /// The entity name as the sibling document shows it.
    pub name: String,
    /// Index of the file in the root.
    pub file: usize,
    /// The span of the item (the variant, for a goal).
    pub span: Span,
    /// Anchor of the owning system.
    pub system: Option<String>,
    /// The `realization` and `verified_by` clauses, in written order.
    pub clauses: Vec<PlanClause>,
    // frob:ticket 01MA5B1N5CF8BEX7Y01W22CQZ0
    /// System, scenario: the `verified_by` clauses of its `on_fault` body, anchored `{anchor}/on_fault/verified_by[n]`.
    pub ambient_clauses: Vec<PlanClause>,
    /// The `verified_by planned SEL;` rows: named before the test exists, so they are evidence of nothing and absent from `clauses` (MDL035 reads them).
    pub planned_rows: Vec<PlanClause>,
    /// A whole-body `sorry` stands for the body (scenario: a main chain of one `sorry`; impl, page: a `sorry` clause); PLAN015 reports it instead of PLAN004 and PLAN005 (grmb-spec 15.3).
    pub whole_sorry: bool,
    /// Every written `sorry` of the entity (whole-body, or a chain tail of a scenario) with its debt keys.
    pub sorries: Vec<SorryDebt>,
    /// Actor kind word.
    pub actor_kind: Option<String>,
    /// Actor `node`, or the `in node` of an impl (a node anchor).
    pub node: Option<String>,
    /// Goal: the parent goal or actor anchor.
    pub parent: Option<String>,
    /// Goal: the dimension key of the declaring block.
    pub dimension: Option<String>,
    /// Goal: no goal refines it.
    pub leaf: bool,
    /// Goal: anchors of the goals it requires.
    pub requires: Vec<String>,
    /// Step: the owner as written (`system` or an actor reference).
    pub owner: String,
    /// Step: `(variant, payload)` outcomes.
    pub outcomes: Vec<(String, Option<String>)>,
    /// Step: the trailing `idempotent` fact is written; each impl of the step owes evidence for it.
    pub idempotent: bool,
    /// Step: a `retry` (arm or `on_fault`) repeats it; a `restart` does not count (code-proofs.md 9.1, derived row).
    pub repeated: bool,
    /// Goal leaf, scenario, impl or page: a `critical;` clause is written, so its obligations need two kinds (evidence-strength.md 5).
    pub critical: bool,
    /// Scenario: goals realized.
    pub realizes: Vec<String>,
    /// Scenario: the declared `fails with` set.
    pub fails_with: Vec<String>,
    /// Scenario: `E(s)`, the declared `fails with` set or the inferred set of `end err` variants.
    pub error_set: Vec<String>,
    /// Scenario: the collected pairs with the handle arm taking each (`None` propagates).
    pub collected: Vec<CollectedPair>,
    /// Scenario: steps used directly, in order of first use.
    pub uses: Vec<String>,
    // frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
    /// Scenario: a chain of it ends in `sorry`, so its paths are not all known.
    pub chain_sorry: bool,
    /// Scenario: it includes a scenario that resolves to nothing, so its paths are not all known.
    pub unknown_include: bool,
    /// Scenario: its terminals in written order, each with the evidence written on it.
    pub leaves: Vec<PlanLeaf>,
    /// Actor: the kinds of its `channel` clause, `None` when it writes none (the class row of the channel table applies).
    pub channels: Option<Vec<String>>,
    /// Actor: anchors of the steps `never uses` forbids.
    pub never_uses: Vec<String>,
    /// Actor: `never uses` references that name no step, as written.
    pub never_uses_unresolved: Vec<String>,
    /// Goal leaf: anchors of the outage units `survives` names (an actor or a node).
    pub survives: Vec<String>,
    /// Goal leaf: `survives` references that name no actor or node, as written.
    pub survives_unresolved: Vec<String>,
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    /// Scenario: each `erases LABEL everywhere within Q;` as `(label, window as written)` (language-v2 L15).
    pub erases: Vec<(String, String)>,
    /// Scenario: the patterns of its match and handle arms, in written order.
    pub arms: Vec<String>,
    /// Scenario: scenarios included.
    pub includes: Vec<String>,
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    /// Scenario: every step use of its chains with the arms its variants take (outage analysis).
    pub step_uses: Vec<StepUse>,
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    /// Scenario: the `handle` arms as `(pattern, end)`.
    pub handle_arms: Vec<(String, ArmEnd)>,
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    /// System, scenario: the `on_fault` policy as written.
    pub on_fault: Option<String>,
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    /// Step: the outcome set is written open.
    pub open_outcomes: bool,
    /// Scenario: anchor of the first main-chain element (a step or an included scenario).
    pub first: Option<String>,
    /// Impl: the step anchor.
    pub impl_step: Option<String>,
    /// Impl: the scenario anchor; `None` for `for *`.
    pub impl_scenario: Option<String>,
    /// Impl: pages it requires.
    pub pages: Vec<String>,
    /// Impl: the chain waypoints and their outcome maps.
    pub waypoints: Vec<PlanWaypoint>,
    /// Page: marked `entry`.
    pub entry: bool,
    /// Page: pages that navigate to it.
    pub from: Vec<String>,
}

/// The planning graph of a model root.
#[derive(Clone, Debug, Default)]
pub struct PlanModel {
    /// Nodes in anchor order.
    pub nodes: Vec<PlanNode>,
    /// Edges in sorted order.
    pub edges: Vec<PlanEdge>,
}

struct Raw<'a> {
    file: usize,
    ctx: Vec<String>,
    item: &'a PlanItem,
}

#[derive(Default)]
struct Tables {
    systems: BTreeSet<String>,
    actors: BTreeMap<String, String>,
    /// Goal variant full name to its anchor.
    variants: BTreeMap<String, String>,
    steps: BTreeMap<String, String>,
    scenarios: BTreeMap<String, String>,
    pages: BTreeMap<String, String>,
}

fn collect<'a>(file: usize, items: &'a [Item], ctx: &mut Vec<String>, out: &mut Vec<Raw<'a>>) {
    for item in items {
        match item {
            Item::Namespace(n) => {
                ctx.push(n.name.text.clone());
                collect(file, &n.items, ctx, out);
                ctx.pop();
            }
            Item::Plan(p) => {
                let p: &PlanItem = p;
                out.push(Raw {
                    file,
                    ctx: ctx.clone(),
                    item: p,
                });
                if let PlanItem::System(s) = p {
                    ctx.push(s.name.text.clone());
                    collect(file, &s.items, ctx, out);
                    ctx.pop();
                }
            }
            _ => {}
        }
    }
}

/// Collects one file's top level, joining its planning items to the file's one system exactly
/// as the analyzer does (grmb-spec 11.2 membership rule 2, D157), so anchors agree with
/// `scenario_errors`.
// frob:ticket 01M6DW3Z8G8RP3KH21YMX421RC
fn collect_file<'a>(file: usize, items: &'a [Item], ctx: &mut Vec<String>, out: &mut Vec<Raw<'a>>) {
    let home = file_system(items, !ctx.is_empty());
    tracing::debug!(file, ?home, "plan index file system membership");
    for item in items {
        match (item, &home) {
            (Item::Plan(p), Some(name)) if !matches!(**p, PlanItem::System(_)) => {
                ctx.push(name.clone());
                out.push(Raw {
                    file,
                    ctx: ctx.clone(),
                    item: p,
                });
                ctx.pop();
            }
            _ => collect(file, std::slice::from_ref(item), ctx, out),
        }
    }
}

fn register(t: &mut Tables, r: &Raw<'_>) {
    let ctx = &r.ctx;
    match r.item {
        PlanItem::System(s) => {
            t.systems.insert(join(ctx, &s.name.text));
        }
        PlanItem::Actor(a) => {
            let full = join(ctx, &a.name.text);
            t.actors.insert(full.clone(), format!("actor/{full}"));
        }
        PlanItem::Goal(g) => {
            let block = join(ctx, &g.path.dotted());
            for v in &g.variants {
                let full = format!("{block}.{}", v.name.text);
                t.variants.insert(full.clone(), format!("goal/{full}"));
            }
        }
        PlanItem::Step(s) => {
            let full = join(ctx, &s.target.dotted());
            t.steps.insert(full.clone(), format!("step/{full}"));
        }
        PlanItem::Scenario(s) => {
            let full = join(ctx, &s.name.text);
            t.scenarios.insert(full.clone(), format!("scenario/{full}"));
        }
        PlanItem::Page(p) => {
            let full = join(ctx, &p.name.text);
            t.pages.insert(full.clone(), format!("page/{full}"));
        }
        PlanItem::Impl(_) | PlanItem::NeverUses(_) => {}
    }
}

fn system_of(t: &Tables, ctx: &[String]) -> Option<String> {
    (0..=ctx.len())
        .rev()
        .map(|n| ctx[..n].join("."))
        .find(|k| t.systems.contains(k))
        .map(|k| format!("system/{k}"))
}

fn lookup(map: &BTreeMap<String, String>, ctx: &[String], p: &RefPath) -> Option<String> {
    find(map, ctx, p).map(|(_, a)| a.clone())
}

/// The anchors of the steps `refs` name, and the written spelling of those that name none.
fn resolve_steps(t: &Tables, ctx: &[String], refs: &[RefPath]) -> (Vec<String>, Vec<String>) {
    let (mut found, mut missing) = (Vec::new(), Vec::new());
    for p in refs {
        match lookup(&t.steps, ctx, p) {
            Some(a) => found.push(a),
            None => missing.push(p.dotted()),
        }
    }
    (found, missing)
}

/// Collect the chain waypoints of an impl with their declared outcome-map sources.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn plan_waypoints(anchor: &str, clauses: &[crate::plan::PClause]) -> Vec<PlanWaypoint> {
    let mut out = Vec::new();
    for c in clauses {
        if let PClauseKind::Chain(wps) = &c.kind {
            for w in wps {
                let key = match &w.real.name {
                    Some(n) => n.text.clone(),
                    None => out.len().to_string(),
                };
                out.push(plan_waypoint(format!("{anchor}/wp[{key}]"), w));
            }
        }
    }
    out
}

/// One waypoint read as its map sources, its map targets and its own `verified_by` clauses.
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
fn plan_waypoint(anchor: String, w: &crate::plan::Waypoint) -> PlanWaypoint {
    let mut targets: Vec<String> = Vec::new();
    for m in &w.maps {
        if !targets.contains(&m.target.text) {
            targets.push(m.target.text.clone());
        }
    }
    let (clauses, _planned) = plan_clauses(&anchor, &w.clauses);
    PlanWaypoint {
        mapped: w
            .maps
            .iter()
            .flat_map(|m| m.sources.iter().map(|s| s.value.clone()))
            .collect(),
        targets,
        clauses,
        span: w.span,
        anchor,
        sel: w.real.sel.clone(),
        maps: w
            .maps
            .iter()
            .flat_map(|m| {
                m.sources
                    .iter()
                    .map(|s| (s.value.clone(), m.target.text.clone()))
            })
            .collect(),
    }
}

impl PlanNode {
    /// Set `clauses` and `planned_rows` from the written clauses of this node.
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    fn set_clauses(&mut self, clauses: &[crate::plan::PClause]) {
        self.critical = clauses
            .iter()
            .any(|c| matches!(c.kind, PClauseKind::Critical));
        // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
        self.on_fault = clauses.iter().find_map(|c| match &c.kind {
            PClauseKind::Ambient(a) => Some(crate::fmt::policy_text(&a.policy)),
            _ => None,
        });
        let (out, planned) = plan_clauses(&self.anchor, clauses);
        self.planned_rows = planned;
        self.clauses = out;
        // frob:ticket 01MA5B1N5CF8BEX7Y01W22CQZ0
        let ambient: Vec<crate::plan::PClause> = clauses
            .iter()
            .filter_map(|c| match &c.kind {
                PClauseKind::Ambient(a) => Some(a.clauses.iter().cloned()),
                _ => None,
            })
            .flatten()
            .collect();
        self.ambient_clauses = plan_clauses(&format!("{}/on_fault", self.anchor), &ambient).0;
    }
}

/// The selector clauses of `clauses`, and the `verified_by planned` rows apart.
// frob:ticket 01M9PNSY1RAXAV8K2MM9C2EJE2
fn plan_clauses(
    anchor: &str,
    clauses: &[crate::plan::PClause],
) -> (Vec<PlanClause>, Vec<PlanClause>) {
    let (mut real, mut ver) = (0usize, 0usize);
    let mut out = Vec::new();
    let mut planned = Vec::new();
    for c in clauses {
        match &c.kind {
            PClauseKind::Realization(r) => {
                out.push(PlanClause {
                    anchor: format!("{anchor}/realization[{real}]"),
                    realization_kind: Some(r.kind.text.clone()),
                    name: r.name.as_ref().map(|n| n.text.clone()),
                    sel: r.sel.clone(),
                    pair: None,
                    span: c.span,
                    leaf: None,
                });
                real += 1;
            }
            PClauseKind::Verified(v) => {
                let dest = if v.planned.is_some() {
                    &mut planned
                } else {
                    &mut out
                };
                dest.push(PlanClause {
                    anchor: format!("{anchor}/verified_by[{ver}]"),
                    realization_kind: None,
                    name: None,
                    sel: v.sel.clone(),
                    pair: v
                        .pair
                        .as_ref()
                        .map(|p| ClauseFor::Pair(p.written()))
                        .or_else(|| v.idempotent.map(|_| ClauseFor::Idempotent)),
                    span: c.span,
                    leaf: None,
                });
                ver += 1;
            }
            _ => {}
        }
    }
    (out, planned)
}

struct Walk<'t> {
    t: &'t Tables,
    ctx: Vec<String>,
    uses: Vec<String>,
    includes: Vec<String>,
    seen_uses: BTreeSet<String>,
    /// The patterns of the match and handle arms, in written order.
    arms: Vec<String>,
    seen_includes: BTreeSet<String>,
    edges: BTreeSet<PlanEdge>,
    scenario: String,
    /// A chain ends in `sorry`.
    sorry: bool,
    /// The debt keys of each `sorry` tail met.
    debts: Vec<SorryDebt>,
    /// An `include` names no scenario.
    unknown_include: bool,
}

impl Walk<'_> {
    /// Visits one element; returns its step anchor when it is a step.
    fn elem(&mut self, e: &Elem, prev: &mut Option<String>) -> Option<String> {
        match e {
            Elem::Step(p) => {
                let a = lookup(&self.t.steps, &self.ctx, p)?;
                if self.seen_uses.insert(a.clone()) {
                    self.uses.push(a.clone());
                }
                if let Some(from) = prev.take() {
                    self.edges.insert(PlanEdge {
                        kind: "succ",
                        from,
                        to: a.clone(),
                        scenario: Some(self.scenario.clone()),
                    });
                }
                *prev = Some(a.clone());
                Some(a)
            }
            Elem::Include(p) => {
                let Some(a) = lookup(&self.t.scenarios, &self.ctx, p) else {
                    self.unknown_include = true;
                    return None;
                };
                if self.seen_includes.insert(a.clone()) {
                    self.includes.push(a.clone());
                }
                self.edges.insert(PlanEdge {
                    kind: "invokes",
                    from: self.scenario.clone(),
                    to: a,
                    scenario: None,
                });
                None
            }
        }
    }

    /// The anchor the first element of a chain resolves to (a step or a scenario anchor).
    fn first_of(&self, c: &Chain) -> Option<String> {
        let e = match (c.links.first(), &c.tail) {
            (Some((e, _)), _) => e,
            (None, Tail::Match { elem, .. } | Tail::Open(elem)) => elem,
            _ => return None,
        };
        match e {
            Elem::Step(p) => lookup(&self.t.steps, &self.ctx, p),
            Elem::Include(p) => lookup(&self.t.scenarios, &self.ctx, p),
        }
    }

    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    /// Records every step use of `c` and of the chains nested in its arms and `retry` else, with
    /// the arms written on it. Only a matched element carries arms.
    fn step_uses(&self, c: &Chain, out: &mut Vec<StepUse>) {
        let mut push = |e: &Elem, arms: Vec<(String, ArmEnd)>| {
            if let Elem::Step(p) = e
                && let Some(step) = lookup(&self.t.steps, &self.ctx, p)
            {
                out.push(StepUse { step, arms });
            }
        };
        for (e, _) in &c.links {
            push(e, Vec::new());
        }
        match &c.tail {
            Tail::Match { elem, arms } => {
                push(
                    elem,
                    arms.iter()
                        .map(|a| (a.pattern.written(), chain_end(&a.chain)))
                        .collect(),
                );
                for a in arms {
                    self.step_uses(&a.chain, out);
                }
            }
            Tail::Open(e) => push(e, Vec::new()),
            Tail::Retry {
                otherwise: Some(o), ..
            } => self.step_uses(o, out),
            _ => {}
        }
    }

    fn chain(&mut self, c: &Chain, mut prev: Option<String>) {
        for (e, _) in &c.links {
            self.elem(e, &mut prev);
        }
        match &c.tail {
            Tail::Match { elem, arms } => {
                self.elem(elem, &mut prev);
                for arm in arms {
                    self.arms.push(arm.pattern.written());
                    self.chain(&arm.chain, prev.clone());
                }
            }
            Tail::Open(e) => {
                self.elem(e, &mut prev);
            }
            Tail::Retry {
                step, otherwise, ..
            } => {
                self.elem(&Elem::Step(step.clone()), &mut prev);
                if let Some(o) = otherwise {
                    self.chain(o, prev);
                }
            }
            Tail::Sorry(d) => {
                self.sorry = true;
                self.debts.push(SorryDebt::of(d));
            }
            Tail::EndOk(_) | Tail::EndErr(_) => {}
        }
    }
}

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5
/// The debt keys of every whole-body `sorry` clause of an impl or page.
fn clause_sorries(clauses: &[crate::plan::PClause]) -> Vec<SorryDebt> {
    clauses
        .iter()
        .filter_map(|c| match &c.kind {
            PClauseKind::Sorry(d) => Some(SorryDebt::of(d)),
            _ => None,
        })
        .collect()
}

// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
/// Where the chain `c` ends once followed from the failing step: `end ok` survives; `end err` fails;
/// a `retry` fails again, so its `else` is taken (none: it propagates); a nested `match` follows its
/// `ok` or `_` arm, since only the step under analysis is out.
fn chain_end(c: &Chain) -> ArmEnd {
    match &c.tail {
        Tail::EndOk(_) => ArmEnd::Ok,
        Tail::EndErr(v) => ArmEnd::Fail(format!("end err({})", v.text)),
        Tail::Sorry(_) => ArmEnd::Unknown("the path ends in `sorry`".to_owned()),
        Tail::Open(_) => ArmEnd::Unknown("the chain has no terminal".to_owned()),
        Tail::Retry { otherwise, .. } => otherwise.as_ref().map_or_else(
            || ArmEnd::Fail("retry with no `else` propagates".to_owned()),
            |c| chain_end(c),
        ),
        Tail::Match { arms, .. } => arms
            .iter()
            .find(|a| {
                let p = a.pattern.written();
                p == "_" || p == "ok" || p.rsplit_once('.').is_some_and(|(_, v)| v == "ok")
            })
            .map_or_else(
                || ArmEnd::Unknown("the nested match has no `ok` arm".to_owned()),
                |a| chain_end(&a.chain),
            ),
    }
}

fn node(
    t: &Tables,
    r: &Raw<'_>,
    anchor: String,
    kind: &'static str,
    name: &str,
    span: Span,
) -> PlanNode {
    PlanNode {
        anchor,
        kind,
        name: name.to_owned(),
        file: r.file,
        span,
        system: if kind == "system" {
            None
        } else {
            system_of(t, &r.ctx)
        },
        ..PlanNode::default()
    }
}

struct Build<'i, 'a> {
    idx: &'i Index<'a>,
    t: Tables,
    nodes: Vec<PlanNode>,
    edges: BTreeSet<PlanEdge>,
}

#[allow(clippy::many_single_char_names)] // short AST binders mirror the grammar
impl Build<'_, '_> {
    fn node_ref(&self, ctx: &[String], p: &RefPath) -> Option<String> {
        let r = self.idx.resolve(ctx, p)?;
        (self.idx.kind(r.rec) == EntityKind::Node)
            .then(|| format!("node/{}", self.idx.entities[r.rec].full))
    }

    fn edge(&mut self, kind: &'static str, from: &str, to: &str) {
        self.edges.insert(PlanEdge {
            kind,
            from: from.to_owned(),
            to: to.to_owned(),
            scenario: None,
        });
    }

    fn goal(&mut self, r: &Raw<'_>, g: &crate::plan::GoalBlock) {
        let block = join(&r.ctx, &g.path.dotted());
        let bctx: Vec<String> = block.split('.').map(str::to_owned).collect();
        let parent = lookup(&self.t.variants, &r.ctx, &g.path)
            .or_else(|| lookup(&self.t.actors, &r.ctx, &g.path));
        for v in &g.variants {
            self.variant(r, g, v, parent.as_ref(), &block, &bctx);
        }
    }

    fn variant(
        &mut self,
        r: &Raw<'_>,
        g: &crate::plan::GoalBlock,
        v: &Variant,
        parent: Option<&String>,
        block: &str,
        bctx: &[String],
    ) {
        let anchor = format!("goal/{block}.{}", v.name.text);
        let mut n = node(&self.t, r, anchor.clone(), "goal", &v.name.text, v.span);
        n.parent = parent.cloned();
        n.dimension = g.key.as_ref().map(|k| k.text.clone());
        for q in &v.requires {
            if let Some(a) = lookup(&self.t.variants, bctx, q) {
                self.edge("requires", &anchor, &a);
                n.requires.push(a);
            }
        }
        if let Some(p) = parent
            && p.starts_with("goal/")
        {
            self.edge("refines", &anchor, p);
        }
        // frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
        for c in &v.clauses {
            if let PClauseKind::Survives(ps) = &c.kind {
                for p in ps {
                    match lookup(&self.t.actors, bctx, p).or_else(|| self.node_ref(bctx, p)) {
                        Some(a) => n.survives.push(a),
                        None => n.survives_unresolved.push(p.dotted()),
                    }
                }
            }
        }
        n.set_clauses(&v.clauses);
        self.nodes.push(n);
    }

    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    fn realize_edges(
        &mut self,
        r: &Raw<'_>,
        anchor: &str,
        s: &crate::plan::Scenario,
    ) -> Vec<String> {
        let hits: Vec<String> = s
            .realizes
            .iter()
            .filter_map(|g| lookup(&self.t.variants, &r.ctx, g))
            .collect();
        for a in &hits {
            self.edge("realizes", anchor, a);
        }
        hits
    }

    // frob:ticket 01M9P4MWZP7CE540GXTC7F8D6V
    fn scenario(&mut self, r: &Raw<'_>, s: &crate::plan::Scenario) {
        let full = join(&r.ctx, &s.name.text);
        let anchor = format!("scenario/{full}");
        let mut n = node(&self.t, r, anchor.clone(), "scenario", &s.name.text, s.span);
        n.realizes = self.realize_edges(r, &anchor, s);
        n.erases = erases_of(s);
        n.fails_with = s.fails.iter().flatten().map(|i| i.text.clone()).collect();
        let mut w = Walk {
            t: &self.t,
            ctx: r.ctx.clone(),
            uses: Vec::new(),
            includes: Vec::new(),
            seen_uses: BTreeSet::new(),
            arms: Vec::new(),
            seen_includes: BTreeSet::new(),
            edges: BTreeSet::new(),
            scenario: anchor.clone(),
            sorry: false,
            debts: Vec::new(),
            unknown_include: false,
        };
        for m in &s.members {
            match m {
                ScMember::Chain(_, c) => {
                    if n.first.is_none() {
                        n.first = w.first_of(c);
                    }
                    w.chain(c, None);
                }
                ScMember::Handle(h) => {
                    for arm in &h.arms {
                        w.arms.push(arm.pattern.written());
                        w.chain(&arm.chain, None);
                    }
                }
                ScMember::Clause(_) => {}
            }
        }
        n.whole_sorry = s.members.iter().any(
            |m| matches!(m, ScMember::Chain(_, c) if c.links.is_empty() && matches!(c.tail, Tail::Sorry(_))),
        );
        // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
        for m in &s.members {
            match m {
                ScMember::Chain(_, c) => w.step_uses(c, &mut n.step_uses),
                ScMember::Handle(h) => {
                    for arm in &h.arms {
                        n.handle_arms
                            .push((arm.pattern.written(), chain_end(&arm.chain)));
                        w.step_uses(&arm.chain, &mut n.step_uses);
                    }
                }
                ScMember::Clause(_) => {}
            }
        }
        n.chain_sorry = w.sorry;
        n.sorries = std::mem::take(&mut w.debts);
        n.unknown_include = w.unknown_include;
        n.uses = w.uses;
        n.arms = w.arms;
        n.includes = w.includes;
        self.edges.extend(w.edges);
        let clauses: Vec<_> = s
            .members
            .iter()
            .filter_map(|m| match m {
                ScMember::Clause(c) => Some(c.clone()),
                _ => None,
            })
            .collect();
        // frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
        // terminal evidence (`end ok verified_by ...`) is scenario evidence, remembered per leaf
        let body_verified = clauses
            .iter()
            .filter(|c| matches!(c.kind, PClauseKind::Verified(_)))
            .count();
        let mut clauses = clauses;
        let mut leaves: Vec<PlanLeaf> = Vec::new();
        let mut leaf_of: Vec<usize> = Vec::new();
        for m in &s.members {
            match m {
                ScMember::Chain(_, c) => {
                    collect_leaves(c, &mut clauses, &mut leaves, &mut leaf_of);
                }
                ScMember::Handle(h) => h.arms.iter().for_each(|a| {
                    collect_leaves(&a.chain, &mut clauses, &mut leaves, &mut leaf_of);
                }),
                ScMember::Clause(_) => {}
            }
        }
        n.set_clauses(&clauses);
        for (j, leaf) in leaf_of.iter().enumerate() {
            let anchor = format!("{}/verified_by[{}]", n.anchor, body_verified + j);
            if let Some(c) = n.clauses.iter_mut().find(|c| c.anchor == anchor) {
                c.leaf = Some(*leaf);
                leaves[*leaf].evidence.push(anchor);
            } else if let Some(c) = n.planned_rows.iter_mut().find(|c| c.anchor == anchor) {
                c.leaf = Some(*leaf);
            }
        }
        n.leaves = leaves;
        self.nodes.push(n);
    }

    // frob:ticket 01M9P4MW7DT6DD27VXKAZY03GM
    fn imp(&mut self, r: &Raw<'_>, i: &crate::plan::Impl) {
        let tname = match &i.target {
            ImplTarget::Scenario(p) => p.dotted(),
            ImplTarget::Any(_) => "_".to_owned(),
        };
        let full = join(&r.ctx, &format!("{tname}.{}", i.step.dotted()));
        let anchor = format!("impl/{full}");
        let mut n = node(
            &self.t,
            r,
            anchor.clone(),
            "impl",
            &format!("{tname}.{}", i.step.dotted()),
            i.span,
        );
        n.impl_step = lookup(&self.t.steps, &r.ctx, &i.step);
        if let ImplTarget::Scenario(p) = &i.target {
            n.impl_scenario = lookup(&self.t.scenarios, &r.ctx, p);
        }
        if let Some(s) = n.impl_step.clone() {
            self.edge("impl_of", &anchor, &s);
        }
        if let Some(s) = n.impl_scenario.clone() {
            self.edge("impl_for", &anchor, &s);
        }
        for c in &i.clauses {
            match &c.kind {
                PClauseKind::RequiresPage(p) => {
                    if let Some(a) = lookup(&self.t.pages, &r.ctx, p) {
                        self.edge("on_page", &anchor, &a);
                        n.pages.push(a);
                    }
                }
                PClauseKind::InNode(p) => {
                    n.node = self.node_ref(&r.ctx, p);
                    if let Some(a) = n.node.clone() {
                        self.edge("in_node", &anchor, &a);
                    }
                }
                _ => {}
            }
        }
        n.whole_sorry = i
            .clauses
            .iter()
            .any(|c| matches!(c.kind, PClauseKind::Sorry(_)));
        n.sorries = clause_sorries(&i.clauses);
        n.waypoints = plan_waypoints(&anchor, &i.clauses);
        n.set_clauses(&i.clauses);
        self.nodes.push(n);
    }

    // frob:ticket 01M9P4MW7DT6DD27VXKAZY03GM
    fn page(&mut self, r: &Raw<'_>, p: &crate::plan::Page) {
        let anchor = format!("page/{}", join(&r.ctx, &p.name.text));
        let mut n = node(&self.t, r, anchor.clone(), "page", &p.name.text, p.span);
        for c in &p.clauses {
            match &c.kind {
                PClauseKind::Entry => n.entry = true,
                PClauseKind::From(ps) => {
                    for q in ps {
                        if let Some(a) = lookup(&self.t.pages, &r.ctx, q) {
                            self.edge("navigates", &a, &anchor);
                            n.from.push(a);
                        }
                    }
                }
                _ => {}
            }
        }
        n.whole_sorry = p
            .clauses
            .iter()
            .any(|c| matches!(c.kind, PClauseKind::Sorry(_)));
        n.sorries = clause_sorries(&p.clauses);
        n.set_clauses(&p.clauses);
        self.nodes.push(n);
    }

    // frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
    /// Adds a top-level `never ACTOR uses STEP, ...;` to its actor's `never uses` (an actor that
    /// resolves to nothing is MDL006 in the checker).
    fn top_never(&mut self, r: &Raw<'_>, n: &crate::plan::TopNever) {
        let Some(anchor) = lookup(&self.t.actors, &r.ctx, &n.actor) else {
            tracing::debug!(actor = %n.actor.written(), "top-level never names no actor");
            return;
        };
        let steps = resolve_steps(&self.t, &r.ctx, &n.steps);
        if let Some(a) = self.nodes.iter_mut().find(|a| a.anchor == anchor) {
            a.never_uses.extend(steps.0);
            a.never_uses_unresolved.extend(steps.1);
        }
    }

    fn one(&mut self, r: &Raw<'_>) {
        match r.item {
            PlanItem::System(s) => {
                let anchor = format!("system/{}", join(&r.ctx, &s.name.text));
                let mut n = node(&self.t, r, anchor, "system", &s.name.text, s.span);
                n.set_clauses(&s.clauses);
                self.nodes.push(n);
            }
            PlanItem::Actor(a) => {
                let anchor = format!("actor/{}", join(&r.ctx, &a.name.text));
                let mut n = node(&self.t, r, anchor.clone(), "actor", &a.name.text, a.span);
                n.actor_kind = Some(a.kind.text.clone());
                for c in &a.clauses {
                    match &c.kind {
                        PClauseKind::Node(p) | PClauseKind::InNode(p) => {
                            n.node = self.node_ref(&r.ctx, p);
                            if let Some(x) = n.node.clone() {
                                self.edge("in_node", &anchor, &x);
                            }
                        }
                        // frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
                        PClauseKind::Channel(ks) => {
                            n.channels
                                .get_or_insert_with(Vec::new)
                                .extend(ks.iter().map(|k| k.text.clone()));
                        }
                        // frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
                        PClauseKind::NeverUses(ps) => {
                            let (found, missing) = resolve_steps(&self.t, &r.ctx, ps);
                            n.never_uses.extend(found);
                            n.never_uses_unresolved.extend(missing);
                        }
                        _ => {}
                    }
                }
                n.set_clauses(&a.clauses);
                self.nodes.push(n);
            }
            PlanItem::Goal(g) => self.goal(r, g),
            PlanItem::Step(s) => {
                let anchor = format!("step/{}", join(&r.ctx, &s.target.dotted()));
                let mut n = node(&self.t, r, anchor, "step", &s.target.dotted(), s.span);
                n.owner = if s.is_system() {
                    "system".to_owned()
                } else {
                    lookup(&self.t.actors, &r.ctx, &s.owner()).unwrap_or_else(|| s.owner().dotted())
                };
                n.outcomes = match &s.outcome {
                    Some(o) => o
                        .iter()
                        .map(|x| (x.name.text.clone(), x.payload.as_ref().map(RefPath::dotted)))
                        .collect(),
                    None => vec![("ok".to_owned(), None)],
                };
                n.idempotent = s.idempotent;
                n.open_outcomes = s.open;
                n.set_clauses(&s.clauses);
                self.nodes.push(n);
            }
            PlanItem::Scenario(s) => self.scenario(r, s),
            PlanItem::Impl(i) => self.imp(r, i),
            PlanItem::Page(p) => self.page(r, p),
            PlanItem::NeverUses(_) => {}
        }
    }
}

impl PlanModel {
    /// Build the planning graph of the root indexed by `idx`.
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    pub fn build(idx: &Index<'_>) -> Self {
        let mut order: Vec<usize> = (0..idx.root.files.len()).collect();
        order.sort_by(|&a, &b| {
            idx.root.files[a]
                .parsed
                .path
                .cmp(&idx.root.files[b].parsed.path)
        });
        let mut raws = Vec::new();
        for fi in order {
            let f = &idx.root.files[fi];
            if f.parsed.status != FileStatus::Parsed {
                continue;
            }
            let mut ctx: Vec<String> = if f.mount.is_empty() {
                Vec::new()
            } else {
                f.mount.split('.').map(str::to_owned).collect()
            };
            collect_file(fi, &f.parsed.items, &mut ctx, &mut raws);
        }
        let mut t = Tables::default();
        for r in &raws {
            register(&mut t, r);
        }
        let mut b = Build {
            idx,
            t,
            nodes: Vec::new(),
            edges: BTreeSet::new(),
        };
        for r in &raws {
            b.one(r);
        }
        for r in &raws {
            if let PlanItem::NeverUses(n) = r.item {
                b.top_never(r, n);
            }
        }
        let mut nodes = b.nodes;
        let parents: BTreeSet<String> = nodes
            .iter()
            .filter(|n| n.kind == "goal")
            .filter_map(|n| n.parent.clone())
            .collect();
        let PlanFacts {
            mut errors,
            repeated,
        } = plan_facts(idx);
        for n in &mut nodes {
            if n.kind == "goal" {
                n.leaf = !parents.contains(&n.anchor);
            }
            if n.kind == "step" {
                n.repeated = n
                    .anchor
                    .strip_prefix("step/")
                    .is_some_and(|f| repeated.contains(f));
            }
            if n.kind == "scenario" {
                if let Some(e) = errors.remove(&n.anchor) {
                    n.error_set = e.error_set;
                    n.collected = e.collected;
                } else {
                    tracing::debug!(anchor = %n.anchor, "scenario not analysed; error set falls back to fails_with");
                    n.error_set = n.fails_with.clone();
                }
            }
        }
        nodes.sort_by(|a, b| a.anchor.cmp(&b.anchor));
        tracing::info!(
            nodes = nodes.len(),
            edges = b.edges.len(),
            "planning graph built"
        );
        Self {
            nodes,
            edges: b.edges.into_iter().collect(),
        }
    }
}

// frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
/// Gathers the terminals of a chain and of every chain nested in its arms and `retry` else, and the
/// evidence written on each: `leaf_of[j]` is the leaf of the j-th evidence clause pushed onto `out`.
fn collect_leaves(
    c: &crate::plan::Chain,
    out: &mut Vec<crate::plan::PClause>,
    leaves: &mut Vec<PlanLeaf>,
    leaf_of: &mut Vec<usize>,
) {
    match &c.tail {
        Tail::EndOk(_) | Tail::EndErr(_) => {
            let (terminal, ok) = match &c.tail {
                Tail::EndErr(v) => (format!("err({})", v.text), false),
                _ => ("ok".to_owned(), true),
            };
            for e in &c.end_evidence {
                out.push(e.clone());
                leaf_of.push(leaves.len());
            }
            leaves.push(PlanLeaf {
                terminal,
                ok,
                span: c.span,
                evidence: Vec::new(),
            });
        }
        Tail::Match { arms, .. } => arms
            .iter()
            .for_each(|a| collect_leaves(&a.chain, out, leaves, leaf_of)),
        Tail::Retry {
            otherwise: Some(o), ..
        } => collect_leaves(o, out, leaves, leaf_of),
        _ => {}
    }
}

/// The `(label, window)` of each `erases` clause of a scenario, in written order (language-v2 L15).
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn erases_of(s: &crate::plan::Scenario) -> Vec<(String, String)> {
    s.members
        .iter()
        .filter_map(|m| match m {
            ScMember::Clause(c) => match &c.kind {
                PClauseKind::Erases { label, within } => {
                    Some((label.text.clone(), crate::text::quantity_text(within)))
                }
                _ => None,
            },
            _ => None,
        })
        .collect()
}
