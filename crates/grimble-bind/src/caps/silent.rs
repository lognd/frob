//! The unbounded-effect causes that used to produce no finding (unknown-callee.md section 2, C6
//! and C12): a call through a function value, and a call into a dependency no vocabulary row
//! vouches for. Each is now an uncertain use of its `unbounded-effect/<cause>` stand-in, so CAP001
//! reports it Unresolved and it fails closed until a grant or an `accept` parks it.
//!
//! - **C6, function value** (`opaque-value`): a call edge whose callee is a parameter, a `let`
//!   binding or a closure parameter (`GapReason::LocalValue`). A name the file binds only to
//!   function literals (`gob_symbols::literal_function_names`) is decided: the literal's body is
//!   analysed where it is written.
//! - **C12, unvouched dependency** (`unvouched-dependency`, reason `unknown-dep`): a Rust call whose
//!   import-resolved path is rooted in a registry dependency of the calling crate (its
//!   `Cargo.toml` names it with no `path`) that no vocabulary row of any atom names. A dependency
//!   with at least one row, or a `[[pure_dependency]]` row of the core-effects pack, is vetted, as `std` is.

// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9

use std::collections::{BTreeMap, BTreeSet};

use gob_symbols::{EdgeKind, GapReason, StatusEdge, Target};

use super::{UNBOUNDED_DEPENDENCY, UNBOUNDED_OPAQUE, Use, Uses, owner_of_use, route, seen_uses};
use crate::eval::Cx;

/// Roots no registry dependency can be: the toolchain crates and the relative heads.
const NEVER_DEPENDENCY: &[&str] = &["std", "core", "alloc", "crate", "self", "super"];

/// Per-run cache of the registry dependencies of each crate and the vetted dependency roots.
#[derive(Default)]
pub(super) struct Dependencies {
    /// The manifest directory of each source directory (`None`: no `Cargo.toml` above it).
    owner: BTreeMap<String, Option<String>>,
    /// The registry dependency extern names of each manifest directory.
    registry: BTreeMap<String, BTreeSet<String>>,
    /// The root manifest's text, read once.
    workspace: Option<String>,
    /// The crate roots some Rust vocabulary row names (`ureq` for `ureq::Agent.run`).
    vetted: Option<BTreeSet<String>>,
}

impl Dependencies {
    /// The stand-in atom of the call `pu` of `callee` in `path` when it enters an unvouched
    /// dependency, `None` otherwise.
    // frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
    pub(super) fn unvouched(
        &mut self,
        cx: &Cx<'_>,
        path: &str,
        language: &str,
        vocab: &[(&str, BTreeSet<&str>)],
        pu: &gob_symbols::PathUse,
        callee: &str,
    ) -> Option<&'static str> {
        if language != "rust" || !pu.call || pu.computed || pu.dynamic {
            return None;
        }
        let root = dependency_root(callee);
        if !callee.contains("::")
            || NEVER_DEPENDENCY.contains(&root.as_str())
            || self.vetted(vocab).contains(&root)
        {
            return None;
        }
        let dir = self.crate_dir(cx, path)?;
        let listed = self.registry_of(cx, &dir).contains(&root);
        if listed {
            tracing::debug!(file = path, line = pu.line, callee, root = %root, "call into an unvouched dependency");
        }
        listed.then_some(UNBOUNDED_DEPENDENCY)
    }

    /// The crate roots a Rust vocabulary row names.
    fn vetted(&mut self, vocab: &[(&str, BTreeSet<&str>)]) -> &BTreeSet<String> {
        self.vetted.get_or_insert_with(|| {
            vocab
                .iter()
                .flat_map(|(_, names)| names.iter())
                .filter_map(|n| n.trim_start_matches("::").split_once("::"))
                .map(|(root, _)| root.to_owned())
                .chain(gob_ir::core_pack::pure_dependencies("rust").map(|p| p.krate.to_owned()))
                .collect()
        })
    }

    /// The directory of the nearest walked `Cargo.toml` above `path`.
    fn crate_dir(&mut self, cx: &Cx<'_>, path: &str) -> Option<String> {
        let dir = path.rsplit_once('/').map_or("", |(d, _)| d).to_owned();
        if let Some(hit) = self.owner.get(&dir) {
            return hit.clone();
        }
        let mut cur = dir.as_str();
        let found = loop {
            if cx.code.file(&manifest_path(cur)).is_some() {
                break Some(cur.to_owned());
            }
            match cur.rsplit_once('/') {
                Some((up, _)) => cur = up,
                None if cur.is_empty() => break None,
                None => cur = "",
            }
        };
        self.owner.insert(dir, found.clone());
        found
    }

    /// The registry dependencies the manifest of crate directory `dir` declares.
    fn registry_of(&mut self, cx: &Cx<'_>, dir: &str) -> &BTreeSet<String> {
        if !self.registry.contains_key(dir) {
            let workspace = self
                .workspace
                .get_or_insert_with(|| read_walked(cx, "Cargo.toml"))
                .clone();
            let manifest = read_walked(cx, &manifest_path(dir));
            let deps = gob_symbols::registry_dependencies(&manifest, &workspace);
            tracing::debug!(krate = dir, deps = deps.len(), "registry dependencies read");
            self.registry.insert(dir.to_owned(), deps);
        }
        &self.registry[dir]
    }
}

