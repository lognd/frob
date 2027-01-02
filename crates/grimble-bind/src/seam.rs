//! Seams: the units of an object node a flow's subject may touch (language-v2.md 8, slice L5; flows-v2.md 5.1).
//!
//! The **allowed surface** of a flow `A => B` is its `only` set when written, else B's `surface`.
//!
//! - SYS014 `sys-outside-surface`: a crossing edge targets a unit outside the allowed surface of every
//!   flow that joins the pair. The finding prints the legal route first (which unit of the surface
//!   reaches the target) and the widening last. A May edge whose candidate target is outside is
//!   Unresolved, required: it is never a pass.
//! - FLOW009 `flow-surface-missing`: a flow whose object owns code has no `only`, and the object has no
//!   `surface`. "Everything" is never the default.
//! - FLOW008 `flow-slack` (the `surface` kind): an `only` operand that no crossing edge targets. A node's
//!   own `surface` is exempt. Unresolved when an edge of the subject could be the use.

// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;

use gob_rules::Severity;
use gob_symbols::Symref;
use gob_walk::Selector;
use grimble_model::ast::EntityKind;

use crate::crossing::{CrossingTable, SeamEdge};
use crate::edges::{is_subject, needs_graph};
use crate::eval::{Cx, Output};
use crate::model::{Entity, Model};
use crate::types::Reason;

/// How many example edges one finding names.
const EXAMPLES: usize = 3;

/// The flows between two distinct nodes, with their ends.
fn flows(model: &Model) -> impl Iterator<Item = (&Entity, &str, &str)> {
    model.entities.values().filter_map(|e| {
        if e.kind != EntityKind::Flow {
            return None;
        }
        match &e.ends {
            Some((Some(a), Some(b))) if a != b => Some((e, a.as_str(), b.as_str())),
            _ => None,
        }
    })
}

/// True when `name` is a node that owns product code (not `kind external`, not `kind test`).
fn is_code_node(model: &Model, name: &str) -> bool {
    model
        .entities
        .get(name)
        .is_some_and(|n| n.kind == EntityKind::Node && !n.external && !n.test_node && n.owns_code())
}

/// The operands of the allowed surface of `flow` onto `object`: its `only`, else the node's `surface`.
pub(crate) fn allowed<'m>(
    model: &'m Model,
    flow: &'m Entity,
    object: &str,
) -> (&'m [Selector], &'m [String]) {
    if !flow.only.is_empty() {
        return (&flow.only, &flow.seam_text.only);
    }
    model
        .entities
        .get(object)
        .map_or((&[], &[]), |n| (&n.surface, &n.seam_text.surface))
}

pub(crate) fn selects(sels: &[Selector], to: &Symref) -> bool {
    sels.iter()
        .any(|s| gob_walk::selects_unit_or_enclosing(s, to.path(), to.segments()))
}

/// Why SYS014 has no subject, or `None` when a flow joins two nodes that own code and the snapshot has edges.
pub fn sys014_inapplicable(
    model: &Model,
    graph: &gob_symbols::SymbolGraph,
) -> Option<&'static str> {
    if let Some(why) = seam_inapplicable(model) {
        return Some(why);
    }
    (!graph.edges_with_status().iter().any(is_subject))
        .then_some("the snapshot has no import or call edge to check")
}

/// Why FLOW008 and FLOW009 have no subject, or `None` when a flow joins two nodes that own code.
// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
pub fn seam_inapplicable(model: &Model) -> Option<&'static str> {
    if !needs_graph(model) {
        return Some("the model has fewer than two nodes that own code, so no flow has a seam");
    }
    let any = flows(model).any(|(_, a, b)| is_code_node(model, a) && is_code_node(model, b));
    (!any).then_some("no flow joins two nodes that own code")
}

/// Evaluate SYS014, FLOW008 and FLOW009 over the crossing table.
// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
pub(crate) fn evaluate(cx: &Cx<'_>, table: &CrossingTable, out: &mut Output) {
    if seam_inapplicable(cx.model).is_some() {
        return;
    }
    let mut missing: BTreeSet<&str> = BTreeSet::new();
    for (f, a, b) in flows(cx.model) {
        if !is_code_node(cx.model, a) || !is_code_node(cx.model, b) {
            continue;
        }
        out.count("FLOW009", 1);
        if allowed(cx.model, f, b).0.is_empty() {
            missing.insert(f.anchor.as_str());
            out.fire(
                "FLOW009",
                Severity::Error,
                format!(
                    "`{}` has no seam: `{b}` declares no `surface` and the flow writes no `only`. Name the units of `{b}` the flow may touch with `only SEL, ...;`, or give `{b}` a `surface`",
                    f.anchor
                ),
                &f.anchor,
                Some((f.file.as_str(), (f.span.start, f.span.end))),
            );
        }
    }
    sys014(cx, table, &missing, out);
    flow008(cx, table, &missing, out);
}

