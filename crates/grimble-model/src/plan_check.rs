//! Planning well-formedness and scenario typing: MDL022-MDL031 (grmb-spec 12.3-12.6, 16.1).
//!
//! The pass runs over the parsed planning items of one model root. It builds name tables
//! (systems, actors, goal variants, steps, scenarios), then types every scenario once, in
//! include order, with a memoized summary `(Eok, E, starts_system)` per scenario.

// frob:ticket 01M4FDBAAEX7HMVM8H6VKN98M6

// The typing walk is one cohesive pass; splitting it would scatter the shared run state.
#![allow(clippy::too_many_lines, clippy::unused_self)]

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::ast::{Item, RefPath};
use crate::keywords::is_planning_word;
use crate::model::Index;
use crate::plan::{
    Arm, Chain, Elem, Hop, ImplTarget, PClauseKind, Pattern, PlanItem, ScMember, Scenario, Tail,
};
use crate::span::Span;

mod goal_bound;
mod never;
mod path;
mod within;
pub use path::{PathNode, ScenarioPaths, scenario_paths};

/// Actor kinds that need no pack (grmb-spec 11.3).
pub const CORE_ACTOR_KINDS: &[&str] = &["human", "external", "timer", "device"];

/// Realization kinds known without a pack (grmb-spec 11.7); packs add more as atoms.
pub const CORE_REALIZATION_KINDS: &[&str] = &[
    "ui", "cli", "page", "api", "handler", "isr", "driver", "topic", "job", "task", "worker",
    "cron", "rpc", "queue", "consumer", "producer", "command", "view", "route", "endpoint",
];

/// One finding of the planning pass.
#[derive(Clone, Debug)]
pub struct PlanFinding {
    /// The rule id (`MDL022` .. `MDL031`, or `MDL006` for an unresolved planning reference).
    pub rule: &'static str,
    /// Index of the file in the root.
    pub file: usize,
    /// Where.
    pub span: Span,
    /// The message.
    pub message: String,
    /// The stable anchor of the finding.
    pub anchor: String,
    /// True when the model cannot decide the finding (SYS015, SYS016): reported Unresolved.
    pub unresolved: bool,
}

/// Where an item sits: its file, containing prefix and full name.
#[derive(Clone, Debug)]
struct Rec {
    file: usize,
    ctx: Vec<String>,
    full: String,
}

struct StepRec {
    /// The `attr KEY = Q;` quantities of the step (`bound` sums).
    declared: Vec<(String, crate::ast::Quantity)>,
    outcomes: Vec<String>,
    is_system: bool,
    /// True when the outcome set is written `open` (MDL033).
    open: bool,
    /// True when the step carries the trailing `idempotent` fact (PLAN016).
    idempotent: bool,
    rec: Rec,
    span: Span,
}

struct ScRec<'a> {
    rec: Rec,
    sc: &'a Scenario,
}

struct Pending {
    rec: Rec,
    span: Span,
    what: &'static str,
}

