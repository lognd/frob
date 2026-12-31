//! Error facts from the code, for the outage claims (language-v2.md L12, design-guarantees.md 6).
//!
//! A waypoint is realized by a code unit (`handler "path::fn"`). When that unit is a Rust function
//! returning `Result<T, E>` and `E` resolves to a closed enum, the waypoint's error set is Exact and
//! the variant set of an outage claim is decided. Everything else (another language, an erased or
//! `#[non_exhaustive]` error, an ambiguous selector, an unreadable file) has no entry, which the
//! outage judge reads as undecided: it never narrows.
//!
//! Rust and C/C++ are linked here (C/C++ never Exact: `gob_symbols::c_error_facts` gives Bounds with an
//! open `hi`, or Unknown for a `noexcept` claim). Python and TypeScript are linked too and are never
//! Exact either: a `raise E(..)` or `throw new E(..)` is a `lo` member, `hi` stays open (a dynamic
//! language can raise what the body does not show), a guarded or unnameable throw is Unknown, and a
//! unit with no entry stays undecided. A selector that names several units of one file is Unknown.

// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
// frob:ticket 01MAF11PZD3P7Z6PZSGBCRJHT5
// frob:ticket 01MAF11S3E56MZAKYKVPR1TEYN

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

// frob:ticket 01MAF11S3E56MZAKYKVPR1TEYN
fn is_dynamic(path: &str) -> bool {
    gob_symbols::is_python_path(path) || gob_symbols::is_typescript_path(path)
}

// frob:ticket 01MAF11PZD3P7Z6PZSGBCRJHT5
fn is_c_family(path: &str) -> bool {
    gob_symbols::is_c_path(path) || gob_symbols::is_cpp_path(path)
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

/// The unit a waypoint selector names, when it is exactly one Rust, C/C++, Python or TypeScript function.
// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
// frob:ticket 01MAF11PZD3P7Z6PZSGBCRJHT5
// frob:ticket 01MAF11S3E56MZAKYKVPR1TEYN
fn code_unit(code: &Code, selector: &str) -> Option<String> {
    match resolve_symref(code, selector.trim().trim_matches('"')) {
        Resolution::One(h) => {
            let path = h.symref.split("::").next().unwrap_or("");
            (is_rust(path) || is_c_family(path) || is_dynamic(path)).then_some(h.symref)
        }
        _ => None,
    }
}

/// The files of the walk that satisfy `keep`, with their text; an unreadable file is logged and left out.
// frob:ticket 01MAF11PZD3P7Z6PZSGBCRJHT5
// frob:ticket 01MAF11S3E56MZAKYKVPR1TEYN
fn texts_where<'e>(
    root: &Path,
    entries: &'e [FileEntry],
    keep: fn(&str) -> bool,
) -> Vec<(&'e FileEntry, String)> {
    entries
        .iter()
        .filter(|e| keep(&e.path))
        .filter_map(|e| match std::fs::read_to_string(root.join(&e.path)) {
            Ok(t) => Some((e, t)),
            Err(err) => {
                tracing::warn!(path = %e.path, %err, "file unreadable for error facts");
                None
            }
        })
        .collect()
}

/// The error facts of every waypoint of `model` whose code unit is a Rust function with a resolved
/// error type, or a C/C++, Python or TypeScript function, keyed by waypoint anchor.
// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
// frob:ticket 01MAF11PZD3P7Z6PZSGBCRJHT5
// frob:ticket 01MAF11S3E56MZAKYKVPR1TEYN
#[must_use]
pub fn of_waypoints(
    root: &Path,
    entries: &[FileEntry],
    code: &Code,
    model: &Model,
) -> BTreeMap<String, ErrorFacts> {
    let units = waypoint_units(model, code);
    if units.is_empty() {
        return BTreeMap::new();
    }
    let by_fn = facts_by_fn(root, entries);
    tracing::info!(
        waypoints = units.len(),
        functions = by_fn.len(),
        "error facts read for waypoints"
    );
    units
        .into_iter()
        .filter_map(|(anchor, unit)| Some((anchor.to_owned(), by_fn.get(&unit)?.clone())))
        .collect()
}

/// The waypoint anchors of `model` paired with their code unit, for the waypoints that name one.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn waypoint_units<'m>(model: &'m Model, code: &Code) -> Vec<(&'m str, String)> {
    model
        .plan
        .iter()
        .flat_map(|p| p.node.waypoints.iter())
        .filter_map(|w| Some((w.anchor.as_str(), code_unit(code, &w.sel.text)?)))
        .collect()
}

/// The error facts of every function of the workspace files, by symref text.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn facts_by_fn(root: &Path, entries: &[FileEntry]) -> BTreeMap<String, ErrorFacts> {
    let texts = rust_texts(root, entries);
    let files: Vec<(&FileEntry, &str)> = texts.iter().map(|(e, t)| (*e, t.as_str())).collect();
    let mut by_fn: BTreeMap<String, ErrorFacts> = gob_symbols::workspace_rust_error_facts(&files)
        .into_iter()
        .map(|f| (f.symref.to_string(), f.facts))
        .collect();
    let c_files = texts_where(root, entries, is_c_family);
    let c_refs: Vec<(&FileEntry, &str)> = c_files.iter().map(|(e, t)| (*e, t.as_str())).collect();
    by_fn.extend(
        gob_symbols::workspace_c_error_facts(&c_refs)
            .into_iter()
            .map(|f| (f.symref.to_string(), f.facts)),
    );
    let py_files = texts_where(root, entries, gob_symbols::is_python_path);
    let py_refs: Vec<(&FileEntry, &str)> = py_files.iter().map(|(e, t)| (*e, t.as_str())).collect();
    let ts_files = texts_where(root, entries, gob_symbols::is_typescript_path);
    let ts_refs: Vec<(&FileEntry, &str)> = ts_files.iter().map(|(e, t)| (*e, t.as_str())).collect();
    let mut redefined = std::collections::BTreeSet::new();
    for f in gob_symbols::workspace_python_error_facts(&py_refs)
        .into_iter()
        .chain(gob_symbols::workspace_typescript_error_facts(&ts_refs))
    {
        let key = f.symref.to_string();
        // The fold names a second definition `name[dupN]`; the later one shadows the first at run time,
        // so the plain name is ambiguous: Unknown, never one of them.
        if let Some((base, _)) = key.split_once("[dup") {
            redefined.insert(base.to_owned());
        }
        by_fn.insert(key, f.facts);
    }
    for base in redefined {
        by_fn.insert(
            base,
            ErrorFacts {
                errors: gob_ir::Answer::Unknown,
                reasons: vec!["dynamic:redefined-unit".to_owned()],
                assumed: Vec::new(),
            },
        );
    }
    by_fn
}
