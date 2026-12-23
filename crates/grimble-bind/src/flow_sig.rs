//! Signature facts across owners (language-v2.md L14, flows-v2.md 5.2 and 4).
//!
//! - FLOW010 `flow-mediator-leak`: for a claim `A depends on B only via C`, a public unit of C's
//!   `surface` whose parameters or return name a type that node `B` owns, or whose returned C-owned
//!   type has a public field naming one (one level). A type that cannot be placed is a required
//!   Unresolved, never clean.
//! - FLOW011 `flow-data-against-verb`, reasons read from the signatures of the crossing callees of a
//!   flow: `returns-data` (a `writes` flow, a callee that returns a value) and `contract-wrong-side`
//!   (the contract's shape type is only returned by the callees of a `sends`, or only taken by those
//!   of a `returns`), and `async-returns-nothing` (a `reads` flow where every crossing callee is
//!   declared `async` and returns nothing). A callee whose signature does not resolve is
//!   Unresolved.
//!
//! Read: Rust, Python and TypeScript signatures. Link facts (LK 3.1 `Sync = no`) do not exist yet,
//! so reason (c) reads the callee's own `async` keyword instead, and only for `reads`.

// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R

use std::collections::BTreeSet;

use gob_rules::Severity;
use gob_symbols::{FnSignature, RetShape, SigLang, SigType, Symref};
use grimble_model::ast::{EntityKind, FlowVerb};

use crate::crossing::CrossingTable;
use crate::eval::{Cx, Output};
use crate::flow_grants::{head, node_name};
use crate::model::{DepClaim, Entity, Model};
use crate::sig_index::{Res, SigIndex};
use crate::types::{Reason, Role};

/// What one signature position shows.
enum Seen {
    /// A type the claim forbids: the sentence.
    Leak(String),
    /// A type that cannot be placed: why.
    Unsure(String),
}

/// The `only via` claims: the claim, its subject, its object and its mediators.
fn only_via(model: &Model) -> Vec<(&Entity, &DepClaim)> {
    model
        .entities
        .values()
        .filter_map(|e| e.dep.as_ref().map(|d| (e, d)))
        .filter(|(_, d)| !d.via.is_empty())
        .collect()
}

/// The flows whose callees' signatures FLOW011 reads: a `writes` or `reads` flow, or one with a contract.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
pub(crate) fn sig_flows(model: &Model) -> impl Iterator<Item = &Entity> {
    model.entities.values().filter(|f| {
        f.kind == EntityKind::Flow
            && matches!(&f.ends, Some((Some(a), Some(b))) if a != b)
            && (matches!(f.verb, Some(FlowVerb::Writes | FlowVerb::Reads))
                || f.directions.iter().any(|d| d.contract_anchor.is_some()))
    })
}

/// Why FLOW010 has no subject, or `None` when a claim `only via` names a mediator.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
pub fn flow010_inapplicable(model: &Model) -> Option<&'static str> {
    only_via(model)
        .is_empty()
        .then_some("no claim `A depends on B only via C` is declared")
}

/// Evaluate FLOW010 and the signature reasons of FLOW011.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
pub(crate) fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    let claims = only_via(cx.model);
    let flows: Vec<&Entity> = sig_flows(cx.model).collect();
    if claims.is_empty() && flows.is_empty() {
        return;
    }
    let idx = SigIndex::build(cx);
    for (claim, dep) in claims {
        mediator_leaks(cx, &idx, claim, dep, out);
    }
    if !flows.is_empty() {
        let table = cx.crossing_table();
        for f in flows {
            verb_reasons(cx, &idx, table, f, out);
        }
    }
}

// ---- FLOW010 ----

