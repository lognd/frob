//! Claim verdicts over the declared flows (grmb-spec 4.4, language-v2.md 3.1): `never A flows to B`
//! and `A flows to B` are decided on the data graph of the flow verbs (`calls` moves data both ways,
//! `reads` from object to subject, `writes` from subject to object), `never A depends on B` on the
//! dependency graph (the subject depends on the object, whatever the verb), `bound` is decided in [`crate::bound`] from declared quantities and is Unresolved here only for a target with none.

// frob:ticket 01M4FGYHSXQXJD0JXFV2AZCED5

use std::collections::{BTreeMap, VecDeque};

use crate::ast::{EntityKind, Header, RefPath};
use crate::model::Index;

/// The verdict on one claim proposition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The proposition holds on the declared flows.
    Satisfied,
    /// The proposition fails; the message carries the witness.
    Refuted(String),
    /// The model cannot decide it; the message gives the reason.
    Unresolved(String),
}

/// Resolve `path` from `ctx` to a node record index of `idx`, if it names a node.
pub(crate) fn node_of(idx: &Index<'_>, ctx: &[String], path: &RefPath) -> Option<usize> {
    let r = idx.resolve(ctx, path)?;
    (idx.kind(r.rec) == EntityKind::Node).then_some(r.rec)
}

// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
/// Node kinds that can be out on their own (design-guarantees.md 6.2): a store, queue, cache, external or service.
const OUTAGE_KINDS: [&str; 5] = ["store", "queue", "cache", "external", "service"];

// frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
/// True when node `n` can be out alone: its `kind` is one of [`OUTAGE_KINDS`], or it is the object
/// of a declared flow. Anything else is a library linked into its callers (MDL009 `not-an-outage-unit`).
///
/// The derived `wire` or `linked` fact of the flow (language-v2.md L5) is not read here: any declared flow
/// into the node makes it a unit, which fails closed (a unit that is no unit is never silently dropped).
/// A node that `ships with` a unit is part of that unit (design-guarantees.md 8.2).
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
pub(crate) fn is_outage_unit(idx: &Index<'_>, n: usize) -> bool {
    alone_unit(idx, n) || shipmates(idx, n).into_iter().any(|m| alone_unit(idx, m))
}

/// True when node `n` can be out alone by its own kind or by a flow into it.
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn alone_unit(idx: &Index<'_>, n: usize) -> bool {
    has_outage_kind(&idx.entities[n]) || is_flow_object(idx, n)
}

/// True when the item declares a `kind` that can be out on its own ([`OUTAGE_KINDS`]).
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn has_outage_kind(rec: &crate::model::EntityRec<'_>) -> bool {
    rec.entity.clauses.iter().any(
        |c| matches!(&c.kind, crate::ast::ClauseKind::Kind(k) if OUTAGE_KINDS.contains(&k.text.as_str())),
    )
}

/// True when some declared flow has node `n` as its object.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn is_flow_object(idx: &Index<'_>, n: usize) -> bool {
    idx.entities.iter().any(|f| {
        matches!(&f.entity.header, Header::Flow { to, .. } if node_of(idx, &f.ctx, to) == Some(n))
    })
}

/// The nodes `ships with` joins to node `n`, either side having written it (the word is symmetric).
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn shipmates(idx: &Index<'_>, n: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, rec) in idx.entities.iter().enumerate() {
        for c in &rec.entity.clauses {
            let crate::ast::ClauseKind::ShipsWith(names) = &c.kind else {
                continue;
            };
            for m in names.iter().filter_map(|p| node_of(idx, &rec.ctx, p)) {
                if i == n && m != n {
                    out.push(m);
                } else if m == n && i != n {
                    out.push(i);
                }
            }
        }
    }
    out
}

/// Which graph over the declared flows a claim is decided on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Graph {
    /// Where data moves, by the verb of each flow.
    Data,
    /// Who depends on whom: the subject of a flow on its object.
    Dependency,
}

/// The shortest declared flow path from node `from` to node `to`, as flow names; `None` when none.
// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
pub(crate) fn flow_path(
    idx: &Index<'_>,
    graph: Graph,
    from: usize,
    to: usize,
) -> Option<Vec<String>> {
    flow_path_avoiding(idx, graph, (from, to), &[])
}

