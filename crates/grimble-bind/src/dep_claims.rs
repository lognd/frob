//! Premise `E1` (edge-closed) of the dependency claims `never A depends on B` and
//! `A depends on B only via C, D` (flows-v2.md 5.3, language-v2.md 3.4, slice L6).
//!
//! The model checker judges these claims on the declared flows only. A claim that holds there is not
//! known to hold while the code of a node it reads has an edge the model cannot place (a May edge, a
//! gap, a May-owned end) or a file no adapter reads: that edge could be the path. So the claim is
//! CLAIM003, Unresolved and required, never a pass. A node reads as "in the read part of the graph"
//! when the declared dependency graph reaches it from the subject without entering a mediator. An
//! unplaced edge counts only when it could end in the object (or a node that reaches it): a Rust edge
//! names the crates its file links, any other edge a file of its own language (`crossing::gap_reach`).
//! Scope: a claim covers same-language code edges; cross-language use (a subprocess, FFI, a socket)
//! is not an edge here and is judged by the capability rules.
//!
//! The `proven` shortcut (flows-v2.md 5.3, F4): a claim that holds on the declared graph (no path
//! for `never`; every path through a mediator, and at least one path, for `only via`) and whose read
//! part raises no CLAIM003 is recorded in `Output::proven_claims`; it owes no class C evidence. The
//! P1 and P2 premises of the certificate have no fact kind here, so `E1` above is the whole premise
//! this module can see; the model checker's degraded verdict and FLOW010 are joined by the reader
//! (`Binding::is_proven`, `grimble explain flow`), never guessed here.

// frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use grimble_model::ast::EntityKind;

use crate::crossing::{CrossingTable, has_blind_file};
use crate::eval::{Cx, Output};
use crate::model::{DepClaim, Entity, Model};
use crate::types::Reason;

/// The declared dependency graph: each subject node and the objects its flows reach.
// frob:ticket 01MBB9RKR7KR81HMRX2DM4895V
pub(crate) fn graph(model: &Model) -> BTreeMap<&str, Vec<&str>> {
    let mut edges: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for f in model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Flow)
    {
        if let Some((Some(a), Some(b))) = &f.ends {
            edges.entry(a.as_str()).or_default().push(b.as_str());
        }
    }
    edges
}

/// The nodes `from` reaches on the declared dependency graph without entering one of `avoid`, itself included.
pub(crate) fn read_part(
    edges: &BTreeMap<&str, Vec<&str>>,
    from: &str,
    avoid: &BTreeSet<&str>,
) -> BTreeSet<String> {
    let mut seen: BTreeSet<String> = BTreeSet::from([from.to_owned()]);
    let mut queue = VecDeque::from([from]);
    while let Some(n) = queue.pop_front() {
        for next in edges.get(n).into_iter().flatten() {
            if !avoid.contains(next) && seen.insert((*next).to_owned()) {
                queue.push_back(next);
            }
        }
    }
    seen
}

/// The nodes that reach `to` on the declared dependency graph without entering one of `avoid`, itself included.
// frob:ticket 01MAFBSYVE3CB8Y3VM60Q6QT2T
fn reaching(
    edges: &BTreeMap<&str, Vec<&str>>,
    to: &str,
    avoid: &BTreeSet<&str>,
) -> BTreeSet<String> {
    let mut back: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (a, bs) in edges {
        for b in bs {
            back.entry(b).or_default().push(a);
        }
    }
    read_part(&back, to, avoid)
}

/// Why CLAIM003 has nothing to judge: the model declares no claim, so no verdict can be unresolved.
// frob:ticket 01MA5J9YD69T2CDTKJSSJJWGXQ
pub fn claim003_inapplicable(model: &Model) -> Option<&'static str> {
    let any = model.entities.values().any(|e| e.kind == EntityKind::Claim);
    (!any).then_some("no claim is declared")
}

/// Judge `E1` for every dependency claim of the model.
// frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
// frob:ticket 01MA5J9YD69T2CDTKJSSJJWGXQ
// frob:ticket 01MBB9RKR7KR81HMRX2DM4895V
pub(crate) fn evaluate(cx: &Cx<'_>, table: &CrossingTable, out: &mut Output) {
    let edges = graph(cx.model);
    let claims: Vec<(&Entity, &DepClaim)> = cx
        .model
        .entities
        .values()
        .filter_map(|e| e.dep.as_ref().map(|d| (e, d)))
        .collect();
    out.count(
        "CLAIM003",
        cx.model
            .entities
            .values()
            .filter(|e| e.kind == EntityKind::Claim)
            .count(),
    );
    for (claim, dep) in claims {
        let (Some(a), Some(b)) = (dep.ends.0.as_deref(), dep.ends.1.as_deref()) else {
            continue;
        };
        // an operand that resolves to no node is already Unresolved in the model checker
        let Some(via): Option<Vec<&str>> = dep.via.iter().map(|m| m.as_deref()).collect() else {
            continue;
        };
        let avoid: BTreeSet<&str> = via.into_iter().collect();
        let read = read_part(&edges, a, &avoid);
        if read.contains(b) {
            // refuted on the declared graph already: a possible edge adds nothing
            continue;
        }
        // `only via` with no path at all is vacuous, not proven: the claim should say `never`
        let vacuous = !avoid.is_empty() && !read_part(&edges, a, &BTreeSet::new()).contains(b);
        // an unplaced edge only matters when it could end in B, or in a node that reaches B on the
        // declared graph: one whose every possible end is elsewhere cannot be the path
        let targets = reaching(&edges, b, &avoid);
        let hidden: Vec<&str> = read
            .iter()
            .map(String::as_str)
            .filter(|n| table.may_reach(n, &targets) || has_blind_file(cx, n))
            .collect();
        if hidden.is_empty() {
            if !vacuous {
                out.proven_claims.insert(claim.anchor.clone());
            }
            continue;
        }
        let sample: Vec<&str> = hidden
            .iter()
            .flat_map(|n| table.hidden_sites(n, &targets, 2))
            .take(3)
            .collect();
        let sample = if sample.is_empty() {
            String::new()
        } else {
            format!("; for example {}", sample.join("; "))
        };
        let names = hidden
            .iter()
            .map(|n| n.split_once('/').map_or(*n, |(_, n)| n))
            .collect::<Vec<_>>()
            .join(", ");
        tracing::info!(claim = %claim.anchor, hidden = %names, "dependency claim not edge-closed");
        out.unresolved_required(
            "CLAIM003",
            Reason::UnresolvedEdge,
            &format!(
                "`{}`: no declared dependency path breaks it, but an edge or a file of {names} cannot be placed and could be one (premise E1, edge-closed, does not hold), so the claim is not known to hold{sample}",
                dep.text
            ),
            &format!("{}|e1", claim.anchor),
            Some((claim.file.as_str(), (claim.span.start, claim.span.end))),
        );
    }
}