/// FLOW010 for every mediator of one claim.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn mediator_leaks(cx: &Cx<'_>, idx: &SigIndex, claim: &Entity, dep: &DepClaim, out: &mut Output) {
    let (Some(a), Some(b)) = (dep.ends.0.as_deref(), dep.ends.1.as_deref()) else {
        return;
    };
    for c in dep.via.iter().flatten() {
        let Some(mediator) = cx.model.entities.get(c.as_str()) else {
            continue;
        };
        let (units, problems) = surface_units(cx, idx, mediator);
        out.count("FLOW010", units.len().max(1));
        let site = Some((claim.file.as_str(), (claim.span.start, claim.span.end)));
        for why in problems {
            out.unresolved_required(
                "FLOW010",
                Reason::UnseenRemainder,
                &format!(
                    "`{}`: the surface of `{}` cannot be read for leaks of `{}` types: {why}",
                    dep.text,
                    node_name(c),
                    node_name(b)
                ),
                &format!("{}|{c}", claim.anchor),
                site,
            );
        }
        for (path, sig) in units {
            let unit = format!("{path}::{}", sig.qual.join("::"));
            let seen = unit_seen(cx, idx, &sig, b, c);
            report(out, claim, dep, (a, b, c), &unit, seen, site);
        }
    }
}

/// The public units of a mediator's surface, and why some part of it cannot be read.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn surface_units(
    cx: &Cx<'_>,
    idx: &SigIndex,
    mediator: &Entity,
) -> (Vec<(String, FnSignature)>, Vec<String>) {
    let mut units = Vec::new();
    let mut problems = Vec::new();
    if mediator.surface.is_empty() {
        problems.push("it declares no `surface`".to_owned());
    }
    let mut paths = BTreeSet::new();
    for sel in &mediator.surface {
        paths.extend(
            gob_walk::select_files(sel, &cx.code.walk)
                .into_iter()
                .map(|m| m.path),
        );
    }
    for path in paths {
        if SigLang::of_path(&path).is_none() {
            problems.push(format!(
                "`{path}` is in a language whose signatures are not read"
            ));
            continue;
        }
        let Some(file) = idx.file(&path) else {
            problems.push(format!("`{path}` did not read"));
            continue;
        };
        for sig in file.fns.iter().filter(|f| f.public) {
            let covered = mediator
                .surface
                .iter()
                .any(|s| gob_walk::selects_unit_or_enclosing(s, &path, &sig.qual));
            if covered {
                units.push((path.clone(), sig.clone()));
            }
        }
    }
    (units, problems)
}

/// What the parameters and return of one unit show against the object `b` and the mediator `c`.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn unit_seen(cx: &Cx<'_>, idx: &SigIndex, sig: &FnSignature, b: &str, c: &str) -> Vec<Seen> {
    let mut seen = Vec::new();
    let positions = sig
        .params
        .iter()
        .map(|t| ("takes", t))
        .chain(sig.ret.iter().map(|t| ("returns", t)));
    for (word, t) in positions {
        match idx.resolve(cx, t) {
            Res::Owner(o) if o == b => seen.push(Seen::Leak(format!(
                "{word} `{}` (owned by node {})",
                type_name(t),
                node_name(b)
            ))),
            Res::Owner(o) if o == c && word == "returns" => {
                seen.extend(field_seen(cx, idx, type_name(t), b));
            }
            Res::Unresolved(why) => seen.push(Seen::Unsure(why)),
            Res::Owner(_) | Res::Builtin => {}
        }
    }
    seen
}

fn type_name(t: &SigType) -> &str {
    match t {
        SigType::Named(n) => n,
        SigType::Opaque(w) => w,
    }
}

/// The public fields of the mediator-owned type `name`, one level, against the object `b`.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn field_seen(cx: &Cx<'_>, idx: &SigIndex, name: &str, b: &str) -> Vec<Seen> {
    let Some(decl) = idx.decl(name) else {
        return vec![Seen::Unsure(format!("the fields of `{name}` are not read"))];
    };
    decl.fields
        .iter()
        .filter_map(|f| match idx.resolve(cx, f) {
            Res::Owner(o) if o == b => Some(Seen::Leak(format!(
                "returns `{name}` whose public field names `{}` (owned by node {})",
                type_name(f),
                node_name(b)
            ))),
            Res::Unresolved(why) => Some(Seen::Unsure(format!("a field of `{name}`: {why}"))),
            Res::Owner(_) | Res::Builtin => None,
        })
        .collect()
}

