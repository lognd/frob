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

use super::{
    CallHop, UNBOUNDED_DEPENDENCY, UNBOUNDED_OPAQUE, Use, Uses, Walk, call_hops, direct_uses,
    expand_target, owner_of_use, provided_covers, route, seen_uses,
};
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

/// The directory prefix of the modules below the Rust file `path` (`a/b/` for `a/b.rs` and
/// `a/mod.rs`), or `None` when `path` has no module position.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn module_prefix(path: &str) -> Option<String> {
    let (dir, file) = path.rsplit_once('/')?;
    let stem = file.strip_suffix(".rs")?;
    Some(if matches!(stem, "mod" | "lib" | "main") {
        format!("{dir}/")
    } else {
        format!("{dir}/{stem}/")
    })
}

/// Whether `src` spells `name` as a whole word.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn spells_word(src: &str, name: &str) -> bool {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    src.match_indices(name).any(|(at, _)| {
        !word(src[..at].chars().next_back()) && !word(src[at + name.len()..].chars().next())
    })
}

/// Whether a Rust file in a module below `path` (the files a private item of `path` is visible
/// to) spells `name`, or `path` has no module position to judge by (fail closed).
// frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn below_names(cx: &Cx<'_>, path: &str, name: &str) -> bool {
    let Some(prefix) = module_prefix(path) else {
        return true;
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
        .any(|f| f.source().is_none_or(|src| spells_word(&src, name)))
}

/// Per-run state for deciding calls through function values: the scoped bindings of each file
/// and the whole-tree caller analysis. Shared by CAP001 (here) and SYS013 (`edges.rs`).
#[derive(Default)]
pub(crate) struct FunctionValues {
    /// The scoped literal bindings of each file, read on first use.
    literals: BTreeMap<String, gob_symbols::LiteralFunctions>,
    /// Whether every caller of a function passes a closure literal or a fn item.
    flow: super::arg_flow::ArgFlow,
}

impl FunctionValues {
    /// The scoped literal bindings of the file `path` (empty when it has no source).
    fn literals_of(&mut self, cx: &Cx<'_>, path: &str) -> Option<&gob_symbols::LiteralFunctions> {
        let code = cx.code.file(path)?;
        Some(self.literals.entry(path.to_owned()).or_insert_with(|| {
            code.source()
                .map(|src| gob_symbols::literal_functions(&code.language, &src))
                .unwrap_or_default()
        }))
    }

    /// True when the call edge `e` through a function value adds nothing the analysis cannot see:
    /// the name is bound only to function literals or to aliases of items (their bodies and
    /// imports are analysed where they are written), or it is a parameter of a function whose
    /// every caller in the tree passes a literal or a fn item.
    // frob:ticket 01MAD6TG64XDB8QZ25EHH3WNMF
    pub(crate) fn decided(&mut self, cx: &Cx<'_>, e: &StatusEdge) -> bool {
        if !is_function_value_call(e) {
            return false;
        }
        let path = e.from.path();
        let name = spelled_name(e);
        // a call with no known line falls back to the whole-file answer (line 0 is in no scope)
        let line = e.line.map_or(0, |l| l as usize);
        let escapes = |function: &str| below_names(cx, path, function);
        let Some(decided) = self.literals_of(cx, path) else {
            return false;
        };
        if decided.decides_in_crate(&name, line, &escapes) {
            return true;
        }
        let rust = cx.code.file(path).is_some_and(|c| c.language == "rust");
        if rust && let Some(site) = decided.param_site(&name, line) {
            return self.flow.decides(cx, path, &site);
        }
        false
    }
}

