//! COV001: public functions and methods that no test reaches.
//!
//! Reach is forward from every test function: the resolved and ambiguous call
//! edges of the symbol graph, plus the unique-name call scan that
//! `frob-tests` uses as a backstop for calls the graph cannot see (macro
//! arguments, calls across workspace crates). A `frob:tests` directive naming
//! a symbol covers it as well.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::path::Path;

use rayon::prelude::*;

use frob_tests::catalog::is_test_fn;
use frob_tests::reach::{Sources, called_names, dynamic_calls, engine_roots};
use gob_directives::Binding;
use gob_directives::DirectiveRecord;
use gob_languages::Language;
use gob_rules::Out;
use gob_symbols::{
    Admit, CallEdge, CrateDeps, EdgeKind, Fidelity, Status, StatusEdge, SymbolGraph, SymbolKind,
    SymbolRecord, Symref, Target,
};
use gob_text::TextRange;

use crate::rules::cov001::Cov001;
use crate::unity::EnabledPack;

/// True for functions and methods.
fn is_callable(rec: &SymbolRecord) -> bool {
    matches!(rec.kind, SymbolKind::Function | SymbolKind::Method)
}

// frob:ticket 01M43A5DJT8XBQYEK36F0KSGKF
// frob:ticket 01M6VRR46TR8D8C4TG0GYNK2NK
/// Number of test-capable source files (Rust, Python, C# and TypeScript) in `graph`: the subjects `COV001` examines.
///
/// Zero while the walk holds Rust files means the graph came up empty, so a
/// clean `COV001` would be silence, not a pass.
pub(crate) fn test_capable_files(graph: &SymbolGraph) -> usize {
    graph
        .records()
        .filter(|r| matches!(r.symref.target(), Target::File))
        .filter(|r| {
            matches!(
                Language::detect(r.symref.path()),
                Some(
                    Language::Rust
                        | Language::Python
                        | Language::CSharp
                        | Language::TypeScript
                        | Language::Tsx
                )
            )
        })
        .count()
}

type Adjacency = HashMap<Symref, Vec<Symref>>;

// frob:ticket 01M9KP6M6PW2B5X42ZED2KJ8PR
/// Forward call adjacency twice over, `(must, maybe)`.
///
/// Both hold the graph's resolved edges plus the unique-name edges found in function bodies;
/// `maybe` adds the ambiguous edges. The body scan, the costly part, runs once for the pair.
fn adjacency(graph: &SymbolGraph, sources: &mut Sources) -> (Adjacency, Adjacency) {
    let mut adj: Adjacency = HashMap::new();
    for edge in graph.call_edges() {
        if let CallEdge::Resolved { caller, callee } = edge {
            adj.entry(caller.clone()).or_default().push(callee.clone());
        }
    }
    let callables: Vec<&SymbolRecord> = graph.records().filter(|r| is_callable(r)).collect();
    let mut by_name: HashMap<&str, Vec<&Symref>> = HashMap::new();
    for r in &callables {
        if let Some(n) = r.symref.name() {
            by_name.entry(n).or_default().push(&r.symref);
        }
    }
    for r in &callables {
        let Some(text) = sources.get(r.symref.path()) else {
            continue;
        };
        let range = usize::try_from(u32::from(r.span.start())).unwrap_or(usize::MAX)
            ..usize::try_from(u32::from(r.span.end())).unwrap_or(usize::MAX);
        let Some(body) = text.get(range) else {
            continue;
        };
        for name in called_names(body) {
            if let Some([only]) = by_name.get(name.as_str()).map(Vec::as_slice)
                && **only != r.symref
            {
                adj.entry(r.symref.clone())
                    .or_default()
                    .push((*only).clone());
            }
        }
    }
    let mut maybe = adj.clone();
    for edge in graph.call_edges() {
        if let CallEdge::Ambiguous { caller, candidates } = edge {
            maybe
                .entry(caller.clone())
                .or_default()
                .extend(candidates.iter().cloned());
        }
    }
    (adj, maybe)
}