/// Fire each distinct leak of a unit, and one Unresolved for what could not be placed.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn report(
    out: &mut Output,
    claim: &Entity,
    dep: &DepClaim,
    (a, b, c): (&str, &str, &str),
    unit: &str,
    seen: Vec<Seen>,
    site: Option<(&str, (usize, usize))>,
) {
    let mut leaks = BTreeSet::new();
    let mut unsure = BTreeSet::new();
    for s in seen {
        match s {
            Seen::Leak(t) => leaks.insert(t),
            Seen::Unsure(t) => unsure.insert(t),
        };
    }
    for leak in leaks {
        out.fire(
            "FLOW010",
            Severity::Error,
            format!(
                "`{unit}` {leak}, which breaks the claim `{}`: `{}` can read its fields with no call or import an edge check sees. Return a type `{}` owns (a DTO); or, if `{}` may know `{}`'s shape, drop the claim and declare `{} reads {}`",
                dep.text,
                node_name(a),
                node_name(c),
                node_name(a),
                node_name(b),
                node_name(a),
                node_name(b)
            ),
            &format!("{}|{unit}", claim.anchor),
            site,
        );
    }
    if !unsure.is_empty() {
        let why = unsure.into_iter().collect::<Vec<_>>().join("; ");
        out.unresolved_required(
            "FLOW010",
            Reason::UnresolvedArgument,
            &format!(
                "`{unit}`: a type-unresolved signature, so a leak of `{}` types through it is not ruled out ({why})",
                node_name(b)
            ),
            &format!("{}|{unit}|type-unresolved", claim.anchor),
            site,
        );
    }
}

// ---- FLOW011 ----

/// The distinct callees of the crossing call edges from `a` to `b`; an import names no signature.
// frob:ticket 01MACYTRXHFWNC1X812Y43KZFB
fn callees(table: &CrossingTable, a: &str, b: &str) -> Vec<Symref> {
    let set: BTreeSet<String> = table
        .edges
        .iter()
        .filter(|e| e.from_owner == a && e.to_owner == b && !e.import)
        .map(|e| e.to.to_string())
        .collect();
    set.iter().filter_map(|s| s.parse().ok()).collect()
}

/// The signature reasons of FLOW011 for one flow.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn verb_reasons(cx: &Cx<'_>, idx: &SigIndex, table: &CrossingTable, f: &Entity, out: &mut Output) {
    let Some((Some(a), Some(b))) = &f.ends else {
        return;
    };
    let callees = callees(table, a, b);
    if callees.is_empty() {
        return;
    }
    out.count("FLOW011", 1);
    if f.verb == Some(FlowVerb::Writes) {
        returns_data(f, idx, &callees, out);
    }
    if f.verb == Some(FlowVerb::Reads) {
        async_returns_nothing(f, idx, &callees, out);
    }
    for d in f.directions.iter().filter(|d| d.contract_anchor.is_some()) {
        wrong_side(cx, f, d, idx, &callees, out);
    }
}

fn site(f: &Entity) -> (&str, (usize, usize)) {
    (f.file.as_str(), (f.span.start, f.span.end))
}

/// Reason `returns-data`: a `writes` flow whose crossing callee returns a value.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn returns_data(f: &Entity, idx: &SigIndex, callees: &[Symref], out: &mut Output) {
    for to in callees {
        let anchor = format!("{}|returns-data|{to}", f.anchor);
        match idx.fn_of(to).map(|s| s.ret_shape) {
            Some(RetShape::Data) => out.fire(
                "FLOW011",
                Severity::Error,
                format!(
                    "returns-data: `{}` writes, but its crossing callee `{to}` returns a value. Write `calls` and label what comes back",
                    head(f)
                ),
                &anchor,
                Some(site(f)),
            ),
            Some(RetShape::Unit | RetShape::Bool | RetShape::ErrorOnly) => {}
            Some(RetShape::Unknown) | None => out.unresolved_required(
                "FLOW011",
                Reason::UnresolvedArgument,
                &format!(
                    "`{}` writes, and the return of its crossing callee `{to}` does not resolve (type-unresolved), so `returns-data` is not ruled out",
                    head(f)
                ),
                &anchor,
                Some(site(f)),
            ),
        }
    }
}

