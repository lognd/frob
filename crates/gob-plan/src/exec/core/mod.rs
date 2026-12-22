//! The executor core: bindings, conditions and three-valued connectives over a [`Model`].
//!
//! [`run`] takes a validated [`Plan`] and the model of one artifact and returns every binding
//! of the plan's `find` clauses whose clauses do not fail, in `(path, offset)` order, each with
//! the Kleene [`Verdict`] of its conditions (grl-spec.md 7.0 and 7.1). Outcomes (fire,
//! Unresolved, clean) are the polarity layer's job, not this one's.
//!
//! Edge verbs, `reaches`, side-relation finds and `count` read their data from
//! [`Relations`](super::relations::Relations); [`run`] supplies none, [`run_with`] supplies them.
//!
//! # Semantics implemented here
//!
//! - Connectives are Kleene's, via [`gob_ir::Truth`]; a [`Verdict`] keeps the doubts that decide
//!   an Unknown.
//! - `some` and `no` range over the kind's domain, a spread attribute counting as a member at
//!   status May, and add an Unknown disjunct when the model has unread regions.
//! - `inside` is transitive and `directly inside` one level (term ancestry); `before` and `after`
//!   order whole nodes of one file; `adjoins` needs the file text.
//! - Field comparison is Kleene over [`Datum`]: unknown data never decides.

mod call;
mod eval;
mod field;
pub(super) mod fxmap;
mod kind;
mod rowkind;
mod verdict;

use self::fxmap::FastMap;
use std::collections::HashMap;

use gob_ir::{Model, NodeId, Truth};
use gob_text::SourceText;
use regex::RegexBuilder;

pub use eval::Val;
pub(crate) use eval::{Env, Eval, Wired, is_test_word};
pub(crate) use field::Reader;
pub use field::{Datum, Scalar, compare};
pub use verdict::{Doubt, Verdict};

use eval::Matcher;
pub use kind::{BUCKET_ATTR, COMPONENT_ATTR};
pub(crate) use kind::{KindTest, PATH_ATTR, WORKSPACE_ATTR, is_external_unit, may_hide_members};

use crate::exec::relations::{
    Count, MODEL_SELECTORS, OWNED_BY, PEER_OF, Relations, SideRow, row_kind_table,
};
use crate::plan::{Op, OpId, Operand, Plan, PlanParts, Polarity, StrId, VarId};

/// Compiled regexes are refused above this size, in bytes (security.md 2.5).
const REGEX_SIZE_LIMIT: usize = 1 << 20;

/// Why a plan cannot run on this executor; always the plan's or the caller's fault, never a
/// silently empty answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ExecError {
    /// A kind word has no node test in this executor.
    #[error("rule {rule}: kind `{kind}` is not supported by the executor")]
    UnsupportedKind {
        /// The rule.
        rule: String,
        /// The kind word.
        kind: String,
    },
    /// An op is not supported by this executor.
    #[error("rule {rule}: op {op} (`{what}`) is not supported by the executor")]
    UnsupportedOp {
        /// The rule.
        rule: String,
        /// The op.
        op: OpId,
        /// Its name.
        what: &'static str,
    },
    /// The plan names an edge relation or side table the caller did not supply.
    #[error("rule {rule}: no {what} `{name}` was supplied to the run")]
    MissingRelation {
        /// The rule.
        rule: String,
        /// `edge relation` or `side table`.
        what: &'static str,
        /// The relation's name as the plan writes it.
        name: String,
    },
    /// [`count`] was given an op that is not a quantifier.
    #[error("rule {rule}: op {op} is not a quantifier, so it cannot be counted")]
    NotCountable {
        /// The rule.
        rule: String,
        /// The op.
        op: OpId,
    },
    /// A regex or glob pattern does not compile (or is too large).
    #[error("rule {rule}: pattern `{pattern}` is invalid: {why}")]
    BadPattern {
        /// The rule.
        rule: String,
        /// The pattern as written.
        pattern: String,
        /// Why.
        why: String,
    },
}

