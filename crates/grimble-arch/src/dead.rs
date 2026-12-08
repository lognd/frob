//! DEAD001: private functions and methods nothing references.

// frob:ticket 01M3Z7141TW2H3HXJRK1QBHP7T

use std::collections::{BTreeMap, BTreeSet};

use gob_rules::{Severity, UnresolvedReason};
use gob_symbols::{EdgeBasis, EdgeKind, Status, SymbolGraph, SymbolKind, SymbolRecord, Symref};

use crate::{DEAD, Verdict};

/// What reaches a unit.
#[derive(Default)]
struct Reach {
    must: bool,
    may: bool,
}

/// True when `inner` is `outer` or lies inside it.
fn within(inner: &Symref, outer: &Symref) -> bool {
    inner.path() == outer.path() && inner.segments().starts_with(outer.segments())
}

/// True when the unit, or any unit enclosing it, is a test (`#[test]`, `#[cfg(test)]`): test scaffolding is an entry point.
pub(crate) fn in_test(
    key: &str,
    tests: &BTreeSet<String>,
    parents: &BTreeMap<String, String>,
) -> bool {
    let mut cur = key;
    // A parent chain longer than the map is a cycle: a malformed graph must not hang the pass.
    for _ in 0..=parents.len() {
        if tests.contains(cur) {
            return true;
        }
        match parents.get(cur) {
            Some(p) => cur = p,
            None => return false,
        }
    }
    false
}

/// The last segment of a spelled callee (`a::b`, `a.b`).
pub(crate) fn last_segment(name: &str) -> &str {
    name.rsplit([':', '.']).next().unwrap_or(name)
}

/// A symref string without the `[dupN]` mark on its last segment: cfg-gated variants of one function share reachability.
pub(crate) fn undup(key: &str) -> &str {
    match key.rfind("[dup") {
        Some(i) if key.ends_with(']') => &key[..i],
        _ => key,
    }
}

/// True for a file under a `benches/` directory: `criterion_group!` names its functions in item-level macro tokens.
fn is_bench_file(path: &str) -> bool {
    path.split('/').any(|seg| seg == "benches")
}

/// The symrefs marked as tests and the child-to-parent map used to find enclosing test units.
pub(crate) fn test_scaffolding(
    graph: &SymbolGraph,
) -> (BTreeSet<String>, BTreeMap<String, String>) {
    let tests = graph
        .records()
        .filter(|r| r.test)
        .map(|r| r.symref.to_string())
        .collect();
    let parents = graph
        .records()
        .filter_map(|r| Some((r.symref.to_string(), r.parent.as_ref()?.to_string())))
        .collect();
    (tests, parents)
}

/// True for a C# method the engine calls by name (`Awake`, `Update`): an entry point, never dead.
fn is_engine_entry(rec: &SymbolRecord, is_entry: &dyn Fn(&str) -> bool) -> bool {
    let named = rec.symref.name().is_some_and(|n| is_entry(undup(n)));
    let root = named
        && std::path::Path::new(rec.symref.path())
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("cs"));
    if root {
        tracing::debug!(unit = %rec.symref, "DEAD001 skips an engine entry point");
    }
    root
}

/// The private functions and methods that `DEAD001` examines.
fn candidates_of<'g>(
    graph: &'g SymbolGraph,
    is_entry: &dyn Fn(&str) -> bool,
) -> Vec<&'g SymbolRecord> {
    let public: BTreeSet<String> = graph
        .public_api()
        .iter()
        .map(|r| r.symref.to_string())
        .collect();
    let kinds: BTreeMap<String, SymbolKind> = graph
        .records()
        .map(|r| (r.symref.to_string(), r.kind))
        .collect();
    let (tests, parents) = test_scaffolding(graph);
    graph
        .records()
        .filter(|r| matches!(r.kind, SymbolKind::Function | SymbolKind::Method))
        .filter(|r| !public.contains(&r.symref.to_string()))
        .filter(|r| r.symref.name() != Some("main") && r.implements.is_none())
        .filter(|r| {
            r.parent
                .as_ref()
                .is_none_or(|p| kinds.get(&p.to_string()) != Some(&SymbolKind::Trait))
        })
        .filter(|r| !grimble_bind::eval::is_test_unit(&r.symref.to_string()))
        .filter(|r| !is_bench_file(r.symref.path()))
        .filter(|r| !is_engine_entry(r, is_entry))
        .filter(|r| !in_test(&r.symref.to_string(), &tests, &parents))
        .collect()
}

// frob:ticket 01M98T29CWQZNV6MDHM7YTFTZP
// frob:ticket 01M999P2C6XKRKR6R1B3JFP6JX
/// Per call site (caller, line, callee text), how many distinct workspace units it may call.
///
/// The cfg-gated variants of one function (`[dupN]`) are one unit, and so are repeated edges to the same target.
fn name_only_fanout(graph: &SymbolGraph) -> BTreeMap<(String, Option<u32>, Option<String>), usize> {
    let mut targets: BTreeMap<(String, Option<u32>, Option<String>), BTreeSet<String>> =
        BTreeMap::new();
    for e in graph.edges_with_status() {
        if let (EdgeKind::Calls, Status::May, Some(to)) = (e.kind, e.status, &e.to) {
            targets
                .entry((e.from.to_string(), e.line, e.text.clone()))
                .or_default()
                .insert(undup(&to.to_string()).to_owned());
        }
    }
    targets.into_iter().map(|(k, v)| (k, v.len())).collect()
}

