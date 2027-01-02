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

/// The nodes of the model, their ranks in the declared dependency graph and whether the model is degraded.
struct Ranked {
    nodes: BTreeSet<String>,
    rank: BTreeMap<String, usize>,
    degraded: bool,
}

/// Rank the declared dependency graph: rank 0 holds the nodes that depend on no other node; a node's rank is one
/// more than the highest rank among the nodes it depends on. A node on or above a cycle has no rank.
// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
fn ranked(files: &ModelFiles) -> Ranked {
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
    Ranked {
        nodes,
        rank,
        degraded,
    }
}

/// The topological ranks of the declared dependency graph, one line per rank, then the cyclic nodes.
///
/// Rank 0 holds the nodes that depend on no other node; a node's rank is one more than the highest
/// rank among the nodes it depends on. `above` and `below` are read off these ranks.
pub fn layers(files: &ModelFiles) -> Vec<String> {
    let Ranked {
        nodes,
        rank,
        degraded,
    } = ranked(files);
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
/// crossing, the unused operands, the approval and the claims that read the flow need the binding:
/// `grimble explain flow` appends them (`crates/grimble/src/explain_flow.rs`).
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

/// What the check found for one member of a `where` claim: the input of [`claim`], read from the findings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberVerdict {
    /// The member name, `C[X, Y]`.
    pub name: String,
    /// True for a refuted member (CLAIM001), false for an undecided one (CLAIM003).
    pub refuted: bool,
    /// The anchor of the flow that breaks a refuted member, when the path has one.
    pub root: Option<String>,
    /// Why an undecided member cannot be decided.
    pub reason: String,
    /// True when an `accept` names this member.
    pub accepted: bool,
}

// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
/// The `where` sentence of the claim `name` (its full name, or a unique last segment) and the lowering of it, or `None`.
fn lower_claim(
    files: &ModelFiles,
    name: &str,
) -> Option<(String, String, String, crate::where_claim::Lowered)> {
    for root in load_roots(files) {
        let idx = Index::build(&root);
        let hits: Vec<usize> = (0..idx.entities.len())
            .filter(|&i| {
                let r = &idx.entities[i];
                r.entity.kind == EntityKind::Claim
                    && (r.full == name || r.full.rsplit('.').next() == Some(name))
            })
            .collect();
        let [i] = hits[..] else { continue };
        let rec = &idx.entities[i];
        let found = rec.entity.clauses.iter().find_map(|c| match &c.kind {
            ClauseKind::What(w @ crate::ast::ClaimWhat::Where { .. }) => Some((w, c.span)),
            _ => None,
        });
        let (w, span) = found?;
        let spec = crate::where_claim::Spec::of(w, span, &rec.ctx)?;
        let cond = spec.expr.map_or_else(
            || {
                format!(
                    "attr {} of {} {} attr {} of {}",
                    spec.key,
                    spec.lhs,
                    spec.cmp.text(),
                    spec.key,
                    spec.rhs
                )
            },
            crate::ast::WhereExpr::written,
        );
        let sentence = format!(
            "never {}{} {} {}{} where {cond}",
            spec.subject,
            spec.subject_iface
                .map_or_else(String::new, |i| format!(": {i}")),
            if matches!(w, crate::ast::ClaimWhat::Where { depends: true, .. }) {
                "depends on"
            } else {
                "flows to"
            },
            spec.object,
            spec.object_iface
                .map_or_else(String::new, |i| format!(": {i}")),
        );
        let lowered = crate::where_claim::lower(&idx, rec.file, &spec);
        return Some((rec.full.clone(), sentence, spec.key.to_owned(), lowered));
    }
    None
}

// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
/// The domain table: each node that carries the key with its value, its rank derived from the declared flows, and a
/// marker where the pinned value sits above that rank (room left on purpose).
fn domain_lines(key: &str, domain: &[crate::where_claim::Carrier], ranked: &Ranked) -> Vec<String> {
    let mut out = vec![format!(
        "domain: {} node(s) carry `attr {key}`",
        domain.len()
    )];
    for c in domain {
        let derived = ranked.rank.get(&c.full);
        let note = match (derived, c.number) {
            (None, _) => "no derived rank (on or above a cycle)".to_owned(),
            (Some(r), Some(n)) if n > f64::from(rank_u32(*r)) => {
                format!(
                    "derived rank {r}, pinned {} above it (room left on purpose)",
                    n - f64::from(rank_u32(*r))
                )
            }
            (Some(r), _) => format!("derived rank {r}"),
        };
        out.push(format!("  {}  {} = {}  ({note})", c.full, key, c.printed));
    }
    out
}