/// What a run reads: one artifact's model and, optionally, its text.
#[derive(Clone, Copy)]
pub struct Input<'a> {
    /// The artifact's model.
    pub model: &'a Model,
    /// The artifact's text; without it `.line`, `.text` of non-literals and `adjoins` are Unknown.
    pub source: Option<&'a SourceText>,
}

/// One binding of the `find` variables with the Kleene value of its conditions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The variable slots; quantifier variables are unbound again after evaluation.
    pub vars: Vec<Option<Val>>,
    /// The conjunction of memberships and condition clauses; never `No`.
    pub verdict: Verdict,
    /// P-: the good-thing formula (the clauses after the subject split), kept even when `No`
    /// because absence fires; `Yes` for every other polarity.
    pub formula: Verdict,
}

impl Row {
    /// The side-relation row bound to `var`, if any.
    ///
    /// frob:ticket 01M5ETB7SWJPH7EVK97WHEVEHY
    pub fn side_row(&self, var: VarId) -> Option<SideRow> {
        match self.vars.get(usize::from(var)).copied().flatten()? {
            Val::Row(r) => Some(r),
            Val::Node(_) => None,
        }
    }

    /// The node bound to `var`, if any.
    pub fn node(&self, var: VarId) -> Option<NodeId> {
        self.vars
            .get(usize::from(var))
            .copied()
            .flatten()
            .and_then(|v| match v {
                Val::Node(n) => Some(n),
                Val::Row(_) => None,
            })
    }
}

/// The result of running a plan over one model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// Surviving bindings in enumeration order (first `find` outermost, each in location order).
    pub rows: Vec<Row>,
    /// Whether the model has unread regions that may hide members of any kind.
    pub hidden: bool,
    /// How many def views were materialised (one per def and distinct argument values).
    pub views: usize,
    /// Whether the evaluation budget ran out; the bindings not yet reached are missing and the
    /// ones reached may carry the `budget` doubt.
    pub truncated: bool,
}

/// Kind tests by kind word, compiled patterns by op and the supplied relations the plan names.
type Prepared<'r> = (FastMap<StrId, KindTest>, FastMap<OpId, Matcher>, Wired<'r>);

fn missing(p: &PlanParts, what: &'static str, name: &str) -> ExecError {
    ExecError::MissingRelation {
        rule: p.rule.clone(),
        what,
        name: name.to_owned(),
    }
}

/// Reads the known cells of one side-table column as a membership set.
fn side_members(
    p: &PlanParts,
    rels: &Relations,
    table: StrId,
    column: StrId,
) -> Result<Vec<Scalar>, ExecError> {
    let name = &p.strings[table as usize];
    let t = rels
        .side
        .get(name)
        .ok_or_else(|| missing(p, "side table", name))?;
    let col = &p.strings[column as usize];
    let members: Vec<Scalar> = (0..t.len())
        .filter_map(|row| {
            let row = u32::try_from(row).expect("side tables are far below u32::MAX rows");
            match t.cell(row, col) {
                Datum::Known(s) => Some(s),
                _ => None,
            }
        })
        .collect();
    tracing::debug!(
        table = name.as_str(),
        members = members.len(),
        "member set read"
    );
    Ok(members)
}

/// The most compiled regexes the process-wide memo keeps before it starts over.
const REGEX_MEMO_CAP: usize = 256;

