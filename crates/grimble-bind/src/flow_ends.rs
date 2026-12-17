//! FLOW006 and FLOW007: the code a flow names must exist, and belong to the flow's ends.
//!
//! FLOW006 judges each `producer` and `consumer` clause of a flow: its selector must match at
//! least one file of the repository and every unit it selects must be owned by the flow's source
//! (producer) or destination (consumer) node. FLOW007 judges the `shape "path::Type"` clause of
//! the contract a flow names: the file must exist and hold a type (struct, class, enum, trait,
//! interface, alias) of that name. An end that cannot be decided (an empty file set, units owned
//! only at May, a file of a language the symbol index does not read) is Unresolved, never clean.

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX

use std::collections::BTreeMap;

use gob_rules::Severity;
use gob_symbols::Fidelity;
use gob_walk::Owner;
use grimble_model::ast::EntityKind;

use crate::eval::{Cx, Output};
use crate::model::{Clause, Entity, Model};
use crate::relation::ClauseResult;
use crate::types::{Reason, Role};

/// The unit kinds that are types: what a contract `shape` may name.
const TYPE_KINDS: [&str; 10] = [
    "struct",
    "enum",
    "trait",
    "class",
    "interface",
    "union",
    "type",
    "type_alias",
    "record",
    "typedef",
];

/// Units named in a message before it folds the rest into `(+N more)`.
const SAMPLE: usize = 3;

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn result_of<'a>(cx: &'a Cx<'_>, c: &Clause) -> Option<&'a ClauseResult> {
    cx.rel.clauses.iter().find(|r| r.clause.anchor == c.anchor)
}

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn site(c: &Clause) -> (&str, (usize, usize)) {
    (c.file.as_str(), (c.span.start, c.span.end))
}

/// The node anchor at the producer (`from`) or consumer (`to`) end of `flow`, when it owns code.
fn end_of(model: &Model, flow: &Entity, role: Role) -> Option<String> {
    let (from, to) = flow.ends.as_ref()?;
    let end = if role == Role::Producer { from } else { to };
    let end = end.as_ref()?;
    model
        .entities
        .get(end)
        .is_some_and(|n| !n.external)
        .then(|| end.clone())
}

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn flows(model: &Model) -> impl Iterator<Item = &Entity> {
    model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Flow)
}

/// Why FLOW006 has no subject, or `None` when a flow end that owns code writes a path.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
pub fn flow006_inapplicable(model: &Model) -> Option<&'static str> {
    let has = flows(model).any(|f| {
        [Role::Producer, Role::Consumer]
            .into_iter()
            .any(|r| end_of(model, f, r).is_some() && f.clauses_of(r).next().is_some())
    });
    (!has).then_some(
        "the model declares no flow with a producer or consumer path at a node that owns code",
    )
}

/// Why FLOW007 has no subject, or `None` when a flow names a contract that writes a `shape`.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
pub fn flow007_inapplicable(model: &Model) -> Option<&'static str> {
    let has = flows(model).any(|f| shape_clauses(model, f).next().is_some());
    (!has).then_some("the model declares no flow whose contract writes a shape")
}

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn shape_clauses<'a>(model: &'a Model, flow: &Entity) -> impl Iterator<Item = &'a Clause> {
    flow.contract
        .as_ref()
        .and_then(|c| model.entities.get(c))
        .into_iter()
        .flat_map(|c| c.clauses_of(Role::Shape))
}

/// Why the file set cannot be trusted: the walk holds no file at all.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn walk_unreadable(cx: &Cx<'_>) -> bool {
    cx.code.walk.files.is_empty()
}

/// Name `units` as a count plus a bounded sample.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn sample(units: &[String]) -> String {
    let shown: Vec<String> = units
        .iter()
        .take(SAMPLE)
        .map(|u| format!("`{u}`"))
        .collect();
    let more = units.len().saturating_sub(SAMPLE);
    if more == 0 {
        shown.join(", ")
    } else {
        format!("{}; +{more} more", shown.join(", "))
    }
}

/// Evaluate FLOW006 and FLOW007 over every flow of the model.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
pub fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    for f in flows(cx.model) {
        for role in [Role::Producer, Role::Consumer] {
            let Some(end) = end_of(cx.model, f, role) else {
                continue;
            };
            for c in f.clauses_of(role) {
                end_path(cx, f, role, &end, c, out);
            }
        }
    }
    shapes(cx, out);
}

/// FLOW006 on one `producer` or `consumer` clause.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn end_path(cx: &Cx<'_>, f: &Entity, role: Role, end: &str, c: &Clause, out: &mut Output) {
    let Some(r) = result_of(cx, c) else { return };
    out.count("FLOW006", 1);
    let text = c.selector_text.as_deref().unwrap_or("?");
    let what = format!("the {} `{text}` of {}", role.as_str(), f.anchor);
    if walk_unreadable(cx) {
        out.unresolved(
            "FLOW006",
            Reason::UnseenRemainder,
            &format!("{what} cannot be checked: the repository file set is empty or unreadable"),
            &c.anchor,
            Some(site(c)),
        );
        return;
    }
    if r.files_matched == 0 {
        out.fire(
            "FLOW006",
            Severity::Error,
            format!("{what} matches no file of the repository; correct the path"),
            &c.anchor,
            Some(site(c)),
        );
        return;
    }
    if r.matches.is_empty() && r.hidden.is_empty() {
        if text.contains("::") {
            out.fire(
                "FLOW006",
                Severity::Error,
                format!("{what} matches no unit: the file exists but the symbol does not"),
                &c.anchor,
                Some(site(c)),
            );
        } else {
            out.unresolved(
                "FLOW006",
                Reason::Fidelity,
                &format!("{what} matches files the code index reads no unit from, so their owner is unknown"),
                &c.anchor,
                Some(site(c)),
            );
        }
        return;
    }
    owned_by_end(cx, r, &what, end, c, out);
}