/// The crate a Rust path is rooted in (`serde_json` of `serde_json::to_string`).
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
fn dependency_root(callee: &str) -> String {
    let path = callee.trim_start_matches("::");
    path.split_once("::")
        .map_or(path, |(root, _)| root)
        .to_owned()
}

/// The `Cargo.toml` path of crate directory `dir`.
fn manifest_path(dir: &str) -> String {
    if dir.is_empty() {
        "Cargo.toml".to_owned()
    } else {
        format!("{dir}/Cargo.toml")
    }
}

/// The text of walked file `path`, empty when it is not walked or unreadable.
fn read_walked(cx: &Cx<'_>, path: &str) -> String {
    cx.code
        .file(path)
        .and_then(crate::code::CodeFile::source)
        .unwrap_or_default()
}

/// True when `e` is a call through a function value: the graph has no target for its callee.
fn is_function_value_call(e: &StatusEdge) -> bool {
    e.kind == EdgeKind::Calls && e.to.is_none() && e.reason == Some(GapReason::LocalValue)
}

/// The callee name a function-value call spells (`f` of `f(..)`).
fn spelled_name(e: &StatusEdge) -> String {
    e.name.clone().unwrap_or_else(|| {
        e.text
            .as_deref()
            .map(super::callee_of)
            .unwrap_or_default()
            .to_owned()
    })
}

/// Whether a Rust file in a module below `path` (the files a private item of `path` is visible
/// to) spells `name`, or `path` has no module position to judge by (fail closed).
// frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
fn below_names(cx: &Cx<'_>, path: &str, name: &str) -> bool {
    let Some((dir, file)) = path.rsplit_once('/') else {
        return true;
    };
    let Some(stem) = file.strip_suffix(".rs") else {
        return true;
    };
    let prefix = if matches!(stem, "mod" | "lib" | "main") {
        format!("{dir}/")
    } else {
        format!("{dir}/{stem}/")
    };
    cx.code
        .files
        .iter()
        .filter(|f| {
            f.path != path
                && f.path.starts_with(&prefix)
                && std::path::Path::new(&f.path)
                    .extension()
                    .is_some_and(|e| e == "rs")
        })
        .any(|f| {
            f.source().is_none_or(|src| {
                src.match_indices(name).any(|(at, _)| {
                    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
                    !word(src[..at].chars().next_back())
                        && !word(src[at + name.len()..].chars().next())
                })
            })
        })
}

/// One uncertain `unbounded-effect/opaque-value` use for every call through a function value whose
/// name the file does not bind only to function literals (C6). Added unless an earlier pass
/// recorded the same atom on the same line of the same unit.
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
pub(super) fn scan_function_values(cx: &Cx<'_>, uses: &mut Uses) {
    let mut seen = seen_uses(uses);
    let mut literals: BTreeMap<String, gob_symbols::LiteralFunctions> = BTreeMap::new();
    let mut flow = super::arg_flow::ArgFlow::default();
    let mut added = 0usize;
    for e in cx
        .graph
        .edges_with_status()
        .iter()
        .filter(|e| is_function_value_call(e))
    {
        let path = e.from.path();
        let name = spelled_name(e);
        let Some(code) = cx.code.file(path) else {
            continue;
        };
        let decided = literals.entry(path.to_owned()).or_insert_with(|| {
            code.source()
                .map(|src| gob_symbols::literal_functions(&code.language, &src))
                .unwrap_or_default()
        });
        // a call with no known line falls back to the whole-file answer (line 0 is in no scope)
        let line = e.line.map_or(0, |l| l as usize);
        let escapes = |function: &str| below_names(cx, path, function);
        if decided.decides_in_crate(&name, line, &escapes) {
            tracing::debug!(file = path, line = ?e.line, name = %name, "function value is a literal: decided");
            continue;
        }
        if code.language == "rust"
            && let Some(site) = decided.param_site(&name, line)
            && flow.decides(cx, path, &site)
        {
            tracing::debug!(file = path, line = ?e.line, name = %name, function = %site.function, "parameter decided by every caller in the tree");
            continue;
        }
        let unit = if cx.owners.units.contains_key(&e.from.to_string()) {
            e.from.to_string()
        } else {
            gob_symbols::Symref::file(path).to_string()
        };
        let Some(owner) = owner_of_use(cx, &unit, path) else {
            continue;
        };
        if !seen.insert((unit.clone(), e.line, UNBOUNDED_OPAQUE.to_owned(), false)) {
            continue;
        }
        tracing::debug!(file = path, line = ?e.line, name = %name, "call through a function value");
        added += 1;
        route(
            uses,
            &owner,
            Use {
                atom: UNBOUNDED_OPAQUE.to_owned(),
                file: path.to_owned(),
                unit,
                qual: match e.from.target() {
                    Target::Symbol(segs) => segs.clone(),
                    _ => Vec::new(),
                },
                line: e.line,
                offset: None,
                callee: format!("{name} (function value)"),
                certain: false,
                arg: None,
            },
        );
    }
    tracing::info!(added, "function-value calls added as opaque-value uses");
}