#[derive(Default)]
struct Tables<'a> {
    systems: BTreeSet<String>,
    steps: BTreeMap<String, StepRec>,
    scenarios: BTreeMap<String, ScRec<'a>>,
    /// Full name of every goal variant, with its system, file and span.
    variants: BTreeMap<String, (Rec, Span)>,
    /// Requires edges between variants: (from full, resolved target, requires path, span).
    pending: Vec<Pending>,
    findings: Vec<PlanFinding>,
    impls: Vec<(Rec, &'a crate::plan::Impl)>,
    /// Every whole-body `sorry` of an impl or page: (record, `sorry` span, `impl` or `page`) (PLAN015).
    body_sorries: Vec<(Rec, Span, &'static str)>,
    keys_by_goal: BTreeMap<String, Vec<(Rec, String, Span)>>,
    reqs: Vec<(Rec, Rec, RefPath)>,
    kinds: Vec<(Rec, crate::ast::Ident)>,
    realizations: Vec<(Rec, crate::ast::Ident)>,
    /// Every system with its record, for the ambient rules.
    system_decls: BTreeMap<String, (Rec, &'a crate::plan::System)>,
    /// Every `system REF;` marker in a mounted file: (record, span, mount prefix, REF) (D157).
    markers: Vec<(Rec, Span, Vec<String>, String)>,
    /// Every arm `retry` with a resolved step and a written bound (AMB004).
    arm_retries: Vec<ArmRetry>,
    /// Include edges `(includer, included)` between scenario full names (AMB004).
    includes: Vec<(String, String)>,
    /// `includes` indexed by included scenario: who includes it (built once by `index_includes`).
    included_by: HashMap<String, Vec<String>>,
    /// `includes` indexed by includer: what it includes (built once by `index_includes`).
    includes_of: HashMap<String, Vec<String>>,
    /// Every goal block with its record, for the coverage rules (PLAN014, PLAN018).
    goal_blocks: Vec<(Rec, &'a crate::plan::GoalBlock)>,
    /// Every actor with its record and the node it sits in, if it names one (SYS015).
    actors: BTreeMap<String, (Rec, Option<RefPath>)>,
    /// Every top-level `never ACTOR uses STEP;` with its record.
    top_never_list: Vec<(Rec, &'a crate::plan::TopNever)>,
    /// Every declared flow by full name with the `attr KEY = Q;` quantities it declares (`via FLOW` sums).
    flows: BTreeMap<String, Vec<(String, crate::ast::Quantity)>>,
}

/// An arm `retry` seen while typing a scenario, kept for the ambient product check.
struct ArmRetry {
    rec: Rec,
    step: String,
    target: String,
    max: crate::ast::Spanned<String>,
    span: Span,
    /// Keys (steps and includes) re-run by the retry, target first; `None` for a handle arm (PLAN016).
    repeated: Option<Vec<String>>,
}

pub(crate) fn join(ctx: &[String], tail: &str) -> String {
    if ctx.is_empty() {
        tail.to_owned()
    } else {
        format!("{}.{tail}", ctx.join("."))
    }
}

/// The system a file's other top-level planning items join, when its top level declares exactly
/// one (braced or by marker); a marker in a mounted file never relocates items (grmb-spec 11.2).
pub(crate) fn file_system(items: &[Item], mounted: bool) -> Option<String> {
    let mut names: BTreeSet<&str> = BTreeSet::new();
    let mut braced = false;
    for item in items {
        if let Item::Plan(p) = item
            && let PlanItem::System(s) = &**p
        {
            names.insert(s.name.text.as_str());
            braced |= s.braced;
        }
    }
    match (names.len(), names.first()) {
        (1, Some(n)) if braced || !mounted => Some((*n).to_owned()),
        _ => None,
    }
}

/// Resolves a mounted file's marker `REF` from mount prefix `mount` (5.3, nearest prefix first);
/// `Some(full)` only when it names a declared system equal to the prefix or a proper prefix of it.
// frob:ticket 01M6D124NJ6QRDAX1QD2V4GRJE
pub(crate) fn marker_target(
    systems: &BTreeSet<String>,
    mount: &[String],
    name: &str,
) -> Option<String> {
    let hit = (0..=mount.len())
        .rev()
        .map(|n| join(&mount[..n], name))
        .find(|k| systems.contains(k))?;
    let m = mount.join(".");
    (m == hit || m.starts_with(&format!("{hit}."))).then_some(hit)
}

/// Resolves `path` from inside `ctx`, nearest enclosing prefix first (grmb-spec 5.3).
pub(crate) fn find<'t, T>(
    map: &'t BTreeMap<String, T>,
    ctx: &[String],
    path: &RefPath,
) -> Option<(&'t String, &'t T)> {
    let dotted = path.dotted();
    let top = if path.rooted { 0 } else { ctx.len() };
    for n in (0..=top).rev() {
        let key = join(&ctx[..n], &dotted);
        if let Some(hit) = map.get_key_value(&key) {
            return Some(hit);
        }
    }
    None
}

impl<'a> Tables<'a> {
    fn raise(&mut self, rule: &'static str, rec: &Rec, span: Span, message: String) {
        self.emit_as(rule, rec, span, message, false);
    }

    fn emit_as(
        &mut self,
        rule: &'static str,
        rec: &Rec,
        span: Span,
        message: String,
        unresolved: bool,
    ) {
        let anchor = format!("plan/{}", rec.full);
        tracing::debug!(rule, %span, %message, unresolved, "plan finding");
        self.findings.push(PlanFinding {
            rule,
            file: rec.file,
            span,
            message,
            anchor,
            unresolved,
        });
    }

    fn reserved(&mut self, rec: &Rec, name: &crate::ast::Ident, what: &str) {
        if is_planning_word(&name.text) && !(name.text == "ok" && what == "outcome variant") {
            self.raise(
                "MDL031",
                rec,
                name.span,
                format!(
                    "`{}` is a planning word and cannot name a {what}",
                    name.text
                ),
            );
        }
    }

    fn collect(&mut self, file: usize, items: &'a [Item], ctx: &mut Vec<String>) {
        for item in items {
            match item {
                Item::Namespace(n) => {
                    ctx.push(n.name.text.clone());
                    self.collect(file, &n.items, ctx);
                    ctx.pop();
                }
                Item::Plan(p) => self.collect_plan(file, p, ctx),
                _ => {}
            }
        }
    }

    /// Collects one file's top level, joining its planning items to the file's one system
    /// (grmb-spec 11.2 membership rule 2, D157).
    fn collect_file(&mut self, file: usize, items: &'a [Item], ctx: &mut Vec<String>) {
        let home = file_system(items, !ctx.is_empty());
        tracing::debug!(file, ?home, "file system membership");
        for item in items {
            match (item, &home) {
                (Item::Plan(p), Some(name)) if !matches!(**p, PlanItem::System(_)) => {
                    ctx.push(name.clone());
                    self.collect_plan(file, p, ctx);
                    ctx.pop();
                }
                // A marker in a mounted file never declares; it is checked once all systems
                // are known (grmb-spec 11.2, D157).
                (Item::Plan(p), _)
                    if !ctx.is_empty() && matches!(&**p, PlanItem::System(s) if !s.braced) =>
                {
                    if let PlanItem::System(s) = &**p {
                        let rec = self.rec(file, ctx, &s.name.text);
                        tracing::debug!(file, name = %s.name.text, "mounted system marker deferred");
                        self.markers
                            .push((rec, s.name.span, ctx.clone(), s.name.text.clone()));
                    }
                }
                _ => self.collect(file, std::slice::from_ref(item), ctx),
            }
        }
    }

    /// MDL000 `not-built` for every body clause that parsed as an unbuilt production (such as
    /// `erases` inside a scenario, slice L15); unknown fails closed.
    // frob:ticket 01MA567N6YHPAX0DQZJ7AZX5KH
    fn refuse_unbuilt(&mut self, rec: &Rec, clauses: &[crate::plan::PClause]) {
        for c in clauses {
            if let PClauseKind::Common(cl) = &c.kind
                && let crate::ast::ClauseKind::Unbuilt(u) = &cl.kind
            {
                let msg = crate::keywords::not_built_message(&format!("`{}`", u.text), u.slice);
                self.raise("MDL000", rec, c.span, msg);
            }
        }
    }

    fn rec(&self, file: usize, ctx: &[String], name: &str) -> Rec {
        Rec {
            file,
            ctx: ctx.to_vec(),
            full: join(ctx, name),
        }
    }

    fn pend(&mut self, rec: &Rec, span: Span, what: &'static str) {
        self.pending.push(Pending {
            rec: rec.clone(),
            span,
            what,
        });
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    fn collect_plan(&mut self, file: usize, p: &'a PlanItem, ctx: &mut Vec<String>) {
        match p {
            PlanItem::System(s) => {
                let rec = self.rec(file, ctx, &s.name.text);
                self.systems.insert(rec.full.clone());
                self.refuse_unbuilt(&rec, &s.clauses);
                match self.system_decls.get(&rec.full) {
                    Some((first, prev)) if prev.braced && s.braced => {
                        let msg = format!(
                            "system `{}` already has a braced declaration (file {}); a system has at most one",
                            rec.full, first.file
                        );
                        self.raise("MDL001", &rec, s.name.span, msg);
                    }
                    // a marker never displaces a declaration already recorded
                    Some((_, prev)) if prev.braced || !s.braced => {}
                    _ => {
                        self.system_decls.insert(rec.full.clone(), (rec.clone(), s));
                    }
                }
                ctx.push(s.name.text.clone());
                self.collect(file, &s.items, ctx);
                ctx.pop();
            }
            PlanItem::Actor(a) => {
                let rec = self.rec(file, ctx, &a.name.text);
                self.pend(&rec, a.name.span, "actor");
                self.reserved(&rec, &a.name, "actor");
                let node = a.clauses.iter().find_map(|c| match &c.kind {
                    PClauseKind::Node(p) | PClauseKind::InNode(p) => Some(p.clone()),
                    _ => None,
                });
                self.actors.insert(rec.full.clone(), (rec.clone(), node));
                self.kind_check(&rec, &a.kind, &a.clauses);
                self.refuse_unbuilt(&rec, &a.clauses);
            }
            PlanItem::NeverUses(n) => {
                let rec = self.rec(file, ctx, &n.actor.dotted());
                self.top_never_list.push((rec, n));
            }
            PlanItem::Goal(g) => {
                let rec = self.rec(file, ctx, &g.path.dotted());
                self.pend(&rec, g.path.span, "goal");
                if let Some(k) = &g.key {
                    self.keys_by_goal
                        .entry(rec.full.clone())
                        .or_default()
                        .push((rec.clone(), k.text.clone(), k.span));
                }
                self.goal_blocks.push((rec.clone(), g));
                for v in g
                    .variants
                    .iter()
                    .chain(g.groups.iter().flat_map(|o| o.variants.iter()))
                {
                    let vfull = join(&rec_ctx(&rec), &v.name.text);
                    let vrec = Rec {
                        file,
                        ctx: rec.full.split('.').map(str::to_owned).collect(),
                        full: vfull.clone(),
                    };
                    self.reserved(&vrec, &v.name, "goal variant");
                    self.refuse_unbuilt(&vrec, &v.clauses);
                    for r in &v.requires {
                        self.reqs.push((vrec.clone(), vrec.clone(), r.clone()));
                    }
                    self.variants.insert(vfull, (vrec, v.name.span));
                }
            }
            PlanItem::Step(s) => {
                let rec = self.rec(file, ctx, &s.target.dotted());
                self.pend(&rec, s.target.span, "step");
                let mut outcomes: Vec<String> = match &s.outcome {
                    Some(o) => o.iter().map(|x| x.name.text.clone()).collect(),
                    None => vec!["ok".to_owned()],
                };
                if let Some(o) = &s.outcome {
                    for x in o {
                        self.reserved(&rec, &x.name, "outcome variant");
                    }
                }
                outcomes.dedup();
                self.refuse_unbuilt(&rec, &s.clauses);
                if let Some(last) = s.target.segments.last() {
                    let id = crate::ast::Ident {
                        text: last.clone(),
                        raw: false,
                        span: s.target.span,
                    };
                    self.reserved(&rec, &id, "step");
                }
                self.steps.insert(
                    rec.full.clone(),
                    StepRec {
                        declared: path::step_declared(&s.clauses),
                        outcomes,
                        is_system: s.is_system(),
                        open: s.open,
                        idempotent: s.idempotent,
                        span: s.target.span,
                        rec: rec.clone(),
                    },
                );
            }
            PlanItem::Scenario(sc) => {
                let rec = self.rec(file, ctx, &sc.name.text);
                self.pend(&rec, sc.name.span, "scenario");
                self.reserved(&rec, &sc.name, "scenario");
                if let Some(f) = &sc.fails {
                    for v in f {
                        self.reserved(&rec, v, "error variant");
                    }
                }
                for m in &sc.members {
                    if let ScMember::Clause(c) = m {
                        self.refuse_unbuilt(&rec, std::slice::from_ref(c));
                    }
                }
                self.scenarios.insert(rec.full.clone(), ScRec { rec, sc });
            }
            PlanItem::Impl(i) => {
                let rec = self.rec(file, ctx, &i.step.dotted());
                self.pend(&rec, i.step.span, "impl");
                self.realization_check(&rec, &i.clauses);
                self.note_body_sorry(&rec, &i.clauses, "impl");
                self.refuse_unbuilt(&rec, &i.clauses);
                self.impls.push((rec, i));
            }
            PlanItem::Page(pg) => {
                let rec = self.rec(file, ctx, &pg.name.text);
                self.pend(&rec, pg.name.span, "page");
                self.reserved(&rec, &pg.name, "page");
                self.realization_check(&rec, &pg.clauses);
                self.note_body_sorry(&rec, &pg.clauses, "page");
                self.refuse_unbuilt(&rec, &pg.clauses);
            }
        }
    }

    // frob:ticket 01M9P4MW7DT6DD27VXKAZY03GM
    /// Records the whole-body `sorry` of an impl or page, which PLAN015 reports (grmb-spec 15.3).
    fn note_body_sorry(&mut self, rec: &Rec, clauses: &[crate::plan::PClause], what: &'static str) {
        for c in clauses {
            if let PClauseKind::Sorry(d) = &c.kind {
                self.body_sorries.push((rec.clone(), d.span, what));
            }
        }
    }

    fn kind_check(
        &mut self,
        rec: &Rec,
        kind: &crate::ast::Ident,
        _clauses: &[crate::plan::PClause],
    ) {
        self.kinds.push((rec.clone(), kind.clone()));
    }

    fn realization_check(&mut self, rec: &Rec, clauses: &[crate::plan::PClause]) {
        for c in clauses {
            if let PClauseKind::Realization(r) = &c.kind {
                self.realizations.push((rec.clone(), r.kind.clone()));
            }
        }
    }
}

impl Tables<'_> {
    /// Builds the include indexes once, so a walk over includes never rescans every edge.
    fn index_includes(&mut self) {
        self.included_by.clear();
        self.includes_of.clear();
        for (from, to) in &self.includes {
            self.included_by
                .entry(to.clone())
                .or_default()
                .push(from.clone());
            self.includes_of
                .entry(from.clone())
                .or_default()
                .push(to.clone());
        }
    }

    /// The scenarios that directly include `key`.
    fn includers(&self, key: &str) -> &[String] {
        self.included_by.get(key).map_or(&[], Vec::as_slice)
    }

    /// The scenarios `key` directly includes.
    fn included(&self, key: &str) -> &[String] {
        self.includes_of.get(key).map_or(&[], Vec::as_slice)
    }
}

fn rec_ctx(rec: &Rec) -> Vec<String> {
    // The goal path is part of `full`, so variants hang off `full` directly.
    vec![rec.full.clone()]
}

/// The summary of a typed scenario (grmb-spec 12.3, 12.4).
#[derive(Clone, Debug)]
struct Summary {
    eok: bool,
    errs: BTreeSet<String>,
    starts_system: bool,
    collected: Vec<CollectedPair>,
}

/// One collected `(step, variant)` pair of a scenario and what takes it (grmb-spec 12.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectedPair {
    /// Anchor of the collecting element: `step/NAME`, or `scenario/NAME` for an include.
    pub step: String,
    /// The collected outcome variant.
    pub variant: String,
    /// Anchor of the handle arm that takes the pair, or `None` when it propagates.
    pub handled_by: Option<String>,
}

/// The error facts of one scenario: its error set `E(s)` and the pairs it collects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScenarioErrors {
    /// `E(s)`: the declared `fails with` set, else the variants of every `end err`, sorted.
    pub error_set: Vec<String>,
    /// `Col(s)` then `Colh(s)`, deduplicated, in first-collected order.
    pub collected: Vec<CollectedPair>,
}

#[derive(Clone, Debug)]
struct Pair {
    label: String,
    key: String,
    anchor: String,
    var: String,
    span: Span,
}

struct ElemInfo {
    key: String,
    anchor: String,
    label: String,
    vars: Vec<String>,
    span: Span,
    is_step: bool,
    /// True when the matched step's outcome set is `open` (MDL033).
    open: bool,
}

struct ArmCtx {
    var: Option<String>,
    handle: bool,
}

struct Run {
    rec: Rec,
    f: Option<Vec<String>>,
    col: Vec<Pair>,
    colh: Vec<Pair>,
    errs: BTreeSet<String>,
    eok: bool,
    main_keys: Vec<String>,
    uses: BTreeSet<String>,
}

struct Analyzer<'a, 't> {
    t: &'t mut Tables<'a>,
    degraded: bool,
    memo: HashMap<String, Option<Summary>>,
    busy: HashSet<String>,
    uses: HashMap<String, BTreeSet<String>>,
}

/// The deepest chain of nested scenario includes the analysis follows (a bound on recursion, like the parser's `MAX_NESTING`).
const MAX_INCLUDE_DEPTH: usize = 32;

impl Analyzer<'_, '_> {
    fn raise(&mut self, rule: &'static str, rec: &Rec, span: Span, message: String) {
        self.t.raise(rule, rec, span, message);
    }

    fn unresolved(&mut self, rec: &Rec, path: &RefPath, what: &str) {
        if !self.degraded {
            let msg = format!("`{}` does not resolve to a {what}", path.written());
            self.raise("MDL006", rec, path.span, msg);
        }
    }

    fn elem(&mut self, run: &mut Run, e: &Elem) -> Option<ElemInfo> {
        let path = e.path();
        let ctx = run.rec.ctx.clone();
        match e {
            Elem::Step(p) => {
                let Some((key, st)) = find(&self.t.steps, &ctx, p) else {
                    self.unresolved(&run.rec.clone(), p, "step");
                    return None;
                };
                let key = key.clone();
                let vars = st.outcomes.clone();
                let open = st.open;
                run.uses.insert(key.clone());
                Some(ElemInfo {
                    anchor: format!("step/{key}"),
                    key,
                    label: p.dotted(),
                    vars,
                    span: path.span,
                    is_step: true,
                    open,
                })
            }
            Elem::Include(p) => {
                let Some((key, _)) = find(&self.t.scenarios, &ctx, p) else {
                    self.unresolved(&run.rec.clone(), p, "scenario");
                    return None;
                };
                let key = key.clone();
                self.t.includes.push((run.rec.full.clone(), key.clone()));
                if self.busy.contains(&key) {
                    self.raise(
                        "MDL026",
                        &run.rec.clone(),
                        p.span,
                        format!(
                            "`include {}` closes a cycle in the include graph",
                            p.written()
                        ),
                    );
                    return None;
                }
                let sum = self.analyze(&key)?;
                let mut vars = Vec::new();
                if sum.eok {
                    vars.push("ok".to_owned());
                }
                vars.extend(sum.errs.iter().cloned());
                Some(ElemInfo {
                    anchor: format!("scenario/{key}"),
                    key,
                    label: p.dotted(),
                    vars,
                    span: p.span,
                    is_step: false,
                    open: false,
                })
            }
        }
    }

    fn analyze(&mut self, key: &str) -> Option<Summary> {
        if let Some(s) = self.memo.get(key) {
            return s.clone();
        }
        let sc_ref: &Scenario = self.t.scenarios.get(key)?.sc;
        let rec = self.t.scenarios.get(key)?.rec.clone();
        if self.busy.len() >= MAX_INCLUDE_DEPTH {
            let msg = format!(
                "scenario `{}` sits under more than {MAX_INCLUDE_DEPTH} nested includes; flatten the include chain",
                sc_ref.name.text
            );
            self.raise("MDL026", &rec, sc_ref.name.span, msg);
            return None;
        }
        self.busy.insert(key.to_owned());
        tracing::debug!(scenario = key, "typing scenario");
        for r in &sc_ref.realizes {
            if find(&self.t.variants, &rec.ctx, r).is_none() && !is_non_goal(self.t, &rec, r) {
                self.unresolved(&rec, r, "goal variant");
            }
        }
        let mut run = Run {
            rec: rec.clone(),
            f: sc_ref
                .fails
                .as_ref()
                .map(|v| v.iter().map(|i| i.text.clone()).collect()),
            col: Vec::new(),
            colh: Vec::new(),
            errs: BTreeSet::new(),
            eok: false,
            main_keys: Vec::new(),
            uses: BTreeSet::new(),
        };
        let chains: Vec<&Chain> = sc_ref
            .members
            .iter()
            .filter_map(|m| match m {
                ScMember::Chain(_, c) => Some(c),
                _ => None,
            })
            .collect();
        let handles: Vec<&crate::plan::Handle> = sc_ref
            .members
            .iter()
            .filter_map(|m| match m {
                ScMember::Handle(h) => Some(h),
                _ => None,
            })
            .collect();
        let mut starts_system = false;
        match chains.as_slice() {
            [] => self.raise(
                "MDL026",
                &rec,
                sc_ref.name.span,
                format!("scenario `{}` has no main chain", sc_ref.name.text),
            ),
            [main, rest @ ..] => {
                for extra in rest {
                    self.raise(
                        "MDL031",
                        &rec,
                        extra.span,
                        format!(
                            "scenario `{}` has more than one main chain",
                            sc_ref.name.text
                        ),
                    );
                }
                starts_system = self.start_check(&mut run, main);
                let mut path = Vec::new();
                self.walk(&mut run, main, false, &mut path, None);
                run.main_keys = path;
            }
        }
        if let Some((_, extra)) = handles.split_first() {
            for h in extra {
                self.raise(
                    "MDL031",
                    &rec,
                    h.span,
                    format!("scenario `{}` has more than one handle", sc_ref.name.text),
                );
            }
        }
        let mut collected = self.resolve_collected(&mut run, handles.first().copied());
        let colh = std::mem::take(&mut run.colh);
        for p in colh {
            let row = CollectedPair {
                step: p.anchor.clone(),
                variant: p.var.clone(),
                handled_by: None,
            };
            if !collected.contains(&row) {
                collected.push(row);
            }
            if !self.declared(&run, &p.var) {
                self.raise(
                    "MDL023",
                    &rec,
                    p.span,
                    format!(
                        "`{}.{}` collected inside a handle arm must be in `fails with`",
                        p.label, p.var
                    ),
                );
            }
        }
        let errs = match &run.f {
            Some(f) => f.iter().cloned().collect(),
            None => run.errs.clone(),
        };
        let sum = Summary {
            eok: run.eok,
            errs,
            starts_system,
            collected,
        };
        self.busy.remove(key);
        self.uses.insert(key.to_owned(), run.uses);
        self.memo.insert(key.to_owned(), Some(sum.clone()));
        Some(sum)
    }

    fn declared(&self, run: &Run, var: &str) -> bool {
        run.f.as_ref().is_some_and(|f| f.iter().any(|x| x == var))
    }

    /// MDL029: the main chain must start with an actor step (grmb-spec 12.6).
    fn start_check(&mut self, run: &mut Run, main: &Chain) -> bool {
        let first = match main.links.first() {
            Some((e, _)) => e,
            None => match &main.tail {
                Tail::Match { elem, .. } | Tail::Open(elem) => elem,
                _ => return false,
            },
        };
        let sys = match first {
            Elem::Step(p) => {
                let ctx = run.rec.ctx.clone();
                find(&self.t.steps, &ctx, p).is_some_and(|(_, s)| s.is_system)
            }
            Elem::Include(p) => {
                let ctx = run.rec.ctx.clone();
                let key = find(&self.t.scenarios, &ctx, p).map(|(k, _)| k.clone());
                key.and_then(|k| {
                    if self.busy.contains(&k) {
                        None
                    } else {
                        self.analyze(&k)
                    }
                })
                .is_some_and(|s| s.starts_system)
            }
        };
        if sys {
            self.raise(
                "MDL029",
                &run.rec.clone(),
                first.path().span,
                format!(
                    "scenario starts with `{}`, a system step; start with an actor step",
                    first.path().written()
                ),
            );
        }
        sys
    }

    fn end_err(&mut self, run: &mut Run, var: &str, span: Span) {
        if run.f.is_some() && !self.declared(run, var) {
            self.raise(
                "MDL023",
                &run.rec.clone(),
                span,
                format!("`end err({var})` is not in the declared `fails with` set"),
            );
        }
        run.errs.insert(var.to_owned());
    }

    fn walk(
        &mut self,
        run: &mut Run,
        chain: &Chain,
        handle: bool,
        path: &mut Vec<String>,
        arm: Option<&ArmCtx>,
    ) {
        let rec = run.rec.clone();
        for (e, hop) in &chain.links {
            let Some(info) = self.elem(run, e) else {
                continue;
            };
            path.push(info.key.clone());
            let non_ok: Vec<&String> = info.vars.iter().filter(|v| *v != "ok").collect();
            let has_ok = info.vars.iter().any(|v| v == "ok");
            match hop {
                Hop::Seq if !(non_ok.is_empty() && has_ok) => {
                    self.raise(
                        "MDL024",
                        &rec,
                        info.span,
                        format!(
                            "`->` after `{}`, whose outcomes are {{ {} }}; use `-!>` or `=>`",
                            info.label,
                            info.vars.join(", ")
                        ),
                    );
                }
                Hop::Seq => {}
                Hop::Try if !has_ok => {
                    self.raise(
                        "MDL024",
                        &rec,
                        info.span,
                        format!("`-!>` after `{}`, which has no `ok` outcome", info.label),
                    );
                }
                Hop::Try => {
                    for v in non_ok {
                        let pair = Pair {
                            label: info.label.clone(),
                            key: info.key.clone(),
                            anchor: info.anchor.clone(),
                            var: v.clone(),
                            span: info.span,
                        };
                        if handle {
                            run.colh.push(pair);
                        } else {
                            run.col.push(pair);
                        }
                    }
                }
            }
        }
        match &chain.tail {
            Tail::EndOk(_) => run.eok = true,
            // frob:ticket 01M6CFZKEKAJM0YF9FB5820W3Y
            Tail::Sorry(_) => {}
            Tail::EndErr(v) => self.end_err(run, &v.text, v.span),
            Tail::Open(e) => {
                let _ = self.elem(run, e);
                self.raise(
                    "MDL026",
                    &rec,
                    chain.span,
                    "chain ends without `end ok`, `end err(..)`, `retry` or `=>`".to_owned(),
                );
            }
            Tail::Match { elem, arms } => {
                let Some(info) = self.elem(run, elem) else {
                    for a in arms {
                        self.walk(
                            run,
                            &a.chain,
                            handle,
                            &mut path.clone(),
                            Some(&arm_ctx(a, handle)),
                        );
                    }
                    return;
                };
                path.push(info.key.clone());
                let pairs: Vec<Pair> = info
                    .vars
                    .iter()
                    .map(|v| Pair {
                        label: info.label.clone(),
                        key: info.key.clone(),
                        anchor: info.anchor.clone(),
                        var: v.clone(),
                        span: info.span,
                    })
                    .collect();
                let best = self.match_arms(run, arms, &pairs);
                let missing: Vec<String> = pairs
                    .iter()
                    .zip(&best)
                    .filter(|(_, b)| b.is_none())
                    .map(|(p, _)| p.var.clone())
                    .collect();
                if !missing.is_empty() {
                    self.raise(
                        "MDL022",
                        &rec,
                        info.span,
                        format!(
                            "`=>` on `{}` does not match: {}",
                            info.label,
                            missing.join(", ")
                        ),
                    );
                }
                self.unknown_arms(&rec, &info, arms, &pairs, &best);
                let _ = info.is_step;
                for a in arms {
                    self.walk(
                        run,
                        &a.chain,
                        handle,
                        &mut path.clone(),
                        Some(&arm_ctx(a, handle)),
                    );
                }
            }
            Tail::Retry {
                step,
                max,
                otherwise,
                span,
                ..
            } => {
                self.retry(
                    run,
                    handle,
                    path,
                    arm,
                    step,
                    max.as_ref(),
                    otherwise.as_deref(),
                    *span,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn retry(
        &mut self,
        run: &mut Run,
        handle: bool,
        path: &[String],
        arm: Option<&ArmCtx>,
        step: &RefPath,
        max: Option<&crate::ast::Spanned<String>>,
        otherwise: Option<&Chain>,
        span: Span,
    ) {
        let rec = run.rec.clone();
        let ctx = rec.ctx.clone();
        let target = find(&self.t.steps, &ctx, step).map(|(k, _)| k.clone());
        if target.is_none() {
            self.unresolved(&rec, step, "step");
        }
        let Some(arm) = arm else {
            self.raise(
                "MDL027",
                &rec,
                span,
                "`retry` is only allowed as the tail of an arm chain".to_owned(),
            );
            if let Some(c) = otherwise {
                self.walk(run, c, handle, &mut path.to_vec(), None);
            }
            return;
        };
        match max {
            None => self.raise("MDL027", &rec, span, "`retry` needs `max N`".to_owned()),
            Some(m) => {
                if m.value.parse::<u64>().map_or(true, |n| n < 1) {
                    self.raise(
                        "MDL027",
                        &rec,
                        m.span,
                        format!("`max {}` must be a number of at least 1", m.value),
                    );
                }
            }
        }
        if let (Some(k), Some(m)) = (&target, max) {
            self.t.arm_retries.push(ArmRetry {
                rec: rec.clone(),
                step: step.written(),
                target: k.clone(),
                max: m.clone(),
                span: step.span,
                repeated: (!arm.handle)
                    .then(|| path.iter().skip_while(|p| *p != k).cloned().collect()),
            });
        }
        if let Some(k) = &target {
            run.uses.insert(k.clone());
            let on_path = if arm.handle {
                run.main_keys.contains(k)
            } else {
                path.contains(k)
            };
            if !on_path {
                self.raise(
                    "MDL027",
                    &rec,
                    step.span,
                    format!("`retry {}` is not on the path to this arm", step.written()),
                );
            }
        }
        match (otherwise, &arm.var) {
            (Some(c), _) => self.walk(run, c, handle, &mut path.to_vec(), None),
            (None, Some(v)) => self.end_err(run, v, span),
            (None, None) => self.raise(
                "MDL027",
                &rec,
                span,
                "a `_` arm needs an explicit `else` after `retry`".to_owned(),
            ),
        }
    }

    /// Matches `pairs` against `arms`; returns the best arm per pair and reports MDL025/MDL028.
    fn match_arms(&mut self, run: &Run, arms: &[Arm], pairs: &[Pair]) -> Vec<Option<usize>> {
        let rec = run.rec.clone();
        let mut used = vec![false; arms.len()];
        let mut best = Vec::with_capacity(pairs.len());
        for p in pairs {
            let specs: Vec<Option<u8>> = arms.iter().map(|a| self.spec(run, a, p)).collect();
            let top = specs.iter().flatten().max().copied();
            let hits: Vec<usize> = specs
                .iter()
                .enumerate()
                .filter(|(_, s)| top.is_some() && **s == top)
                .map(|(i, _)| i)
                .collect();
            if hits.len() > 1 {
                self.raise(
                    "MDL025",
                    &rec,
                    arms[hits[1]].span,
                    format!(
                        "two arms of equal specificity match `{}.{}`",
                        p.label, p.var
                    ),
                );
                for h in &hits {
                    used[*h] = true;
                }
            }
            best.push(hits.first().copied());
            if let Some(h) = hits.first() {
                used[*h] = true;
            }
        }
        for (i, a) in arms.iter().enumerate() {
            if let Pattern::Wild(sp) = &a.pattern {
                self.raise(
                    "MDL028",
                    &rec,
                    *sp,
                    "a `_` arm hides variants added later; name each variant".to_owned(),
                );
            }
            if !used[i] && !is_unknown(a) {
                self.raise(
                    "MDL025",
                    &rec,
                    a.span,
                    format!(
                        "arm `{}` matches no pair of its domain (unknown, not collected, or shadowed)",
                        a.pattern.written()
                    ),
                );
            }
        }
        best
    }

    /// MDL032 (lone or premature `unknown` arm) and MDL033 (`open` match with no catch-all).
    ///
    /// frob:ticket 01M6P033KB0H2X52QC73P40F6M
    fn unknown_arms(
        &mut self,
        rec: &Rec,
        info: &ElemInfo,
        arms: &[Arm],
        pairs: &[Pair],
        best: &[Option<usize>],
    ) {
        let unknown = arms.iter().find(|a| is_unknown(a));
        if let Some(u) = unknown {
            let missing: Vec<&str> = pairs
                .iter()
                .zip(best)
                .filter(|(_, b)| b.is_none())
                .map(|(p, _)| p.var.as_str())
                .collect();
            if arms.len() == 1 {
                tracing::debug!(label = %info.label, "MDL032: lone `unknown` arm");
                self.raise(
                    "MDL032",
                    rec,
                    u.span,
                    format!("`unknown` is the only arm of the match on `{}`", info.label),
                );
            } else if !missing.is_empty() {
                tracing::debug!(label = %info.label, "MDL032: known variant without an arm");
                self.raise(
                    "MDL032",
                    rec,
                    u.span,
                    format!(
                        "`unknown` arm on `{}` but known variants have no arm: {}",
                        info.label,
                        missing.join(", ")
                    ),
                );
            }
        }
        let catch_all =
            unknown.is_some() || arms.iter().any(|a| matches!(a.pattern, Pattern::Wild(_)));
        if info.open && !catch_all {
            tracing::debug!(label = %info.label, "MDL033: open match without catch-all");
            self.raise(
                "MDL033",
                rec,
                info.span,
                format!(
                    "`=>` on the `open` outcome set of `{}` needs an `unknown` or `_` arm",
                    info.label
                ),
            );
        }
    }

    fn spec(&self, run: &Run, arm: &Arm, pair: &Pair) -> Option<u8> {
        match &arm.pattern {
            Pattern::Wild(_) => Some(0),
            Pattern::Path(p) => {
                let (var, prefix) = p.segments.split_last()?;
                if *var != pair.var {
                    return None;
                }
                if prefix.is_empty() {
                    return Some(1);
                }
                let pre = RefPath {
                    rooted: p.rooted,
                    segments: prefix.to_vec(),
                    span: p.span,
                };
                let ctx = &run.rec.ctx;
                let key = find(&self.t.steps, ctx, &pre)
                    .map(|(k, _)| k)
                    .or_else(|| find(&self.t.scenarios, ctx, &pre).map(|(k, _)| k))?;
                (*key == pair.key).then_some(2)
            }
        }
    }

    /// Handles or propagates every collected pair (grmb-spec 12.4).
    fn resolve_collected(
        &mut self,
        run: &mut Run,
        handle: Option<&crate::plan::Handle>,
    ) -> Vec<CollectedPair> {
        let rec = run.rec.clone();
        let mut pairs: Vec<Pair> = Vec::new();
        let mut seen = HashSet::new();
        for p in &run.col {
            if seen.insert((p.key.clone(), p.var.clone())) {
                pairs.push(p.clone());
            }
        }
        let arms: &[Arm] = handle.map_or(&[], |h| h.arms.as_slice());
        let best = self.match_arms(run, arms, &pairs);
        let rows: Vec<CollectedPair> = pairs
            .iter()
            .zip(&best)
            .map(|(p, b)| CollectedPair {
                step: p.anchor.clone(),
                variant: p.var.clone(),
                handled_by: b.map(|i| arm_anchor(&rec, &arms[i])),
            })
            .collect();
        for (p, b) in pairs.iter().zip(&best) {
            if b.is_none() && !self.declared(run, &p.var) {
                self.raise(
                    "MDL023",
                    &rec,
                    p.span,
                    format!(
                        "`{}.{}` is collected but neither handled nor listed in `fails with`",
                        p.label, p.var
                    ),
                );
            }
        }
        for a in arms {
            self.walk(
                run,
                &a.chain,
                true,
                &mut run.main_keys.clone(),
                Some(&arm_ctx(a, true)),
            );
        }
        rows
    }
}

/// True for the `unknown` arm (a lone-segment `unknown` path pattern).
fn is_unknown(a: &Arm) -> bool {
    matches!(&a.pattern, Pattern::Path(p) if p.segments.len() == 1 && p.segments[0] == "unknown")
}

/// `scenario/S/handle[PATTERN]`, the anchor the fold gives a handle arm (grmb-spec 9.4).
fn arm_anchor(rec: &Rec, arm: &Arm) -> String {
    format!("scenario/{}/handle[{}]", rec.full, arm.pattern.written())
}

fn arm_ctx(a: &Arm, handle: bool) -> ArmCtx {
    ArmCtx {
        var: match &a.pattern {
            Pattern::Path(p) => p.segments.last().cloned(),
            Pattern::Wild(_) => None,
        },
        handle,
    }
}

/// Runs the planning checks over the model root of `idx` (MDL022-MDL031).
///
/// `pack_atoms` are the vocabulary words enabled packs contribute (actor and realization kinds).
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
pub fn plan_findings(
    idx: &Index<'_>,
    pack_atoms: &BTreeSet<String>,
    table: &crate::units::UnitTable,
) -> Vec<PlanFinding> {
    analyze_plan(idx, pack_atoms, table).findings
}

/// The error set and collected pairs of every typed scenario, by scenario anchor (`scenario/S`).
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
pub fn scenario_errors(idx: &Index<'_>) -> BTreeMap<String, ScenarioErrors> {
    analyze_plan(idx, &BTreeSet::new(), crate::units::builtin()).errors
}

/// The facts the planning graph reads from one planning pass.
#[derive(Debug, Default)]
pub struct PlanFacts {
    /// The error set and collected pairs of every typed scenario, by scenario anchor (`scenario/S`).
    pub errors: BTreeMap<String, ScenarioErrors>,
    /// The full names of the steps a `retry` repeats: an arm `retry`'s segment, every step of a scenario with a handle-arm
    /// `retry` (its segment is unspecified, so all of it), and every system step an `on_fault retry` re-runs. A `restart` or
    /// at-least-once delivery joins the set `R` of code-proofs.md 9 but does not raise the tier, so it is not here;
    /// evidence-strength.md 5 derives `critical` for `idempotent` from this set.
    pub repeated: BTreeSet<String>,
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// Collect every parsed file of `root` into the name tables, in path order.
fn collect_root<'a>(t: &mut Tables<'a>, root: &'a crate::model::LoadedRoot) {
    let mut order: Vec<usize> = (0..root.files.len()).collect();
    order.sort_by(|&a, &b| root.files[a].parsed.path.cmp(&root.files[b].parsed.path));
    for fi in order {
        let f = &root.files[fi];
        if f.parsed.status != crate::ast::FileStatus::Parsed {
            continue;
        }
        let mut ctx: Vec<String> = if f.mount.is_empty() {
            Vec::new()
        } else {
            f.mount.split('.').map(str::to_owned).collect()
        };
        t.collect_file(fi, &f.parsed.items, &mut ctx);
    }
}

/// The findings and the facts of one planning pass.
struct PlanPass {
    findings: Vec<PlanFinding>,
    errors: BTreeMap<String, ScenarioErrors>,
    repeated: BTreeSet<String>,
}

/// The scenario error facts and the repeated steps of the root of `idx`, from one planning pass.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
pub fn plan_facts(idx: &Index<'_>) -> PlanFacts {
    let pass = analyze_plan(idx, &BTreeSet::new(), crate::units::builtin());
    PlanFacts {
        errors: pass.errors,
        repeated: pass.repeated,
    }
}

/// One planning pass: the findings and the per-scenario error facts it computed on the way.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
// frob:ticket 01MA3A28P460EHFAKXK4X6FNTQ
fn analyze_plan(
    idx: &Index<'_>,
    pack_atoms: &BTreeSet<String>,
    table: &crate::units::UnitTable,
) -> PlanPass {
    let mut t = Tables::default();
    collect_root(&mut t, idx.root);
    path::collect_flows(&mut t, idx);
    structure(&mut t, pack_atoms);
    let keys: Vec<String> = t.scenarios.keys().cloned().collect();
    let mut an = Analyzer {
        t: &mut t,
        degraded: idx.degraded,
        memo: HashMap::new(),
        busy: HashSet::new(),
        uses: HashMap::new(),
    };
    for k in &keys {
        let _ = an.analyze(k);
    }
    let uses = std::mem::take(&mut an.uses);
    let degraded = an.degraded;
    let errors: BTreeMap<String, ScenarioErrors> = std::mem::take(&mut an.memo)
        .into_iter()
        .filter_map(|(k, s)| {
            let s = s?;
            Some((
                format!("scenario/{k}"),
                ScenarioErrors {
                    error_set: s.errs.into_iter().collect(),
                    collected: s.collected,
                },
            ))
        })
        .collect();
    t.index_includes();
    ambient_checks(&mut t, idx);
    plan_rules(&mut t, &uses, degraded);
    within::within_checks(&mut t, table);
    goal_bound::goal_bound_checks(&mut t, table);
    never::top_never_checks(&mut t, degraded);
    plan016(&mut t, &uses);
    let repeated = repeated_steps(&t, &uses);
    outcome_maps(&mut t);
    plan020(&mut t);
    sys_flow(&mut t, idx, degraded);
    impl_checks(&mut t, &uses, degraded);
    tracing::debug!(
        findings = t.findings.len(),
        scenarios = errors.len(),
        "planning pass done"
    );
    PlanPass {
        findings: t.findings,
        errors,
        repeated,
    }
}

/// Every step a `retry` can repeat (the part of code-proofs.md 9's set `R` that raises the tier: no `restart`).
///
/// A handle-arm `retry` names no segment, so every step its scenario runs is repeated (fail closed).
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn repeated_steps(t: &Tables<'_>, uses: &HashMap<String, BTreeSet<String>>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for r in &t.arm_retries {
        let mut seen = BTreeSet::new();
        match &r.repeated {
            Some(keys) => keys
                .iter()
                .for_each(|k| steps_run(t, uses, k, &mut seen, &mut out)),
            None => steps_run(t, uses, &r.rec.full, &mut seen, &mut out),
        }
    }
    out.extend(ambient_repeated(t, uses));
    tracing::debug!(repeated = out.len(), "repeated steps computed");
    out
}

/// The system steps an `on_fault retry` re-runs: every system step of the scenarios it governs and their includes.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn ambient_repeated(t: &Tables<'_>, uses: &HashMap<String, BTreeSet<String>>) -> BTreeSet<String> {
    let mut run = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for (k, sr) in &t.scenarios {
        let policy = override_of(t, k).or_else(|| {
            system_of(t, &sr.rec)
                .and_then(|sys| t.system_decls.get(&sys))
                .and_then(|(_, decl)| ambient_of(&decl.clauses))
                .map(|a| &a.policy)
        });
        let repeats =
            policy.is_some_and(|p| policy_chain(p).iter().any(|q| q.action.text == "retry"));
        if repeats {
            for sc in include_closure(t, vec![k.clone()]) {
                steps_run(t, uses, &sc, &mut seen, &mut run);
            }
        }
    }
    run.retain(|k| t.steps.get(k).is_some_and(|s| s.is_system));
    run
}

/// True when `path` names a `non_goal` of the system enclosing `rec` (PLAN027, not MDL006).
fn is_non_goal(t: &Tables<'_>, rec: &Rec, path: &RefPath) -> bool {
    let Some(sys) = system_of(t, rec) else {
        return false;
    };
    let Some((_, decl)) = t.system_decls.get(&sys) else {
        return false;
    };
    let dotted = path.dotted();
    non_goals_of(decl).any(|n| n.text == dotted || path.segments.last() == Some(&n.text))
}

/// The `non_goal` names a system declares.
fn non_goals_of(sys: &crate::plan::System) -> impl Iterator<Item = &crate::ast::Ident> {
    sys.clauses.iter().filter_map(|c| match &c.kind {
        PClauseKind::NonGoal(n) => Some(n),
        _ => None,
    })
}

/// Calls `f` on `chain` and on every chain nested in its arms or `retry .. else`.
fn visit_chain<'c>(
    chain: &'c Chain,
    arm: Option<&'c Arm>,
    f: &mut dyn FnMut(&'c Chain, Option<&'c Arm>),
) {
    f(chain, arm);
    match &chain.tail {
        Tail::Match { arms, .. } => {
            for a in arms {
                visit_chain(&a.chain, Some(a), f);
            }
        }
        Tail::Retry {
            otherwise: Some(o), ..
        } => visit_chain(o, None, f),
        _ => {}
    }
}

/// Calls `f` on every chain of `sc`, main chains and `handle` arms alike.
fn visit_scenario<'c>(sc: &'c Scenario, f: &mut dyn FnMut(&'c Chain, Option<&'c Arm>)) {
    for m in &sc.members {
        match m {
            ScMember::Chain(_, c) => visit_chain(c, None, f),
            ScMember::Handle(h) => {
                for a in &h.arms {
                    visit_chain(&a.chain, Some(a), f);
                }
            }
            ScMember::Clause(_) => {}
        }
    }
}

/// True when goal paths `a` and `b` are equal or one is a dotted ancestor of the other.
/// True when some name in `realized` equals `a`, sits under it, or encloses it (dotted paths).
fn related_any(a: &str, realized: &BTreeSet<String>) -> bool {
    use std::ops::Bound;
    if realized.contains(a) {
        return true;
    }
    let under = format!("{a}.");
    let below = realized
        .range::<str, _>((Bound::Included(under.as_str()), Bound::Unbounded))
        .next()
        .is_some_and(|r| r.starts_with(&under));
    below
        || a.match_indices('.')
            .any(|(i, _)| realized.contains(&a[..i]))
}

/// PLAN012..PLAN027: coverage of goals, steps and impls, `sorry` holes and `non_goal`s.
// frob:ticket 01M6CKH5QRMZWZVDBEF49S8FVJ
// frob:ticket 01M9P4MW7DT6DD27VXKAZY03GM
fn plan_rules(t: &mut Tables<'_>, uses: &HashMap<String, BTreeSet<String>>, degraded: bool) {
    let mut out: Vec<AmbFinding> = Vec::new();
    let reached: BTreeSet<&String> = uses.values().flatten().collect();
    let mut realized: BTreeSet<String> = BTreeSet::new();
    for (key, sr) in &t.scenarios {
        for r in &sr.sc.realizes {
            if let Some((k, _)) = find(&t.variants, &sr.rec.ctx, r) {
                realized.insert(k.clone());
            } else if is_non_goal(t, &sr.rec, r) {
                let msg = format!(
                    "scenario `{key}` realizes `{}`, which the system declares a `non_goal`",
                    r.written()
                );
                out.push(("PLAN027", sr.rec.clone(), r.span, msg));
            }
        }
        scenario_holes(t, key, sr, &mut out);
    }
    for (rec, span, what) in &t.body_sorries {
        let msg = format!("`sorry` hole stands for the whole {what} `{}`", rec.full);
        out.push(("PLAN015", rec.clone(), *span, msg));
    }
    for (rec, imp) in &t.impls {
        let ImplTarget::Any(span) = imp.target else {
            continue;
        };
        if let Some((step, _)) = find(&t.steps, &rec.ctx, &imp.step)
            && !degraded
            && !reached.contains(step)
        {
            let msg = format!(
                "`impl {} for *` covers a step no scenario uses",
                imp.step.written()
            );
            out.push(("PLAN013", rec.clone(), span, msg));
        }
    }
    if !degraded {
        let implemented: BTreeSet<&String> = t
            .impls
            .iter()
            .filter_map(|(r, i)| find(&t.steps, &r.ctx, &i.step).map(|(k, _)| k))
            .collect();
        for (key, st) in &t.steps {
            if !reached.contains(key) && !implemented.contains(key) {
                let msg = format!("step `{key}` is reached by no scenario and has no impl");
                out.push(("PLAN014", st.rec.clone(), st.span, msg));
            }
        }
    }
    goal_shape(t, &realized, degraded, &mut out);
    for (rule, rec, span, msg) in out {
        t.raise(rule, &rec, span, msg);
    }
}

/// PLAN012 and PLAN015 for one scenario: `end ok` arms with no effect, and `sorry` holes.
fn scenario_holes(t: &Tables<'_>, key: &str, sr: &ScRec<'_>, out: &mut Vec<AmbFinding>) {
    visit_scenario(sr.sc, &mut |chain, arm| {
        path::via_findings(t, sr, chain, out);
        if let Some(a) = arm
            && let Pattern::Path(p) = &a.pattern
            && p.segments.last().is_some_and(|s| s != "ok")
            && chain.links.is_empty()
            && matches!(chain.tail, Tail::EndOk(_))
        {
            let msg = format!(
                "arm `{}` of scenario `{key}` ends `end ok` with no effect on a non-ok outcome",
                a.pattern.written()
            );
            out.push(("PLAN012", sr.rec.clone(), a.span, msg));
        }
        if let Tail::Sorry(d) = &chain.tail {
            let mut tainted: BTreeSet<String> = BTreeSet::new();
            let mut todo = vec![key.to_owned()];
            while let Some(cur) = todo.pop() {
                for from in t.includers(&cur) {
                    if tainted.insert(from.clone()) {
                        todo.push(from.clone());
                    }
                }
            }
            let dep = if tainted.is_empty() {
                String::new()
            } else {
                format!(
                    "; tainted: {}",
                    tainted.into_iter().collect::<Vec<_>>().join(", ")
                )
            };
            let msg = format!("`sorry` hole in scenario `{key}`{dep}");
            out.push(("PLAN015", sr.rec.clone(), d.span, msg));
        }
    });
}

/// PLAN014 (one-variant refinement or `one_of`) and PLAN018 (unrealized `one_of`).
fn goal_shape(
    t: &Tables<'_>,
    realized: &BTreeSet<String>,
    degraded: bool,
    out: &mut Vec<AmbFinding>,
) {
    // Per refined goal: (variants in all, variants written directly, record, span).
    let mut counts: BTreeMap<&str, (usize, usize, &Rec, Span)> = BTreeMap::new();
    for (rec, g) in &t.goal_blocks {
        if t.variants.contains_key(&rec.full) {
            let e = counts
                .entry(rec.full.as_str())
                .or_insert((0, 0, rec, g.path.span));
            e.0 += g.variants.len() + g.groups.iter().map(|o| o.variants.len()).sum::<usize>();
            e.1 += g.variants.len();
        }
        for o in &g.groups {
            if o.exclusive {
                let mut seen = BTreeSet::new();
                for v in &o.variants {
                    if !seen.insert(v.name.text.as_str()) {
                        tracing::debug!(alt = %v.name.text, "MDL034: duplicate exclusive alternative");
                        let msg = format!(
                            "alternative `{}` appears twice in an `exclusive` `one_of` under `{}`",
                            v.name.text, rec.full
                        );
                        out.push(("MDL034", rec.clone(), v.span, msg));
                    }
                }
            }
            if o.variants.len() == 1 {
                let msg = format!("`one_of` under `{}` has a single alternative", rec.full);
                out.push(("PLAN014", rec.clone(), o.span, msg));
            }
            let alts: Vec<String> = o
                .variants
                .iter()
                .map(|v| join(&rec_ctx(rec), &v.name.text))
                .collect();
            let hit = alts.iter().any(|a| related_any(a, realized));
            if !hit && !degraded && !o.variants.is_empty() {
                let msg = format!(
                    "no scenario realizes any alternative of the `one_of` under `{}`",
                    rec.full
                );
                out.push(("PLAN018", rec.clone(), o.span, msg));
            }
        }
    }
    for (full, (n, direct, rec, span)) in counts {
        // A lone `one_of` alternative is already reported above.
        if n == 1 && direct == 1 {
            let msg = format!("goal `{full}` is refined into a single variant");
            out.push(("PLAN014", rec.clone(), span, msg));
        }
    }
}

/// The checks that need only the name tables: enclosure, kinds, goal keys, requires.
fn structure(t: &mut Tables<'_>, pack_atoms: &BTreeSet<String>) {
    for (rec, span, mount, name) in std::mem::take(&mut t.markers) {
        if marker_target(&t.systems, &mount, &name).is_none() {
            let msg = format!(
                "a mounted file names a different system: `system {name};` does not resolve to `{}` or an enclosing system; drop the marker or the `as`",
                mount.join(".")
            );
            t.raise("MDL031", &rec, span, msg);
        }
    }
    for p in std::mem::take(&mut t.pending) {
        let enclosed = (0..=p.rec.ctx.len())
            .rev()
            .any(|n| t.systems.contains(&p.rec.ctx[..n].join(".")));
        if !enclosed {
            let msg = format!("this {} is outside any `system`", p.what);
            t.raise("MDL031", &p.rec, p.span, msg);
        }
    }
    for (rec, kind) in std::mem::take(&mut t.kinds) {
        if !CORE_ACTOR_KINDS.contains(&kind.text.as_str()) && !pack_atoms.contains(&kind.text) {
            let msg = format!("unknown actor kind `{}`", kind.text);
            t.raise("MDL031", &rec, kind.span, msg);
        }
    }
    for (rec, kind) in std::mem::take(&mut t.realizations) {
        if !CORE_REALIZATION_KINDS.contains(&kind.text.as_str()) && !pack_atoms.contains(&kind.text)
        {
            let msg = format!("unknown realization kind `{}`", kind.text);
            t.raise("MDL031", &rec, kind.span, msg);
        }
    }
    for (_, list) in std::mem::take(&mut t.keys_by_goal) {
        let first = list[0].1.clone();
        for (rec, key, span) in list.iter().skip(1) {
            if *key != first {
                let msg = format!("goal path has two different `as` keys: `{first}` and `{key}`");
                t.raise("MDL031", rec, *span, msg);
            }
        }
    }
}

fn system_of(t: &Tables<'_>, rec: &Rec) -> Option<String> {
    (0..=rec.ctx.len())
        .rev()
        .map(|n| rec.ctx[..n].join("."))
        .find(|k| t.systems.contains(k))
}

/// The `max` of a policy or retry as a count of at least 1, when it parses.
fn max_count(max: Option<&crate::ast::Spanned<String>>) -> Option<u64> {
    max?.value.parse::<u64>().ok().filter(|n| *n >= 1)
}

/// The `on_fault` clause of a system or scenario clause list.
fn ambient_of(clauses: &[crate::plan::PClause]) -> Option<&crate::plan::Ambient> {
    clauses.iter().find_map(|c| match &c.kind {
        PClauseKind::Ambient(a) => Some(a),
        _ => None,
    })
}

/// The policy and every `else` fallback of it, outermost first.
fn policy_chain(p: &crate::plan::Policy) -> Vec<&crate::plan::Policy> {
    let mut out = vec![p];
    let mut cur = p;
    while let Some(next) = cur.otherwise.as_deref() {
        out.push(next);
        cur = next;
    }
    out
}

type AmbFinding = (&'static str, Rec, Span, String);

/// Adds to `out` every step run by scenario or step `key`, expanding includes (PLAN016).
///
/// `seen` holds the keys already expanded, so a shared include is walked once however many
/// scenarios reach it; pass the same set across calls that fill the same `out`.
fn steps_run(
    t: &Tables<'_>,
    uses: &HashMap<String, BTreeSet<String>>,
    key: &str,
    seen: &mut BTreeSet<String>,
    out: &mut BTreeSet<String>,
) {
    let mut todo = vec![key.to_owned()];
    while let Some(cur) = todo.pop() {
        if !seen.insert(cur.clone()) {
            continue;
        }
        if t.steps.contains_key(&cur) {
            out.insert(cur);
        } else if t.scenarios.contains_key(&cur) {
            out.extend(uses.get(&cur).into_iter().flatten().cloned());
            todo.extend(t.included(&cur).iter().cloned());
        }
    }
}

/// The scenarios in `roots` and everything they include, transitively.
fn include_closure(t: &Tables<'_>, roots: Vec<String>) -> BTreeSet<String> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut todo = roots;
    while let Some(cur) = todo.pop() {
        if seen.insert(cur.clone()) {
            todo.extend(t.included(&cur).iter().cloned());
        }
    }
    seen
}

/// The written names of the non-`idempotent` steps among `keys`, sorted; `system_only` skips actor steps.
fn hazardous(t: &Tables<'_>, keys: &BTreeSet<String>, system_only: bool) -> Vec<String> {
    keys.iter()
        .filter(|k| {
            t.steps
                .get(*k)
                .is_some_and(|s| !s.idempotent && (s.is_system || !system_only))
        })
        .cloned()
        .collect()
}

/// PLAN016: a `retry` (arm or ambient) whose repeated path holds a step that is not `idempotent`.
///
/// An arm `retry` repeats the chain path from its target to the matched element (12.5); an
/// `on_fault` `retry` repeats every system step of the scenarios it covers and their includes
/// (15.1). Handle-arm retries are not read: their repeated path is not specified.
// frob:ticket 01M6D467FK4WW4H4HB6NTVM2T5
fn plan016(t: &mut Tables<'_>, uses: &HashMap<String, BTreeSet<String>>) {
    let mut out: Vec<AmbFinding> = Vec::new();
    for r in &t.arm_retries {
        let Some(keys) = &r.repeated else {
            tracing::debug!(step = %r.step, "PLAN016 skips a handle-arm retry");
            continue;
        };
        let mut run = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for k in keys {
            steps_run(t, uses, k, &mut seen, &mut run);
        }
        let bad = hazardous(t, &run, false);
        if !bad.is_empty() {
            let msg = format!(
                "`retry {}` repeats non-idempotent step(s): {}",
                r.step,
                bad.join(", ")
            );
            out.push(("PLAN016", r.rec.clone(), r.span, msg));
        }
    }
    let mut ambient: Vec<(Rec, &crate::plan::Policy, Vec<String>)> = Vec::new();
    let mut plain_by_system: HashMap<String, Vec<String>> = HashMap::new();
    for (k, sr) in &t.scenarios {
        if override_of(t, k).is_none()
            && let Some(sys) = system_of(t, &sr.rec)
        {
            plain_by_system.entry(sys).or_default().push(k.clone());
        }
    }
    for (srec, sys) in t.system_decls.values() {
        let Some(a) = ambient_of(&sys.clauses) else {
            continue;
        };
        let roots = plain_by_system.remove(&srec.full).unwrap_or_default();
        ambient.push((srec.clone(), &a.policy, roots));
    }
    for (k, sr) in &t.scenarios {
        if let Some(p) = override_of(t, k) {
            ambient.push((sr.rec.clone(), p, vec![k.clone()]));
        }
    }
    for (rec, policy, roots) in ambient {
        let retries: Vec<&crate::plan::Policy> = policy_chain(policy)
            .into_iter()
            .filter(|p| p.action.text == "retry")
            .collect();
        if retries.is_empty() {
            continue;
        }
        let mut run = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for sc in include_closure(t, roots) {
            steps_run(t, uses, &sc, &mut seen, &mut run);
        }
        for p in retries {
            let bad = hazardous(t, &run, true);
            if !bad.is_empty() {
                let msg = format!(
                    "the on_fault `retry` repeats non-idempotent system step(s): {}",
                    bad.join(", ")
                );
                out.push(("PLAN016", rec.clone(), p.action.span, msg));
            }
        }
    }
    tracing::debug!(findings = out.len(), "PLAN016 done");
    for (rule, rec, span, msg) in out {
        t.raise(rule, &rec, span, msg);
    }
}

/// AMB001, AMB003, AMB004, AMB005, AMB007, AMB008 and AMB009 over the parsed ambient policies (grmb-spec 15.1, 16.4).
fn ambient_checks(t: &mut Tables<'_>, idx: &Index<'_>) {
    let mut out: Vec<AmbFinding> = Vec::new();
    amb001(t, &mut out);
    amb003(t, &mut out);
    amb005(t, &mut out);
    amb008(t, &mut out);
    amb004(t, &mut out);
    amb009(t, idx, &mut out);
    tracing::debug!(findings = out.len(), "ambient pass done");
    for (rule, rec, span, msg) in out {
        t.raise(rule, &rec, span, msg);
    }
}

/// Ambient failure classes owned by grimble; they never enter an outcome map (AMB005).
const AMBIENT_CLASSES: [&str; 4] = ["exhausted", "defect", "interrupted", "killed"];

/// Language-root catch-all error types that an outcome map must not name (AMB005).
const ROOT_CATCHERS: [&str; 3] = ["Throwable", "BaseException", "recover"];

/// Source words that name a panic-converting call (`unwrap`, `expect`, `panic`) in an outcome map (AMB007).
const PANIC_CONVERSIONS: [&str; 3] = ["unwrap", "expect", "panic"];

/// AMB001: a system with no `on_fault` policy.
fn amb001(t: &Tables<'_>, out: &mut Vec<AmbFinding>) {
    for (rec, sys) in t.system_decls.values() {
        if ambient_of(&sys.clauses).is_none() {
            tracing::debug!(system = %rec.full, "AMB001: no on_fault policy");
            out.push((
                "AMB001",
                rec.clone(),
                sys.name.span,
                format!("system `{}` declares no on_fault policy", rec.full),
            ));
        }
    }
}

/// AMB003: a `retry` or `restart` policy (system or scenario override) with no `max` or no `else` tail.
fn amb003(t: &Tables<'_>, out: &mut Vec<AmbFinding>) {
    let mut policies: Vec<(Rec, &crate::plan::Policy)> = Vec::new();
    for (rec, sys) in t.system_decls.values() {
        if let Some(a) = ambient_of(&sys.clauses) {
            policies.push((rec.clone(), &a.policy));
        }
    }
    for (key, sc) in &t.scenarios {
        if let Some(p) = override_of(t, key) {
            policies.push((sc.rec.clone(), p));
        }
    }
    for (rec, root) in policies {
        for p in policy_chain(root) {
            if !matches!(p.action.text.as_str(), "retry" | "restart") {
                continue;
            }
            let mut missing = Vec::new();
            if p.max.is_none() {
                missing.push("`max`");
            }
            if p.otherwise.is_none() {
                missing.push("an `else` tail");
            }
            if !missing.is_empty() {
                tracing::debug!(scope = %rec.full, action = %p.action.text, "AMB003: unbounded policy");
                out.push((
                    "AMB003",
                    rec.clone(),
                    p.action.span,
                    format!(
                        "the on_fault `{}` policy of `{}` has no {}",
                        p.action.text,
                        rec.full,
                        missing.join(" and ")
                    ),
                ));
            }
        }
    }
}

/// AMB005 and AMB007: an ambient class, root catch-all or panic conversion named as a waypoint outcome-map source.
fn amb005(t: &Tables<'_>, out: &mut Vec<AmbFinding>) {
    for (irec, imp) in &t.impls {
        for c in &imp.clauses {
            let PClauseKind::Chain(wps) = &c.kind else {
                continue;
            };
            for wp in wps {
                for m in &wp.maps {
                    for src in &m.sources {
                        if PANIC_CONVERSIONS.contains(&src.value.as_str()) {
                            tracing::debug!(source = %src.value, "AMB007: domain error panics");
                            out.push((
                                "AMB007",
                                irec.clone(),
                                src.span,
                                format!(
                                    "outcome map source `{}` converts a mapped domain error into a panic",
                                    src.value
                                ),
                            ));
                            continue;
                        }
                        let what = if AMBIENT_CLASSES.contains(&src.value.as_str()) {
                            "an ambient class"
                        } else if ROOT_CATCHERS.contains(&src.value.as_str()) {
                            "a root catch-all"
                        } else {
                            continue;
                        };
                        tracing::debug!(source = %src.value, "AMB005: over-catch");
                        out.push((
                            "AMB005",
                            irec.clone(),
                            src.span,
                            format!("outcome map source `{}` is {what}", src.value),
                        ));
                    }
                }
            }
        }
    }
}

/// PLAN041, PLAN042 and PLAN044 over the outcome maps of impl waypoints (grmb-spec 14.4); producible errors of the unit need adapter facts, so PLAN041 judges only declared failure variants no map reaches.
// frob:ticket 01M6P033S4VV7JST84C3Q0TF80
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn outcome_maps(t: &mut Tables<'_>) {
    let mut out: Vec<AmbFinding> = Vec::new();
    for (irec, imp) in &t.impls {
        let Some((key, st)) = find(&t.steps, &irec.ctx, &imp.step) else {
            continue;
        };
        impl_map_findings(irec, imp, (key, st), &mut out);
    }
    for (rule, rec, span, msg) in out {
        t.raise(rule, &rec, span, msg);
    }
}

/// PLAN041, PLAN042 and PLAN044 findings of one impl of step `key`, pushed to `out`.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn impl_map_findings(
    irec: &Rec,
    imp: &crate::plan::Impl,
    (key, st): (&String, &StepRec),
    out: &mut Vec<AmbFinding>,
) {
    let mut mapped: BTreeSet<&str> = BTreeSet::new();
    let mut any_map = false;
    for c in &imp.clauses {
        let PClauseKind::Chain(wps) = &c.kind else {
            continue;
        };
        for wp in wps {
            any_map |= !wp.maps.is_empty();
            mapped.extend(wp.maps.iter().map(|m| m.target.text.as_str()));
            waypoint_map_findings(irec, wp, (key, st), out);
        }
    }
    if any_map {
        for o in st.outcomes.iter().filter(|o| *o != "ok") {
            if !mapped.contains(o.as_str()) {
                tracing::debug!(step = %key, variant = %o, "PLAN041: failure variant with no source");
                out.push((
                    "PLAN041",
                    irec.clone(),
                    imp.step.span,
                    format!("no outcome-map source reaches the failure variant `{o}` of `{key}`"),
                ));
            }
        }
    }
}

/// PLAN042 and PLAN044 findings of one waypoint's outcome maps over step `key`, pushed to `out`.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn waypoint_map_findings(
    irec: &Rec,
    wp: &crate::plan::Waypoint,
    (key, st): (&String, &StepRec),
    out: &mut Vec<AmbFinding>,
) {
    if wp.maps.is_empty() {
        return;
    }
    let wild = wp
        .maps
        .iter()
        .any(|m| m.sources.iter().any(|s| s.value == "_"));
    if st.open && !wild {
        tracing::debug!(step = %key, "PLAN044: open map without `_`");
        out.push((
            "PLAN044",
            irec.clone(),
            wp.span,
            format!("the outcome map over the `open` set of `{key}` has no `_` source"),
        ));
    }
    for m in &wp.maps {
        if !st.outcomes.contains(&m.target.text) {
            tracing::debug!(step = %key, variant = %m.target.text, "PLAN042: unproducible variant");
            out.push((
                "PLAN042",
                irec.clone(),
                m.target.span,
                format!(
                    "outcome map targets `{}`, which is not a variant of `{key}`",
                    m.target.text
                ),
            ));
        }
    }
}