// frob:ticket 01M9AEK3FSD5DK067ZDN67GMZQ
/// Every symbol reachable from `tests` over `adj`, the tests included.
fn reach_of(tests: &BTreeSet<Symref>, adj: &HashMap<Symref, Vec<Symref>>) -> HashSet<Symref> {
    let mut reached = gob_ir::reach::reachable(tests.iter().cloned(), |s, out| {
        out.extend(adj.get(s).into_iter().flatten().cloned());
    });
    reached.extend(tests.iter().cloned());
    reached
}

/// An unresolved call in a test's reach that could be a call of some callable.
#[derive(Debug, Clone)]
struct Poison {
    /// True when the call's qualifier pins exactly this callable among the candidates.
    pinned: bool,
    /// The call site: `file:line` and the call text.
    site: String,
    /// What the call's qualifier says, for the message.
    how: String,
    /// Why the engine, not the code, picks the callee, when the pack names the call as dynamic.
    dynamic: Option<&'static str>,
}

/// Dynamic-call reasons keyed by (file, line, callee name).
type DynamicReasons = HashMap<(String, u32, String), &'static str>;

/// The `file:line: text` call site of `e`, the text in backticks.
fn site_of(e: &StatusEdge) -> String {
    format!(
        "{}:{}: `{}`",
        e.from.path(),
        e.line.unwrap_or(0),
        e.text.as_deref().unwrap_or("?")
    )
}

// frob:ticket 01M9GNEFYWF8KTPV3HZ0APFXK1
/// The callers of unknown-status `Calls` edges that poison the reach of any of `tests`.
fn poisoned_by_tests(graph: &SymbolGraph, tests: &BTreeSet<Symref>) -> HashSet<Symref> {
    graph.poisoned_by_reach(tests, &[EdgeKind::Calls])
}

// frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
/// The callables each unresolved call in a test's reach could be, matched on (qualifier, name).
///
/// A qualifier-less call keeps the broad name match; a qualified one only
/// admits callables its qualifier cannot rule out (`SymbolGraph::admits`).
fn poison_map(
    graph: &SymbolGraph,
    tests: &BTreeSet<Symref>,
    by_name: &HashMap<&str, Vec<&SymbolRecord>>,
    deps: &mut CrateDeps,
    dynamic: &DynamicReasons,
) -> HashMap<Symref, Poison> {
    let poisoned = poisoned_by_tests(graph, tests);
    let mut out: HashMap<Symref, Poison> = HashMap::new();
    // `file_can_reach` answers per file pair, so repeated names over the same files cost one lookup.
    let mut reach: HashMap<(&str, &str), bool> = HashMap::new();
    for e in graph
        .edges_with_status()
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls && e.status == Status::Unknown)
        .filter(|e| poisoned.contains(&e.from))
    {
        let Some(cands) = e.name.as_deref().and_then(|n| by_name.get(n)) else {
            continue;
        };
        let linked: Vec<&SymbolRecord> = cands
            .iter()
            .copied()
            .filter(|r| {
                *reach
                    .entry((e.from.path(), r.symref.path()))
                    .or_insert_with(|| deps.file_can_reach(e.from.path(), r.symref.path()))
            })
            .collect();
        let admitted: Vec<(&SymbolRecord, Admit)> = match &e.qualifier {
            None => linked.iter().map(|r| (*r, Admit::Maybe)).collect(),
            Some(q) => linked
                .iter()
                .map(|r| (*r, graph.admits(q, r)))
                .filter(|(_, a)| *a != Admit::No)
                .collect(),
        };
        let only_one = admitted.len() == 1;
        let how = e.qualifier.as_ref().map_or_else(
            || "no qualifier is known".to_owned(),
            gob_symbols::CallQualifier::describe,
        );
        let reason = e.line.zip(e.name.as_ref()).and_then(|(line, name)| {
            dynamic
                .get(&(e.from.path().to_owned(), line, name.clone()))
                .copied()
        });
        for (rec, a) in admitted {
            let pinned = only_one && a == Admit::Pinned;
            let better = out.get(&rec.symref).is_none_or(|p| pinned && !p.pinned);
            if better {
                out.insert(
                    rec.symref.clone(),
                    Poison {
                        pinned,
                        site: site_of(e),
                        how: how.clone(),
                        dynamic: reason,
                    },
                );
            }
        }
    }
    tracing::debug!(
        poisoned_callables = out.len(),
        "COV001 qualifier-matched poison"
    );
    out
}

