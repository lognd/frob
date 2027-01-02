//! The measured view of one flow for `grimble explain flow NAME` (flows-v2.md 7), and the `proven`
//! dependency claims that view reports.
//!
//! The crossing is the table `Cx::crossing_table` builds once per bind: the Must edges from the
//! subject's code to the object's. The view keeps its count, its first sites, its width (distinct
//! target units), each allowed operand with whether a crossing edge uses it, and the claims that read
//! the flow. It decides nothing: FLOW007, FLOW008, SYS014 and CLAIM001 stay where they are. An edge the
//! model cannot place (`hidden`) is shown, because it could be a use the count does not see.

// frob:ticket 01MBB9RKR7KR81HMRX2DM4895V

use std::collections::BTreeSet;

use grimble_model::ast::EntityKind;

use crate::crossing::{CrossingTable, has_blind_file};
use crate::dep_claims::{graph, read_part};
use crate::eval::{Cx, Output};
use crate::model::Entity;
use crate::seam::{allowed, selects};
use crate::types::BindFinding;

/// How many example crossing sites a view keeps.
const SITES: usize = 3;

/// One allowed operand of a flow (`only SEL` or the object's `surface SEL`) and whether the code uses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperandUse {
    /// The operand as written.
    pub text: String,
    /// True when a Must crossing edge targets a unit it selects.
    pub used: bool,
}

/// A claim that reads a flow: one whose verdict the flow can change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadBy {
    /// The claim item's anchor.
    pub anchor: String,
    /// The sentence as written.
    pub text: String,
    /// True for a dependency claim proven on `E1` (see [`proven`]); set by the reader's join.
    pub proven: bool,
}

/// The measured view of one flow between two distinct nodes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlowView {
    /// Must edges from the subject's code into the object's.
    pub crossing: usize,
    /// The first sites of those edges, `path:line: from -> to`.
    pub sites: Vec<String>,
    /// Distinct target units of the crossing.
    pub width: usize,
    /// Where the allowed surface comes from: `only`, `surface`, or empty when none is written.
    pub source: &'static str,
    /// The allowed operands, each marked used or unused.
    pub operands: Vec<OperandUse>,
    /// True when an edge of the subject's code cannot be placed, so an unused operand may be used.
    pub hidden: bool,
    /// The claims that read this flow.
    pub read_by: Vec<ReadBy>,
}

/// The claims of `model` that read the flow `f` running `a` to `b`.
fn readers(cx: &Cx<'_>, f: &Entity, a: &str, b: &str) -> Vec<ReadBy> {
    let edges = graph(cx.model);
    let mut out = Vec::new();
    for c in cx.model.entities.values() {
        let mut add = |text: String| {
            out.push(ReadBy {
                anchor: c.anchor.clone(),
                text,
                proven: false,
            });
        };
        if let Some(d) = &c.dep {
            let (Some(x), Some(_)) = (d.ends.0.as_deref(), d.ends.1.as_deref()) else {
                continue;
            };
            let Some(via): Option<BTreeSet<&str>> = d.via.iter().map(|m| m.as_deref()).collect()
            else {
                continue;
            };
            if read_part(&edges, x, &via).contains(a) {
                add(d.text.clone());
            }
        } else if let Some((x, y)) = &c.noflow {
            if (x == a && y == b) || (x == b && y == a) {
                add(format!("noflow {} -> {}", bare(x), bare(y)));
            }
        } else if let Some(bd) = &c.bound {
            let hit = match bd.metric.as_str() {
                "units_used" | "width" => bd.target.as_deref() == Some(f.anchor.as_str()),
                "fan_out" => bd.target.as_deref() == Some(a),
                "fan_in" => bd.target.as_deref() == Some(b),
                _ => false,
            };
            if hit {
                let limit = bd.limit.map_or_else(|| "?".to_owned(), |l| l.to_string());
                add(format!("bound {} {} <= {limit}", bd.metric, bd.written));
            }
        }
    }
    out
}

/// The node or flow name of an anchor (`node/api` is `api`).
fn bare(anchor: &str) -> &str {
    anchor.split_once('/').map_or(anchor, |(_, n)| n)
}

/// Fill `Output::flow_views` for every flow between two distinct resolved nodes.
pub(crate) fn evaluate(cx: &Cx<'_>, table: &CrossingTable, out: &mut Output) {
    for f in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Flow)
    {
        let Some((Some(a), Some(b))) = &f.ends else {
            continue;
        };
        if a == b {
            continue;
        }
        let (sels, texts) = allowed(cx.model, f, b);
        let edges: Vec<_> = table
            .edges
            .iter()
            .filter(|e| e.must && &e.from_owner == a && &e.to_owner == b)
            .collect();
        let width: BTreeSet<String> = edges.iter().map(|e| e.to.to_string()).collect();
        let operands = sels
            .iter()
            .zip(texts)
            .map(|(s, t)| OperandUse {
                text: t.clone(),
                used: edges
                    .iter()
                    .any(|e| selects(std::slice::from_ref(s), &e.to)),
            })
            .collect();
        let source = match (f.only.is_empty(), sels.is_empty()) {
            (false, _) => "only",
            (true, false) => "surface",
            (true, true) => "",
        };
        out.flow_views.insert(
            f.anchor.clone(),
            FlowView {
                crossing: table.count(a, b),
                sites: table
                    .sites(a, b)
                    .into_iter()
                    .take(SITES)
                    .map(str::to_owned)
                    .collect(),
                width: width.len(),
                source,
                operands,
                hidden: table.may_hide_from(a) || has_blind_file(cx, a),
                read_by: readers(cx, f, a, b),
            },
        );
    }
}

/// The proven claims, less any with an open FLOW010 finding (its anchor is `CLAIM|MEDIATOR`): a leak
/// past a mediator breaks `only via` however well the declared graph holds.
// frob:ticket 01MBB9RKR7KR81HMRX2DM4895V
pub(crate) fn proven(findings: &[BindFinding], held: BTreeSet<String>) -> BTreeSet<String> {
    let leaked: BTreeSet<&str> = findings
        .iter()
        .filter(|f| f.rule == "FLOW010")
        .filter_map(|f| f.anchor.split_once('|').map(|(c, _)| c))
        .collect();
    held.into_iter()
        .filter(|c| !leaked.contains(c.as_str()))
        .collect()
}