/// The flows of the ordered pair `(a, b)` whose seam is written.
fn pair_flows<'m>(model: &'m Model, a: &str, b: &str, missing: &BTreeSet<&str>) -> Vec<&'m Entity> {
    flows(model)
        .filter(|(f, x, y)| *x == a && *y == b && !missing.contains(f.anchor.as_str()))
        .map(|(f, _, _)| f)
        .collect()
}

/// True when some flow of the pair allows `to`.
fn permitted(model: &Model, flows: &[&Entity], b: &str, to: &Symref) -> bool {
    flows.iter().any(|f| selects(allowed(model, f, b).0, to))
}

/// The intra-node Must edges of `node`, as adjacency lists by unit text, and the units' refs.
type Adjacency = (BTreeMap<String, Vec<String>>, BTreeMap<String, Symref>);

fn adjacency(cx: &Cx<'_>, node: &str) -> Adjacency {
    use crate::edges::{End, end_of};
    let mut adj: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut refs: BTreeMap<String, Symref> = BTreeMap::new();
    for e in cx
        .graph
        .edges_with_status()
        .iter()
        .filter(|e| is_subject(e))
    {
        let Some(to) = &e.to else { continue };
        if e.status != gob_symbols::Status::Must {
            continue;
        }
        let inside = |s: &Symref| matches!(end_of(cx, &s.to_string()), End::Node(n) if n == node);
        if inside(&e.from) && inside(to) {
            let (f, t) = (e.from.to_string(), to.to_string());
            refs.insert(f.clone(), e.from.clone());
            refs.insert(t.clone(), to.clone());
            adj.entry(f).or_default().push(t);
        }
    }
    for v in adj.values_mut() {
        v.sort();
        v.dedup();
    }
    (adj, refs)
}

/// The shortest chain from a unit the allowed surface selects to `target`: its first unit and the hop count.
fn route(adj: &Adjacency, sels: &[Selector], target: &str) -> Option<(String, usize)> {
    let (edges, refs) = adj;
    let roots: Vec<&String> = refs
        .iter()
        .filter(|(_, r)| selects(sels, r))
        .map(|(k, _)| k)
        .collect();
    let mut best: Option<(String, usize)> = None;
    for root in roots {
        let mut dist: BTreeMap<&str, usize> = BTreeMap::from([(root.as_str(), 0)]);
        let mut q = VecDeque::from([root.as_str()]);
        while let Some(v) = q.pop_front() {
            if v == target {
                let d = dist[v];
                if d > 0 && best.as_ref().is_none_or(|(_, bd)| d < *bd) {
                    best = Some((root.clone(), d));
                }
                break;
            }
            let d = dist[v];
            for w in edges.get(v).into_iter().flatten() {
                if !dist.contains_key(w.as_str()) {
                    dist.insert(w, d + 1);
                    q.push_back(w);
                }
            }
        }
    }
    best
}

