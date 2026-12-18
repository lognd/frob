//! Count budgets: `bound fan_out|fan_in|writers|units_used TARGET <= N;` (language-v2.md 8, slice L11;
//! flows-v2.md 5.4, design-guarantees.md DG9).
//!
//! The measure comes from the declared flow graph (`fan_out`, `fan_in`, `writers`: the model checker
//! already refutes those above the bound as CLAIM001) and from the crossing (`units_used`: the distinct
//! units of the object the Must edges of the flow's pair target, refuted here).
//!
//! - above the bound: CLAIM001 (`units_used` only, here);
//! - an edge that cannot be placed could be a use: CLAIM003, required, never a pass;
//! - below the bound and nothing hidden: FLOW008 `flow-slack`, with the tight form, so a budget follows
//!   the code down and never drifts up unreviewed.
//!
//! Any other metric is not read here and stays Unresolved where it is checked.

// frob:ticket 01MA5DR08428SVB225X3K8SCFH

use std::collections::BTreeSet;

use gob_rules::Severity;
use grimble_model::ast::{EntityKind, FlowVerb};

use crate::crossing::{CrossingTable, has_blind_file};
use crate::eval::{Cx, Output};
use crate::model::{CountBound, Entity, Model};
use crate::types::Reason;

/// True when the model has a count budget: its slack is FLOW008's subject even with no `only`.
pub fn has_claims(model: &Model) -> bool {
    model.entities.values().any(|e| e.bound.is_some())
}

/// The declared flows between two resolved nodes, as `(subject, verb, object)` anchors.
fn triples(model: &Model) -> Vec<(&str, FlowVerb, &str)> {
    model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Flow)
        .filter_map(|f| match (&f.ends, f.verb) {
            (Some((Some(a), Some(b))), Some(v)) => Some((a.as_str(), v, b.as_str())),
            _ => None,
        })
        .collect()
}

/// What one budget measured: how many, the names it counted, and whether an unplaced edge could add one.
struct Measure {
    count: u64,
    names: Vec<String>,
    hidden: bool,
}

/// Measure `b` on its target, or `None` when the target is not what the metric counts (the model
/// checker has already said so as CLAIM003).
fn measure(cx: &Cx<'_>, table: &CrossingTable, b: &CountBound) -> Option<Measure> {
    let target = b.target.as_deref()?;
    let ent = cx.model.entities.get(target)?;
    if b.metric == "units_used" {
        if ent.kind != EntityKind::Flow {
            return None;
        }
        let Some((Some(a), Some(o))) = ent.ends.as_ref() else {
            return None;
        };
        let names: BTreeSet<String> = table
            .edges
            .iter()
            .filter(|e| e.must && &e.from_owner == a && &e.to_owner == o)
            .map(|e| e.to.to_string())
            .collect();
        return Some(Measure {
            count: names.len() as u64,
            hidden: table.may_hide_from(a) || has_blind_file(cx, a),
            names: names.into_iter().collect(),
        });
    }
    if ent.kind != EntityKind::Node {
        return None;
    }
    let names = grimble_model::claim::count_names(&b.metric, target, &triples(cx.model))?;
    let hidden = if b.metric == "fan_out" {
        table.may_hide_from(target) || has_blind_file(cx, target)
    } else {
        table.any_open()
            || cx
                .model
                .entities
                .keys()
                .any(|n| n.starts_with("node/") && has_blind_file(cx, n))
    };
    Some(Measure {
        count: names.len() as u64,
        names: names.into_iter().map(str::to_owned).collect(),
        hidden,
    })
}

/// The node or flow name of an anchor (`node/api` is `api`).
fn bare(anchor: &str) -> &str {
    anchor.split_once('/').map_or(anchor, |(_, n)| n)
}

/// Judge every count budget of the model against the crossing.
// frob:ticket 01MA5DR08428SVB225X3K8SCFH
pub(crate) fn evaluate(cx: &Cx<'_>, table: &CrossingTable, out: &mut Output) {
    for claim in cx.model.entities.values() {
        let Some(b) = &claim.bound else { continue };
        out.count("FLOW008", 1);
        let (Some(limit), Some(m)) = (b.limit, measure(cx, table, b)) else {
            continue;
        };
        judge(claim, b, limit, &m, out);
    }
}

/// One budget against its measure.
fn judge(claim: &Entity, b: &CountBound, limit: u64, m: &Measure, out: &mut Output) {
    let site = Some((claim.file.as_str(), (claim.span.start, claim.span.end)));
    let names = m
        .names
        .iter()
        .map(|n| bare(n))
        .collect::<Vec<_>>()
        .join(", ");
    let what = format!("`{} {}`", b.metric, b.written);
    if m.count > limit {
        // the declared-graph metrics are refuted by the model checker; the crossing metric here
        if b.metric == "units_used" {
            out.fire(
                "CLAIM001",
                Severity::Error,
                format!(
                    "{what} is {} ({names}), over the bound {limit}: raising the bound is a model edit under review",
                    m.count
                ),
                &claim.anchor,
                site,
            );
        }
        return;
    }
    if m.hidden {
        out.unresolved_required(
            "CLAIM003",
            Reason::UnresolvedEdge,
            &format!(
                "`bound {} {} <= {limit}`: {} counted so far, but an edge or a file that cannot be placed could add one, so the bound is not known to hold",
                b.metric, b.written, m.count
            ),
            &format!("{}|budget", claim.anchor),
            site,
        );
    } else if m.count < limit {
        out.fire(
            "FLOW008",
            Severity::Error,
            format!(
                "{what} is {} but the bound is {limit}: the budget is slack; tight form: bound {} {} <= {};",
                m.count, b.metric, b.written, m.count
            ),
            &format!("{}|budget", claim.anchor),
            site,
        );
    }
}
