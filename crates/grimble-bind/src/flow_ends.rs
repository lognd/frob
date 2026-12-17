//! FLOW018: the shape a flow's contract names must exist.
//!
//! FLOW018 judges the `shape "path::Type"` clause of each contract a flow's `sends` or `returns`
//! names: the file must exist and hold a type (struct, class, enum, trait, interface, alias) of
//! that name. A shape that cannot be decided (an empty file set, a file of a language the symbol
//! index does not read) is Unresolved, never clean. The rules that judge a flow against the code it
//! crosses (FLOW006, FLOW007) live in `crossing.rs`; the ends of a flow are derived from that code
//! (language-v2.md 3.1).

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX

use std::collections::BTreeMap;

use gob_rules::Severity;
use gob_symbols::Fidelity;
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

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn result_of<'a>(cx: &'a Cx<'_>, c: &Clause) -> Option<&'a ClauseResult> {
    cx.rel.clauses.iter().find(|r| r.clause.anchor == c.anchor)
}

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn site(c: &Clause) -> (&str, (usize, usize)) {
    (c.file.as_str(), (c.span.start, c.span.end))
}

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn flows(model: &Model) -> impl Iterator<Item = &Entity> {
    model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Flow)
}

/// Why FLOW018 has no subject, or `None` when a flow names a contract that writes a `shape`.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
pub fn flow018_inapplicable(model: &Model) -> Option<&'static str> {
    let has = flows(model).any(|f| shape_clauses(model, f).next().is_some());
    (!has).then_some("the model declares no flow whose contract writes a shape")
}

// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn shape_clauses<'a>(model: &'a Model, flow: &Entity) -> impl Iterator<Item = &'a Clause> {
    flow.contracts
        .iter()
        .filter_map(|c| model.entities.get(c))
        .flat_map(|c| c.clauses_of(Role::Shape))
}

/// Why the file set cannot be trusted: the walk holds no file at all.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn walk_unreadable(cx: &Cx<'_>) -> bool {
    cx.code.walk.files.is_empty()
}

/// Evaluate FLOW018 over every flow of the model.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
pub fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    shapes(cx, out);
}

/// FLOW018 over the shape clause of every contract a flow names.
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

/// FLOW018 on one `shape` clause, used by the flows `used_by`.
// frob:ticket 01MA22N6P47FXRH4Z6HTMW3TMX
fn shape(cx: &Cx<'_>, c: &Clause, used_by: &str, out: &mut Output) {
    let Some(r) = result_of(cx, c) else { return };
    out.count("FLOW018", 1);
    let text = c.selector_text.as_deref().unwrap_or("?");
    let what = format!("the shape `{text}` of the contract of {used_by}");
    let fire = |out: &mut Output, why: String| {
        out.fire(
            "FLOW018",
            Severity::Error,
            format!("{what} {why}"),
            &c.anchor,
            Some(site(c)),
        );
    };
    if walk_unreadable(cx) {
        out.unresolved(
            "FLOW018",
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
            "FLOW018",
            Reason::Fidelity,
            &format!("{what} is in a file whose language the symbol index does not read, so its type cannot be confirmed"),
            &c.anchor,
            Some(site(c)),
        );
    } else if !r.hidden.is_empty() {
        out.unresolved(
            "FLOW018",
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