/// Compiles `src` once per process and returns a cheap clone afterwards.
///
/// A rule runs once per file, so compiling its patterns inside every run repeated the same
/// automaton build per file; the plan's patterns are fixed, so the compiled form is specialised to
/// the pattern once (frob:ticket PYM5S6B). `Regex` clones share one compiled program.
fn compiled_regex(src: &str) -> Result<regex::Regex, regex::Error> {
    static MEMO: std::sync::Mutex<Option<HashMap<String, regex::Regex>>> =
        std::sync::Mutex::new(None);
    let mut guard = MEMO
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let memo = guard.get_or_insert_with(HashMap::new);
    if let Some(re) = memo.get(src) {
        return Ok(re.clone());
    }
    let re = RegexBuilder::new(src)
        .size_limit(REGEX_SIZE_LIMIT)
        .build()?;
    if memo.len() >= REGEX_MEMO_CAP {
        memo.clear();
    }
    memo.insert(src.to_owned(), re.clone());
    Ok(re)
}
// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
/// The matcher for `x in rel.col`: withheld when the table's source is unavailable.
fn side_matcher(
    p: &PlanParts,
    rels: &Relations,
    table: StrId,
    column: StrId,
) -> Result<Matcher, ExecError> {
    if rels.side.is_unavailable(&p.strings[table as usize]) {
        return Ok(Matcher::Withheld);
    }
    Ok(Matcher::Members(side_members(p, rels, table, column)?))
}

/// Resolves every kind word, compiles every pattern and finds every relation the plan names,
/// or names what cannot run.
// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
fn prepare<'r>(p: &PlanParts, rels: &'r Relations) -> Result<Prepared<'r>, ExecError> {
    let mut kinds = FastMap::default();
    let mut matchers = FastMap::default();
    let mut wired = Wired {
        knobs: rels.knobs.clone(),
        budget: rels.step_budget,
        ..Wired::default()
    };
    for (i, op) in p.ops.iter().enumerate() {
        let id = OpId::try_from(i).expect("validated plans have at most MAX_OPS ops");
        match op {
            Op::CountPair { lhs, rhs, .. } => {
                wire_kind(p, rels, &mut wired, &mut kinds, lhs.kind)?;
                wire_kind(p, rels, &mut wired, &mut kinds, rhs.kind)?;
            }
            Op::Find { kind, .. } | Op::Quant { kind, .. } | Op::CountCmp { kind, .. } => {
                wire_kind(p, rels, &mut wired, &mut kinds, *kind)?;
            }
            Op::MatchRegex { pattern, .. } => {
                let src = &p.strings[*pattern as usize];
                let re = compiled_regex(src).map_err(|e| bad_pattern(p, src, &e))?;
                matchers.insert(id, Matcher::Regex(re));
            }
            Op::MatchGlob { pattern, .. } => {
                let src = &p.strings[*pattern as usize];
                let g = gob_walk::Pattern::new(src, gob_walk::Dialect::Plain)
                    .map_err(|e| bad_pattern(p, src, &e))?;
                matchers.insert(id, Matcher::Glob(g));
            }
            Op::InSide { table, column, .. } => {
                matchers.insert(id, side_matcher(p, rels, *table, *column)?);
            }
            Op::MatchGlobSet { table, column, .. } => {
                let name = &p.strings[*table as usize];
                let t = rels
                    .side
                    .get(name)
                    .ok_or_else(|| missing(p, "side table", name))?;
                let col = &p.strings[*column as usize];
                let mut globs = Vec::new();
                for row in 0..t.len() {
                    let row = u32::try_from(row).expect("side tables are far below u32::MAX rows");
                    if let Datum::Known(Scalar::Str(src)) = t.cell(row, col) {
                        gob_walk::Pattern::new(&src, gob_walk::Dialect::Plain)
                            .map_err(|e| bad_pattern(p, &src, &e))?;
                        globs.push(src);
                    }
                }
                let set = gob_walk::PatternSet::new(&globs, gob_walk::Dialect::Plain)
                    .map_err(|e| bad_pattern(p, name, &e))?;
                tracing::debug!(table = name.as_str(), rows = t.len(), "glob set compiled");
                matchers.insert(id, Matcher::Set(set));
            }
            Op::FindSide { table, .. } => {
                let name = &p.strings[*table as usize];
                let t = rels
                    .side
                    .get(name)
                    .ok_or_else(|| missing(p, "side table", name))?;
                wired.side.insert(*table, t);
            }
            Op::Verb { verb: word, .. } if p.strings[*word as usize] == PEER_OF => {}
            Op::Verb { verb: word, .. } if p.strings[*word as usize] == OWNED_BY => {
                wire_owners(p, rels, &mut wired)?;
            }
            Op::Verb { verb: word, .. } | Op::Reaches { via: word, .. } => {
                let name = &p.strings[*word as usize];
                let r = rels
                    .edges
                    .get(name)
                    .ok_or_else(|| missing(p, "edge relation", name))?;
                wired.edges.insert(*word, r);
            }
            Op::And(_)
            | Op::Or(_)
            | Op::Not(_)
            | Op::Call { .. }
            | Op::Inside { .. }
            | Op::Order { .. }
            | Op::Cmp { .. }
            | Op::Is { .. }
            | Op::Exists { .. }
            | Op::HasAttr { .. }
            | Op::Under { .. }
            | Op::MatchGlobOperand { .. }
            | Op::InVocab { .. }
            | Op::Role { .. }
            | Op::InUnit { .. } => {}
            Op::MatchSnippet { lang, pattern, .. } => {
                let (l, src) = (&p.strings[*lang as usize], &p.strings[*pattern as usize]);
                let pat = gob_pattern::grammar::Pattern::compile(l, src)
                    .map_err(|e| bad_pattern(p, src, &e))?;
                matchers.insert(id, Matcher::Snippet(Box::new(pat)));
            }
        }
    }
    Ok((kinds, matchers, wired))
}

