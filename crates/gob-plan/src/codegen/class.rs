//! Cost classes C0-C4 of a plan (docs/design/shared/grl-v2/03-core.md section 4.2).
//!
//! The class comes from the rule's primal graph: the variables are vertices and two variables
//! share an edge when one atom mentions both. A quantifier body counts as part of its atom, so
//! `no d: directive where d adjoins c` ties `d` to `c`. Only the shape is read: the bound is cheap
//! (alpha-acyclicity by GYO reduction, width by greedy min-degree elimination), never optimal.

// frob:ticket 01MADZH6318A3GJQQ393GVDBC9

use std::collections::BTreeSet;

use crate::exec::free_vars;
use crate::exec::relations::row_kind_table;
use crate::plan::{Op, OpId, Plan, PlanParts, VarId};

/// The widest join a pack may declare (03-core.md 4.2); wider joins are C4.
pub const MAX_WIDTH: usize = 4;

/// How a rule's cost grows with the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RuleClass {
    /// One subject variable, no joins and no scans: linear in subjects.
    C0,
    /// Node subjects, joins confined to one file: linear per file, parallel over files.
    C1,
    /// Acyclic joins that reach a side relation: linear in input plus output.
    C2,
    /// Cyclic joins of bounded width: polynomial of the width.
    C3,
    /// Closures or joins wider than [`MAX_WIDTH`]: budgeted.
    C4,
}

impl RuleClass {
    /// Every class, in order.
    pub const ALL: [RuleClass; 5] = [Self::C0, Self::C1, Self::C2, Self::C3, Self::C4];

    /// The class as the registry and `rule check` print it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::C0 => "C0",
            Self::C1 => "C1",
            Self::C2 => "C2",
            Self::C3 => "C3",
            Self::C4 => "C4",
        }
    }
}

type Edge = BTreeSet<VarId>;

/// The class of `plan`.
#[must_use]
pub fn classify(plan: &Plan) -> RuleClass {
    classify_parts(plan.parts())
}

/// The class of the plan with these parts.
#[must_use]
pub fn classify_parts(p: &PlanParts) -> RuleClass {
    if p.ops.iter().any(|op| matches!(op, Op::Reaches { .. })) {
        return RuleClass::C4;
    }
    let edges = hyperedges(p);
    if binders(p).count() == 1 && is_flat(p, &edges) {
        return RuleClass::C0;
    }
    if !gyo_reduces(edges.clone()) {
        return if width(&edges) <= MAX_WIDTH {
            RuleClass::C3
        } else {
            RuleClass::C4
        };
    }
    if reaches_side_relation(p) {
        RuleClass::C2
    } else {
        RuleClass::C1
    }
}

/// The `find` clauses of the plan.
fn binders(p: &PlanParts) -> impl Iterator<Item = &Op> {
    p.clauses
        .iter()
        .map(|&c| &p.ops[c as usize])
        .filter(|op| matches!(op, Op::Find { .. } | Op::FindSide { .. }))
}

/// Whether a `find` ranges over rows of a side relation, not over the nodes of one file.
fn is_side_binder(p: &PlanParts, op: &Op) -> bool {
    match op {
        Op::FindSide { .. } => true,
        Op::Find { kind, .. } => row_kind_table(&p.strings[*kind as usize]).is_some(),
        _ => false,
    }
}

/// Whether the plan joins over a side relation, which is global to the run, not to one file.
fn reaches_side_relation(p: &PlanParts) -> bool {
    binders(p).any(|op| is_side_binder(p, op))
}

/// No atom ties two variables and no op scans a domain: one subject, tested by its own fields.
fn is_flat(p: &PlanParts, edges: &[Edge]) -> bool {
    let scans = p.ops.iter().any(|op| {
        matches!(
            op,
            Op::Quant { .. }
                | Op::CountCmp { .. }
                | Op::CountPair { .. }
                | Op::Call { .. }
                | Op::Verb { .. }
        )
    });
    !scans && edges.iter().all(|e| e.len() <= 1)
}