/// PLAN020: an arm of a scenario that names a sibling variant of the goal variant the scenario realizes (an input-chosen alternative modeled as an outcome arm, grmb-spec 5.2).
// frob:ticket 01M6D467K5GSWH3VRBNZM68NSY
fn plan020(t: &mut Tables<'_>) {
    let mut out: Vec<AmbFinding> = Vec::new();
    for (key, sr) in &t.scenarios {
        let mut siblings: BTreeSet<String> = BTreeSet::new();
        for r in &sr.sc.realizes {
            let Some((vk, _)) = find(&t.variants, &sr.rec.ctx, r) else {
                continue;
            };
            let Some((parent, _)) = vk.rsplit_once('.') else {
                continue;
            };
            let prefix = format!("{parent}.");
            for other in t.variants.keys() {
                if other != vk
                    && let Some(leaf) = other.strip_prefix(&prefix)
                    && !leaf.contains('.')
                {
                    siblings.insert(leaf.to_owned());
                }
            }
        }
        if siblings.is_empty() {
            continue;
        }
        visit_scenario(sr.sc, &mut |_, arm| {
            if let Some(a) = arm
                && let Pattern::Path(p) = &a.pattern
                && let Some(last) = p.segments.last()
                && siblings.contains(last)
            {
                tracing::debug!(scenario = %key, arm = %last, "PLAN020: variant as arm");
                let msg = format!(
                    "arm `{}` of scenario `{key}` repeats the sibling goal variant `{last}`; a choice made by the input is a goal variant, not an outcome arm",
                    a.pattern.written()
                );
                out.push(("PLAN020", sr.rec.clone(), a.span, msg));
            }
        });
    }
    for (rule, rec, span, msg) in out {
        t.raise(rule, &rec, span, msg);
    }
}

