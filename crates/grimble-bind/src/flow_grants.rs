//! Grants on flows (language-v2.md 8, slice L10; cohesion.md R2 and R4).
//!
//! A grant whose object is another declared node is written on the flow that joins the two nodes,
//! so the permission and the dependency are one line. Three rules read the join:
//!
//! - FLOW011 `flow-data-against-verb` (reason `op-against-verb`): a grant on a flow whose operation
//!   class does not fit the verb: a `reads` flow whose grant can change state, a `writes` flow whose
//!   grants only read. A grant whose atom no registry names is Unresolved, never clean.
//! - FLOW019 `grant-off-flow` (the design's X2): a node-level `may` whose slot names a declared node.
//!   A slot that is a wildcard able to name a declared node is Unresolved (CAP008 shape), never an
//!   error that no node is named.
//! - FLOW020 `offer-outside-surface` (the design's X3): `offers ATOM via U` where `U` is outside the
//!   node's own `surface`.

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG

use std::collections::BTreeSet;

use gob_rules::Severity;
use grimble_model::ast::{EntityKind, FlowVerb};

use crate::eval::{Cx, Output};
use crate::model::{Entity, Grant, Model};
use crate::types::Reason;

/// The slots whose value is the object of the grant: the program a spawn runs, the host a
/// connection reaches, the table a statement touches.
const OBJECT_SLOTS: [&str; 3] = ["program", "host", "table"];

/// The atoms that only read state.
const READ_ONLY: [&str; 4] = ["fs.read", "env.read", "db.query", "store.read"];

/// What a grant lets its holder do to the object.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    /// The atom, or a child of it, can change state.
    Writes,
    /// Every member of the atom's family only reads.
    Reads,
    /// Neither: the atom has no read or write meaning (`log`, `clock`).
    Neither,
    /// No registry names the atom (a pack atom): its class is unknown.
    Unknown,
}

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
fn op_of(atom: &str) -> Op {
    let family = gob_ir::registry::family(atom);
    if family.is_empty() {
        return if crate::caps::may_change_state(atom) {
            Op::Writes
        } else {
            Op::Unknown
        };
    }
    if family.iter().any(|a| crate::caps::may_change_state(a)) {
        Op::Writes
    } else if family.iter().all(|a| READ_ONLY.contains(a)) {
        Op::Reads
    } else {
        Op::Neither
    }
}

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
pub(crate) fn node_name(anchor: &str) -> &str {
    anchor.strip_prefix("node/").unwrap_or(anchor)
}

/// The flows with a verb that fixes a direction and a grant written under them.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
fn granted_flows(model: &Model) -> impl Iterator<Item = &Entity> {
    model.entities.values().filter(|e| {
        e.kind == EntityKind::Flow
            && !e.grants.is_empty()
            && matches!(e.verb, Some(FlowVerb::Reads | FlowVerb::Writes))
    })
}

/// The node-level grants a node writes itself: not from a policy, not from a flow.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
fn own_grants(n: &Entity) -> impl Iterator<Item = &Grant> {
    n.grants
        .iter()
        .filter(|g| g.via_policy.is_none() && g.via_flow.is_none())
}

/// Why FLOW011 has no subject, or `None` when a `reads` or `writes` flow writes a grant.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
pub fn flow011_inapplicable(model: &Model) -> Option<&'static str> {
    let any =
        granted_flows(model).next().is_some() || crate::flow_sig::sig_flows(model).next().is_some();
    (!any).then_some("no flow writes a `may`, a `writes` verb or a contract")
}

/// Why FLOW019 has no subject, or `None` when a node writes a grant with a named slot.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
pub fn flow019_inapplicable(model: &Model) -> Option<&'static str> {
    let any = model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
        .any(|n| own_grants(n).any(|g| !g.slots.is_empty()));
    (!any).then_some("no node writes a `may` with a named slot")
}

/// Why FLOW020 has no subject, or `None` when a node has a `surface` and an `offers ... via`.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
pub fn flow020_inapplicable(model: &Model) -> Option<&'static str> {
    let any = model
        .entities
        .values()
        .any(|n| n.kind == EntityKind::Node && !n.providers.is_empty() && !n.surface.is_empty());
    (!any).then_some("no node writes both a `surface` and an `offers ... via`")
}