/// Reason `async-returns-nothing`: a `reads` flow whose crossing callees are all `async` and return
/// nothing, so no data can come back. Without link facts the evidence is the callee's own `async`
/// keyword and unit return; a single callee that returns data, or is not async, clears the flow.
/// A callee that does not resolve, with every resolved one async and unit, is a required Unresolved.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn async_returns_nothing(f: &Entity, idx: &SigIndex, callees: &[Symref], out: &mut Output) {
    let anchor = format!("{}|async-returns-nothing", f.anchor);
    let mut unsure = None;
    for to in callees {
        match idx.fn_of(to) {
            Some(s) if s.is_async && s.ret_shape == RetShape::Unit => {}
            Some(s) if s.ret_shape == RetShape::Unknown => unsure = Some(to),
            Some(_) => return,
            None => unsure = Some(to),
        }
    }
    if let Some(to) = unsure {
        out.unresolved_required(
            "FLOW011",
            Reason::UnresolvedArgument,
            &format!(
                "`{}` reads, and the signature of its crossing callee `{to}` does not resolve (type-unresolved), so `async-returns-nothing` is not ruled out",
                head(f)
            ),
            &anchor,
            Some(site(f)),
        );
        return;
    }
    out.fire(
        "FLOW011",
        Severity::Error,
        format!(
            "async-returns-nothing: `{}` reads, but every crossing callee is async and returns nothing. Write `writes` or `calls`, or return the data",
            head(f)
        ),
        &anchor,
        Some(site(f)),
    );
}

/// The type a contract's `shape "path::Type"` names.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn shape_type<'m>(model: &'m Model, contract: &str) -> Option<&'m str> {
    let text = model
        .entities
        .get(contract)?
        .clauses_of(Role::Shape)
        .find_map(|c| c.selector_text.as_deref())?;
    let (_, ty) = text.split_once("::")?;
    ty.trim_matches('"').rsplit("::").next()
}

/// Where the shape type appears among the callees' signatures: (returned, taken, why unsure).
///
/// Each unsure entry names the callee and what did not resolve, so a required-unresolved finding
/// says which signature to fix.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
// frob:ticket 01MACYTRXHFWNC1X812Y43KZFB
fn positions(idx: &SigIndex, callees: &[Symref], ty: &str) -> (bool, bool, Vec<String>) {
    let (mut ret, mut par, mut unsure) = (false, false, Vec::new());
    for to in callees {
        let Some(sig) = idx.fn_of(to) else {
            unsure.push(format!("`{to}` has no readable signature"));
            continue;
        };
        for (list, hit, side) in [
            (&sig.ret, &mut ret, "return"),
            (&sig.params, &mut par, "parameter"),
        ] {
            for t in list {
                match t {
                    SigType::Named(n) if n == ty => *hit = true,
                    SigType::Opaque(why) => {
                        unsure.push(format!("`{to}` has an opaque {side} type ({why})"));
                    }
                    SigType::Named(_) => {}
                }
            }
        }
    }
    unsure.sort();
    unsure.dedup();
    (ret, par, unsure)
}

/// Reason `contract-wrong-side`: the shape type only on the wrong side of the callees' signatures.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
// frob:ticket 01MACYTRXHFWNC1X812Y43KZFB
fn wrong_side(
    cx: &Cx<'_>,
    f: &Entity,
    d: &crate::model::Direction,
    idx: &SigIndex,
    callees: &[Symref],
    out: &mut Output,
) {
    let Some(ty) = d
        .contract_anchor
        .as_deref()
        .and_then(|c| shape_type(cx.model, c))
    else {
        return;
    };
    let anchor = format!("{}|contract-wrong-side|{}", f.anchor, d.word);
    let (ret, par, unsure) = positions(idx, callees, ty);
    if !unsure.is_empty() {
        out.unresolved_required(
            "FLOW011",
            Reason::UnresolvedArgument,
            &format!(
                "`{}`: a crossing callee's signature does not resolve (type-unresolved: {}), so the side of `{ty}` for `{}` is not ruled out",
                head(f),
                unsure.join("; "),
                d.word
            ),
            &anchor,
            Some(site(f)),
        );
        return;
    }
    let (wrong, place) = match d.word {
        "sends" => (ret && !par, "only in return position"),
        _ => (par && !ret, "only in parameter position"),
    };
    if wrong {
        out.fire(
            "FLOW011",
            Severity::Error,
            format!(
                "contract-wrong-side: `{}` {} `{ty}` (its contract shape), but the crossing callees name it {place}. Move the type to the other side, or swap `sends` and `returns`",
                head(f),
                d.word
            ),
            &anchor,
            Some(site(f)),
        );
    }
}
