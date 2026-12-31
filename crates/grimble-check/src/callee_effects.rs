//! Body-based callee effects for COH002.
//!
//! The name classifier ([`gob_caps::EffectsCapability`]) places a callee by its qualifier and name
//! only; everything else is Unknown. This module looks at the callee's *body* instead, once the
//! callee is resolved to its definition with status Must through the symbol graph: a body that
//! performs a classified effect is Impure ([`EffectClass::Effect`] to COH002), a body that is fully
//! resolved and effect-free is Pure ([`EffectClass::Trivial`]), and anything open stays Unknown.
//! A call the graph resolves to several candidates (May), by method name alone, or not at all gets
//! no entry, so the caller keeps the Unknown verdict.
//!
//! Each unit's class is computed once (memoised by its [`Symref`]); a call cycle or a chain deeper
//! than [`MAX_DEPTH`] widens the answer instead of recursing.

// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW

use std::collections::{BTreeMap, HashMap, HashSet};

use gob_caps::{EffectClass, EffectsCapability};
use gob_ir::effect_class::{Callee, EffectClass as BodyClass, EffectCollector, Inferred};
use gob_ir::{NodeId, Term, effects_for};
use gob_languages::Language;
use gob_symbols::{
    EdgeBasis, EdgeKind, Folded, Status, StatusEdge, SymbolGraph, SymbolKind, Symref,
};
use grimble_lints::lang::tag;
use tracing::{debug, trace};

use crate::coh_pass::function_units;
use crate::coh002::{Coh002Options, callee_path, is_call};

/// The deepest callee chain followed before the answer is widened.
pub const MAX_DEPTH: usize = 48;

/// The byte range of a call node: the key COH002 looks a call's body-based class up by.
pub type CallKey = (usize, usize);

/// One folded file the inference may read.
#[derive(Debug, Clone, Copy)]
pub struct CalleeInput<'a> {
    /// Repo-relative path.
    pub path: &'a str,
    /// The language the walk detected.
    pub language: Language,
    /// The file text (call sites are placed on lines with it).
    pub text: &'a str,
    /// The folded file.
    pub folded: &'a Folded,
}

/// A call site of a unit's body.
struct Site {
    key: CallKey,
    path: Vec<String>,
    target: Option<Symref>,
}

/// Where a unit lives: its input, its node and its graph address.
struct UnitRef {
    input: usize,
    unit: NodeId,
}

/// The inference state of one run.
struct Solver<'a> {
    inputs: &'a [CalleeInput<'a>],
    opts: &'a Coh002Options,
    lines: Vec<gob_text::LineIndex>,
    edges: HashMap<Symref, Vec<&'a StatusEdge>>,
    units: HashMap<Symref, UnitRef>,
    memo: HashMap<Symref, Inferred>,
    active: HashSet<Symref>,
}

/// Every call node under `n`, nested units included: a closure's effects are the unit's effects.
// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
fn all_calls(term: &Term, n: NodeId, out: &mut Vec<NodeId>) {
    for &c in term.node(n).children() {
        if is_call(term, c) {
            out.push(c);
        }
        all_calls(term, c, out);
    }
}

/// The byte range of a node, when it has a span.
// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
fn span_of(term: &Term, n: NodeId) -> Option<CallKey> {
    let sp = term.node(n).location().span()?;
    Some((
        u32::from(sp.range.start()) as usize,
        u32::from(sp.range.end()) as usize,
    ))
}

/// The classification by name alone, with the `[coh]` overrides first.
// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
fn name_class(
    opts: &Coh002Options,
    cap: Option<&EffectsCapability>,
    path: &[String],
) -> EffectClass {
    let Some(callee) = path.last() else {
        return EffectClass::Unknown;
    };
    if opts.trivial.contains(callee) {
        EffectClass::Trivial
    } else if opts.effect_calls.contains(callee) {
        EffectClass::Effect
    } else {
        cap.map_or(EffectClass::Unknown, |c| c.classify(path))
    }
}

/// The last segment of a spelled callee (`a::b.c` gives `c`).
// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
fn last_segment(spelled: &str) -> &str {
    spelled
        .trim_end_matches('!')
        .rsplit([':', '.'])
        .next()
        .unwrap_or(spelled)
}