/// [`flow_path`] that never enters a node of `avoid`.
fn flow_path_avoiding(
    idx: &Index<'_>,
    graph: Graph,
    (from, to): (usize, usize),
    avoid: &[usize],
) -> Option<Vec<String>> {
    let mut edges: BTreeMap<usize, Vec<(usize, String)>> = BTreeMap::new();
    for rec in idx
        .entities
        .iter()
        .filter(|r| r.entity.kind == EntityKind::Flow)
    {
        if let Header::Flow {
            verb,
            from: f,
            to: t,
        } = &rec.entity.header
            && let (Some(a), Some(b)) = (node_of(idx, &rec.ctx, f), node_of(idx, &rec.ctx, t))
        {
            if graph == Graph::Dependency || verb.sends() {
                edges.entry(a).or_default().push((b, rec.full.clone()));
            }
            if graph == Graph::Data && verb.returns() {
                edges.entry(b).or_default().push((a, rec.full.clone()));
            }
        }
    }
    let mut prev: BTreeMap<usize, (usize, String)> = BTreeMap::new();
    let mut queue = VecDeque::from([from]);
    while let Some(n) = queue.pop_front() {
        if n == to && n != from {
            break;
        }
        for (next, flow) in edges.get(&n).into_iter().flatten() {
            if *next != from && !avoid.contains(next) && !prev.contains_key(next) {
                prev.insert(*next, (n, flow.clone()));
                queue.push_back(*next);
            }
        }
    }
    let mut path = Vec::new();
    let mut at = to;
    while let Some((p, flow)) = prev.get(&at) {
        path.push(flow.clone());
        at = *p;
    }
    path.reverse();
    (!path.is_empty()).then_some(path)
}

/// Decide `never a flows to b`, `a flows to b` or `never a depends on b` stated inside prefix `ctx`.
///
/// `degraded` is true when a hole or unread file may hide flows, so a missing path proves nothing.
pub fn flow_verdict(
    idx: &Index<'_>,
    ctx: &[String],
    (src, dst): (&RefPath, &RefPath),
    (reach, graph): (bool, Graph),
    degraded: bool,
) -> Verdict {
    let (sentence, verb) = match graph {
        Graph::Data => ("flows to", "flows to"),
        Graph::Dependency => ("depends on", "depends on"),
    };
    let (Some(from), Some(to)) = (node_of(idx, ctx, src), node_of(idx, ctx, dst)) else {
        return Verdict::Unresolved(format!(
            "`{} {sentence} {}`: an operand resolves to no node, so no verdict can be given",
            src.written(),
            dst.written()
        ));
    };
    let path = flow_path(idx, graph, from, to);
    let verdict = match (reach, path, degraded) {
        (false, Some(names), _) => Verdict::Refuted(format!(
            "`never {} {verb} {}` is refuted by the declared flow path {}",
            src.written(),
            dst.written(),
            names.join(" -> ")
        )),
        (_, None, true) => Verdict::Unresolved(format!(
            "no declared flow path from `{}` to `{}`, but the model has holes or unread files that may declare one",
            src.written(),
            dst.written()
        )),
        (false, None, false) | (true, Some(_), _) => Verdict::Satisfied,
        (true, None, false) => Verdict::Refuted(format!(
            "`{} {verb} {}` is refuted: no declared flow path connects them",
            src.written(),
            dst.written()
        )),
    };
    tracing::debug!(?verdict, reach, ?graph, "flow claim decided");
    verdict
}

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// A member verdict with the values the comparison read put after the claim text: "`never X depends on Y` (attr layer 7 <= 8) is
/// refuted ..." (claim-compaction.md 4.5). A message that does not begin with the claim text gets the note in front.
pub(crate) fn with_note(v: Verdict, note: &str) -> Verdict {
    let put = |m: String| match m.find("` ") {
        Some(i) if m.starts_with("`never ") => format!("{} ({note}){}", &m[..=i], &m[i + 1..]),
        _ => format!("({note}) {m}"),
    };
    match v {
        Verdict::Satisfied => Verdict::Satisfied,
        Verdict::Refuted(m) => Verdict::Refuted(put(m)),
        Verdict::Unresolved(m) => Verdict::Unresolved(put(m)),
    }
}