/// AMB008: a system policy or a scenario override with no `verified_by` body.
// frob:ticket 01MA553EZPHKJ2H0TBDWXTV59Q
fn amb008(t: &Tables<'_>, out: &mut Vec<AmbFinding>) {
    for (rec, sys) in t.system_decls.values() {
        let Some(a) = ambient_of(&sys.clauses) else {
            continue;
        };
        let proven = a
            .clauses
            .iter()
            .any(|c| matches!(c.kind, PClauseKind::Verified(_)));
        if !proven {
            out.push((
                "AMB008",
                rec.clone(),
                a.policy.action.span,
                format!(
                    "the on_fault `{}` policy of system `{}` has no `verified_by` test",
                    a.policy.action.text, rec.full
                ),
            ));
        }
    }
    for sr in t.scenarios.values() {
        let own = sr.sc.members.iter().find_map(|m| match m {
            ScMember::Clause(c) => match &c.kind {
                PClauseKind::Ambient(a) => Some(a),
                _ => None,
            },
            _ => None,
        });
        let Some(a) = own else { continue };
        if !a
            .clauses
            .iter()
            .any(|c| matches!(c.kind, PClauseKind::Verified(_)))
        {
            out.push((
                "AMB008",
                sr.rec.clone(),
                a.policy.action.span,
                format!(
                    "the on_fault `{}` override of scenario `{}` has no `verified_by` test",
                    a.policy.action.text, sr.rec.full
                ),
            ));
        }
    }
}

