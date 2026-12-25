//! Wire contracts and `ships with` (design-guarantees.md 8, language-v2.md slice L13).
//!
//! A flow whose object owns no code (`kind store`, `queue`, `cache` or `external`) is a **wire** flow:
//! the object can be absent, older, newer, or someone else's. Three readings follow:
//!
//! - FLOW014 `flow-wire-uncontracted`: a `sends` or `returns` direction of a wire flow names no
//!   `contract` (`no-contract`), names one with no `compat` or `compat=none` (`no-compat`), or is
//!   persisted (the object is a `store`, `queue` or `cache`) and its contract is `compat=forward`
//!   only (`persisted-needs-backward`: old data outlives every deploy). A non-persisted wire flow
//!   between two nodes that `ships with` each other owes none of this; a persisted flow is never
//!   exempt, because last month's message is still in the queue.
//! - FLOW016 `flow-ships-unbacked`: every `ships with` pair is Unresolved and required until a config
//!   row shows one deployable for both nodes. The one reader built (distributed-stacks D5) is the
//!   image: both nodes' `config` clauses select the same Dockerfile (`Dockerfile*`, `*.Dockerfile`,
//!   `Containerfile*`) that exists exactly, so one image serves both and the pair is backed. Anything
//!   else stays Unresolved; the exit is an approved `accept`.
//! - FLOW008 reason `ships`: a pair with no declared flow joining it is a pointless `ships with`. A
//!   pair whose flows are not decided wire is Unresolved, never slack.
//!
//! The data-class half of the wire fact (an `http`, `rpc`, `queue`, `db` or `spawn` link between two
//! nodes that own code, LK K1) is not read: such a flow is `wire (unresolved)` and no rule here
//! judges it, so an unknown is never a finding and never a pass.

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP

use std::collections::BTreeMap;

use gob_rules::Severity;
use grimble_model::ast::{EntityKind, FlowVerb};

use crate::eval::{Cx, Output};
use crate::model::{Entity, Model};
use crate::types::Reason;

/// The node kinds whose object owns no code, so a flow into one is wire.
const CODELESS: [&str; 4] = ["store", "queue", "cache", "external"];

/// The node kinds that keep what is written to them past a deploy.
const PERSISTED: [&str; 3] = ["store", "queue", "cache"];

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn name(anchor: &str) -> &str {
    anchor.strip_prefix("node/").unwrap_or(anchor)
}

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn kind_in(n: &Entity, kinds: &[&str]) -> bool {
    n.node_kind.as_deref().is_some_and(|k| kinds.contains(&k))
}

/// The object of a flow with both ends resolved to declared nodes: `(flow, subject, object)`.
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
pub(crate) fn wire_flows(model: &Model) -> impl Iterator<Item = (&Entity, &str, &Entity)> {
    model.entities.values().filter_map(|f| {
        if f.kind != EntityKind::Flow {
            return None;
        }
        let Some((Some(a), Some(b))) = &f.ends else {
            return None;
        };
        let object = model.entities.get(b)?;
        kind_in(object, &CODELESS).then_some((f, a.as_str(), object))
    })
}

/// Every `ships with` pair once, as `(low, high)` anchors, with the node that wrote it first.
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn pairs(model: &Model) -> BTreeMap<(String, String), &Entity> {
    let mut out: BTreeMap<(String, String), &Entity> = BTreeMap::new();
    for n in model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
    {
        for other in n.ships_with.iter().filter_map(|(_, a)| a.as_ref()) {
            if *other == n.anchor {
                continue;
            }
            let key = if n.anchor < *other {
                (n.anchor.clone(), other.clone())
            } else {
                (other.clone(), n.anchor.clone())
            };
            out.entry(key).or_insert(n);
        }
    }
    out
}

/// Why FLOW014 has no subject, or `None` when a flow ends at a node that owns no code.
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
// frob:ticket 01MAP70PQPAE142317S0H7YXF5
pub fn flow014_inapplicable(model: &Model) -> Option<&'static str> {
    if wire_flows(model).next().is_some() {
        return None;
    }
    Some(if model.unapproved.is_empty() {
        "no flow ends at a store, queue, cache or external node"
    } else {
        "no approved flow ends at a store, queue, cache or external node: a new or widened flow with no live `flow` approval is judged absent, so its wire is not read (run `grimble approve flows --review --reason \"...\"`)"
    })
}