/// Wires the kind a binder ranges over: a side-table row kind, or a node kind test.
fn wire_kind<'r>(
    p: &PlanParts,
    rels: &'r Relations,
    wired: &mut Wired<'r>,
    kinds: &mut FastMap<StrId, KindTest>,
    kind: StrId,
) -> Result<(), ExecError> {
    let word = &p.strings[kind as usize];
    if let Some(table) = row_kind_table(word) {
        return wire_row_kind(p, rels, wired, (kind, table));
    }
    let test = KindTest::from_word(word).ok_or_else(|| ExecError::UnsupportedKind {
        rule: p.rule.clone(),
        kind: word.clone(),
    })?;
    kinds.insert(kind, test);
    Ok(())
}

/// Wires a model-backed kind word to the side table whose rows it ranges over.
///
/// frob:ticket 01M5ETB7SWJPH7EVK97WHEVEHY
fn wire_row_kind<'r>(
    p: &PlanParts,
    rels: &'r Relations,
    wired: &mut Wired<'r>,
    (kind, table): (StrId, &str),
) -> Result<(), ExecError> {
    let t = rels
        .side
        .get(table)
        .ok_or_else(|| missing(p, "side table", table))?;
    wired.side.insert(kind, t);
    wired.row_kinds.insert(kind);
    Ok(())
}

/// Wires the per-node ownership globs `owned by` reads, once per plan.
///
/// frob:ticket 01M5ETB7SWJPH7EVK97WHEVEHY
fn wire_owners(p: &PlanParts, rels: &Relations, wired: &mut Wired<'_>) -> Result<(), ExecError> {
    if !wired.owners.is_empty() {
        return Ok(());
    }
    let t = rels
        .side
        .get(MODEL_SELECTORS)
        .ok_or_else(|| missing(p, "side table", MODEL_SELECTORS))?;
    wired.owners = rowkind::owners(t).map_err(|(src, e)| bad_pattern(p, &src, &e))?;
    Ok(())
}

fn bad_pattern(p: &PlanParts, src: &str, e: &dyn std::fmt::Display) -> ExecError {
    ExecError::BadPattern {
        rule: p.rule.clone(),
        pattern: src.to_owned(),
        why: e.to_string(),
    }
}

