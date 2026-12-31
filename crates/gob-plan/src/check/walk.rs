//! Evaluating a regular path expression over an edge list (docs/design/shared/grl-v2/03-core.md
//! section 3.6).
//!
//! The graph is multiplied with the expression's automaton and searched breadth first, so the
//! cost is polynomial in `|edges| * |automaton|` and nodes may repeat (walk semantics). It is the
//! reference the plan executor's path closure must agree with; the executor does not call it yet
//! (roadmap S5, deferred part).
//!
//! The answer is three-valued the way every other relation is: `Yes` when a walk uses certain
//! edges only, `Maybe` when one needs a possible edge, and `No` when none exists. A walk cut off
//! by `within` is `Budget`, never `No`.

use std::collections::{BTreeMap, BTreeSet};

use crate::grl::ast::{PathKind, PathRe};

/// One directed edge with the verb it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathEdge {
    /// Source node.
    pub from: u32,
    /// The verb word.
    pub verb: String,
    /// Target node.
    pub to: u32,
    /// True for a certain edge, false for a possible one.
    pub certain: bool,
}

impl PathEdge {
    /// A certain edge.
    pub fn must(from: u32, verb: &str, to: u32) -> Self {
        Self {
            from,
            verb: verb.to_owned(),
            to,
            certain: true,
        }
    }

    /// A possible edge.
    pub fn may(from: u32, verb: &str, to: u32) -> Self {
        Self {
            certain: false,
            ..Self::must(from, verb, to)
        }
    }
}

/// The three-valued answer of a path query, plus the budget cut-off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// A walk of certain edges matches.
    Yes,
    /// A walk matches only through a possible edge.
    Maybe,
    /// No walk matches within the bound, and the bound did not cut the search short.
    No,
    /// No walk matched, but the bound stopped the search with steps left to try.
    Budget,
}

/// A Thompson automaton: states with verb and empty transitions.
struct Nfa {
    verbs: Vec<Vec<(String, usize)>>,
    empty: Vec<Vec<usize>>,
}

impl Nfa {
    fn state(&mut self) -> usize {
        self.verbs.push(Vec::new());
        self.empty.push(Vec::new());
        self.verbs.len() - 1
    }

    /// Adds `p` and returns its `(start, end)` states.
    fn add(&mut self, p: &PathRe) -> (usize, usize) {
        let (s, e) = (self.state(), self.state());
        match &p.node {
            PathKind::Verb(w) => self.verbs[s].push((w.text.clone(), e)),
            PathKind::Seq(parts) => {
                let mut at = s;
                for q in parts {
                    let (qs, qe) = self.add(q);
                    self.empty[at].push(qs);
                    at = qe;
                }
                self.empty[at].push(e);
            }
            PathKind::Alt(parts) => {
                for q in parts {
                    let (qs, qe) = self.add(q);
                    self.empty[s].push(qs);
                    self.empty[qe].push(e);
                }
            }
            PathKind::Star(q) | PathKind::Plus(q) | PathKind::Opt(q) => {
                let (qs, qe) = self.add(q);
                self.empty[s].push(qs);
                self.empty[qe].push(e);
                if !matches!(p.node, PathKind::Plus(_)) {
                    self.empty[s].push(e);
                }
                if !matches!(p.node, PathKind::Opt(_)) {
                    self.empty[qe].push(qs);
                }
            }
        }
        (s, e)
    }

    fn closure(&self, q: usize, out: &mut BTreeSet<usize>) {
        let mut todo = vec![q];
        while let Some(q) = todo.pop() {
            if out.insert(q) {
                todo.extend(&self.empty[q]);
            }
        }
    }
}

// frob:ticket 01MADZH0DDF0C730P6CCEQCNSF
// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Whether a walk from `from` to `to` matches `path`, following at most `within` edges (no bound
/// when `None`) and never touching a node of `avoid`, the start and end included: the walk lives
/// in the subgraph the boundary leaves.
pub fn reach(
    path: &PathRe,
    edges: &[PathEdge],
    from: u32,
    to: u32,
    within: Option<u16>,
    avoid: &BTreeSet<u32>,
) -> Reach {
    let (nfa, ends) = compile(path);
    let (sure, _) = search(&nfa, ends, edges, (from, to), within, avoid, true);
    if sure {
        return Reach::Yes;
    }
    let (any, cut) = search(&nfa, ends, edges, (from, to), within, avoid, false);
    verdict(any, cut)
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The automaton of `path` with its `(start, accept)` states.
fn compile(path: &PathRe) -> (Nfa, (usize, usize)) {
    let mut nfa = Nfa {
        verbs: Vec::new(),
        empty: Vec::new(),
    };
    let ends = nfa.add(path);
    (nfa, ends)
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The answer when no certain walk matched: `any` walk matched, or the bound `cut` the search short.
fn verdict(any: bool, cut: bool) -> Reach {
    match (any, cut) {
        (true, _) => Reach::Maybe,
        (false, true) => Reach::Budget,
        (false, false) => Reach::No,
    }
}

/// `(a walk matches, the bound cut the search short)` over the certain edges or all of them.
fn search(
    nfa: &Nfa,
    (start, accept): (usize, usize),
    edges: &[PathEdge],
    (from, to): (u32, u32),
    within: Option<u16>,
    avoid: &BTreeSet<u32>,
    certain_only: bool,
) -> (bool, bool) {
    if avoid.contains(&from) {
        return (false, false);
    }
    let mut by_node: BTreeMap<u32, Vec<&PathEdge>> = BTreeMap::new();
    for e in edges.iter().filter(|e| e.certain || !certain_only) {
        by_node.entry(e.from).or_default().push(e);
    }
    let mut seen: BTreeSet<(u32, usize)> = BTreeSet::new();
    let mut layer: BTreeSet<(u32, usize)> = BTreeSet::new();
    let mut first = BTreeSet::new();
    nfa.closure(start, &mut first);
    for q in first {
        layer.insert((from, q));
    }
    seen.extend(layer.iter().copied());
    let mut depth: u32 = 0;
    loop {
        if layer.contains(&(to, accept)) {
            return (true, false);
        }
        let mut next = BTreeSet::new();
        for &(n, q) in &layer {
            for (verb, q2) in &nfa.verbs[q] {
                for e in by_node.get(&n).into_iter().flatten() {
                    if e.verb != *verb || avoid.contains(&e.to) {
                        continue;
                    }
                    let mut reached = BTreeSet::new();
                    nfa.closure(*q2, &mut reached);
                    next.extend(reached.into_iter().map(|q| (e.to, q)));
                }
            }
        }
        next.retain(|s| !seen.contains(s));
        if next.is_empty() {
            return (false, false);
        }
        if within.is_some_and(|w| depth >= u32::from(w)) {
            return (false, true);
        }
        seen.extend(next.iter().copied());
        layer = next;
        depth += 1;
    }
}