/// A function-value reference: the referring unit, the spelled name and the path written before it.
type ValueKey = (String, String, Option<String>);

// frob:ticket 01M9BQE8A59S0RQPDC2P3KPVNZ
/// The [`ValueKey`] of the reference to `name` (as written under `qualifier`) from `from`.
fn value_key(from: &str, name: &str, qualifier: Option<&gob_symbols::CallQualifier>) -> ValueKey {
    (
        from.to_owned(),
        name.to_owned(),
        qualifier.map(|q| format!("{q:?}")),
    )
}

// frob:ticket 01M999P2C6XKRKR6R1B3JFP6JX
// frob:ticket 01M9BQE8A59S0RQPDC2P3KPVNZ
/// Per referring unit, spelled name and written path, how many distinct targets a function-value reference may mean.
///
/// Naming one function twice from one unit, or naming it in cfg-gated variants, is still one target.
fn value_fanout(graph: &SymbolGraph) -> BTreeMap<ValueKey, usize> {
    let mut targets: BTreeMap<ValueKey, BTreeSet<String>> = BTreeMap::new();
    for e in graph.edges_with_status() {
        if let (EdgeKind::References, Status::May, Some(name), Some(to)) =
            (e.kind, e.status, &e.name, &e.to)
        {
            targets
                .entry(value_key(&e.from.to_string(), name, e.qualifier.as_ref()))
                .or_default()
                .insert(undup(&to.to_string()).to_owned());
        }
    }
    targets.into_iter().map(|(k, v)| (k, v.len())).collect()
}

/// True when `key` or a unit enclosing it is in `dead`: what a dead unit calls is not a use.
fn inside_dead(key: &str, dead: &BTreeSet<String>, parents: &BTreeMap<String, String>) -> bool {
    let mut cur = key;
    for _ in 0..=parents.len() {
        if dead.contains(undup(cur)) {
            return true;
        }
        match parents.get(cur) {
            Some(p) => cur = p,
            None => return false,
        }
    }
    false
}

/// How many candidates each name-only call site and each function-value reference may mean.
///
/// Both depend only on the graph, so the dead-cluster rounds share one copy.
struct Fanouts {
    /// Per name-only call site (see [`name_only_fanout`]).
    name_only: BTreeMap<(String, Option<u32>, Option<String>), usize>,
    /// Per referring unit and spelled name (see [`value_fanout`]).
    value: BTreeMap<ValueKey, usize>,
}

/// The fan-outs of `graph`, computed once.
fn fanouts_of(graph: &SymbolGraph) -> Fanouts {
    Fanouts {
        name_only: name_only_fanout(graph),
        value: value_fanout(graph),
    }
}

// frob:ticket 01M9BQE8A59S0RQPDC2P3KPVNZ
/// How each unit is reached, and the names spelled by unresolved calls; edges leaving a `dead` unit are ignored.
fn reach_of<'g>(
    graph: &'g SymbolGraph,
    dead: &BTreeSet<String>,
    parents: &BTreeMap<String, String>,
    fanouts: &Fanouts,
) -> (BTreeMap<String, Reach>, BTreeSet<&'g str>) {
    let mut reach: BTreeMap<String, Reach> = BTreeMap::new();
    let mut spelled: BTreeSet<&str> = BTreeSet::new();
    let (fanout, value_fanout) = (&fanouts.name_only, &fanouts.value);
    for e in graph.edges_with_status() {
        if !matches!(
            e.kind,
            EdgeKind::Calls | EdgeKind::References | EdgeKind::Imports
        ) {
            continue;
        }
        if !dead.is_empty() && inside_dead(&e.from.to_string(), dead, parents) {
            continue;
        }
        match &e.to {
            Some(to) => {
                if within(&e.from, to) {
                    continue;
                }
                let r = reach.entry(undup(&to.to_string()).to_owned()).or_default();
                match e.status {
                    Status::Must => r.must = true,
                    // A call site with exactly one candidate, however it was found, can only mean that unit.
                    Status::May
                        if e.kind == EdgeKind::Calls
                            && fanout.get(&(e.from.to_string(), e.line, e.text.clone()))
                                == Some(&1) =>
                    {
                        tracing::debug!(unit = %to, "DEAD001 sole name-only candidate counts as reached");
                        r.must = true;
                    }
                    // A function value naming exactly one unit can only mean that unit.
                    Status::May
                        if e.kind == EdgeKind::References
                            && e.basis == EdgeBasis::Symbolic
                            && e.name.as_ref().is_some_and(|n| {
                                let key = value_key(&e.from.to_string(), n, e.qualifier.as_ref());
                                value_fanout.get(&key) == Some(&1)
                            }) =>
                    {
                        tracing::debug!(unit = %to, "DEAD001 sole function-value reference counts as reached");
                        r.must = true;
                    }
                    Status::May => r.may = true,
                    Status::Unknown => {}
                }
            }
            None => {
                if let Some(n) = &e.name {
                    spelled.insert(last_segment(n));
                }
            }
        }
    }
    (reach, spelled)
}