/// One uncertain `unbounded-effect/opaque-value` use for every call through a function value whose
/// name the file does not bind only to function literals (C6). Added unless an earlier pass
/// recorded the same atom on the same line of the same unit.
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
#[allow(clippy::too_many_lines)] // one scan: decided, bounded and opaque call sites together
pub(super) fn scan_function_values(cx: &Cx<'_>, uses: &mut Uses) {
    let mut seen = seen_uses(uses);
    let mut values = FunctionValues::default();
    let bounds = Bounds::of(cx);
    let no_literals = gob_symbols::LiteralFunctions::default();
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
        if values.decided(cx, e) {
            tracing::debug!(file = path, line = ?e.line, name = %name, "function value is decided");
            continue;
        }
        let decided = values.literals_of(cx, path).unwrap_or(&no_literals);
        // a call with no known line falls back to the whole-file answer (line 0 is in no scope)
        let line = e.line.map_or(0, |l| l as usize);
        let unit = if cx.owners.units.contains_key(&e.from.to_string()) {
            e.from.to_string()
        } else {
            gob_symbols::Symref::file(path).to_string()
        };
        let Some(owner) = owner_of_use(cx, &unit, path) else {
            continue;
        };
        // frob:ticket 01MA47BVQD5JWEAD49N429W1R8
        if code.language == "rust"
            && let Some(site) = decided.param_site(&name, line)
            && let Some(row) = bounds.get(path, &site.function, &name)
        {
            tracing::debug!(file = path, line = ?e.line, name = %name, function = %site.function, atoms = ?row.atoms, "call through a bounded callback parameter");
            for atom in &row.atoms {
                if !seen.insert((unit.clone(), e.line, atom.clone(), true)) {
                    continue;
                }
                route(
                    uses,
                    &owner,
                    Use {
                        atom: atom.clone(),
                        file: path.to_owned(),
                        unit: unit.clone(),
                        qual: match e.from.target() {
                            Target::Symbol(segs) => segs.clone(),
                            _ => Vec::new(),
                        },
                        line: e.line,
                        offset: None,
                        callee: format!("{name} (callback bound of {})", site.function),
                        certain: true,
                        arg: None,
                        origin: None,
                        delete: false,
                    },
                );
            }
            uses.bounds_used
                .entry((path.to_owned(), site.function.clone(), name.clone()))
                .or_insert_with(|| UsedBound {
                    site,
                    row: row.clone(),
                });
            continue;
        }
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
                origin: None,
                delete: false,
            },
        );
    }
    tracing::info!(added, "function-value calls added as opaque-value uses");
}

/// The callback bounds the model declares, by (file, function, parameter).
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
struct Bounds {
    rows: BTreeMap<(String, String, String), BoundRow>,
}

/// One declared bound, the union of the rows that name the same parameter.
#[derive(Clone, Debug)]
pub(super) struct BoundRow {
    /// The atoms a call through the parameter uses; empty for `may none`.
    pub(super) atoms: BTreeSet<String>,
    /// The node that declares the row (the first, when several do).
    anchor: String,
    /// The .grmb file and byte span of the row.
    file: String,
    span: (usize, usize),
}

/// A bound a call site consumed: the parameter it bounds and the row.
#[derive(Clone, Debug)]
pub(super) struct UsedBound {
    site: gob_symbols::ParamSite,
    row: BoundRow,
}

/// An unverified (or unusable) bound, reported once per row as an Unresolved CAP001 finding.
#[derive(Clone, Debug)]
pub(super) struct BoundNote {
    anchor: String,
    file: String,
    span: (usize, usize),
    message: String,
}

impl Bounds {
    /// Every `callback` row of every node, rows naming one parameter merged by union.
    fn of(cx: &Cx<'_>) -> Self {
        let mut rows: BTreeMap<(String, String, String), BoundRow> = BTreeMap::new();
        for e in cx.model.entities.values() {
            for b in &e.callbacks {
                let key = (b.path.clone(), b.function().to_owned(), b.param.clone());
                let row = rows.entry(key).or_insert_with(|| BoundRow {
                    atoms: BTreeSet::new(),
                    anchor: e.anchor.clone(),
                    file: b.file.clone(),
                    span: (b.span.start, b.span.end),
                });
                row.atoms.extend(b.atoms.iter().cloned());
            }
        }
        tracing::debug!(rows = rows.len(), "callback bounds read");
        Self { rows }
    }

    fn get(&self, path: &str, function: &str, param: &str) -> Option<&BoundRow> {
        self.rows
            .get(&(path.to_owned(), function.to_owned(), param.to_owned()))
    }
}

/// True when the bound `atoms` cover a use of `atom` (an atom, or its parent).
fn within(atoms: &BTreeSet<String>, atom: &str) -> bool {
    atoms.iter().any(|b| provided_covers(b, atom))
}

/// The lines (inclusive) a creation site spans and the function it must not be confused with.
struct Creator {
    file: String,
    first: usize,
    last: usize,
}