/// The free variables of the condition `id` (variables bound inside it are not free).
pub(crate) fn free_vars(p: &PlanParts, id: OpId, out: &mut Vec<VarId>) {
    fn operand(o: &Operand, out: &mut Vec<VarId>) {
        match o {
            Operand::Var(v) | Operand::Field(v, _) => out.push(*v),
            Operand::Slug(a) => operand(&a.operand(), out),
            Operand::Resolve(a, b) => {
                operand(&a.operand(), out);
                operand(&b.operand(), out);
            }
            Operand::Int(_) | Operand::Str(_) | Operand::Bool(_) | Operand::KnobInt { .. } => {}
        }
    }
    match &p.ops[id as usize] {
        Op::And(cs) | Op::Or(cs) => cs.iter().for_each(|&c| free_vars(p, c, out)),
        Op::Not(c) => free_vars(p, *c, out),
        Op::Quant { var, cond, .. } | Op::CountCmp { var, cond, .. } => {
            let mut inner = Vec::new();
            free_vars(p, *cond, &mut inner);
            out.extend(inner.into_iter().filter(|v| v != var));
        }
        Op::CountPair { lhs, rhs, .. } => {
            for side in [lhs, rhs] {
                let mut inner = Vec::new();
                free_vars(p, side.cond, &mut inner);
                out.extend(inner.into_iter().filter(|v| *v != side.var));
            }
        }
        Op::Call { args, .. } => out.extend(args.iter().copied()),
        Op::Inside { sub: a, sup: b, .. } | Op::Order { a, b, .. } => out.extend([*a, *b]),
        Op::Verb {
            subject, object, ..
        } => out.extend([*subject, *object]),
        Op::Reaches { from, to, .. } => out.extend([*from, *to]),
        Op::Cmp { lhs, rhs, .. } => {
            operand(lhs, out);
            operand(rhs, out);
        }
        Op::MatchRegex { subject, .. }
        | Op::MatchGlob { subject, .. }
        | Op::MatchGlobSet { subject, .. }
        | Op::InSide { subject, .. }
        | Op::Is { subject, .. }
        | Op::Exists { subject } => operand(subject, out),
        Op::HasAttr { var, .. } | Op::MatchSnippet { var, .. } | Op::InVocab { var, .. } => {
            out.push(*var);
        }
        Op::Under {
            subject,
            prefix: other,
        }
        | Op::MatchGlobOperand {
            subject,
            pattern: other,
        } => {
            operand(subject, out);
            operand(other, out);
        }
        Op::InUnit { sub, unit } => out.extend([*sub, *unit]),
        Op::Role { var, base, .. } => out.extend([*var, *base]),
        Op::Find { .. } | Op::FindSide { .. } => {}
    }
}

/// A rough cost of evaluating condition `id`: leaf tests cost one, a quantifier, count, call or
/// relation walk costs a scan of the model, and connectives cost their parts.
fn cost(p: &PlanParts, id: OpId) -> u64 {
    const SCAN: u64 = 1_000;
    match &p.ops[id as usize] {
        Op::And(cs) | Op::Or(cs) => cs.iter().map(|&c| cost(p, c)).sum::<u64>().max(1),
        Op::Not(c) => cost(p, *c),
        Op::Quant { cond, .. } | Op::CountCmp { cond, .. } => SCAN + cost(p, *cond),
        Op::CountPair { lhs, rhs, .. } => SCAN * 2 + cost(p, lhs.cond) + cost(p, rhs.cond),
        Op::Call { .. }
        | Op::Reaches { .. }
        | Op::MatchSnippet { .. }
        | Op::MatchGlobSet { .. } => SCAN,
        Op::Verb { .. } => 10,
        Op::MatchRegex { .. } | Op::MatchGlob { .. } | Op::InSide { .. } => 5,
        Op::Cmp { lhs, rhs, .. } => {
            let computed = |o: &Operand| {
                u64::from(!matches!(
                    o,
                    Operand::Var(_)
                        | Operand::Int(_)
                        | Operand::Str(_)
                        | Operand::Bool(_)
                        | Operand::KnobInt { .. }
                ))
            };
            2 + computed(lhs) + computed(rhs)
        }
        _ => 1,
    }
}

/// The clause schedule: binders in order, and for each depth the conditions that become
/// evaluable once that many binders are bound.
struct Schedule {
    binders: Vec<OpId>,
    ready: Vec<Vec<OpId>>,
    /// The clauses after the subject split (P-), evaluated once every binder is bound.
    formula: Vec<OpId>,
}

