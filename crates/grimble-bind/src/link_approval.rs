//! VMOD023 `link-invalid` (links.md 4.2, 5.3, 11 K2 and K3).
//!
//! A `link` declares an edge the call graph cannot see. It is an assumption, so it needs a live
//! approval of class `link`, tier `review`, which its author never gives (independent-approval.md
//! 4). Reasons built here:
//!
//! - `unapproved`: no live `[[approval]]` row of class `link` names the link's identity
//!   `(mechanism, from, to, key)` at the fingerprint now. The link is inert for evidence.
//! - `end-not-product`: an end names test code (`gob_symbols::is_test_path`).
//! - `not-an-edge`: an end names a data file (a table, a config or a cache file), which holds
//!   state and is not a call site or a handler (links.md 3, "shared table, file, cache key").
//! - `redundant`: the symbol graph already holds a Must call path `from` to `to`, so the link
//!   declares nothing the code does not already say (links.md 4.2).
//!
//! - `unfounded`: for the mechanisms whose gap site is an unresolved call edge (`reflect`,
//!   `other`), `from` is a parsed function that holds no such edge, so there is nothing to link.
//!
//! Not built yet: `unfounded` for the other mechanisms, `dead-site`, `site-ambiguous`, `loop`
//! (they read port sites, which no adapter emits), `key-mismatch` (it reads the keys at both
//! ports, and the graph keeps the callee text of a call, not its arguments), `unused` (no walk
//! consumes a link yet, so every link would be unused), the site fingerprint of `to`'s
//! decorators and the `stale` it gives, expiry, and the derived sorries.

// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7

use gob_rules::Severity;
use gob_symbols::{EdgeKind, GapReason, SymbolGraph, Symref};
use grimble_model::ast::EntityKind;

use crate::eval::Output;
use crate::flow_approval::{Judge, row_live_of};
use crate::model::{Entity, Model};

/// The approval class of a link.
pub const CLASS: &str = "link";

/// The links of the model that have a mechanism.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
fn links(model: &Model) -> impl Iterator<Item = &Entity> {
    model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Link && e.link.is_some())
}

/// Why VMOD023 has no subject, or `None` when the model declares a `link`.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
#[must_use]
pub fn vmod023_inapplicable(model: &Model) -> Option<&'static str> {
    links(model)
        .next()
        .is_none()
        .then_some("no `link` is declared")
}

/// The `link` rows of the lock.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
#[must_use]
pub fn rows(lock: Option<&gob_lock::LockFile>) -> Vec<gob_lock::ApprovalEntry> {
    lock.map(|l| {
        l.approvals
            .iter()
            .filter(|r| r.class == CLASS)
            .cloned()
            .collect()
    })
    .unwrap_or_default()
}

/// File extensions that hold state, not code: a link end there is not an edge.
const DATA_EXTENSIONS: &[&str] = &[
    "json", "yaml", "yml", "toml", "csv", "tsv", "ini", "env", "db", "sqlite", "sqlite3", "parquet",
];

/// True when `path` names a data file by its extension (case-free).
fn is_data_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.')
        .is_some_and(|(_, x)| DATA_EXTENSIONS.iter().any(|d| x.eq_ignore_ascii_case(d)))
}

/// True when `graph` holds a Must call path from the symbol `from` to the symbol `to`.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
fn must_path(graph: &SymbolGraph, from: &str, to: &str) -> bool {
    let (Ok(from), Ok(to)) = (Symref::parse(from), Symref::parse(to)) else {
        return false;
    };
    from != to
        && graph
            .reach_with_status(&from, &[EdgeKind::Calls])
            .reached
            .get(&to)
            .is_some_and(|s| *s == gob_ir::Status::Must)
}

/// True when `from` is a function of a parsed file that holds no unresolved call edge of the
/// shape `mechanism` needs (`reflect`: a dynamic callee or function value; `other`: any
/// unresolved call). False for every other mechanism, for an unparsed or unknown `from`.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
fn unfounded(graph: &SymbolGraph, mechanism: &str, from: &str) -> bool {
    if !matches!(mechanism, "reflect" | "other") {
        return false;
    }
    let Ok(sym) = Symref::parse(from) else {
        return false;
    };
    if !from.contains("::") || graph.get(&sym).is_none() {
        return false;
    }
    if graph
        .file_info(path_of(from))
        .is_none_or(|f| f.degraded || f.is_opaque())
    {
        return false;
    }
    !graph.edges_with_status().iter().any(|e| {
        e.from == sym
            && e.to.is_none()
            && e.kind == EdgeKind::Calls
            && (mechanism == "other"
                || matches!(e.reason, Some(GapReason::Dynamic | GapReason::LocalValue)))
    })
}

/// The file part of a selector text (`api/x.py::debit` is `api/x.py`).
fn path_of(selector: &str) -> &str {
    selector.split("::").next().unwrap_or(selector)
}

/// Evaluate VMOD023 over every declared link.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
pub(crate) fn evaluate(
    model: &Model,
    rows: &[gob_lock::ApprovalEntry],
    judge: &Judge,
    graph: &SymbolGraph,
    out: &mut Output,
) {
    for e in links(model) {
        let Some(l) = e.link.as_ref() else { continue };
        out.count("VMOD023", 1);
        let site = Some((e.file.as_str(), (e.span.start, e.span.end)));
        for (end, text) in [("from", &l.from), ("to", &l.to)] {
            if !text.is_empty() && gob_symbols::is_test_path(path_of(text)) {
                out.fire(
                    "VMOD023",
                    Severity::Error,
                    format!(
                        "`{}`: end-not-product, `{end}` names test code `{text}`; a link relates product units",
                        e.anchor
                    ),
                    &e.anchor,
                    site,
                );
            }
            if !text.is_empty() && is_data_file(path_of(text)) {
                out.fire(
                    "VMOD023",
                    Severity::Error,
                    format!(
                        "`{}`: not-an-edge, `{end}` names the data file `{text}`; units that only share state (a table, a file, a cache key) are not linked, name the code that calls or handles",
                        e.anchor
                    ),
                    &e.anchor,
                    site,
                );
            }
        }
        if must_path(graph, &l.from, &l.to) {
            out.fire(
                "VMOD023",
                Severity::Error,
                format!(
                    "`{}`: redundant, the code already holds a Must call path `{}` to `{}`; remove the link",
                    e.anchor, l.from, l.to
                ),
                &e.anchor,
                site,
            );
        }
        if unfounded(graph, &l.mechanism, &l.from) {
            out.fire(
                "VMOD023",
                Severity::Error,
                format!(
                    "`{}`: unfounded, `{}` holds no {} call site of mechanism `{}`; a link cannot invent an edge the code does not make",
                    e.anchor,
                    l.from,
                    if l.mechanism == "reflect" { "dynamic" } else { "unresolved" },
                    l.mechanism
                ),
                &e.anchor,
                site,
            );
        }
        let (subject, fingerprint) = (l.subject(), l.fingerprint());
        if !rows
            .iter()
            .any(|r| row_live_of(CLASS, r, &subject, &fingerprint, judge))
        {
            out.fire(
                "VMOD023",
                Severity::Error,
                format!(
                    "`{}`: unapproved, no live `link` approval names {subject}; until a reviewer other than the author approves it the link carries no evidence",
                    e.anchor
                ),
                &e.anchor,
                site,
            );
        }
    }
}
