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
//! - `backup-outlives`: the node offers `retention(backup)` longer than the erasing scenario's window.
//! - `queue-replays`: a `queue` node offers a `retention` longer than that window.
//! - `unmodelled-sink`: the label arrives at a node that is no `store`, `queue`, `cache` or
//!   `external` but holds an `fs.write` or `log` grant, so it keeps in a place the model does not
//!   name (design-guarantees.md 7.2: an unmodelled sink keeps, fail closed).
//!
//! Two more answers besides `erased`:
//!
//! - `held`: an `exempt FLOW013` written in the node or `on` it, with `owner=` and `because=`. A
//!   legal hold is permanent, so an `accept` is not the same thing (DF 4.2). It answers every label
//!   at the node and is named in `explain rest`.
//! - `expires`: the node offers `retention = Q` no longer than the window of the erasing scenario
//!   (and `retention(backup)` no longer either). Nothing reads the infrastructure config that
//!   enforces the offer yet (GUAR003 waits for distributed-stacks D5), so an offer within the
//!   window is a required Unresolved, never a pass; unknown fails closed.
//!
//! The `erased` answer (slice L16) is a Must SQL `DELETE` or `TRUNCATE` of the table named like the
//! node, in a unit that a Must-bound impl of a step the erasing scenario uses reaches over Must calls
//! (`plan::erase_facts`). An open summary is a required Unresolved. An external acknowledgement
//! needs `assumed` on a node, which is not built; the exit for such a node is `held` or an approved
//! `accept FLOW013`. A flow that carries an owed label to a node that does not resolve is a
//! required Unresolved. A file removal (`os.remove`, `shutil.rmtree`, `Path.unlink`, `fs::remove_file`, ..) in a
//! bound unit ties to no node, so it leaves the summary open (a required Unresolved) and never answers.
//!
//! Not built: PLAN065 and PLAN016 for `erases`, and the config read behind `expires`.

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG

use std::collections::{BTreeMap, BTreeSet};

use std::cmp::Ordering;

use gob_rules::Severity;
use grimble_model::ast::{EntityKind, FlowVerb, Quantity};
use grimble_model::span::Span;
use grimble_model::text::quantity_text;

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
    /// The legal hold that answers the node: `owner` and `because` of its `exempt FLOW013`.
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    pub held: Option<String>,
    /// The node holds no modelled sink but an `fs.write` or `log` grant: the label keeps there unseen.
    pub sink: bool,
    /// What the node's offered retention says against the strictest erasing window.
    pub expiry: Expiry,
}

/// What a node's offered `retention` says about an erasing window (language-v2 L15).
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Expiry {
    /// No offer applies: no retention is offered or no scenario erases the label.
    #[default]
    None,
    /// The offer is within the window but nothing reads the config that enforces it.
    Unbacked(String),
    /// The primary offer is within the window and the backup offer is not.
    BackupOutlives(String),
    /// A queue offers a retention longer than the window.
    Replays(String),
    /// A non-queue node offers a retention longer than the window.
    Exceeds(String),
    /// An offer or a window that does not compare (another dimension, an overflow, an unknown unit).
    Unknown(String),
}

impl RestRow {
    /// The reason FLOW013 gives for this row, or `no-erasure` when no scenario erases the label.
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    pub fn reason(&self) -> &'static str {
        if !self.answered_by.is_empty() {
            "erased"
        } else if self.held.is_some() {
            "held"
        } else if self.erased_by.is_empty() {
            "no-erasure"
        } else if matches!(self.expiry, Expiry::BackupOutlives(_)) {
            "backup-outlives"
        } else if matches!(self.expiry, Expiry::Replays(_)) {
            "queue-replays"
        } else if self.sink {
            "unmodelled-sink"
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
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    fn answer(&self) -> String {
        if !self.answered_by.is_empty() {
            format!(
                "erased (a Must delete of `{}` in a unit bound under {})",
                self.node,
                self.answered_by.join(", ")
            )
        } else if let Some(h) = &self.held {
            format!("held ({h})")
        } else if !self.open.is_empty() {
            format!("open ({})", self.open.join("; "))
        } else if let Expiry::Unbacked(w) | Expiry::Unknown(w) = &self.expiry {
            format!("open ({w})")
        } else {
            match &self.expiry {
                Expiry::BackupOutlives(w) | Expiry::Replays(w) | Expiry::Exceeds(w) => {
                    format!("none ({}: {w})", self.reason())
                }
                _ => format!("none ({})", self.reason()),
            }
        }
    }
}

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn bare(anchor: &str) -> &str {
    anchor.split_once('/').map_or(anchor, |(_, n)| n)
}

/// The label that arrives for the `word` direction of `f` after any `declassify` boundary on it
/// (one written `for` the other direction does not apply).
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
// frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
fn arriving<'e>(f: &'e Entity, word: &str, label: &'e str) -> &'e str {
    f.declassified
        .iter()
        .find(|(from, _, part)| from == label && part.as_deref().is_none_or(|p| p == word))
        .map_or(label, |(_, to, _)| to.as_str())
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
            let label = arriving(f, d.word, &d.label);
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
        let sink = !node
            .node_kind
            .as_deref()
            .is_some_and(|k| KEEPS.contains(&k))
            && sinks(node);
        let Some(kind) = node
            .node_kind
            .as_deref()
            .filter(|k| sink || KEEPS.contains(k))
            .or_else(|| sink.then_some("node"))
        else {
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
                held: node.holds.first().map(|h| {
                    format!(
                        "legal hold, exempt FLOW013, owner {}: {}",
                        h.owner, h.because
                    )
                }),
                sink,
                expiry: Expiry::None,
            });
        row.arrives.push(head(f, a, b));
    }
    let mut rows: Vec<RestRow> = rows.into_values().collect();
    for row in &mut rows {
        apply_facts(row, facts);
        row.expiry = expiry(model, row);
    }
    rows
}