/// True when a flow between the two nodes is judged absent for want of a `flow` approval.
// frob:ticket 01MAP70PQPAE142317S0H7YXF5
fn is_unapproved(model: &Model, a: &str, b: &str) -> bool {
    let key = |x: &str, y: &str| (x.to_owned(), y.to_owned());
    model.unapproved.contains_key(&key(a, b)) || model.unapproved.contains_key(&key(b, a))
}

/// The tail of the FLOW008 message for a `ships with` pair that no flow joins.
// frob:ticket 01MAP70PQPAE142317S0H7YXF5
fn no_flow_tail(model: &Model, a: &str, b: &str) -> &'static str {
    if is_unapproved(model, a, b) {
        "a flow joins them but has no live `flow` approval, so it is judged absent (run `grimble approve flows --review --reason \"...\"`), and until then no wire is read for the word to remove"
    } else {
        "no flow joins them, so there is no wire for the word to remove: delete the `ships with`"
    }
}

/// Why FLOW016 has no subject, or `None` when a node writes `ships with`.
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
pub fn flow016_inapplicable(model: &Model) -> Option<&'static str> {
    pairs(model)
        .is_empty()
        .then_some("no node writes `ships with`")
}

/// Evaluate FLOW014, FLOW016 and the `ships` reason of FLOW008.
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
pub(crate) fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    let model = cx.model;
    let pairs = pairs(model);
    uncontracted(model, &pairs, out);
    unbacked(cx, &pairs, out);
    pointless(model, &pairs, out);
}

/// The written form of a flow for messages: `a writes b`.
// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn head(f: &Entity, a: &str, b: &Entity) -> String {
    format!(
        "{} {} {}",
        name(a),
        f.verb.map_or("calls", FlowVerb::keyword),
        name(&b.anchor)
    )
}

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn uncontracted(model: &Model, pairs: &BTreeMap<(String, String), &Entity>, out: &mut Output) {
    for (f, a, object) in wire_flows(model) {
        let persisted = kind_in(object, &PERSISTED);
        let key = if a < object.anchor.as_str() {
            (a.to_owned(), object.anchor.clone())
        } else {
            (object.anchor.clone(), a.to_owned())
        };
        let shipped = pairs.contains_key(&key);
        let site = Some((f.file.as_str(), (f.span.start, f.span.end)));
        for d in &f.directions {
            out.count("FLOW014", 1);
            if shipped && !persisted {
                continue;
            }
            let what = format!(
                "`{}` ({}wire): `{} {}`",
                head(f, a, object),
                if persisted { "persisted " } else { "" },
                d.word,
                d.label
            );
            let anchor = format!("{}|wire|{}", f.anchor, d.word);
            let fire = |out: &mut Output, why: &str, fix: &str| {
                out.fire(
                    "FLOW014",
                    Severity::Error,
                    format!("{why}: {what} {fix} See `grimble explain FLOW014`."),
                    &anchor,
                    site,
                );
            };
            let Some(written) = &d.contract else {
                fire(
                    out,
                    "no-contract",
                    &format!(
                        "names no contract, and the two ends are deployed apart. Write `{} {} contract NAME;` and declare `contract NAME {{ shape \"...\"; versioning(scheme=semver, current=\"1.0.0\", compat=backward); }}`.",
                        d.word, d.label
                    ),
                );
                continue;
            };
            let Some(contract) = d.contract_anchor.as_ref() else {
                // the name resolves to no contract: MDL006 says so; nothing is known about its compat
                tracing::debug!(flow = %f.anchor, %written, "wire contract does not resolve; skipped");
                continue;
            };
            let compat = model
                .entities
                .get(contract)
                .and_then(|c| c.compat.as_deref());
            let bare = contract.strip_prefix("contract/").unwrap_or(contract);
            match compat {
                None | Some("none") => fire(
                    out,
                    "no-compat",
                    &format!(
                        "names contract `{bare}`, which promises no compatibility. Add `versioning(scheme=semver, current=\"1.0.0\", compat=backward);` to `{bare}`."
                    ),
                ),
                Some("forward") if persisted => fire(
                    out,
                    "persisted-needs-backward",
                    &format!(
                        "names contract `{bare}` with `compat=forward` only, and what is written here outlives every deploy, so a new reader must read old data. Use `compat=backward` or `compat=full`."
                    ),
                ),
                Some(_) => {}
            }
        }
    }
}