// frob:ticket 01MA59CRV9S54ATG0RP6FH3J64
/// Decide `a depends on b only via c, d` on the declared dependency graph, transitively.
///
/// Refuted by a path that avoids every mediator, and by no path at all (`vacuous`: write
/// `never a depends on b`). A path missing from a degraded model could bypass a mediator, so the
/// "every path passes one" verdict is Unresolved there (flows-v2.md 5.3, 6).
pub fn depends_via_verdict(
    idx: &Index<'_>,
    ctx: &[String],
    (src, dst, via): (&RefPath, &RefPath, &[RefPath]),
    degraded: bool,
) -> Verdict {
    let mediators: Vec<usize> = via.iter().filter_map(|m| node_of(idx, ctx, m)).collect();
    let (Some(from), Some(to)) = (node_of(idx, ctx, src), node_of(idx, ctx, dst)) else {
        return Verdict::Unresolved(format!(
            "`{} depends on {} only via ...`: an operand resolves to no node, so no verdict can be given",
            src.written(),
            dst.written()
        ));
    };
    if mediators.len() != via.len() {
        return Verdict::Unresolved(format!(
            "`{} depends on {} only via ...`: a mediator resolves to no node, so no verdict can be given",
            src.written(),
            dst.written()
        ));
    }
    let list = via
        .iter()
        .map(RefPath::written)
        .collect::<Vec<_>>()
        .join(", ");
    let verdict = if let Some(names) =
        flow_path_avoiding(idx, Graph::Dependency, (from, to), &mediators)
    {
        Verdict::Refuted(format!(
            "`{} depends on {} only via {list}` is refuted by the declared flow path {}, which passes no mediator",
            src.written(),
            dst.written(),
            names.join(" -> ")
        ))
    } else if flow_path(idx, Graph::Dependency, from, to).is_none() {
        if degraded {
            Verdict::Unresolved(format!(
                "no declared flow path from `{}` to `{}`, but the model has holes or unread files that may declare one",
                src.written(),
                dst.written()
            ))
        } else {
            Verdict::Refuted(format!(
                "`{} depends on {} only via {list}` is vacuous: no declared flow path connects them; write `never {} depends on {};`",
                src.written(),
                dst.written(),
                src.written(),
                dst.written()
            ))
        }
    } else if degraded {
        Verdict::Unresolved(format!(
            "every declared path from `{}` to `{}` passes {list}, but the model has holes or unread files that may declare another",
            src.written(),
            dst.written()
        ))
    } else {
        Verdict::Satisfied
    };
    tracing::debug!(?verdict, "depends-only-via claim decided");
    verdict
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
/// Decide `bound METRIC TARGET <= Q` for a target that carries no declared quantity (a node, or a
/// name that resolves to nothing): Unresolved, saying what to bound instead.
pub fn bound_verdict(metric: &str, target: &RefPath) -> Verdict {
    Verdict::Unresolved(format!(
        "`bound {metric} {t}`: `{t}` is not a flow or a scenario, so it declares no {metric} to compare with the limit. Bound a flow or a scenario that declares its quantity (`attr delay = ...;` for latency)",
        t = target.written()
    ))
}

// frob:ticket 01MA5DR08428SVB225X3K8SCFH
/// One declared flow as `(subject node, verb, object node)`, the names the claim is measured on.
pub type FlowTriple<'a> = (&'a str, crate::ast::FlowVerb, &'a str);

/// The distinct node names a count budget measures for `node` over the declared `flows`
/// (flows-v2.md 5.4, design-guarantees.md DG9): `fan_out` the objects of flows it is the subject of,
/// `fan_in` the subjects of flows it is the object of, `writers` the subjects whose flow moves data
/// to it (`writes` and `calls`). `None` for any other metric (`units_used` reads the crossing).
pub fn count_names<'a>(
    metric: &str,
    node: &str,
    flows: &[FlowTriple<'a>],
) -> Option<std::collections::BTreeSet<&'a str>> {
    let pick =
        |keep: &dyn Fn(&FlowTriple<'a>) -> Option<&'a str>| flows.iter().filter_map(keep).collect();
    match metric {
        "fan_out" => Some(pick(&|&(a, _, b)| (a == node && b != node).then_some(b))),
        "fan_in" => Some(pick(&|&(a, _, b)| (b == node && a != node).then_some(a))),
        "writers" => Some(pick(&|&(a, v, b)| {
            (b == node && a != node && v.sends()).then_some(a)
        })),
        _ => None,
    }
}

/// The whole-number limit of a count budget, or `None` for a limit that is not a plain count.
pub fn count_limit(limit: &crate::ast::Quantity) -> Option<u64> {
    limit
        .unit
        .is_empty()
        .then(|| limit.number.parse().ok())
        .flatten()
}

/// Decide a statement-form `assumed`: the model cannot decide it, so with no evidence it is Unresolved
/// ("attested by OWNER, no evidence") whatever its `proof`, never satisfied by say-so.
///
/// With evidence the kernel assigns the verdict (G03), so the model raises nothing.
pub fn assumed_statement_verdict(owner: Option<&str>, has_evidence: bool) -> Verdict {
    if has_evidence {
        return Verdict::Satisfied;
    }
    let verdict = Verdict::Unresolved(format!(
        "attested by {}, no evidence",
        owner.unwrap_or("an unnamed owner")
    ));
    tracing::debug!(?owner, "assumed statement has no evidence");
    verdict
}