/// True when the node holds a grant that writes somewhere the model does not name.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn sinks(node: &Entity) -> bool {
    node.grants
        .iter()
        .any(|g| matches!(g.atom.as_str(), "fs" | "fs.write" | "log" | "log.write"))
}

/// The quantity written as `30 d`, `30d` or `30`.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn parse_quantity(text: &str) -> Quantity {
    let split = text
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(text.len());
    Quantity {
        number: text[..split].to_owned(),
        unit: text[split..].trim().to_owned(),
        span: Span::default(),
    }
}

/// Compare two retention-like quantities: `Some(Ordering)` or `None` when they do not compare.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn compare(a: &Quantity, b: &Quantity) -> Option<Ordering> {
    let table = grimble_model::units::builtin();
    a.to_base(table).ok()?.compare(&b.to_base(table).ok()?)
}

/// The node's offered `retention` and `retention(backup)`.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn offers(node: &Entity) -> (Option<&Quantity>, Option<&Quantity>) {
    (node.retention.0.as_ref(), node.retention.1.as_ref())
}

/// What the node's offered retention says about the strictest window of the scenarios that erase the row's label.
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn expiry(model: &Model, row: &RestRow) -> Expiry {
    let Some(node) = model.entities.get(&format!("node/{}", row.node)) else {
        return Expiry::None;
    };
    let (primary, backup) = offers(node);
    if row.erased_by.is_empty() || (primary.is_none() && backup.is_none()) {
        return Expiry::None;
    }
    let mut window: Option<Quantity> = None;
    for p in model.plan.iter().filter(|p| p.node.kind == "scenario") {
        for (label, w) in &p.node.erases {
            if *label != row.label {
                continue;
            }
            let q = parse_quantity(w);
            window = match window {
                Some(cur) if compare(&q, &cur) != Some(Ordering::Less) => Some(cur),
                _ => Some(q),
            };
        }
    }
    let Some(window) = window else {
        return Expiry::None;
    };
    let w = quantity_text(&window);
    let judge = |offer: &Quantity| compare(offer, &window);
    if let Some(b) = backup {
        match judge(b) {
            Some(Ordering::Greater) => {
                return Expiry::BackupOutlives(format!(
                    "`{}` offers retention(backup) = {}, longer than the erasing window {w}",
                    row.node,
                    quantity_text(b)
                ));
            }
            None => return Expiry::Unknown(not_comparable(&row.node, b, &w)),
            Some(_) => {}
        }
    }
    let Some(p) = primary else {
        return Expiry::None;
    };
    match judge(p) {
        Some(Ordering::Greater) if row.kind == "queue" => Expiry::Replays(format!(
            "`{}` offers retention = {}, longer than the erasing window {w}, so it replays",
            row.node,
            quantity_text(p)
        )),
        Some(Ordering::Greater) => Expiry::Exceeds(format!(
            "`{}` offers retention = {}, longer than the erasing window {w}",
            row.node,
            quantity_text(p)
        )),
        Some(_) => Expiry::Unbacked(format!(
            "`{}` offers retention = {} within the erasing window {w}, but nothing reads the infrastructure config that enforces it (GUAR003, distributed-stacks D5, is not built), so the offer is not a pass",
            row.node,
            quantity_text(p)
        )),
        None => Expiry::Unknown(not_comparable(&row.node, p, &w)),
    }
}

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
fn not_comparable(node: &str, offer: &Quantity, window: &str) -> String {
    format!(
        "`{node}` offers retention {} that does not compare with the erasing window {window}",
        quantity_text(offer)
    )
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
    if let Expiry::Unbacked(why) | Expiry::Unknown(why) = &row.expiry {
        out.unresolved_required(
            "FLOW013",
            Reason::ConfigOpaque,
            &format!(
                "`{}` rests in `{}` ({}) and the node offers an expiry that is not verified: {why}. Delete the label in a bound step, or hold it with `exempt FLOW013 owner=ID because=\"...\"` on the node, or approve an `accept FLOW013` with a reason. Run `grimble explain rest {}`.",
                row.label, row.node, row.kind, row.label
            ),
            &format!("{node}|rest|{}", row.label),
            at.map(site),
        );
        return;
    }
    let detail = match &row.expiry {
        Expiry::BackupOutlives(w) | Expiry::Replays(w) | Expiry::Exceeds(w) => format!(" ({w})"),
        _ if row.sink => " (it holds an `fs.write` or `log` grant and no sink node is modelled for it; model the sink as a `store` or `external` node)".to_owned(),
        _ => String::new(),
    };
    out.fire(
        "FLOW013",
        Severity::Error,
        format!(
            "{}: `{}` rests in `{}` ({}) and nothing answers for it{detail}. It arrives by {}; scenario {} erases it. Delete it there in a step of that scenario that a bound unit performs with a Must SQL `DELETE` of the table named for the node, or hold it with `exempt FLOW013 owner=ID because=\"...\"` on the node, or stop the label with a `declassify` boundary on the flow, or approve an `accept FLOW013` with a reason. Run `grimble explain rest {}` and `grimble explain FLOW013`.",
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
        .filter(|r| !r.erased_by.is_empty() && r.answered_by.is_empty() && r.held.is_none())
    {
        unanswered(model, row, out);
    }
    let unerased: Vec<&RestRow> = rows
        .iter()
        .filter(|r| r.label == OWED && r.held.is_none())
        .collect();
    if !unerased.is_empty() && unerased.iter().all(|r| r.erased_by.is_empty()) {
        no_erasure(model, OWED, &unerased, out);
    }
}
