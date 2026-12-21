//! Rest and erasure (design-guarantees.md 7, language-v2.md slice L15): FLOW013 `flow-rest-unanswered`.
//!
//! A label **rests** at a node when a flow direction labelled with it ends there and the node keeps
//! (its kind is `store`, `queue`, `cache` or `external`). A `sends` direction ends at the object of
//! the flow, a `returns` direction at its subject. A `declassify` boundary on the flow that names
//! the label lowers it: the label that arrives is the boundary's `to`, so the original label does
//! not rest there. Only `Pii` is owed an erasure by default; any other label becomes owed when a
//! scenario writes `erases LABEL everywhere within Q;`.
//!
//! Reasons built:
//!
//! - `no-erasure`: `Pii` rests somewhere and no scenario erases it. One finding per model, so
//!   deleting the `erases` clause is never an escape.
//! - `no-delete`: a scenario erases the label and a node it rests in has no answer.
//! - `external-unacknowledged`: the same, for a node of `kind external`.
//!
//! The `erased` answer (slice L16) is a Must SQL `DELETE` or `TRUNCATE` of the table named like the
//! node, in a unit that a Must-bound impl of a step the erasing scenario uses reaches over Must calls
//! (`plan::erase_facts`). An open summary is a required Unresolved. Not yet read: `expires` needs `offers retention` and its config rows (distributed-stacks D1, D5), `held` needs
//! the rule form of `exempt` (debt-forms 8 item 1) and an external acknowledgement needs `assumed`
//! on a node. Until those exist the exit for such a node is an approved `accept FLOW013`. A flow that carries an owed label to a node that does
//! not resolve is a required Unresolved.
//!
//! Not built: the reasons `backup-outlives`, `queue-replays` and `unmodelled-sink`, and PLAN065 and
//! PLAN016 for `erases`.

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG

use std::collections::{BTreeMap, BTreeSet};

use gob_rules::Severity;
use grimble_model::ast::{EntityKind, FlowVerb};

use crate::eval::Output;
use crate::model::{Entity, Model};
use crate::types::Reason;

/// The node kinds that keep what arrives.
const KEEPS: [&str; 4] = ["store", "queue", "cache", "external"];

/// The label every model owes an erasure for.
const OWED: &str = "Pii";

/// What the units bound under one erasing scenario delete (slice L16).
// frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScenarioErase {
    /// The tables a Must delete in a bound unit answers, lower-cased bare names.
    pub answered: BTreeSet<String>,
    /// Why the summary is open: an unresolved or May call on the way, or a delete that is not surely the unit's own.
    pub open: Vec<String>,
}

/// One label resting at one node, with the flows that bring it.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestRow {
    /// The label that rests.
    pub label: String,
    /// The node it rests at, bare name.
    pub node: String,
    /// The node's kind word.
    pub kind: String,
    /// The flows that bring it, as written (`a writes db`).
    pub arrives: Vec<String>,
    /// The scenarios that erase the label.
    pub erased_by: Vec<String>,
    /// The erasing scenarios whose bound units Must-delete the node's table: the `erased` answer.
    pub answered_by: Vec<String>,
    /// Why the erasing scenarios that do not answer are open (unknown fails closed).
    pub open: Vec<String>,
}

impl RestRow {
    /// The reason FLOW013 gives for this row, or `no-erasure` when no scenario erases the label.
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    pub fn reason(&self) -> &'static str {
        if !self.answered_by.is_empty() {
            "erased"
        } else if self.erased_by.is_empty() {
            "no-erasure"
        } else if self.kind == "external" {
            "external-unacknowledged"
        } else {
            "no-delete"
        }
    }

    /// The row as one line of `explain rest`.
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    pub fn line(&self) -> String {
        format!(
            "{} rests in {} ({}) via {}; answer: {}",
            self.label,
            self.node,
            self.kind,
            self.arrives.join(", "),
            self.answer()
        )
    }

    /// The answer as `explain rest` words it.
    // frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
    fn answer(&self) -> String {
        if !self.answered_by.is_empty() {
            format!(
                "erased (a Must delete of `{}` in a unit bound under {})",
                self.node,
                self.answered_by.join(", ")
            )
        } else if !self.open.is_empty() {
            format!("open ({})", self.open.join("; "))
        } else {
            format!("none ({})", self.reason())
        }
    }
}

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn bare(anchor: &str) -> &str {
    anchor.split_once('/').map_or(anchor, |(_, n)| n)
}

