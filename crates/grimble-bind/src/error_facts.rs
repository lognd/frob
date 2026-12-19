//! Error facts from the code, for the outage claims (language-v2.md L12, design-guarantees.md 6).
//!
//! A waypoint is realized by a code unit (`handler "path::fn"`). When that unit is a Rust function
//! returning `Result<T, E>` and `E` resolves to a closed enum, the waypoint's error set is Exact and
//! the variant set of an outage claim is decided. Everything else (another language, an erased or
//! `#[non_exhaustive]` error, an ambiguous selector, an unreadable file) has no entry, which the
//! outage judge reads as undecided: it never narrows.
//!
//! Only Rust is linked here; Python and TypeScript facts exist in `gob_symbols` but are not read yet.

// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2

use std::collections::BTreeMap;
use std::path::Path;

use gob_ir::error_flow::ErrorFacts;
use gob_walk::FileEntry;

use crate::code::Code;
use crate::model::Model;
use crate::relation::{Resolution, resolve_symref};

fn is_rust(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|x| x == "rs")
}

/// The Rust files of the walk with their text; an unreadable file is logged and left out.
// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
fn rust_texts<'e>(root: &Path, entries: &'e [FileEntry]) -> Vec<(&'e FileEntry, String)> {
    entries
        .iter()
        .filter(|e| is_rust(&e.path))
        .filter_map(|e| match std::fs::read_to_string(root.join(&e.path)) {
            Ok(t) => Some((e, t)),
            Err(err) => {
                tracing::warn!(path = %e.path, %err, "file unreadable for error facts");
                None
            }
        })
        .collect()
}

/// The unit a waypoint selector names, when it is exactly one Rust function.
// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
fn rust_unit(code: &Code, selector: &str) -> Option<String> {
    match resolve_symref(code, selector.trim().trim_matches('"')) {
        Resolution::One(h) if is_rust(h.symref.split("::").next().unwrap_or("")) => Some(h.symref),
        _ => None,
    }
}

/// The error facts of every waypoint of `model` whose code unit is a Rust function with a resolved
/// error type, keyed by waypoint anchor.
// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
#[must_use]
pub fn of_waypoints(
    root: &Path,
    entries: &[FileEntry],
    code: &Code,
    model: &Model,
) -> BTreeMap<String, ErrorFacts> {
    let units: Vec<(&str, String)> = model
        .plan
        .iter()
        .flat_map(|p| p.node.waypoints.iter())
        .filter_map(|w| Some((w.anchor.as_str(), rust_unit(code, &w.sel.text)?)))
        .collect();
    if units.is_empty() {
        return BTreeMap::new();
    }
    let texts = rust_texts(root, entries);
    let files: Vec<(&FileEntry, &str)> = texts.iter().map(|(e, t)| (*e, t.as_str())).collect();
    let by_fn: BTreeMap<String, ErrorFacts> = gob_symbols::workspace_rust_error_facts(&files)
        .into_iter()
        .map(|f| (f.symref.to_string(), f.facts))
        .collect();
    tracing::info!(
        waypoints = units.len(),
        functions = by_fn.len(),
        "rust error facts read for waypoints"
    );
    units
        .into_iter()
        .filter_map(|(anchor, unit)| Some((anchor.to_owned(), by_fn.get(&unit)?.clone())))
        .collect()
}