/// AMB004: an arm `retry` that an applying `on_fault` `retry` repeats, multiplying the attempts.
fn amb004(t: &Tables<'_>, out: &mut Vec<AmbFinding>) {
    for r in &t.arm_retries {
        if !t.steps.get(&r.target).is_some_and(|s| s.is_system) {
            continue;
        }
        let Some(arm_n) = max_count(Some(&r.max)) else {
            continue;
        };
        let mut seen: BTreeSet<Span> = BTreeSet::new();
        for p in applying_policies(t, &r.rec) {
            if p.action.text != "retry" || !seen.insert(p.action.span) {
                continue;
            }
            let Some(amb_n) = max_count(p.max.as_ref()) else {
                continue;
            };
            out.push((
                "AMB004",
                r.rec.clone(),
                r.span,
                format!(
                    "`retry {}` (max {arm_n}) is also repeated by the on_fault `retry max {amb_n}`: up to {} attempts",
                    r.step,
                    arm_n * amb_n
                ),
            ));
        }
    }
}

/// The scenario's own ambient override, when it has one.
fn override_of<'a>(t: &Tables<'a>, key: &str) -> Option<&'a crate::plan::Policy> {
    t.scenarios
        .get(key)?
        .sc
        .members
        .iter()
        .find_map(|m| match m {
            ScMember::Clause(c) => match &c.kind {
                PClauseKind::Ambient(a) => Some(&a.policy),
                _ => None,
            },
            _ => None,
        })
}