/// The label that arrives for a direction of `f` after any `declassify` boundary on it.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn arriving<'e>(f: &'e Entity, label: &'e str) -> &'e str {
    f.declassified
        .iter()
        .find(|(from, _)| from == label)
        .map_or(label, |(_, to)| to.as_str())
}

/// The labels some scenario erases, each with the scenarios that write it.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn erasers(model: &Model) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for p in model.plan.iter().filter(|p| p.node.kind == "scenario") {
        for (label, _) in &p.node.erases {
            out.entry(label.clone())
                .or_default()
                .push(bare(&p.node.anchor).to_owned());
        }
    }
    out
}

/// The text of a flow as written: `a writes db`.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn head(f: &Entity, a: &str, b: &str) -> String {
    format!(
        "{} {} {}",
        bare(a),
        f.verb.map_or("calls", FlowVerb::keyword),
        bare(b)
    )
}

/// Every owed label's arrival: `(label, receiving end, flow, subject, object)` per direction.
type Arrival<'m> = (String, Option<&'m str>, &'m Entity, &'m str, &'m str);

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn arrivals<'m>(model: &'m Model, owed: &BTreeSet<String>) -> Vec<Arrival<'m>> {
    let mut out = Vec::new();
    for f in model
        .entities
        .values()
        .filter(|f| f.kind == EntityKind::Flow)
    {
        let Some((a, b)) = &f.ends else { continue };
        for d in &f.directions {
            let label = arriving(f, &d.label);
            if !owed.contains(label) {
                continue;
            }
            let end = if d.word == "sends" { b } else { a };
            out.push((
                label.to_owned(),
                end.as_deref(),
                f,
                a.as_deref().unwrap_or("?"),
                b.as_deref().unwrap_or("?"),
            ));
        }
    }
    out
}

/// The labels that are owed: `Pii` and every label a scenario erases.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn owed(model: &Model) -> BTreeSet<String> {
    let mut s: BTreeSet<String> = erasers(model).into_keys().collect();
    s.insert(OWED.to_owned());
    s
}

/// The rest closure of the model: one row per label and keeping node it reaches.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
pub fn closure(model: &Model, facts: &Facts) -> Vec<RestRow> {
    let by = erasers(model);
    let mut rows: BTreeMap<(String, String), RestRow> = BTreeMap::new();
    for (label, end, f, a, b) in arrivals(model, &owed(model)) {
        let Some(node) = end.and_then(|e| model.entities.get(e)) else {
            continue;
        };
        let Some(kind) = node.node_kind.as_deref().filter(|k| KEEPS.contains(k)) else {
            continue;
        };
        let row = rows
            .entry((label.clone(), node.anchor.clone()))
            .or_insert_with(|| RestRow {
                erased_by: by.get(&label).cloned().unwrap_or_default(),
                label,
                node: bare(&node.anchor).to_owned(),
                kind: kind.to_owned(),
                arrives: Vec::new(),
                answered_by: Vec::new(),
                open: Vec::new(),
            });
        row.arrives.push(head(f, a, b));
    }
    let mut rows: Vec<RestRow> = rows.into_values().collect();
    for row in &mut rows {
        apply_facts(row, facts);
    }
    rows
}

/// Scenario name to what its bound units delete.
pub type Facts = BTreeMap<String, ScenarioErase>;

/// Record which erasing scenarios answer `row` and which are open about it.
// frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
fn apply_facts(row: &mut RestRow, facts: &Facts) {
    let table = row.node.to_lowercase();
    for name in row.erased_by.clone() {
        let Some(f) = facts.get(&name) else { continue };
        if f.answered.contains(&table) {
            row.answered_by.push(name);
        } else {
            row.open
                .extend(f.open.iter().map(|w| format!("{name}: {w}")));
        }
    }
    if !row.answered_by.is_empty() {
        row.open.clear();
    }
}

