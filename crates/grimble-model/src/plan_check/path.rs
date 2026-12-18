//! The shape of each scenario's paths for sums of declared quantities (`bound latency SCENARIO`).
//!
//! A scenario becomes a small tree: a step carries the `attr METRIC = Q;` values it declares, a
//! chain is a sequence, the arms of a match and the chains of a scenario are alternatives, and
//! anything whose cost this pass does not model (a `retry`, a `handle` block, a name that does
//! not resolve) is a gap that the verdict reports instead of guessing.

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A

use std::collections::BTreeMap;

use super::{Tables, find};
use crate::ast::{Quantity, RefPath, Value};
use crate::plan::{Chain, Elem, PClause, PClauseKind, ScMember, Scenario, Tail};

/// One node of a scenario's path tree.
#[derive(Clone, Debug)]
pub enum PathNode {
    /// A step use with the `attr KEY = Q;` clauses of the step.
    Step {
        /// The step's full name.
        name: String,
        /// Every declared `(key, quantity)`.
        declared: Vec<(String, Quantity)>,
    },
    /// `include SCENARIO`, by the full name of the included scenario.
    Include(String),
    /// Run one after the other.
    Seq(Vec<PathNode>),
    /// Exactly one of these runs; the worst case counts.
    Alt(Vec<PathNode>),
    /// Something the sum cannot model, with the reason.
    Gap(String),
}

/// The path tree of every scenario of one model root, by full name.
#[derive(Debug, Default)]
pub struct ScenarioPaths {
    nodes: BTreeMap<String, PathNode>,
}

impl ScenarioPaths {
    // frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
    /// The scenario `path` names from inside `ctx`, nearest enclosing prefix first.
    pub fn lookup(&self, ctx: &[String], path: &RefPath) -> Option<(&String, &PathNode)> {
        find(&self.nodes, ctx, path)
    }

    // frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
    /// The tree of the scenario with this full name.
    pub fn get(&self, key: &str) -> Option<&PathNode> {
        self.nodes.get(key)
    }
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// The `attr KEY = QUANTITY;` clauses among planning clauses.
fn declared_of(clauses: &[PClause]) -> Vec<(String, Quantity)> {
    clauses
        .iter()
        .filter_map(|c| match &c.kind {
            PClauseKind::Common(cl) => match &cl.kind {
                crate::ast::ClauseKind::Attr {
                    key,
                    value: Some(v),
                } => match &v.value {
                    Value::Quantity(q) => Some((key.text.clone(), q.clone())),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
        .collect()
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// The quantities declared on a step, for the step table.
pub(super) fn step_declared(clauses: &[PClause]) -> Vec<(String, Quantity)> {
    declared_of(clauses)
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
fn elem_node(t: &Tables<'_>, ctx: &[String], e: &Elem) -> PathNode {
    match e {
        Elem::Step(p) => find(&t.steps, ctx, p).map_or_else(
            || {
                PathNode::Gap(format!(
                    "step `{}` resolves to no declared step",
                    p.written()
                ))
            },
            |(k, s)| PathNode::Step {
                name: k.clone(),
                declared: s.declared.clone(),
            },
        ),
        Elem::Include(p) => find(&t.scenarios, ctx, p).map_or_else(
            || PathNode::Gap(format!("`include {}` resolves to no scenario", p.written())),
            |(k, _)| PathNode::Include(k.clone()),
        ),
    }
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
fn tail_node(t: &Tables<'_>, ctx: &[String], tail: &Tail) -> PathNode {
    match tail {
        Tail::Match { elem, arms } => PathNode::Seq(vec![
            elem_node(t, ctx, elem),
            PathNode::Alt(arms.iter().map(|a| chain_node(t, ctx, &a.chain)).collect()),
        ]),
        Tail::Open(e) => elem_node(t, ctx, e),
        Tail::EndOk(_) | Tail::EndErr(_) | Tail::Sorry(_) => PathNode::Seq(Vec::new()),
        Tail::Retry { step, .. } => PathNode::Gap(format!(
            "`retry {}` repeats a step and repeats are not summed",
            step.written()
        )),
    }
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
fn chain_node(t: &Tables<'_>, ctx: &[String], c: &Chain) -> PathNode {
    let mut seq: Vec<PathNode> = c.links.iter().map(|(e, _)| elem_node(t, ctx, e)).collect();
    seq.push(tail_node(t, ctx, &c.tail));
    PathNode::Seq(seq)
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
fn scenario_node(t: &Tables<'_>, ctx: &[String], sc: &Scenario) -> PathNode {
    let alts = sc
        .members
        .iter()
        .filter_map(|m| match m {
            ScMember::Chain(_, c) => Some(chain_node(t, ctx, c)),
            ScMember::Handle(_) => Some(PathNode::Gap(
                "a `handle` block adds paths that are not summed".to_owned(),
            )),
            ScMember::Clause(_) => None,
        })
        .collect();
    PathNode::Alt(alts)
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// The path tree of every scenario of `root`.
pub fn scenario_paths(root: &crate::model::Index<'_>) -> ScenarioPaths {
    let mut t = Tables::default();
    super::collect_root(&mut t, root.root);
    paths_of(&t)
}

// frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
/// The path tree of every scenario already collected in `t`.
pub(super) fn paths_of(t: &Tables<'_>) -> ScenarioPaths {
    let nodes = t
        .scenarios
        .iter()
        .map(|(k, s)| (k.clone(), scenario_node(t, &s.rec.ctx, s.sc)))
        .collect();
    ScenarioPaths { nodes }
}