/// The policies that apply to scenario `rec`: its override else its system policy, plus every includer's override.
fn applying_policies<'a>(t: &Tables<'a>, rec: &Rec) -> Vec<&'a crate::plan::Policy> {
    let mut out = Vec::new();
    match override_of(t, &rec.full) {
        Some(p) => out.push(p),
        None => {
            if let Some((_, sys)) = system_of(t, rec).and_then(|k| t.system_decls.get(&k)) {
                out.extend(ambient_of(&sys.clauses).map(|a| &a.policy));
            }
        }
    }
    let mut seen: BTreeSet<String> = BTreeSet::from([rec.full.clone()]);
    let mut todo = vec![rec.full.clone()];
    while let Some(cur) = todo.pop() {
        for from in t.includers(&cur) {
            if seen.insert(from.clone()) {
                out.extend(override_of(t, from));
                todo.push(from.clone());
            }
        }
    }
    out
}

/// AMB009: a `restart` policy that covers an impl in a stateful node with no flow to a store.
fn amb009(t: &Tables<'_>, idx: &Index<'_>, out: &mut Vec<AmbFinding>) {
    use crate::ast::{ClauseKind, EntityKind, Header, Value};
    let nodes: BTreeMap<String, &crate::model::EntityRec<'_>> = idx
        .entities
        .iter()
        .filter(|e| e.entity.kind == EntityKind::Node && !e.entity.extension)
        .map(|e| (e.full.clone(), e))
        .collect();
    let is_store = |e: &crate::model::EntityRec<'_>| {
        e.entity
            .clauses
            .iter()
            .any(|c| matches!(&c.kind, ClauseKind::Kind(k) if k.text == "store"))
    };
    let stateful = |e: &crate::model::EntityRec<'_>| {
        e.entity.clauses.iter().any(|c| match &c.kind {
            ClauseKind::Attr { key, value } if key.text == "stateful" => !matches!(
                value.as_ref().map(|v| &v.value),
                Some(Value::Ident(i)) if i == "false"
            ),
            _ => false,
        })
    };
    let mut stored: BTreeSet<String> = BTreeSet::new();
    for e in &idx.entities {
        if let Header::Flow { from, to, .. } = &e.entity.header
            && let Some((fk, _)) = find(&nodes, &e.ctx, from)
            && let Some((_, tn)) = find(&nodes, &e.ctx, to)
            && is_store(tn)
        {
            stored.insert(fk.clone());
        }
    }
    let mut done: BTreeSet<(Span, String)> = BTreeSet::new();
    for (irec, imp) in &t.impls {
        let node = imp.clauses.iter().find_map(|c| match &c.kind {
            PClauseKind::InNode(p) => find(&nodes, &irec.ctx, p),
            _ => None,
        });
        let Some((nkey, nrec)) = node else {
            continue;
        };
        if !stateful(nrec) || stored.contains(nkey) {
            continue;
        }
        let scenario = match &imp.target {
            ImplTarget::Scenario(p) => find(&t.scenarios, &irec.ctx, p).map(|(k, _)| k.clone()),
            ImplTarget::Any(_) => None,
        };
        let source: Option<(Rec, &crate::plan::Policy)> = match scenario
            .as_ref()
            .and_then(|k| Some((t.scenarios.get(k)?, override_of(t, k)?)))
        {
            Some((sc, p)) => Some((sc.rec.clone(), p)),
            None => system_of(t, irec)
                .and_then(|k| t.system_decls.get(&k))
                .and_then(|(srec, sd)| Some((srec.clone(), &ambient_of(&sd.clauses)?.policy))),
        };
        let Some((srec, policy)) = source else {
            continue;
        };
        for p in policy_chain(policy) {
            if p.action.text == "restart" && done.insert((p.action.span, nkey.clone())) {
                out.push((
                    "AMB009",
                    srec.clone(),
                    p.action.span,
                    format!(
                        "`restart` loses the state of stateful node `{nkey}`, which has no flow to a store"
                    ),
                ));
            }
        }
    }
}

