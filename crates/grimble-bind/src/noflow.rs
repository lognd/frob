//! The automatic `static` evidence item of a `noflow A -> B` claim (evidence-strength.md 4).
//!
//! The item is issued when the code dependency graph has no import or call edge, in either
//! direction, between a unit A owns and a unit B owns. An edge either way defeats it: code that
//! runs B -> A hands A control and the result back, so it can carry data A -> B. A declared flow
//! joining the pair, in either direction, withdraws the item instead (no item is issued and the
//! claim is not marked Refuted); CLAIM001 over declared flows stays directional and unchanged.
//! Unknown fails closed: a node that owns no code, an owned file the walk cannot read, an edge
//! whose end or target is not decided, or a call that does not resolve gives no item (Unresolved).

// frob:ticket 01MA229YD4EH1BSHMWT61SKQEM

use std::collections::BTreeSet;

use grimble_model::ast::EntityKind;

use crate::caps::{is_data_file, owned_files};
use crate::edges::{End, end_of, is_subject, spell};
use crate::eval::{Cx, Output};

/// What the automatic `static` item of one `noflow` claim is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoflowItem {
    /// No code edge joins the two nodes: the item is issued and counts as a `static` item.
    Issued,
    /// A declared flow (its anchor) joins the pair, so the claim holds over declared flows only
    /// and no code item is issued.
    Withdrawn(String),
    /// Code edges (spelled `from -> to`) join the pair: no item.
    Refuted(Vec<String>),
    /// The call graph or ownership cannot decide it: no item, never a pass.
    Unresolved(String),
}

impl NoflowItem {
    /// True only for an issued item.
    pub fn counts(&self) -> bool {
        matches!(self, Self::Issued)
    }
}

/// How many example edges a refutation names.
const EXAMPLES: usize = 3;

/// True when the model has a `noflow` claim: the symbol graph is needed for it.
// frob:ticket 01MA229YD4EH1BSHMWT61SKQEM
pub fn has_claims(model: &crate::model::Model) -> bool {
    model.entities.values().any(|e| e.noflow.is_some())
}

/// The anchor of a flow that joins `a` and `b` in either direction, if any.
fn joining_flow(cx: &Cx<'_>, a: &str, b: &str) -> Option<String> {
    cx.model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Flow)
        .find(|e| {
            matches!(&e.ends, Some((Some(x), Some(y)))
                if (x == a && y == b) || (x == b && y == a))
        })
        .map(|e| e.anchor.clone())
}

/// True when `n` is one of the two nodes of the claim.
fn is_end(n: &str, a: &str, b: &str) -> bool {
    n == a || n == b
}

/// Why the owned code of `anchor` cannot be read as a whole, or `None` when it can.
fn unreadable_owned(cx: &Cx<'_>, anchor: &str) -> Option<String> {
    let (files, may_owned) = owned_files(cx, anchor);
    if files.is_empty() {
        return Some(format!("{anchor} owns no code the walk holds"));
    }
    if may_owned {
        return Some(format!("some unit may belong to {anchor}"));
    }
    files
        .iter()
        .filter_map(|f| cx.code.file(f))
        .find(|f| !is_data_file(f) && (f.unreadable || f.is_opaque()))
        .map(|f| format!("{} is not read by any adapter", f.path))
}

/// Judge one `noflow` claim between the nodes `a` and `b`.
// frob:ticket 01MA229YD4EH1BSHMWT61SKQEM
fn judge(cx: &Cx<'_>, a: &str, b: &str) -> NoflowItem {
    if a == b {
        return NoflowItem::Unresolved("both ends are one node".to_owned());
    }
    if let Some(flow) = joining_flow(cx, a, b) {
        return NoflowItem::Withdrawn(flow);
    }
    for n in [a, b] {
        if let Some(why) = unreadable_owned(cx, n) {
            return NoflowItem::Unresolved(why);
        }
    }
    let mut refuted: Vec<String> = Vec::new();
    let mut unresolved: Option<String> = None;
    let mut seen = BTreeSet::new();
    for edge in cx
        .graph
        .edges_with_status()
        .iter()
        .filter(|e| is_subject(e))
    {
        if !seen.insert((
            edge.from.to_string(),
            edge.to.clone(),
            edge.kind,
            edge.name.clone(),
        )) {
            continue;
        }
        let from = end_of(cx, &edge.from.to_string());
        let to = edge.to.as_ref().map(|t| end_of(cx, &t.to_string()));
        let touches = |e: &End| match e {
            End::Node(n) => is_end(n, a, b),
            End::Uncertain => true,
            End::Foreign => false,
        };
        match (&from, &to) {
            (End::Foreign, _) | (_, Some(End::Foreign)) => {}
            (_, None) => {
                if touches(&from) && !crate::edges::is_external_gap(edge) {
                    unresolved.get_or_insert_with(|| format!("unresolved edge {}", spell(edge)));
                }
            }
            (End::Node(x), Some(End::Node(y))) => {
                if x != y && is_end(x, a, b) && is_end(y, a, b) {
                    if edge.status == gob_symbols::Status::Must {
                        refuted.push(spell(edge));
                    } else {
                        unresolved
                            .get_or_insert_with(|| format!("edge {} is not certain", spell(edge)));
                    }
                }
            }
            (f, Some(t)) => {
                if touches(f) && touches(t) {
                    unresolved.get_or_insert_with(|| {
                        format!("edge {} has an end whose owner is uncertain", spell(edge))
                    });
                }
            }
        }
    }
    refuted.truncate(EXAMPLES);
    if !refuted.is_empty() {
        NoflowItem::Refuted(refuted)
    } else if let Some(why) = unresolved {
        NoflowItem::Unresolved(why)
    } else {
        NoflowItem::Issued
    }
}

/// Decide the automatic item of every `noflow` claim; the verdicts land in `out.noflow_items`.
// frob:ticket 01MA229YD4EH1BSHMWT61SKQEM
pub fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    for e in cx.model.entities.values() {
        let Some((a, b)) = &e.noflow else { continue };
        let item = judge(cx, a, b);
        tracing::debug!(claim = %e.anchor, ?item, "noflow item judged");
        out.noflow_items.insert(e.anchor.clone(), item);
    }
}
