//! Read-only views of the declared flows: `explain layers` and `explain flow NAME` (flows-v2.md 7).
//!
//! Both read the model alone: the dependency graph of the declared flows (the subject of a flow
//! depends on its object, whatever the verb). Nothing here reads code, so the crossing and the
//! approval are not part of these views.

// frob:ticket 01MA59QQTQQE4TDBAMKQP3VV3M

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{ClauseKind, EntityKind, FlowLabel, Header};
use crate::claim::node_of;
use crate::model::{Index, ModelFiles, load_roots};

/// The topological ranks of the declared dependency graph, one line per rank, then the cyclic nodes.
///
/// Rank 0 holds the nodes that depend on no other node; a node's rank is one more than the highest
/// rank among the nodes it depends on. `above` and `below` are read off these ranks.
pub fn layers(files: &ModelFiles) -> Vec<String> {
    let mut nodes: BTreeSet<String> = BTreeSet::new();
    let mut deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut degraded = false;
    for root in load_roots(files) {
        let idx = Index::build(&root);
        degraded |= idx.degraded;
        let name = |i: usize| idx.entities[i].full.clone();
        for (i, rec) in idx.entities.iter().enumerate() {
            if rec.entity.kind == EntityKind::Node {
                nodes.insert(name(i));
            }
            if let Header::Flow { from, to, .. } = &rec.entity.header
                && let (Some(a), Some(b)) =
                    (node_of(&idx, &rec.ctx, from), node_of(&idx, &rec.ctx, to))
                && a != b
            {
                deps.entry(name(a)).or_default().insert(name(b));
            }
        }
    }
    let mut rank: BTreeMap<String, usize> = BTreeMap::new();
    loop {
        let mut grew = false;
        for n in &nodes {
            if rank.contains_key(n) {
                continue;
            }
            let below: Vec<&String> = deps.get(n).into_iter().flatten().collect();
            if below.iter().all(|d| rank.contains_key(*d)) {
                let r = below.iter().map(|d| rank[*d] + 1).max().unwrap_or(0);
                rank.insert(n.clone(), r);
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    let mut out = Vec::new();
    let top = rank.values().copied().max();
    for r in 0..=top.unwrap_or(0) {
        let at: Vec<&str> = rank
            .iter()
            .filter(|(_, v)| **v == r)
            .map(|(k, _)| k.as_str())
            .collect();
        if !at.is_empty() {
            out.push(format!("rank {r}: {}", at.join(", ")));
        }
    }
    let cyclic: Vec<&str> = nodes
        .iter()
        .filter(|n| !rank.contains_key(*n))
        .map(String::as_str)
        .collect();
    if !cyclic.is_empty() {
        out.push(format!(
            "cyclic or above a cycle (no rank): {}",
            cyclic.join(", ")
        ));
    }
    if nodes.is_empty() {
        out.push("no node is declared".to_owned());
    }
    if degraded {
        out.push(
            "note: the model has holes or unread files; the ranks may be incomplete".to_owned(),
        );
    }
    out
}

fn label_line(dir: &str, l: &FlowLabel) -> String {
    match &l.contract {
        Some(c) => format!("{dir} {} contract {}", l.label.written(), c.written()),
        None => format!("{dir} {}", l.label.written()),
    }
}

/// The declared shape of the flow `name` (its full name, or a unique last segment), or `None`.
///
/// Prints the verb, both ends, the labels, the `only` operands and the object's `surface`. The
/// crossing, the unused operands, the approval and the claims that read the flow need the binding
/// and are not shown here.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
pub fn flow(files: &ModelFiles, name: &str) -> Option<Vec<String>> {
    for root in load_roots(files) {
        let idx = Index::build(&root);
        let hits: Vec<usize> = (0..idx.entities.len())
            .filter(|&i| {
                let r = &idx.entities[i];
                r.entity.kind == EntityKind::Flow
                    && (r.full == name || r.full.rsplit('.').next() == Some(name))
            })
            .collect();
        let [i] = hits[..] else { continue };
        let rec = &idx.entities[i];
        let Header::Flow { verb, from, to } = &rec.entity.header else {
            continue;
        };
        let mut out = vec![
            format!(
                "flow {}: {} {} {}",
                rec.full,
                from.written(),
                verb.keyword(),
                to.written()
            ),
            format!("direction: {} depends on {}", from.written(), to.written()),
        ];
        let mut only = Vec::new();
        for c in &rec.entity.clauses {
            match &c.kind {
                ClauseKind::Sends(l) => out.push(label_line("sends", l)),
                ClauseKind::Returns(l) => out.push(label_line("returns", l)),
                ClauseKind::Only(sels, groups) => {
                    only.extend(sels.iter().map(|s| s.text.clone()));
                    only.extend(groups.iter().map(|g| crate::text::slot_group_text(g)));
                }
                _ => {}
            }
        }
        if only.is_empty() {
            let surface: Vec<String> = node_of(&idx, &rec.ctx, to)
                .into_iter()
                .flat_map(|n| idx.entities[n].entity.clauses.iter())
                .filter_map(|c| match &c.kind {
                    ClauseKind::Surface(s) => Some(s.text.clone()),
                    _ => None,
                })
                .collect();
            if surface.is_empty() {
                out.push("surface: none declared (FLOW009 when the object owns code)".to_owned());
            } else {
                out.push(format!(
                    "surface: {} (the object's own `surface`)",
                    surface.join(", ")
                ));
            }
        } else {
            out.push(format!("surface: only {}", only.join(", ")));
        }
        return Some(out);
    }
    None
}