/// SYS014 over every crossing edge of a pair some flow joins.
// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
fn sys014(cx: &Cx<'_>, table: &CrossingTable, missing: &BTreeSet<&str>, out: &mut Output) {
    let mut by_pair: BTreeMap<(&str, &str), Vec<&SeamEdge>> = BTreeMap::new();
    for e in &table.edges {
        by_pair
            .entry((&e.from_owner, &e.to_owner))
            .or_default()
            .push(e);
    }
    let mut adj: BTreeMap<String, Adjacency> = BTreeMap::new();
    for ((a, b), edges) in by_pair {
        if cx.model.entities.get(a).is_some_and(|n| n.test_node) {
            continue;
        }
        let fl = pair_flows(cx.model, a, b, missing);
        if fl.is_empty() {
            continue;
        }
        let first = fl[0];
        let site = Some((first.file.as_str(), (first.span.start, first.span.end)));
        out.count("SYS014", edges.len());
        let mut outside: Vec<&SeamEdge> = Vec::new();
        let mut soft: Vec<&SeamEdge> = Vec::new();
        for e in edges {
            if permitted(cx.model, &fl, b, &e.to) {
                continue;
            }
            if e.must {
                outside.push(e);
            } else {
                soft.push(e);
            }
        }
        if !outside.is_empty() {
            outside.sort_by(|x, y| x.site.cmp(&y.site));
            let head = outside[0];
            let (sels, texts) = allowed(cx.model, fl[0], b);
            let mut msg = format!(
                "{} edge(s) from `{a}` to `{b}` reach units outside the allowed surface: {}\n  flow {} allows only  {}",
                outside.len(),
                outside
                    .iter()
                    .take(EXAMPLES)
                    .map(|e| e.site.as_str())
                    .collect::<Vec<_>>()
                    .join("; "),
                fl.iter()
                    .map(|f| f.anchor.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                texts.join(", "),
            );
            let target = head.to.to_string();
            let graph = adj.entry(b.to_owned()).or_insert_with(|| adjacency(cx, b));
            if let Some((root, hops)) = route(graph, sels, &target) {
                write!(
                    msg,
                    "\n  route   {root}  reaches {target} ({hops} hop(s)): call it instead"
                )
                .ok();
            }
            write!(
                msg,
                "\n  or      move the logic behind the surface: add a function the surface selects\n  or      widen (needs review):  only {}, \"{}\";",
                texts.join(", "),
                target
            )
            .ok();
            if let Some(subject) = cx.model.unapproved.get(&(a.to_owned(), b.to_owned())) {
                write!(
                    msg,
                    "\n  unapproved  the widening of `{subject}` has no live approval (needs class flow, tier review), so its base seam applies; run `grimble approve flows --review --reason \"...\"`"
                )
                .ok();
            }
            out.fire(
                "SYS014",
                Severity::Error,
                msg,
                &format!("seam/{a}->{b}"),
                site,
            );
        }
        if !soft.is_empty() {
            soft.sort_by(|x, y| x.site.cmp(&y.site));
            out.unresolved_required(
                "SYS014",
                Reason::UnresolvedEdge,
                &format!(
                    "{} edge(s) from `{a}` into `{b}` could reach units outside the allowed surface and are not proven ({}): {}",
                    soft.len(),
                    Reason::UnresolvedEdge.code(),
                    soft.iter().take(EXAMPLES).map(|e| e.site.as_str()).collect::<Vec<_>>().join("; ")
                ),
                &format!("seam/{a}->{b}|soft"),
                site,
            );
        }
    }
}

/// FLOW008 `surface`: an `only` operand that no crossing edge of the flow's pair targets.
// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
fn flow008(cx: &Cx<'_>, table: &CrossingTable, missing: &BTreeSet<&str>, out: &mut Output) {
    for (f, a, b) in flows(cx.model) {
        if f.only.is_empty() || missing.contains(f.anchor.as_str()) {
            continue;
        }
        if !is_code_node(cx.model, a) || !is_code_node(cx.model, b) {
            continue;
        }
        for (sel, text) in f.only.iter().zip(&f.seam_text.only) {
            out.count("FLOW008", 1);
            let used = table
                .edges
                .iter()
                .filter(|e| e.from_owner == a && e.to_owner == b)
                .any(|e| selects(std::slice::from_ref(sel), &e.to));
            if used {
                continue;
            }
            let site = Some((f.file.as_str(), (f.span.start, f.span.end)));
            let tight: Vec<&str> = f
                .only
                .iter()
                .zip(&f.seam_text.only)
                .filter(|(s, _)| {
                    table
                        .edges
                        .iter()
                        .filter(|e| e.from_owner == a && e.to_owner == b)
                        .any(|e| selects(std::slice::from_ref(*s), &e.to))
                })
                .map(|(_, t)| t.as_str())
                .collect();
            if table.may_hide_from(a) {
                out.unresolved(
                    "FLOW008",
                    Reason::UnresolvedEdge,
                    &format!(
                        "`{}`: no Must edge targets `only {text}`, but an edge of `{a}` cannot be placed and could be its use",
                        f.anchor
                    ),
                    &format!("{}|{text}", f.anchor),
                    site,
                );
            } else {
                out.fire(
                    "FLOW008",
                    Severity::Error,
                    format!(
                        "`{}` is slack: no crossing edge from `{a}` targets `only {text}`; tight form: only {};",
                        f.anchor,
                        if tight.is_empty() { "(remove the clause and use the node's surface)".to_owned() } else { tight.join(", ") }
                    ),
                    &format!("{}|{text}", f.anchor),
                    site,
                );
            }
        }
    }
}