/// The Dockerfiles a node's `config` clause selects exactly (a Must match that is readable).
// frob:ticket 01MADV44YGJ67HMJPW5BDTXQTQ
fn images(cx: &Cx<'_>, node: &Entity) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for sel in &node.config {
        for m in gob_walk::select_files(sel, &cx.code.walk) {
            let base = m
                .path
                .rsplit('/')
                .next()
                .unwrap_or(&m.path)
                .to_ascii_lowercase();
            let is_image = base.starts_with("dockerfile")
                || base.ends_with(".dockerfile")
                || base.starts_with("containerfile");
            if is_image && m.status == gob_walk::MatchStatus::Must {
                out.insert(m.path);
            }
        }
    }
    out
}

/// True when both nodes' `config` clauses select one same Dockerfile: one image serves both.
// frob:ticket 01MADV44YGJ67HMJPW5BDTXQTQ
fn shared_image(cx: &Cx<'_>, a: &str, b: &str) -> bool {
    let (Some(na), Some(nb)) = (cx.model.entities.get(a), cx.model.entities.get(b)) else {
        return false;
    };
    let ia = images(cx, na);
    images(cx, nb).iter().any(|p| ia.contains(p))
}

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn unbacked(cx: &Cx<'_>, pairs: &BTreeMap<(String, String), &Entity>, out: &mut Output) {
    for ((a, b), writer) in pairs {
        out.count("FLOW016", 1);
        if shared_image(cx, a, b) {
            continue;
        }
        out.unresolved_required(
            "FLOW016",
            Reason::UnseenRemainder,
            &format!(
                "`{}` ships with `{}`, and no config row shows one deployable for both (the config reader sees no Dockerfile that both name in `config`). Show it in config, or approve an `accept FLOW016` with `reason=config-opaque`. Run `grimble explain FLOW016`.",
                name(a),
                name(b)
            ),
            &format!("{a}|ships|{b}"),
            Some((writer.file.as_str(), (writer.span.start, writer.span.end))),
        );
    }
}

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
fn pointless(model: &Model, pairs: &BTreeMap<(String, String), &Entity>, out: &mut Output) {
    let joined: BTreeMap<(String, String), bool> = {
        let mut m: BTreeMap<(String, String), bool> = BTreeMap::new();
        for f in model
            .entities
            .values()
            .filter(|f| f.kind == EntityKind::Flow)
        {
            let Some((Some(a), Some(b))) = &f.ends else {
                continue;
            };
            let key = if a < b {
                (a.clone(), b.clone())
            } else {
                (b.clone(), a.clone())
            };
            let wire = model.entities.get(b).is_some_and(|o| kind_in(o, &CODELESS));
            *m.entry(key).or_insert(false) |= wire;
        }
        m
    };
    for ((a, b), writer) in pairs {
        out.count("FLOW008", 1);
        let site = Some((writer.file.as_str(), (writer.span.start, writer.span.end)));
        let anchor = format!("{a}|ships-slack|{b}");
        match joined.get(&(a.clone(), b.clone())) {
            None => out.fire(
                "FLOW008",
                Severity::Error,
                format!(
                    "`{}` ships with `{}` (ships), but {}",
                    name(a),
                    name(b),
                    no_flow_tail(model, a, b)
                ),
                &anchor,
                site,
            ),
            Some(false) => out.unresolved(
                "FLOW008",
                Reason::UnresolvedEdge,
                &format!(
                    "`{}` ships with `{}` (ships): a flow joins them, but whether it is a wire is not known (the data-class link fact is not read), so the word is not judged slack",
                    name(a),
                    name(b)
                ),
                &anchor,
                site,
            ),
            Some(true) => {}
        }
    }
}