/// Verify every bound a call site consumed against the creation sites the checker can see.
///
/// A closure literal passed to the parameter, or a fn item named there, is judged by the uses on
/// its lines (direct and carried across nodes) and by everything its call edges reach. A creator
/// that uses an atom the bound does not cover becomes a certain use of
/// `unbounded-effect/callback-bound` in its own unit. Anything the checker cannot see (callers
/// outside the tree, a value that is not a literal or a name, a row naming no judged parameter)
/// leaves the row an unverified claim, reported as a note.
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub(super) fn verify_bounds(cx: &Cx<'_>, uses: &mut Uses) {
    if uses.bounds_used.is_empty() {
        return;
    }
    let consumed: Vec<((String, String, String), UsedBound)> =
        std::mem::take(&mut uses.bounds_used).into_iter().collect();
    let (violations, notes) = judge_bounds(cx, uses, &consumed);
    uses.bounds_used = consumed.into_iter().collect();
    route_violations(cx, uses, violations);
    uses.bound_notes = notes;
}

/// The violations and unverified-bound notes of every consumed bound, judged against the
/// creation sites the checker can see.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn judge_bounds(
    cx: &Cx<'_>,
    uses: &Uses,
    consumed: &[((String, String, String), UsedBound)],
) -> (Vec<Use>, Vec<BoundNote>) {
    let direct = direct_uses(uses);
    let by_file = uses_by_file(&direct);
    let hops = call_hops(cx);
    let mut walk = Walk::default();
    let mut flow = super::arg_flow::ArgFlow::default();
    let mut violations: Vec<Use> = Vec::new();
    let mut notes: Vec<BoundNote> = Vec::new();
    for ((path, function, param), bound) in consumed {
        let mut unverified: Vec<String> = Vec::new();
        if let Some(why) = flow.unseen(cx, path, &bound.site) {
            unverified.push(why.to_owned());
        }
        for (file, shape) in flow.creators(cx, &bound.site) {
            let creator = match creator_of(cx, file, shape) {
                Ok(c) => c,
                Err(why) => {
                    unverified.push(why);
                    continue;
                }
            };
            let exceeded = exceeding(
                cx, &direct, &by_file, &hops, &mut walk, &creator, function, &bound.row,
            );
            if let Some((offender, atoms)) = exceeded {
                tracing::debug!(file = %creator.file, first = creator.first, function = %function, param = %param, ?atoms, "creator exceeds the declared bound");
                violations.push(Use {
                    atom: gob_rules::unbounded::Cause::CallbackBound.atom(),
                    file: creator.file.clone(),
                    unit: offender.unit.clone(),
                    qual: offender.qual.clone(),
                    line: u32::try_from(creator.first).ok(),
                    offset: None,
                    callee: format!(
                        "callback passed to `{function}` parameter `{param}` exceeds its bound `{}`: it uses {}",
                        shown(&bound.row.atoms),
                        atoms.join(", ")
                    ),
                    certain: true,
                    arg: None, origin: None, delete: false,
                });
            }
        }
        notes.extend(bound_note(
            (path.as_str(), function.as_str(), param.as_str()),
            bound,
            unverified,
        ));
    }
    drop(by_file);
    (violations, notes)
}

/// The direct uses by file, each with its index in `direct`.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn uses_by_file(direct: &[Use]) -> BTreeMap<&str, Vec<(usize, &Use)>> {
    let mut by_file: BTreeMap<&str, Vec<(usize, &Use)>> = BTreeMap::new();
    for (i, u) in direct.iter().enumerate() {
        by_file.entry(u.file.as_str()).or_default().push((i, u));
    }
    by_file
}

/// Route each bound violation to the owner of its unit; one with no owner is dropped.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn route_violations(cx: &Cx<'_>, uses: &mut Uses, violations: Vec<Use>) {
    for v in violations {
        let Some(owner) = owner_of_use(cx, &v.unit, &v.file) else {
            continue;
        };
        route(uses, &owner, v);
    }
}