/// Findings for dead private functions and methods, and the candidates examined; `is_entry` names engine entry points.
pub(crate) fn check(graph: &SymbolGraph, is_entry: &dyn Fn(&str) -> bool) -> (Vec<Verdict>, usize) {
    let candidates = candidates_of(graph, is_entry);
    let (reach, spelled) = settled_reach(graph, &candidates);
    judge(&candidates, &reach, &spelled)
}

/// Most rounds of the dead-cluster search before it falls back to counting every edge.
const MAX_ROUNDS: usize = 64;

/// Reach with edges leaving dead candidates ignored, so a function used only by dead code (or only by
/// itself through a cycle) is dead too. Every candidate starts dead and is revived when live code reaches it.
fn settled_reach<'g>(
    graph: &'g SymbolGraph,
    candidates: &[&SymbolRecord],
) -> (BTreeMap<String, Reach>, BTreeSet<&'g str>) {
    let parents: BTreeMap<String, String> = graph
        .records()
        .filter_map(|r| Some((r.symref.to_string(), r.parent.as_ref()?.to_string())))
        .collect();
    let mut dead: BTreeSet<String> = candidates
        .iter()
        .map(|r| undup(&r.symref.to_string()).to_owned())
        .collect();
    let fanouts = fanouts_of(graph);
    for _ in 0..MAX_ROUNDS {
        let (reach, spelled) = reach_of(graph, &dead, &parents, &fanouts);
        let revived: Vec<String> = candidates
            .iter()
            .filter(|r| dead.contains(undup(&r.symref.to_string())))
            .filter(|r| {
                let hit = reach.get(undup(&r.symref.to_string()));
                hit.is_some_and(|h| h.must || h.may)
                    || spelled.contains(undup(r.symref.name().unwrap_or("unit")))
            })
            .map(|r| undup(&r.symref.to_string()).to_owned())
            .collect();
        if revived.is_empty() {
            return (reach, spelled);
        }
        for k in &revived {
            dead.remove(k);
        }
    }
    tracing::warn!("DEAD001 dead-cluster search did not settle; counting every edge");
    reach_of(graph, &BTreeSet::new(), &parents, &fanouts)
}

/// Verdicts for each candidate given how it is reached.
fn judge(
    candidates: &[&SymbolRecord],
    reach: &BTreeMap<String, Reach>,
    spelled: &BTreeSet<&str>,
) -> (Vec<Verdict>, usize) {
    let mut findings = Vec::new();
    for rec in candidates {
        let key = rec.symref.to_string();
        let name = undup(rec.symref.name().unwrap_or("unit"));
        let site = (
            rec.symref.path(),
            (
                usize::try_from(u32::from(rec.span.start())).unwrap_or(0),
                usize::try_from(u32::from(rec.span.end())).unwrap_or(0),
            ),
        );
        let r = reach.get(undup(&key));
        if r.is_some_and(|r| r.must) {
            continue;
        }
        if r.is_some_and(|r| r.may) {
            tracing::debug!(unit = %key, "DEAD001 only a May edge reaches the unit");
            findings.push(Verdict::unresolved(
                DEAD,
                UnresolvedReason::EdgeMay,
                site,
                format!("`{name}` is reached only through a possible (May) edge"),
                key,
            ));
        } else if spelled.contains(name) {
            tracing::debug!(unit = %key, "DEAD001 an unresolved call spells the name");
            findings.push(Verdict::unresolved(
                DEAD,
                UnresolvedReason::EdgeUnknown,
                site,
                format!("`{name}` may be reached by an unresolved call"),
                key,
            ));
        } else {
            findings.push(Verdict::fire(
                DEAD,
                Severity::Error,
                site,
                format!("`{name}` is private and nothing references it"),
                key,
            ));
        }
    }
    (findings, candidates.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two units that name each other as parent.
    fn cycle() -> BTreeMap<String, String> {
        [("a", "b"), ("b", "a")]
            .map(|(c, p)| (c.to_owned(), p.to_owned()))
            .into()
    }

    // frob:tests crates/grimble-arch/src/dead.rs::in_test
    #[test]
    fn a_parent_cycle_ends_the_test_walk_instead_of_hanging() {
        assert!(!in_test("a", &BTreeSet::new(), &cycle()));
        let tests: BTreeSet<String> = ["b".to_owned()].into();
        assert!(in_test("a", &tests, &cycle()));
    }

    // frob:tests crates/grimble-arch/src/dead.rs::inside_dead
    #[test]
    fn a_parent_cycle_ends_the_dead_walk_instead_of_hanging() {
        assert!(!inside_dead("a", &BTreeSet::new(), &cycle()));
        let dead: BTreeSet<String> = ["b".to_owned()].into();
        assert!(inside_dead("a", &dead, &cycle()));
    }
}