/// The owner verdict of the units a FLOW006 clause selected.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn owned_by_end(
    cx: &Cx<'_>,
    r: &ClauseResult,
    what: &str,
    end: &str,
    c: &Clause,
    out: &mut Output,
) {
    let mut wrong: Vec<String> = Vec::new();
    let mut by_owner: BTreeMap<String, usize> = BTreeMap::new();
    let mut unsure = !r.hidden.is_empty();
    for (hit, _) in &r.matches {
        let Some(uo) = cx.owners.units.get(&hit.symref) else {
            unsure = true;
            continue;
        };
        match &uo.merged.owner {
            Owner::Must(n) if n.as_str() == end => {}
            Owner::Must(n) => {
                *by_owner.entry(n.to_string()).or_default() += 1;
                wrong.push(hit.symref.clone());
            }
            Owner::Foreign => {
                *by_owner.entry("no node".to_owned()).or_default() += 1;
                wrong.push(hit.symref.clone());
            }
            Owner::May(_) | Owner::Unknown(_) => unsure = true,
        }
    }
    if !wrong.is_empty() {
        let owners: Vec<String> = by_owner
            .into_iter()
            .map(|(n, k)| format!("{n} ({k})"))
            .collect();
        out.fire(
            "FLOW006",
            Severity::Error,
            format!(
                "{what} selects units not owned by `{end}`: {} owned by {}; point it at code that node owns",
                sample(&wrong),
                owners.join(", ")
            ),
            &c.anchor,
            Some(site(c)),
        );
    } else if unsure {
        out.unresolved(
            "FLOW006",
            Reason::MayOnlyOwner,
            &format!("{what} selects units whose owner is only May or unknown, so `{end}` cannot be confirmed"),
            &c.anchor,
            Some(site(c)),
        );
    }
}

/// FLOW007 over the shape clause of every contract a flow names.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn shapes(cx: &Cx<'_>, out: &mut Output) {
    let mut users: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for f in flows(cx.model) {
        for c in shape_clauses(cx.model, f) {
            users
                .entry(c.anchor.clone())
                .or_default()
                .push(f.anchor.clone());
        }
    }
    for f in flows(cx.model) {
        for c in shape_clauses(cx.model, f) {
            let Some(names) = users.remove(&c.anchor) else {
                continue;
            };
            shape(cx, c, &names.join(", "), out);
        }
    }
}

/// FLOW007 on one `shape` clause, used by the flows `used_by`.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn shape(cx: &Cx<'_>, c: &Clause, used_by: &str, out: &mut Output) {
    let Some(r) = result_of(cx, c) else { return };
    out.count("FLOW007", 1);
    let text = c.selector_text.as_deref().unwrap_or("?");
    let what = format!("the shape `{text}` of the contract of {used_by}");
    let fire = |out: &mut Output, why: String| {
        out.fire(
            "FLOW007",
            Severity::Error,
            format!("{what} {why}"),
            &c.anchor,
            Some(site(c)),
        );
    };
    if walk_unreadable(cx) {
        out.unresolved(
            "FLOW007",
            Reason::UnseenRemainder,
            &format!("{what} cannot be checked: the repository file set is empty or unreadable"),
            &c.anchor,
            Some(site(c)),
        );
    } else if r.files_matched == 0 {
        fire(
            out,
            "names no file of the repository; correct the path".to_owned(),
        );
    } else if !text.contains("::") {
        fire(out, "names no type; write `\"path::Type\"`".to_owned());
    } else if r.paths.iter().any(|p| unreadable_language(cx, p)) {
        out.unresolved(
            "FLOW007",
            Reason::Fidelity,
            &format!("{what} is in a file whose language the symbol index does not read, so its type cannot be confirmed"),
            &c.anchor,
            Some(site(c)),
        );
    } else if !r.hidden.is_empty() {
        out.unresolved(
            "FLOW007",
            Reason::UnseenRemainder,
            &format!("{what} may name a type its file hides"),
            &c.anchor,
            Some(site(c)),
        );
    } else if r.matches.is_empty() {
        fire(out, "names a type its file does not declare".to_owned());
    } else if r
        .matches
        .iter()
        .any(|(h, _)| TYPE_KINDS.contains(&h.kind.as_str()))
    {
        tracing::debug!(clause = %c.anchor, "shape resolves to a type");
    } else {
        let kinds: Vec<&str> = r.matches.iter().map(|(h, _)| h.kind.as_str()).collect();
        fire(
            out,
            format!(
                "resolves to a {}, not a type (struct, class, enum, trait, interface or alias)",
                kinds.join("/")
            ),
        );
    }
}

/// True when the file at `path` is read below the fidelity that names declared symbols.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn unreadable_language(cx: &Cx<'_>, path: &str) -> bool {
    cx.code
        .file(path)
        .is_none_or(|f| f.unreadable || f.fidelity < Fidelity::F2)
}