/// For each callable reached only through May edges, the ambiguous call that first made it so.
///
/// Walks forward from every May edge leaving the Must-reached set; callables
/// further down inherit the label of the May edge that started their chain.
fn may_sites<'g>(
    graph: &'g SymbolGraph,
    must: &HashSet<Symref>,
) -> HashMap<&'g Symref, &'g StatusEdge> {
    let mut out: HashMap<&Symref, &StatusEdge> = HashMap::new();
    let mut calls_from: HashMap<&Symref, Vec<&StatusEdge>> = HashMap::new();
    let mut queue: VecDeque<(&Symref, &StatusEdge)> = VecDeque::new();
    for e in graph
        .edges_with_status()
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls && e.to.is_some())
    {
        calls_from.entry(&e.from).or_default().push(e);
        if let (Some(to), true) = (&e.to, e.status == Status::May && must.contains(&e.from))
            && !must.contains(to)
            && !out.contains_key(to)
            && e.line.is_some()
        {
            out.insert(to, e);
            queue.push_back((to, e));
        }
    }
    while let Some((n, label)) = queue.pop_front() {
        for e in calls_from.get(n).into_iter().flatten() {
            if let Some(to) = &e.to
                && !must.contains(to)
                && !out.contains_key(to)
            {
                out.insert(to, label);
                queue.push_back((to, label));
            }
        }
    }
    out
}

/// Why `rec` is neither covered nor provably uncovered, naming the ambiguous call site.
fn unresolved_reach(
    rec: &SymbolRecord,
    maybe: &HashSet<Symref>,
    maybe_sites: &HashMap<&Symref, &StatusEdge>,
    poison: &HashMap<Symref, Poison>,
) -> Option<String> {
    if let Some(e) = maybe_sites.get(&rec.symref) {
        return Some(format!(
            "it is reached only through ambiguous (May) calls, e.g. {}",
            site_of(e)
        ));
    }
    if maybe.contains(&rec.symref) {
        return Some("it is reached only through ambiguous (May) calls".to_owned());
    }
    poison.get(&rec.symref).map(|p| {
        let strength = if p.pinned { "names it" } else { "may name it" };
        let named = p.dynamic.map_or_else(String::new, |r| format!("; {r}"));
        format!(
            "a test reaches the unresolved call {} that {strength} ({}{named})",
            p.site, p.how
        )
    })
}

fn declared(graph: &SymbolGraph, directives: &[DirectiveRecord]) -> HashSet<Symref> {
    let mut out = HashSet::new();
    for d in directives
        .iter()
        .filter(|d| d.namespace == "frob" && d.verb == "tests")
    {
        if d.source.is_some() {
            let Some(target) = d.args.positional.first() else {
                continue;
            };
            match graph.resolve(&target.value) {
                Ok(r) => {
                    out.insert(r.symref.clone());
                }
                Err(gob_symbols::ResolveError::Ambiguous(c)) => out.extend(c),
                Err(gob_symbols::ResolveError::NotFound(missing)) => {
                    tracing::debug!(target = %target.value, ?missing, "coverage target not found");
                }
            }
        } else if let Binding::Symbol(s) = &d.bound {
            out.insert(s.clone());
        }
    }
    out
}