/// The creator a call passes for a bounded parameter, or why the checker cannot see it.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn creator_of(cx: &Cx<'_>, file: String, shape: gob_symbols::ArgShape) -> Result<Creator, String> {
    match shape {
        gob_symbols::ArgShape::Closure { first, last } => Ok(Creator { file, first, last }),
        gob_symbols::ArgShape::Item(name) => {
            let span = cx
                .code
                .file(&file)
                .and_then(crate::code::CodeFile::source)
                .and_then(|src| gob_symbols::function_span(&src, &name));
            let Some((first, last)) = span else {
                return Err(format!(
                    "`{name}` passed in {file} is not a function defined once in that file"
                ));
            };
            Ok(Creator { file, first, last })
        }
        gob_symbols::ArgShape::Other => Err(format!(
            "a call in {file} passes a value that is not a closure literal or a plain function name (a forwarded parameter, a local or a path)"
        )),
    }
}

/// The note of a bound the checker could not verify, naming what it cannot see; `None` when it saw everything.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn bound_note(
    (path, function, param): (&str, &str, &str),
    bound: &UsedBound,
    mut unverified: Vec<String>,
) -> Option<BoundNote> {
    if unverified.is_empty() {
        return None;
    }
    unverified.sort();
    unverified.dedup();
    Some(BoundNote {
        anchor: bound.row.anchor.clone(),
        file: bound.row.file.clone(),
        span: bound.row.span,
        message: format!(
            "unverified callback bound `{param}` of `{function}` in {path} (`bound {}`): the claim holds only if no unseen creator exceeds it, and the checker cannot see: {}",
            shown(&bound.row.atoms),
            unverified.join("; ")
        ),
    })
}

/// The atoms a bound row declares, as written in a message (`none` when empty).
fn shown(atoms: &BTreeSet<String>) -> String {
    if atoms.is_empty() {
        "none".to_owned()
    } else {
        atoms.iter().cloned().collect::<Vec<_>>().join(", ")
    }
}

/// The first use inside the creator that the bound does not cover, with every uncovered atom.
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
#[allow(clippy::too_many_arguments)] // the verification context, passed as the caller built it
fn exceeding<'u>(
    cx: &Cx<'_>,
    direct: &'u [Use],
    by_file: &BTreeMap<&str, Vec<(usize, &Use)>>,
    hops: &BTreeMap<String, Vec<CallHop>>,
    walk: &mut Walk,
    creator: &Creator,
    function: &str,
    row: &BoundRow,
) -> Option<(&'u Use, Vec<String>)> {
    let inside = |line: Option<u32>| {
        line.and_then(|l| usize::try_from(l).ok())
            .is_some_and(|l| creator.first <= l && l <= creator.last)
    };
    // the call of the bounded function itself shares the closure's first line when the closure is
    // written as its last argument: what the function does is its own, not the callback's
    let is_self = |text: &str| {
        let head = text.split(" -> ").next().unwrap_or(text);
        let name = head.rsplit(['.', ':']).next().unwrap_or(head);
        name.trim() == function
    };
    let mut found: Vec<(&Use, String)> = Vec::new();
    for u in direct
        .iter()
        .filter(|u| u.file == creator.file && inside(u.line))
        .filter(|u| !is_self(&u.callee))
    {
        if !within(&row.atoms, &u.atom) {
            found.push((u, u.atom.clone()));
        }
    }
    for hop in hops
        .get(&creator.file)
        .into_iter()
        .flatten()
        .filter(|h| inside(h.line) && !is_self(&h.text))
    {
        let reached = walk.closure(&hop.to, hop.proven, &mut |target| {
            expand_target(cx, by_file, hops, target)
        });
        for &(idx, _) in reached.iter() {
            let u = &direct[idx];
            if !within(&row.atoms, &u.atom) {
                found.push((u, u.atom.clone()));
            }
        }
    }
    let first = found.first()?.0;
    let mut atoms: Vec<String> = found.into_iter().map(|(_, a)| a).collect();
    atoms.sort();
    atoms.dedup();
    Some((first, atoms))
}

/// One Unresolved CAP001 finding per unverified or unusable bound row, at the node that wrote it.
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
pub(super) fn emit_bound_notes(cx: &Cx<'_>, uses: &Uses, out: &mut crate::eval::Output) {
    for n in &uses.bound_notes {
        let required = cx
            .model
            .entities
            .get(&n.anchor)
            .is_some_and(|e| cx.unknown_gates(e));
        super::emit_unresolved(
            out,
            required,
            "CAP001",
            crate::types::Reason::UnresolvedEdge,
            &n.message,
            &n.anchor,
            Some((n.file.as_str(), n.span)),
        );
    }
}