/// Why FLOW013 has no subject, or `None` when a label is owed an erasure or a scenario erases one.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
pub fn flow013_inapplicable(model: &Model) -> Option<&'static str> {
    let any = !arrivals(model, &owed(model)).is_empty() || !erasers(model).is_empty();
    (!any).then_some("no flow carries `Pii` and no scenario writes `erases`")
}

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn site(f: &Entity) -> (&str, (usize, usize)) {
    (f.file.as_str(), (f.span.start, f.span.end))
}

/// The finding for one resting label that some scenario erases and nothing answers.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
// frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
fn unanswered(model: &Model, row: &RestRow, out: &mut Output) {
    let node = format!("node/{}", row.node);
    let at = model.entities.get(&node);
    if !row.open.is_empty() {
        out.unresolved_required(
            "FLOW013",
            Reason::UnresolvedEdge,
            &format!(
                "`{}` rests in `{}` ({}) and what the units bound under scenario {} delete is not fully known: {}. Make the call and the delete certain, or approve an `accept FLOW013` with a reason. Run `grimble explain rest {}`.",
                row.label,
                row.node,
                row.kind,
                row.erased_by.join(", "),
                row.open.join("; "),
                row.label
            ),
            &format!("{node}|rest|{}", row.label),
            at.map(site),
        );
        return;
    }
    out.fire(
        "FLOW013",
        Severity::Error,
        format!(
            "{}: `{}` rests in `{}` ({}) and nothing answers for it. It arrives by {}; scenario {} erases it. Delete it there in a step of that scenario that a bound unit performs with a Must SQL `DELETE` of the table named for the node, or stop the label with a `declassify` boundary on the flow, or approve an `accept FLOW013` with a reason. Run `grimble explain rest {}` and `grimble explain FLOW013`.",
            row.reason(),
            row.label,
            row.node,
            row.kind,
            row.arrives.join(", "),
            row.erased_by.join(", "),
            row.label
        ),
        &format!("{node}|rest|{}", row.label),
        at.map(site),
    );
}

/// The one `no-erasure` finding of `label`, anchored on the first flow that brings it.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn no_erasure(model: &Model, label: &str, rows: &[&RestRow], out: &mut Output) {
    let at = arrivals(model, &owed(model))
        .into_iter()
        .find(|(l, ..)| l == label)
        .map(|(_, _, f, ..)| f);
    let places: Vec<String> = rows
        .iter()
        .map(|r| format!("{} ({})", r.node, r.kind))
        .collect();
    out.fire(
        "FLOW013",
        Severity::Error,
        format!(
            "no-erasure: `{label}` rests in {} and no scenario erases it. Write `erases {label} everywhere within 30 d;` on the scenario that closes an account, or stop the label with a `declassify` boundary. Run `grimble explain rest {label}` and `grimble explain FLOW013`.",
            places.join(", ")
        ),
        &format!("model|no-erasure|{label}"),
        at.map(site),
    );
}

/// An owed label that reaches an end that resolves to no node: unknown fails closed.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn open_end(model: &Model, out: &mut Output) {
    for (label, end, f, a, b) in arrivals(model, &owed(model)) {
        if end.is_some() {
            continue;
        }
        out.unresolved_required(
            "FLOW013",
            Reason::UnresolvedEdge,
            &format!(
                "`{}` carries `{label}` to an end that resolves to no node, so where it rests is not known. Name a declared node. Run `grimble explain rest {label}`.",
                head(f, a, b)
            ),
            &format!("{}|rest-end|{label}", f.anchor),
            Some(site(f)),
        );
    }
}

/// Evaluate FLOW013.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
pub(crate) fn evaluate(model: &Model, facts: &Facts, out: &mut Output) {
    let rows = closure(model, facts);
    out.count("FLOW013", rows.len());
    open_end(model, out);
    for row in rows
        .iter()
        .filter(|r| !r.erased_by.is_empty() && r.answered_by.is_empty())
    {
        unanswered(model, row, out);
    }
    let unerased: Vec<&RestRow> = rows.iter().filter(|r| r.label == OWED).collect();
    if !unerased.is_empty() && unerased.iter().all(|r| r.erased_by.is_empty()) {
        no_erasure(model, OWED, &unerased, out);
    }
}