/// Evaluate FLOW011, FLOW019 and FLOW020.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
pub(crate) fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    op_against_verb(cx.model, out);
    grant_off_flow(cx.model, out);
    offer_outside_surface(cx, out);
    crate::flow_sig::evaluate(cx, out);
    crate::flow_double::evaluate(cx, out);
}

/// The written form of a flow for messages: `A reads B`.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
pub(crate) fn head(f: &Entity) -> String {
    let (a, b) = match &f.ends {
        Some((Some(a), Some(b))) => (node_name(a), node_name(b)),
        _ => ("?", "?"),
    };
    format!("{a} {} {b}", f.verb.map_or("calls", FlowVerb::keyword))
}

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
fn op_against_verb(model: &Model, out: &mut Output) {
    for f in granted_flows(model) {
        out.count("FLOW011", 1);
        let site = Some((f.file.as_str(), (f.span.start, f.span.end)));
        let ops: Vec<(&Grant, Op)> = f.grants.iter().map(|g| (g, op_of(&g.atom))).collect();
        for (g, _) in ops.iter().filter(|(_, o)| *o == Op::Unknown) {
            out.unresolved_required(
                "FLOW011",
                Reason::UnresolvedArgument,
                &format!(
                    "`{}`: the operation class of `may {}` is unknown (no registry names the atom), so it cannot be checked against the verb",
                    head(f),
                    g.written
                ),
                &f.anchor,
                site,
            );
        }
        let verb = f.verb;
        if verb == Some(FlowVerb::Reads)
            && let Some((g, _)) = ops.iter().find(|(_, o)| *o == Op::Writes)
        {
            out.fire(
                "FLOW011",
                Severity::Error,
                format!(
                    "op-against-verb: `{}` only reads, but `may {}` can change state. Narrow the grant to a read atom, or write the flow with `writes` or `calls`",
                    head(f),
                    g.written
                ),
                &f.anchor,
                site,
            );
        } else if verb == Some(FlowVerb::Writes) && ops.iter().all(|(_, o)| *o == Op::Reads) {
            out.fire(
                "FLOW011",
                Severity::Error,
                format!(
                    "op-against-verb: `{}` writes, but every grant under it only reads (`may {}`). Grant the write the flow performs, or write the flow with `reads`",
                    head(f),
                    ops[0].0.written
                ),
                &f.anchor,
                site,
            );
        }
    }
}

/// True when `text` is a glob (`*` or `?`) that matches `name`.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
fn glob_matches(text: &str, name: &str) -> bool {
    fn go(p: &[u8], s: &[u8]) -> bool {
        match p.split_first() {
            None => s.is_empty(),
            Some((b'*', rest)) => (0..=s.len()).any(|i| go(rest, &s[i..])),
            Some((b'?', rest)) => !s.is_empty() && go(rest, &s[1..]),
            Some((c, rest)) => s.first() == Some(c) && go(rest, &s[1..]),
        }
    }
    go(text.as_bytes(), name.as_bytes())
}

/// Every declared node name: the full path, its last segment and its `key` (A8).
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
fn node_names(model: &Model) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for n in model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
    {
        let full = node_name(&n.anchor);
        names.insert(full.to_owned());
        names.insert(full.rsplit('.').next().unwrap_or(full).to_owned());
        if let Some(k) = &n.key {
            names.insert(k.clone());
        }
    }
    names
}

/// The flow a node-level grant belongs in: an existing flow from `node` to `object`, else a new one.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn route(model: &Model, node: &Entity, object: &str, grant: &Grant) -> String {
    if let Some(f) = flow_between(model, node, object) {
        return format!(
            "write it in flow `{}`: `may {}` belongs under it",
            head(f),
            grant.written
        );
    }
    let from = node_name(&node.anchor);
    let verb = if crate::caps::may_change_state(&grant.atom) {
        "writes"
    } else {
        "reads"
    };
    format!(
        "declare `flow NAME : {from} {verb} {object} {{ may {}; }}` and move the grant there",
        grant.written
    )
}