/// Goal `requires` cycles and cross-system edges, then impl-versus-scenario consistency.
fn impl_checks(t: &mut Tables<'_>, uses: &HashMap<String, BTreeSet<String>>, degraded: bool) {
    let mut edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (from, _, path) in std::mem::take(&mut t.reqs) {
        let hit = find(&t.variants, &from.ctx, &path).map(|(k, v)| (k.clone(), v.0.clone()));
        let Some((key, target)) = hit else {
            if !degraded {
                let msg = format!(
                    "`requires {}` does not resolve to a goal variant",
                    path.written()
                );
                t.raise("MDL006", &from, path.span, msg);
            }
            continue;
        };
        if system_of(t, &from) != system_of(t, &target) {
            let msg = format!("`requires {}` crosses a system boundary", path.written());
            t.raise("MDL031", &from, path.span, msg);
        }
        edges.entry(from.full.clone()).or_default().push(key);
    }
    let mut state: HashMap<String, u8> = HashMap::new();
    let names: Vec<String> = edges.keys().cloned().collect();
    let mut reported = BTreeSet::new();
    for n in names {
        cycle(t, &edges, &n, &mut state, &mut reported);
    }
    for (rec, imp) in std::mem::take(&mut t.impls) {
        let step = find(&t.steps, &rec.ctx, &imp.step).map(|(k, _)| k.clone());
        let Some(step) = step else {
            if !degraded {
                let msg = format!("`impl {}` does not resolve to a step", imp.step.written());
                t.raise("MDL006", &rec, imp.step.span, msg);
            }
            continue;
        };
        let ImplTarget::Scenario(sp) = &imp.target else {
            continue;
        };
        let sc = find(&t.scenarios, &rec.ctx, sp).map(|(k, _)| k.clone());
        let Some(sc) = sc else {
            if !degraded {
                let msg = format!(
                    "`impl .. for {}` does not resolve to a scenario",
                    sp.written()
                );
                t.raise("MDL006", &rec, sp.span, msg);
            }
            continue;
        };
        if uses.get(&sc).is_some_and(|u| !u.contains(&step)) {
            let msg = format!(
                "scenario `{}` never uses step `{}` directly",
                sp.written(),
                imp.step.written()
            );
            t.raise("MDL031", &rec, imp.step.span, msg);
        }
    }
}

fn cycle(
    t: &mut Tables<'_>,
    edges: &BTreeMap<String, Vec<String>>,
    n: &str,
    state: &mut HashMap<String, u8>,
    reported: &mut BTreeSet<String>,
) {
    match state.get(n) {
        Some(2) => return,
        Some(1) => {
            if reported.insert(n.to_owned())
                && let Some((rec, span)) = t.variants.get(n).cloned()
            {
                t.raise(
                    "MDL030",
                    &rec,
                    span,
                    format!("`{n}` is part of a `requires` cycle"),
                );
            }
            return;
        }
        _ => {}
    }
    state.insert(n.to_owned(), 1);
    for m in edges.get(n).cloned().unwrap_or_default() {
        cycle(t, edges, &m, state, reported);
    }
    state.insert(n.to_owned(), 2);
}

/// One step use in a scenario chain, resolved: the step key and where it was written.
#[derive(Clone)]
struct StepUse {
    step: String,
    span: Span,
    /// The `via FLOW` written after this use, naming the flow of the hop into it.
    via: Option<RefPath>,
}

/// A flow declared in the model, with its resolved endpoint nodes.
struct DeclaredFlow {
    name: String,
    /// The `(from, to)` node pairs the verb moves data along; the first is the subject's side.
    data: Vec<(String, String)>,
    /// The subject and object nodes: the dependency the flow declares.
    ends: (String, String),
    rec: Rec,
    span: Span,
}

/// A consecutive step-use pair in one scenario, with the node of each side when known.
struct UsePair {
    rec: Rec,
    a: StepUse,
    b: StepUse,
    na: Option<String>,
    nb: Option<String>,
    /// The flow the hop names with `via`, resolved to its full name.
    via: Option<String>,
}

// frob:ticket 01MA3TE8T1PCAMVGPZVPWXZSJC
/// Collects the `(predecessor, successor)` step-use pairs of `chain` and its arms (`Succ`, 13.5).
///
/// An `include` breaks the sequence: the included scenario's entry and exit are not tracked.
fn succ_pairs(
    t: &Tables<'_>,
    ctx: &[String],
    chain: &Chain,
    mut prev: Option<StepUse>,
    out: &mut Vec<(StepUse, StepUse)>,
) {
    let mut visit = |e: &Elem, at: usize, prev: &mut Option<StepUse>| {
        let cur = match e {
            Elem::Step(p) => find(&t.steps, ctx, p).map(|(k, _)| StepUse {
                step: k.clone(),
                span: p.span,
                via: chain
                    .vias
                    .iter()
                    .find(|(i, _)| *i == at)
                    .map(|(_, v)| v.clone()),
            }),
            Elem::Include(_) => None,
        };
        if let (Some(a), Some(b)) = (prev.as_ref(), cur.as_ref()) {
            out.push((a.clone(), b.clone()));
        }
        *prev = cur;
    };
    for (i, (e, _)) in chain.links.iter().enumerate() {
        visit(e, i, &mut prev);
    }
    let tail_at = chain.links.len();
    match &chain.tail {
        Tail::Open(e) => visit(e, tail_at, &mut prev),
        Tail::Match { elem, arms } => {
            visit(elem, tail_at, &mut prev);
            for a in arms {
                succ_pairs(t, ctx, &a.chain, prev.clone(), out);
            }
        }
        Tail::Retry {
            otherwise: Some(o), ..
        } => succ_pairs(t, ctx, o, None, out),
        _ => {}
    }
}

/// What one scenario could not check: where its first unchecked pair was found, the steps with no
/// known node, and the number of pairs, keyed by scenario so one scenario is one finding.
type Unchecked = BTreeMap<String, (Rec, Span, BTreeSet<String>, usize)>;

// frob:ticket 01M97F8ZDF279VJSFKR0WSRG42
/// One Unresolved SYS015 per scenario, naming the steps with no known node and how many pairs it blocks.
fn emit_unchecked_pairs(t: &mut Tables<'_>, unchecked: Unchecked) {
    for (rec, span, steps, pairs) in unchecked.into_values() {
        let names = steps
            .iter()
            .map(|s| format!("`{s}`"))
            .collect::<Vec<_>>()
            .join(", ");
        let msg = format!(
            "{pairs} step pair(s) of this scenario cannot be checked against the flows: no known node for {names} (declare `in node` on its impl or the actor)"
        );
        t.emit_as("SYS015", &rec, span, msg, true);
    }
}