/// The unique Must target among the `edges` of one call, or `None` when any edge is weaker.
// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
fn unique_must(edges: &[&StatusEdge]) -> Option<Symref> {
    let first = edges.first()?.to.clone()?;
    edges
        .iter()
        .all(|e| {
            e.status == Status::Must
                && e.basis == EdgeBasis::Symbolic
                && e.to.as_ref() == Some(&first)
        })
        .then_some(first)
}

/// The record index: (path, start byte) to the symref of a function or method.
// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
fn function_index(graph: &SymbolGraph) -> HashMap<(String, usize), Symref> {
    graph
        .records()
        .filter(|r| matches!(r.kind, SymbolKind::Function | SymbolKind::Method))
        .map(|r| {
            (
                (
                    r.symref.path().to_owned(),
                    u32::from(r.span.start()) as usize,
                ),
                r.symref.clone(),
            )
        })
        .collect()
}

impl<'a> Solver<'a> {
    /// The edges of one call: Calls edges of `caller` whose line is inside the call and whose
    /// target (or spelled name) is the callee's name.
    // frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
    fn call_edges(&self, caller: &Symref, lines: (u32, u32), name: &str) -> Vec<&'a StatusEdge> {
        self.edges
            .get(caller)
            .map(|es| {
                es.iter()
                    .copied()
                    .filter(|e| {
                        e.line.is_some_and(|l| (lines.0..=lines.1).contains(&l))
                            && match (&e.to, &e.name) {
                                (Some(t), _) => t.name() == Some(name),
                                (None, Some(n)) => last_segment(n) == name,
                                (None, None) => false,
                            }
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The call sites of `unit` with the Must target of each, when there is one.
    // frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    fn sites_of(&self, symref: &Symref, u: &UnitRef) -> Vec<Site> {
        let input = &self.inputs[u.input];
        let term = &input.folded.term;
        let mut calls = Vec::new();
        all_calls(term, u.unit, &mut calls);
        calls
            .into_iter()
            .filter_map(|c| {
                let key = span_of(term, c)?;
                let path = callee_path(term, c);
                let name = path.last()?.clone();
                let lines = (
                    self.lines[u.input].line_at(key.0),
                    self.lines[u.input].line_at(key.1.saturating_sub(1)),
                );
                let found = self.call_edges(symref, lines, &name);
                Some(Site {
                    key,
                    path,
                    target: unique_must(&found),
                })
            })
            .collect()
    }

    /// The inferred effects of the unit at `symref`; open when it is not a walked unit.
    // frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
    fn infer(&mut self, symref: &Symref, depth: usize) -> Inferred {
        if let Some(done) = self.memo.get(symref) {
            return done.clone();
        }
        let mut collector = EffectCollector::new();
        let walked = self.units.get(symref).map(|u| (u.input, u.unit));
        let Some((input, unit)) = walked else {
            collector.widen("unwalked");
            return collector.finish();
        };
        if depth >= MAX_DEPTH || !self.active.insert(symref.clone()) {
            trace!(%symref, depth, "callee effects widened: cycle or depth bound");
            collector.widen("cycle");
            return collector.finish();
        }
        let cap = effects_for(tag(self.inputs[input].language));
        let sites = self.sites_of(symref, &UnitRef { input, unit });
        for site in sites {
            self.fold_site(&mut collector, cap, (symref, &site), depth);
        }
        self.active.remove(symref);
        let inferred = collector.finish();
        self.memo.insert(symref.clone(), inferred.clone());
        inferred
    }

    /// Add one call site of a body to `collector`.
    // frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
    fn fold_site(
        &mut self,
        collector: &mut EffectCollector,
        cap: Option<&EffectsCapability>,
        (me, site): (&Symref, &Site),
        depth: usize,
    ) {
        let spelled = site.path.join("::");
        match name_class(self.opts, cap, &site.path) {
            EffectClass::Trivial => {}
            EffectClass::Effect => collector.ambient("io"),
            // Recursion over a structure adds nothing the body does not already do.
            EffectClass::Unknown if site.target.as_ref() == Some(me) => {}
            EffectClass::Unknown => match &site.target {
                Some(t) => {
                    let callee = self.infer(t, depth + 1);
                    collector.call(&spelled, Callee::Resolved(&callee.effects), &[]);
                }
                None => collector.call(&spelled, Callee::Opaque, &[]),
            },
        }
    }
}

/// The caller's class of a callee whose body was inferred: Impure is an effect, Pure and Honest are
/// trivial, an open body is no verdict.
// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
fn effect_of(class: BodyClass) -> Option<EffectClass> {
    match class {
        BodyClass::Impure => Some(EffectClass::Effect),
        BodyClass::Pure | BodyClass::Honest => Some(EffectClass::Trivial),
        BodyClass::Unknown => None,
    }
}
/// Units placed by symbol address, plus each input's (symbol, node) pairs.
type Placed = (HashMap<Symref, UnitRef>, Vec<Vec<(Symref, NodeId)>>);

/// Place every walked function unit on its symbol-graph address.
// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
fn place_units(inputs: &[CalleeInput<'_>], graph: &SymbolGraph) -> Placed {
    let index = function_index(graph);
    let mut units = HashMap::new();
    let mut per_input = Vec::new();
    for (i, input) in inputs.iter().enumerate() {
        let mut placed = Vec::new();
        for unit in function_units(input.folded) {
            let Some((start, _)) = span_of(&input.folded.term, unit) else {
                continue;
            };
            if let Some(sym) = index.get(&(input.path.to_owned(), start)) {
                units.insert(sym.clone(), UnitRef { input: i, unit });
                placed.push((sym.clone(), unit));
            }
        }
        per_input.push(placed);
    }
    (units, per_input)
}

/// The Calls edges of the graph by caller.
// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
fn call_edges_by_caller(graph: &SymbolGraph) -> HashMap<Symref, Vec<&StatusEdge>> {
    let mut by: HashMap<Symref, Vec<&StatusEdge>> = HashMap::new();
    for e in graph
        .edges_with_status()
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls)
    {
        by.entry(e.from.clone()).or_default().push(e);
    }
    by
}

/// For every walked file, the body-based class of each call that resolves (Must) to a walked
/// function: [`EffectClass::Effect`] for an impure body, [`EffectClass::Trivial`] for a pure one.
/// Calls whose callee is unresolved, ambiguous or whose body stays open have no entry.
// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
// frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
pub fn infer_callee_effects(
    inputs: &[CalleeInput<'_>],
    opts: &Coh002Options,
) -> Vec<BTreeMap<CallKey, EffectClass>> {
    let graph = SymbolGraph::from_files(inputs.iter().map(|i| i.folded.file.clone()).collect());
    let (units, per_input) = place_units(inputs, &graph);
    debug!(
        units = units.len(),
        files = inputs.len(),
        "callee effects: units placed"
    );
    let mut solver = Solver {
        inputs,
        opts,
        lines: line_indexes(inputs),
        edges: call_edges_by_caller(&graph),
        units,
        memo: HashMap::new(),
        active: HashSet::new(),
    };
    per_input
        .iter()
        .map(|placed| classes_of_input(&mut solver, placed))
        .collect()
}

/// The line index of every input's text, in input order.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn line_indexes(inputs: &[CalleeInput<'_>]) -> Vec<gob_text::LineIndex> {
    inputs
        .iter()
        .map(|i| gob_text::LineIndex::new(i.text).unwrap_or_default())
        .collect()
}

/// The effect class of each resolved call in the units `placed` of one input.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn classes_of_input(
    solver: &mut Solver<'_>,
    placed: &[(Symref, NodeId)],
) -> BTreeMap<CallKey, EffectClass> {
    let mut out = BTreeMap::new();
    for (sym, unit) in placed {
        let Some(u) = solver.units.get(sym).map(|u| UnitRef {
            input: u.input,
            unit: *unit,
        }) else {
            continue;
        };
        for site in solver.sites_of(sym, &u) {
            let Some(target) = site.target else { continue };
            if &target == sym {
                // A unit calling itself is recursion, not a decision mixed with an effect.
                out.insert(site.key, EffectClass::Trivial);
                continue;
            }
            if let Some(class) = effect_of(solver.infer(&target, 1).class()) {
                out.insert(site.key, class);
            }
        }
    }
    out
}