/// The variable sets of the plan's atoms, one per conjunct and per quantifier body.
fn hyperedges(p: &PlanParts) -> Vec<Edge> {
    let mut out = Vec::new();
    for &c in &p.clauses {
        atoms(p, c, &mut out);
    }
    out
}

/// Adds the atoms of the condition `id`: a conjunction splits, a quantifier or count adds its
/// body with the bound variable in it.
fn atoms(p: &PlanParts, id: OpId, out: &mut Vec<Edge>) {
    match &p.ops[id as usize] {
        Op::And(cs) => cs.iter().for_each(|&c| atoms(p, c, out)),
        Op::Quant { cond, .. } | Op::CountCmp { cond, .. } => {
            push_atom(p, *cond, out);
            atoms(p, *cond, out);
        }
        Op::CountPair { lhs, rhs, .. } => {
            for side in [lhs, rhs] {
                push_atom(p, side.cond, out);
                atoms(p, side.cond, out);
            }
        }
        Op::Find { .. } | Op::FindSide { .. } => {}
        _ => push_atom(p, id, out),
    }
}

/// Pushes the free variables of `id` as one edge.
fn push_atom(p: &PlanParts, id: OpId, out: &mut Vec<Edge>) {
    let mut vars = Vec::new();
    free_vars(p, id, &mut vars);
    let edge: Edge = vars.into_iter().collect();
    if !edge.is_empty() {
        out.push(edge);
    }
}

/// GYO reduction: the hypergraph is alpha-acyclic exactly when removing variables that sit in one
/// edge and edges contained in another leaves nothing.
fn gyo_reduces(mut edges: Vec<Edge>) -> bool {
    loop {
        let before: usize = edges.iter().map(BTreeSet::len).sum::<usize>() + edges.len();
        drop_ears(&mut edges);
        drop_contained(&mut edges);
        let after: usize = edges.iter().map(BTreeSet::len).sum::<usize>() + edges.len();
        if after == before {
            return edges.is_empty();
        }
    }
}

/// Removes every variable that occurs in exactly one edge.
fn drop_ears(edges: &mut [Edge]) {
    let lonely: Vec<VarId> = edges
        .iter()
        .flatten()
        .copied()
        .filter(|v| edges.iter().filter(|e| e.contains(v)).count() == 1)
        .collect();
    for e in edges.iter_mut() {
        e.retain(|v| !lonely.contains(v));
    }
}

/// Removes empty edges and edges contained in another edge (the later of two equal ones).
fn drop_contained(edges: &mut Vec<Edge>) {
    let snapshot = edges.clone();
    let mut i = 0;
    edges.retain(|e| {
        let at = i;
        i += 1;
        !e.is_empty()
            && !snapshot
                .iter()
                .enumerate()
                .any(|(j, o)| j != at && e.is_subset(o) && (e.len() < o.len() || j < at))
    });
}

/// The width bound: the most variables live at once under greedy min-degree elimination.
fn width(edges: &[Edge]) -> usize {
    let mut graph = adjacency(edges);
    let mut widest = 0;
    while let Some(v) = graph.iter().min_by_key(|(_, n)| n.len()).map(|(&v, _)| v) {
        let nbrs: Vec<VarId> = graph.remove(&v).unwrap_or_default().into_iter().collect();
        widest = widest.max(nbrs.len() + 1);
        for a in &nbrs {
            if let Some(set) = graph.get_mut(a) {
                set.remove(&v);
                set.extend(nbrs.iter().copied().filter(|b| b != a));
            }
        }
    }
    widest
}

/// The primal graph: each edge becomes a clique.
fn adjacency(edges: &[Edge]) -> std::collections::BTreeMap<VarId, BTreeSet<VarId>> {
    let mut graph: std::collections::BTreeMap<VarId, BTreeSet<VarId>> =
        std::collections::BTreeMap::default();
    for e in edges {
        for &a in e {
            let set = graph.entry(a).or_default();
            set.extend(e.iter().copied().filter(|&b| b != a));
        }
    }
    graph
}