// frob:ticket 01M6CKH5T88K0H44GH91F0PXRG
// frob:ticket 01MA3TE8T1PCAMVGPZVPWXZSJC
// frob:ticket 01MA458Y3NKYYB507G27RXRCPS
/// SYS015 and SYS016 (grmb-spec 13.5): behaviour implies a declared data flow.
///
/// A hop's `via FLOW` exercises that flow (SYS016) when it carries the hop's data; a `via` naming
/// a flow that does not is ignored, so SYS015 applies as without it.
///
/// A node is known only from an impl `in node` or an actor `in node`; an owner derived from
/// bound code is not visible here, so such a step use is Unknown and its findings Unresolved.
fn sys_flow(t: &mut Tables<'_>, idx: &Index<'_>, degraded: bool) {
    use crate::ast::{EntityKind, Header};
    if t.scenarios.is_empty() {
        return;
    }
    let nodes: BTreeMap<String, String> = idx
        .entities
        .iter()
        .filter(|e| e.entity.kind == EntityKind::Node && !e.entity.extension)
        .map(|e| (e.full.clone(), e.full.clone()))
        .collect();
    let mut flows: Vec<DeclaredFlow> = Vec::new();
    for e in &idx.entities {
        if let Header::Flow { verb, from, to } = &e.entity.header
            && let Some((fk, _)) = find(&nodes, &e.ctx, from)
            && let Some((tk, _)) = find(&nodes, &e.ctx, to)
        {
            let mut data = Vec::new();
            if verb.sends() {
                data.push((fk.clone(), tk.clone()));
            }
            if verb.returns() {
                data.push((tk.clone(), fk.clone()));
            }
            let rec = Rec {
                file: e.file,
                ctx: e.ctx.clone(),
                full: e.full.clone(),
            };
            flows.push(DeclaredFlow {
                name: e.full.clone(),
                data,
                ends: (fk.clone(), tk.clone()),
                rec,
                span: e.entity.name.span,
            });
        }
    }
    let mut pairs: Vec<UsePair> = Vec::new();
    let keys: Vec<String> = t.scenarios.keys().cloned().collect();
    for key in &keys {
        let sr = &t.scenarios[key];
        let mut found = Vec::new();
        for m in &sr.sc.members {
            match m {
                ScMember::Chain(_, c) => succ_pairs(t, &sr.rec.ctx, c, None, &mut found),
                ScMember::Handle(h) => {
                    for a in &h.arms {
                        succ_pairs(t, &sr.rec.ctx, &a.chain, None, &mut found);
                    }
                }
                ScMember::Clause(_) => {}
            }
        }
        for (a, b) in found {
            let na = use_node(t, &nodes, key, &a.step);
            let nb = use_node(t, &nodes, key, &b.step);
            let via = b
                .via
                .as_ref()
                .and_then(|v| find(&t.flows, &sr.rec.ctx, v).map(|(k, _)| k.clone()));
            pairs.push(UsePair {
                rec: sr.rec.clone(),
                a,
                b,
                na,
                nb,
                via,
            });
        }
    }
    let mut exercised: BTreeSet<String> = BTreeSet::new();
    let mut seen: BTreeSet<(String, Span)> = BTreeSet::new();
    let mut unchecked: Unchecked = BTreeMap::new();
    for UsePair {
        rec,
        a,
        b,
        na,
        nb,
        via,
    } in &pairs
    {
        match (na, nb) {
            (Some(x), Some(y)) if x != y => {
                // The flows that carry data from `x` to `y`: a hop exercises the one it names with
                // `via`, else the only one; several and none named is SYS017 (language-v2 L7).
                let fits: Vec<&DeclaredFlow> = flows
                    .iter()
                    .filter(|f| f.data.iter().any(|(a, b)| a == x && b == y))
                    .collect();
                if let Some(v) = via.as_ref().filter(|v| fits.iter().any(|f| &f.name == *v)) {
                    exercised.insert(v.clone());
                } else if fits.len() > 1 {
                    exercised.extend(fits.iter().map(|f| f.name.clone()));
                    if seen.insert((rec.full.clone(), b.span)) {
                        let names = fits
                            .iter()
                            .map(|f| format!("`{}`", f.name))
                            .collect::<Vec<_>>()
                            .join(", ");
                        let msg = format!(
                            "`{}` (in `{x}`) is followed by `{}` (in `{y}`) and {} flows carry data that way ({names}): write `via FLOW` after `{}`",
                            a.step,
                            b.step,
                            fits.len(),
                            b.step
                        );
                        t.emit_as("SYS017", rec, b.span, msg, false);
                    }
                } else {
                    exercised.extend(fits.iter().map(|f| f.name.clone()));
                }
                if fits.is_empty() {
                    // A flow between the two nodes whose verb moves the data the other way is
                    // `data-against-verb` (language-v2.md 3.4).
                    let against = flows.iter().find(|f| {
                        f.ends == (x.clone(), y.clone()) || f.ends == (y.clone(), x.clone())
                    });
                    if let Some(f) = against.filter(|_| !degraded) {
                        if seen.insert((rec.full.clone(), b.span)) {
                            let msg = format!(
                                "`{}` (in `{x}`) is followed by `{}` (in `{y}`), but flow `{}` moves no data from `{x}` to `{y}` (data-against-verb): change its verb so data moves that way",
                                a.step, b.step, f.name
                            );
                            t.emit_as("SYS015", rec, b.span, msg, false);
                        }
                    } else if degraded {
                        let msg = format!(
                            "no flow `{x} -> {y}` for `{} -> {}`, but the model has holes that may declare one",
                            a.step, b.step
                        );
                        t.emit_as("SYS015", rec, b.span, msg, true);
                    } else if seen.insert((rec.full.clone(), b.span)) {
                        let msg = format!(
                            "`{}` (in `{x}`) is followed by `{}` (in `{y}`) but no flow `{x} -> {y}` is declared",
                            a.step, b.step
                        );
                        t.emit_as("SYS015", rec, b.span, msg, false);
                    }
                }
            }
            (Some(_), Some(_)) => {}
            _ => {
                let unknown = if na.is_none() { &a.step } else { &b.step };
                let entry = unchecked
                    .entry(rec.full.clone())
                    .or_insert_with(|| (rec.clone(), b.span, BTreeSet::new(), 0));
                entry.2.insert(unknown.clone());
                entry.3 += 1;
            }
        }
    }
    emit_unchecked_pairs(t, unchecked);
    let hops_unknown = t.impls.iter().any(|(_, i)| {
        i.clauses
            .iter()
            .any(|c| matches!(&c.kind, PClauseKind::Chain(w) if w.len() > 1))
    });
    for DeclaredFlow {
        name,
        data,
        rec,
        span,
        ..
    } in flows
    {
        if exercised.contains(&name) {
            continue;
        }
        let could = hops_unknown
            || data.iter().any(|(x, y)| {
                pairs.iter().any(|UsePair { na, nb, .. }| {
                    (na.is_none() || nb.is_none())
                        && na.as_ref().is_none_or(|n| n == x)
                        && nb.as_ref().is_none_or(|n| n == y)
                })
            });
        if could || degraded {
            let msg = format!(
                "flow `{name}` is exercised by no known step use or hop; a step with no known node could"
            );
            t.emit_as("SYS016", &rec, span, msg, true);
        } else {
            let msg = format!("flow `{name}` is exercised by no step use or waypoint hop");
            t.emit_as("SYS016", &rec, span, msg, false);
        }
    }
}

/// The node a step use sits in: the scenario's (else the wildcard) impl `in node`, else the actor's.
fn use_node(
    t: &Tables<'_>,
    nodes: &BTreeMap<String, String>,
    scenario: &str,
    step: &str,
) -> Option<String> {
    match impl_node(t, nodes, scenario, step) {
        ImplNode::Matched(found) => found,
        ImplNode::NoImpl => actor_node(t, nodes, step),
    }
}

/// Outcome of looking up the impl that places a step.
enum ImplNode {
    /// An impl matched; its `in node` resolved to this node, if it resolved.
    Matched(Option<String>),
    /// No impl matches the step.
    NoImpl,
}

/// The node a matching impl names with `in node`; `NoImpl` when no impl matches the step.
fn impl_node(
    t: &Tables<'_>,
    nodes: &BTreeMap<String, String>,
    scenario: &str,
    step: &str,
) -> ImplNode {
    let in_node = |imp: &crate::plan::Impl| {
        imp.clauses.iter().find_map(|c| match &c.kind {
            PClauseKind::InNode(p) => Some(p.clone()),
            _ => None,
        })
    };
    let mut specific = None;
    let mut wildcard = None;
    for (rec, imp) in &t.impls {
        if find(&t.steps, &rec.ctx, &imp.step).is_none_or(|(k, _)| k != step) {
            continue;
        }
        let Some(p) = in_node(imp) else { continue };
        match &imp.target {
            ImplTarget::Scenario(sp)
                if find(&t.scenarios, &rec.ctx, sp).is_some_and(|(k, _)| k == scenario) =>
            {
                specific = Some((rec, p));
            }
            ImplTarget::Any(_) => wildcard = Some((rec, p)),
            ImplTarget::Scenario(_) => {}
        }
    }
    let Some((rec, p)) = specific.or(wildcard) else {
        return ImplNode::NoImpl;
    };
    ImplNode::Matched(find(nodes, &rec.ctx, &p).map(|(k, _)| k.clone()))
}

/// The node of the actor owning `step`.
fn actor_node(t: &Tables<'_>, nodes: &BTreeMap<String, String>, step: &str) -> Option<String> {
    let (actor, _) = step.rsplit_once('.')?;
    let (arec, path) = t.actors.get(actor).map(|(r, p)| (r, p.as_ref()))?;
    find(nodes, &arec.ctx, path?).map(|(k, _)| k.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|s| (*s).to_owned()).collect()
    }

    fn m(s: &str) -> Vec<String> {
        s.split('.').map(str::to_owned).collect()
    }

    // frob:tests marker_target
    #[test]
    fn marker_equal_to_mount_resolves() {
        let got = marker_target(&set(&["web_app"]), &m("web_app"), "web_app");
        assert_eq!(got.as_deref(), Some("web_app"));
    }

    // frob:tests marker_target
    #[test]
    fn marker_naming_proper_prefix_resolves() {
        let got = marker_target(&set(&["web_app"]), &m("web_app.sub"), "web_app");
        assert_eq!(got.as_deref(), Some("web_app"));
    }

    // frob:tests marker_target
    #[test]
    fn marker_naming_other_system_is_rejected() {
        assert_eq!(
            marker_target(&set(&["web_app"]), &m("api"), "web_app"),
            None
        );
        assert_eq!(marker_target(&set(&["api"]), &m("api"), "web_app"), None);
    }

    // frob:tests marker_target
    #[test]
    fn marker_not_extending_prefix_by_name_alone_is_rejected() {
        assert_eq!(marker_target(&set(&["web"]), &m("web_app"), "web"), None);
    }

    fn chain_tables(n: usize) -> Tables<'static> {
        let mut t = Tables::default();
        for i in 0..n {
            t.includes.push((format!("s{i}"), format!("s{}", i + 1)));
        }
        t.index_includes();
        t
    }

    // frob:tests include_closure
    #[test]
    fn include_closure_of_a_long_chain_reaches_every_scenario() {
        let t = chain_tables(5000);
        assert_eq!(include_closure(&t, vec!["s0".to_owned()]).len(), 5001);
    }

    // frob:tests include_closure
    #[test]
    fn include_closure_terminates_on_an_include_cycle() {
        let mut t = chain_tables(3);
        t.includes.push(("s3".to_owned(), "s0".to_owned()));
        t.index_includes();
        assert_eq!(include_closure(&t, vec!["s1".to_owned()]).len(), 4);
    }

    // frob:tests Tables.includers
    #[test]
    fn includers_lists_the_direct_includers_only() {
        let t = chain_tables(3);
        assert_eq!(t.includers("s2"), ["s1".to_owned()]);
        assert!(t.includers("s0").is_empty());
    }

    // frob:tests related_any
    #[test]
    fn a_name_relates_to_itself_its_descendants_and_its_ancestors() {
        let realized = set(&["sys.goal.v1"]);
        assert!(related_any("sys.goal.v1", &realized));
        assert!(related_any("sys.goal", &realized));
        assert!(related_any("sys.goal.v1.deep", &realized));
    }

    // frob:tests related_any
    #[test]
    fn a_name_sharing_only_a_textual_prefix_is_unrelated() {
        let realized = set(&["sys.goal.v1"]);
        assert!(!related_any("sys.goal.v", &realized));
        assert!(!related_any("sys.goa", &realized));
        assert!(!related_any("other", &realized));
    }
}