/// A rank as a `u32` (a rank is a count of nodes, far below the limit).
fn rank_u32(r: usize) -> u32 {
    u32::try_from(r).unwrap_or(u32::MAX)
}

/// `a, b, c` of at most five names, then the count.
fn names_head(names: &[&str]) -> String {
    let head = names.iter().take(5).copied().collect::<Vec<_>>().join(", ");
    if names.len() > 5 {
        format!("{head}, ... ({} in all)", names.len())
    } else {
        head
    }
}

// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
/// The verdict lines: refuted members folded by root edge, undecided members folded by reason, and the accepted ones.
fn verdict_lines(total: usize, verdicts: &[MemberVerdict]) -> Vec<String> {
    let mut by_root: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut by_reason: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for v in verdicts.iter().filter(|v| !v.accepted) {
        if v.refuted {
            by_root
                .entry(v.root.as_deref().unwrap_or("(no single edge)"))
                .or_default()
                .push(&v.name);
        } else {
            by_reason.entry(&v.reason).or_default().push(&v.name);
        }
    }
    let accepted: Vec<&str> = verdicts
        .iter()
        .filter(|v| v.accepted)
        .map(|v| v.name.as_str())
        .collect();
    let open: usize = by_root
        .values()
        .chain(by_reason.values())
        .map(Vec::len)
        .sum();
    let mut out = vec![format!(
        "members: {total}; {} hold, {} refuted or undecided, {} accepted",
        total.saturating_sub(open + accepted.len()),
        open,
        accepted.len()
    )];
    for (root, names) in &by_root {
        out.push(format!(
            "  refuted: {} by {root}: {}",
            names.len(),
            names_head(names)
        ));
    }
    for (reason, names) in &by_reason {
        out.push(format!(
            "  undecided: {} ({reason}): {}",
            names.len(),
            names_head(names)
        ));
    }
    if !accepted.is_empty() {
        out.push(format!("  accepted: {}", names_head(&accepted)));
    }
    out
}

// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
/// `grimble explain attrs [suggest]`: every declared attr key with its type, then the keys the model writes
/// that no `declare attr` names (comptime.md 3.4). Pure.
#[must_use]
pub fn attrs(files: &ModelFiles, suggest: bool) -> Vec<String> {
    crate::check::attrs_page(files, suggest)
}

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
/// `grimble explain interface [NAME]`: every interface, or one with its members, implementers and the nodes that
/// set one of its keys without implementing it (comptime.md 4.4). Pure.
#[must_use]
pub fn interface(files: &ModelFiles, name: Option<&str>) -> Vec<String> {
    crate::check::interface_page(files, name)
}

// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
/// `grimble explain claim NAME`: the domain table with derived ranks, the member count, the refuted members folded by
/// root and the undecided members folded by reason, and the approval state; `None` when no `where` claim has that name.
///
/// `verdicts` are what the check found for the members (an empty list reads as "every member holds"); `approval_pending`
/// is true when a removal of members waits for a `claim:NAME` approval. Pure: the caller reads the findings.
#[must_use]
pub fn claim(
    files: &ModelFiles,
    name: &str,
    verdicts: &[MemberVerdict],
    approval_pending: bool,
) -> Option<Vec<String>> {
    let (full, sentence, key, lowered) = lower_claim(files, name)?;
    let ranked = ranked(files);
    let mut out = vec![format!("claim {full}: {sentence}")];
    for p in &lowered.problems {
        out.push(format!("problem: {}", p.message));
    }
    out.extend(domain_lines(&key, &lowered.domain, &ranked));
    out.extend(verdict_lines(lowered.members.len(), verdicts));
    out.push(if approval_pending {
        format!("approval: a removal of members waits for a review approval of `claim:{full}`; run `grimble approve flows`")
    } else {
        format!("approval: none pending; removing a member (an attr changed or deleted, the claim deleted) needs a review approval of `claim:{full}`, adding one needs nothing")
    });
    out.push("next: `grimble explain where` is the grammar; fix a refuted member by changing the flow or the attr, or `accept RULE on C[X, Y] owner= until= because=` for one member".to_owned());
    Some(out)
}