fn schedule(p: &PlanParts) -> Schedule {
    let split = if p.polarity == Polarity::Pminus {
        usize::from(p.subjects).min(p.clauses.len())
    } else {
        p.clauses.len()
    };
    let (subjects, formula) = p.clauses.split_at(split);
    let binders: Vec<OpId> = subjects
        .iter()
        .copied()
        .filter(|&c| matches!(p.ops[c as usize], Op::Find { .. } | Op::FindSide { .. }))
        .collect();
    let mut depth_of: HashMap<VarId, usize> = HashMap::new();
    for (i, &b) in binders.iter().enumerate() {
        if let Op::Find { var, .. } | Op::FindSide { var, .. } = p.ops[b as usize] {
            depth_of.insert(var, i + 1);
        }
    }
    let mut ready = vec![Vec::new(); binders.len() + 1];
    for &c in subjects {
        if binders.contains(&c) {
            continue;
        }
        let mut vars = Vec::new();
        free_vars(p, c, &mut vars);
        let at = vars.iter().map(|v| depth_of[v]).max().unwrap_or(0);
        ready[at].push(c);
    }
    // Conjunction is commutative in truth and a `No` absorbs the doubts of the rest, so the cheap
    // tests run first and a binding that fails one never pays for a scan (frob:ticket 01M4PTYYJ0Z968WHGQ0PYM5S6B).
    for conds in &mut ready {
        conds.sort_by_cached_key(|&c| cost(p, c));
    }
    Schedule {
        binders,
        ready,
        formula: formula.to_vec(),
    }
}

/// Runs `plan` over `input` with no edge relations, side tables or knobs.
///
/// # Errors
/// As [`run_with`]; a plan that names a verb, `reaches` family or side table fails with
/// [`ExecError::MissingRelation`].
pub fn run(plan: &Plan, input: &Input<'_>) -> Result<Run, ExecError> {
    run_with(plan, input, &Relations::new())
}

/// Builds the evaluator for `plan`, or says why it cannot run.
pub(crate) fn evaluator<'a>(
    plan: &'a Plan,
    input: &Input<'a>,
    rels: &'a Relations,
) -> Result<Eval<'a>, ExecError> {
    let p = plan.parts();
    let (kinds, matchers, wired) = prepare(p, rels)?;
    Ok(Eval::new(
        p,
        input.model,
        input.source,
        kinds,
        matchers,
        wired,
    ))
}

/// Like [`evaluator`], with `certainly`/`possibly` read as identity: the `V0` of grl-spec.md 7.0.4.
pub(crate) fn identity_evaluator<'a>(
    plan: &'a Plan,
    input: &Input<'a>,
    rels: &'a Relations,
) -> Result<Eval<'a>, ExecError> {
    let base = evaluator(plan, input, rels)?;
    Ok(base.with_identity_collapse())
}

/// Counts the members of the quantifier `quant` (an op of `plan`) under the bindings of `row`:
/// `[l, h]` where `l` counts those whose body is certainly true and `h` those for which it is not
/// certainly false, `h` unbounded when the model has unread regions (grl-spec.md 7.0.2).
///
/// # Errors
/// [`ExecError::NotCountable`] when `quant` is not a quantifier, plus the refusals of
/// [`run_with`].
pub fn count(
    plan: &Plan,
    input: &Input<'_>,
    rels: &Relations,
    quant: OpId,
    row: &Row,
) -> Result<Count, ExecError> {
    let p = plan.parts();
    let Some(&Op::Quant {
        var, kind, cond, ..
    }) = p.ops.get(quant as usize)
    else {
        return Err(ExecError::NotCountable {
            rule: p.rule.clone(),
            op: quant,
        });
    };
    let ev = evaluator(plan, input, rels)?;
    let mut env = row.vars.clone();
    Ok(ev.count(var, kind, cond, &mut env))
}