// frob:ticket 01M44YQXS4BXE0X07FBYR0STJ5
/// The engine entry points the root config's `unity` pack makes roots; empty when the pack is not enabled.
fn unity_roots(
    pack: Option<&EnabledPack>,
    graph: &SymbolGraph,
    sources: &mut Sources,
) -> BTreeSet<Symref> {
    let Some((gate, pack)) = pack else {
        return BTreeSet::new();
    };
    let mut roots = engine_roots(graph, sources, &pack.vocab);
    roots.retain(|s| gate.is_active_for(s.path()));
    tracing::info!(
        roots = roots.len(),
        "unity engine entry points are reach roots"
    );
    roots
}

// frob:ticket 01M5FX89B11DR9HP9QH19GKAYY
/// The reason of each dynamic call the root config's `unity` pack names; empty when the pack is not enabled.
///
/// Only calls in files the pack gate is active for count, so a path outside the gate keeps its
/// anonymous unresolved reason.
fn unity_dynamic(
    pack: Option<&EnabledPack>,
    graph: &SymbolGraph,
    sources: &mut Sources,
) -> DynamicReasons {
    let Some((gate, pack)) = pack else {
        return DynamicReasons::new();
    };
    let reasons: DynamicReasons = dynamic_calls(graph, sources, &pack.vocab)
        .into_iter()
        .filter(|(path, _)| gate.is_active_for(path))
        .map(|(path, c)| ((path, c.line, c.callee), c.call.reason()))
        .collect();
    tracing::info!(
        calls = reasons.len(),
        "unity dynamic calls name their unresolved edges"
    );
    reasons
}

/// The COV001 caveat naming the files parsed partially, when there are any.
fn partial_parse_message(graph: &SymbolGraph) -> Option<String> {
    let partial = frob_ack::partial_parse_files(graph);
    let (first, _) = partial.first()?;
    Some(format!(
        "{} file(s) parsed partially (first `{first}`); callables inside a parse hole are unseen, so COV001 is undecided for them",
        partial.len()
    ))
}

/// The byte bounds of `range`, as the located `Out` emitters take them.
pub(crate) fn bounds(range: TextRange) -> (usize, usize) {
    (range.start().to_usize(), range.end().to_usize())
}

// frob:ticket 01M5AG2DZAMJP4MBZAZVDJC1HF
/// True when the adapter of `path` stops short of F2 (resolved references), the level COV001 needs.
fn below_reach_fidelity(graph: &SymbolGraph, path: &str) -> bool {
    graph
        .file_info(path)
        .is_some_and(|i| !i.is_opaque() && i.fidelity < Fidelity::F2)
}

// frob:ticket 01M5AG2DZAMJP4MBZAZVDJC1HF
// frob:ticket 01M9M2RP2P8YNMTH8Z4PVB66AW
// frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
/// The COV001 caveat naming the opaque text files (no adapter, so no symbols), when there are any.
///
/// Binary artifacts hold no text and files frob wrote itself are not counted.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn opaque_message(graph: &SymbolGraph, sources: &mut Sources) -> Option<String> {
    let opaque = opaque_text_files(graph, sources);
    let first = opaque.first()?;
    tracing::info!(
        count = opaque.len(),
        first,
        "COV001 skips opaque text files"
    );
    Some(format!(
        "{} opaque text file(s) (no adapter, first `{first}`) were not examined: no adapter provides test items or references",
        opaque.len()
    ))
}

/// The graph's opaque files that hold text and that frob did not write itself.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn opaque_text_files<'g>(graph: &'g SymbolGraph, sources: &mut Sources) -> Vec<&'g str> {
    let candidates: Vec<&str> = graph
        .files()
        .filter(|(_, i)| i.is_opaque())
        .map(|(p, _)| p)
        .filter(|p| !crate::util::is_frob_owned(p))
        .collect();
    sources.preload(candidates.iter().copied());
    let sources = &*sources;
    candidates
        .into_par_iter()
        .filter(|p| {
            sources
                .peek(p)
                .is_some_and(|t| !gob_check::is_binary(p, t.as_bytes()))
        })
        .collect()
}

// frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
// frob:ticket 01M9KP6M6PW2B5X42ZED2KJ8PR
// frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
/// COV001 over the repo: public functions and methods with no test reaching them.
pub(crate) fn cov001(
    root: &Path,
    graph: &SymbolGraph,
    directives: &[DirectiveRecord],
    unity: Option<&EnabledPack>,
    out: &mut Out<'_, Cov001>,
) {
    let mut sources = Sources::new(root);
    sources.preload(graph.records().map(|r| r.symref.path()));
    let records: Vec<&SymbolRecord> = graph.records().collect();
    // One contiguous run of records per worker keeps `is_test_fn`'s last-file cache warm; the set is order-free.
    let tests: BTreeSet<Symref> = records
        .par_iter()
        .filter(|r| is_test_fn(r, sources.peek(r.symref.path())))
        .map(|r| r.symref.clone())
        .collect::<Vec<_>>()
        .into_iter()
        .collect();
    let engine = unity_roots(unity, graph, &mut sources);
    let seeds: BTreeSet<Symref> = tests.union(&engine).cloned().collect();
    let (must_adj, maybe_adj) = adjacency(graph, &mut sources);
    let must = reach_of(&seeds, &must_adj);
    let maybe = reach_of(&seeds, &maybe_adj);
    let mut by_name: HashMap<&str, Vec<&SymbolRecord>> = HashMap::new();
    for r in graph.records().filter(|r| is_callable(r)) {
        if let Some(n) = r.symref.name() {
            by_name.entry(n).or_default().push(r);
        }
    }
    let dynamic = unity_dynamic(unity, graph, &mut sources);
    let poison = poison_map(graph, &tests, &by_name, &mut CrateDeps::new(root), &dynamic);
    let reached = must;
    let maybe_sites = may_sites(graph, &reached);
    let covered = declared(graph, directives);
    tracing::debug!(
        tests = tests.len(),
        reached = reached.len(),
        declared = covered.len(),
        "COV001 reach computed"
    );
    if let Some(message) = partial_parse_message(graph) {
        out.unresolved(message);
    }
    if let Some(message) = opaque_message(graph, &mut sources) {
        out.unresolved(message);
    }
    for rec in graph.public_api() {
        if !is_callable(rec)
            || rec.implements.is_some()
            || gob_symbols::is_test_path(rec.symref.path())
            || tests.contains(&rec.symref)
            || engine.contains(&rec.symref)
            || reached.contains(&rec.symref)
            || covered.contains(&rec.symref)
        {
            continue;
        }
        let path = rec.symref.path();
        let (start, end) = bounds(rec.span);
        let kind = format!("{:?}", rec.kind).to_lowercase();
        if let Some(why) = unresolved_reach(rec, &maybe, &maybe_sites, &poison) {
            tracing::info!(symref = %rec.symref, %why, "COV001 unresolved");
            out.unresolved_range_in(
                path,
                start,
                end,
                format!(
                    "public {kind} `{}`: cannot tell whether a test reaches it, {why}",
                    rec.symref
                ),
            );
            continue;
        }
        if below_reach_fidelity(graph, path) {
            tracing::info!(symref = %rec.symref, "COV001 unresolved: adapter fidelity below F2");
            out.unresolved_range_in(
                path,
                start,
                end,
                format!(
                    "public {kind} `{}`: the adapter resolves no references (below F2), so a test reaching it cannot be certified",
                    rec.symref
                ),
            );
            continue;
        }
        out.fire_range_in(
            path,
            start,
            end,
            format!(
                "public {kind} `{}` is reached by no test; add one or bind it with `frob:tests`",
                rec.symref
            ),
        );
    }
}