/// An existing flow from `node` to the node named `object`.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn flow_between<'m>(model: &'m Model, node: &Entity, object: &str) -> Option<&'m Entity> {
    model.entities.values().find(|f| {
        f.kind == EntityKind::Flow
            && matches!(&f.ends, Some((Some(a), Some(b)))
                if *a == node.anchor && node_name(b).rsplit('.').next() == Some(object))
    })
}

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
fn grant_off_flow(model: &Model, out: &mut Output) {
    let names = node_names(model);
    for n in model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
    {
        for g in own_grants(n) {
            let site = Some((g.file.as_str(), (g.span.start, g.span.end)));
            for (slot, value) in g
                .slots
                .iter()
                .filter(|(s, _)| OBJECT_SLOTS.contains(&s.as_str()))
            {
                out.count("FLOW019", 1);
                if names.contains(value) {
                    out.fire(
                        "FLOW019",
                        Severity::Error,
                        format!(
                            "`{}` grants `may {}` with `{slot}=\"{value}\"`, a declared node: the grant belongs on the flow. {}",
                            node_name(&n.anchor),
                            g.written,
                            route(model, n, value, g)
                        ),
                        &n.anchor,
                        site,
                    );
                } else if value.contains(['*', '?']) && names.iter().any(|x| glob_matches(value, x))
                {
                    out.unresolved_required(
                        "FLOW019",
                        Reason::UnresolvedArgument,
                        &format!(
                            "`{}`: `may {}` has `{slot}=\"{value}\"`, which could name a declared node, so it cannot be told from a grant on a flow. Name the slot, or write the flow",
                            node_name(&n.anchor),
                            g.written
                        ),
                        &n.anchor,
                        site,
                    );
                }
            }
        }
    }
}

/// True when a symbol qualifier is a pattern, not a name.
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
fn is_pattern(qual: &str) -> bool {
    qual.contains(['*', '?', '['])
}

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
fn offer_outside_surface(cx: &Cx<'_>, out: &mut Output) {
    for n in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.surface.is_empty())
    {
        for p in &n.providers {
            out.count("FLOW020", 1);
            let site = Some((p.file.as_str(), (p.span.start, p.span.end)));
            let files = gob_walk::select_files(&p.via, &cx.code.walk);
            let quals = gob_walk::selector_symbols(&p.via);
            let mut outside: Option<String> = None;
            let mut unsure = false;
            for f in &files {
                let covers = |qual: &[String]| {
                    n.surface
                        .iter()
                        .any(|s| gob_walk::selects_unit_or_enclosing(s, &f.path, qual))
                };
                if quals.is_empty() {
                    if !covers(&[]) {
                        outside.get_or_insert_with(|| f.path.clone());
                    }
                    continue;
                }
                for q in &quals {
                    let segs: Vec<String> = q.split("::").map(str::to_owned).collect();
                    if covers(&segs) {
                        continue;
                    }
                    if is_pattern(q) {
                        unsure = true;
                    } else {
                        outside.get_or_insert_with(|| format!("{}::{q}", f.path));
                    }
                }
            }
            let surface = n.seam_text.surface.join(", ");
            if let Some(unit) = outside {
                out.fire(
                    "FLOW020",
                    Severity::Error,
                    format!(
                        "`{}` offers `{}` via `{}`, but `{unit}` is outside its `surface` ({surface}). Move the provider into the surface, or widen the `surface`",
                        node_name(&n.anchor),
                        p.atom,
                        p.via_text
                    ),
                    &n.anchor,
                    site,
                );
            } else if unsure {
                out.unresolved_required(
                    "FLOW020",
                    Reason::UnseenRemainder,
                    &format!(
                        "`{}` offers `{}` via `{}`, a pattern that may reach units outside its `surface` ({surface}); name the provider",
                        node_name(&n.anchor),
                        p.atom,
                        p.via_text
                    ),
                    &n.anchor,
                    site,
                );
            }
        }
    }
}