/// Runs `plan` over `input`, reading edges, side tables and knobs from `rels`.
///
/// # Errors
/// [`ExecError`] when the plan names a kind or op this executor cannot run, a pattern that
/// does not compile, or an edge relation or side table `rels` lacks; nothing is evaluated in
/// that case.
pub fn run_with(plan: &Plan, input: &Input<'_>, rels: &Relations) -> Result<Run, ExecError> {
    let ev = evaluator(plan, input, rels)?;
    Ok(rows_of(&ev))
}

/// Enumerates the bindings of the plan behind `ev` (the body of [`run_with`]).
pub(crate) fn rows_of(ev: &Eval<'_>) -> Run {
    let p = ev.plan;
    let sched = schedule(p);
    let mut rows = Vec::new();
    let mut env: Env = vec![None; usize::from(p.vars)];
    let start = ready_verdict(ev, &sched, 0, &mut env, Verdict::yes());
    if start.truth != Truth::No {
        enumerate(ev, &sched, 0, &mut env, start, &mut rows);
    }
    tracing::debug!(rule = %p.rule, rows = rows.len(), hidden = ev.hidden, views = ev.view_count(), "plan run");
    Run {
        rows,
        hidden: ev.hidden,
        views: ev.view_count(),
        truncated: ev.exhausted(),
    }
}

/// Conjoins `acc` with the conditions that become evaluable at `depth`.
fn ready_verdict(
    ev: &Eval<'_>,
    s: &Schedule,
    depth: usize,
    env: &mut Env,
    mut acc: Verdict,
) -> Verdict {
    for &c in &s.ready[depth] {
        acc = acc.and(ev.eval(c, env));
        if acc.truth == Truth::No {
            break;
        }
    }
    acc
}

fn enumerate(
    ev: &Eval<'_>,
    s: &Schedule,
    depth: usize,
    env: &mut Env,
    acc: Verdict,
    rows: &mut Vec<Row>,
) {
    let Some(&binder) = s.binders.get(depth) else {
        let mut formula = Verdict::yes();
        for &c in &s.formula {
            formula = formula.and(ev.eval(c, env));
        }
        rows.push(Row {
            vars: env.clone(),
            verdict: acc,
            formula,
        });
        return;
    };
    let (var, kind) = match ev.plan.ops[binder as usize] {
        Op::Find { var, kind } if ev.is_row_kind(kind) => {
            return enumerate_rows(ev, s, depth, (var, kind), env, &acc, rows);
        }
        Op::Find { var, kind } => (var, kind),
        Op::FindSide { var, table, .. } => {
            return enumerate_rows(ev, s, depth, (var, table), env, &acc, rows);
        }
        _ => unreachable!("binders are finds"),
    };
    for &(n, member) in ev.domain(kind).iter() {
        if ev.exhausted() {
            break;
        }
        env[usize::from(var)] = Some(Val::Node(n));
        let mut v = acc.clone();
        if member == Truth::Unknown {
            v = v.and(Verdict::unknown(Doubt::Member { node: n }));
        }
        let v = ready_verdict(ev, s, depth + 1, env, v);
        if v.truth != Truth::No {
            enumerate(ev, s, depth + 1, env, v, rows);
        }
    }
    env[usize::from(var)] = None;
}

/// Binds `var` to each row of the side table `table` in turn and enumerates the deeper binders.
fn enumerate_rows(
    ev: &Eval<'_>,
    s: &Schedule,
    depth: usize,
    (var, table): (VarId, StrId),
    env: &mut Env,
    acc: &Verdict,
    rows: &mut Vec<Row>,
) {
    for index in 0..ev.side_rows(table) {
        if ev.exhausted() {
            break;
        }
        env[usize::from(var)] = Some(Val::Row(SideRow { table, index }));
        let v = ready_verdict(ev, s, depth + 1, env, acc.clone());
        if v.truth != Truth::No {
            enumerate(ev, s, depth + 1, env, v, rows);
        }
    }
    env[usize::from(var)] = None;
}
