//! SYS013: an import or call edge between two owners with no flow between them.
//!
//! The edges come from the one symbol graph of the snapshot (`gob-symbols`: TS and TSX imports,
//! calls and JSX component uses, Python, C# and Rust calls), the owners from the owner function
//! of binding.md 2.6, and the permission from the model's flows (language-v2.md 3.1: a flow's subject
//! depends on its object, so an edge from unit A to unit B needs a flow whose subject owns A and
//! whose object owns B; a flow the other way round is `against-direction`, and a Must edge from a
//! product node into a `kind test` node is `into-test`). Per binding.md 6, a P+ rule fires only
//! from `lo`: both ends owned at Must and the edge itself Must. An edge whose target is Unknown
//! or May, or whose end owner is May or Unknown, is Unresolved at every trust level and never
//! reads clean.

// frob:ticket 01M48FXAG32KFM90XWVFS8AX88
// frob:ticket 01M4FGXX1F6W7Z1K22NFSW5067

use std::collections::{BTreeMap, BTreeSet};

use gob_rules::Severity;
use gob_symbols::{CrateDeps, EdgeKind, GapReason, Status as EdgeStatus, StatusEdge, SymbolGraph};
use gob_walk::Owner;
use grimble_model::ast::EntityKind;

use crate::code::Code;
use crate::eval::{Cx, Output, path_of};
use crate::model::Model;
use crate::types::Reason;

/// The rule id.
const RULE: &str = "SYS013";

/// How many example edges one aggregated finding names.
const EXAMPLES: usize = 3;

/// True when the model has two nodes that own code: the only models SYS013 can apply to.
pub fn needs_graph(model: &Model) -> bool {
    model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.external && e.owns_code())
        .count()
        >= 2
}

/// Why SYS013 has no subject, or `None` when two code-owning nodes and an edge exist.
pub fn sys013_inapplicable(model: &Model, graph: &SymbolGraph) -> Option<&'static str> {
    if !needs_graph(model) {
        return Some(
            "the model has fewer than two nodes that own code, so no edge can cross owners",
        );
    }
    (!graph.edges_with_status().iter().any(is_subject))
        .then_some("the snapshot has no import or call edge to check")
}

pub(crate) fn is_subject(e: &StatusEdge) -> bool {
    matches!(e.kind, EdgeKind::Imports | EdgeKind::Calls)
}

/// What the owner function says about one end of an edge.
pub(crate) enum End {
    /// Exactly this node owns it.
    Node(String),
    /// Some node may own it, or its file hides what owns it.
    Uncertain,
    /// No node claims it: unchecked (binding.md B6).
    Foreign,
}

pub(crate) fn end_of(cx: &Cx<'_>, symref: &str) -> End {
    if let Some(uo) = cx.owners.units.get(symref) {
        return match &uo.merged.owner {
            Owner::Must(n) => End::Node(n.as_str().to_owned()),
            Owner::Foreign => End::Foreign,
            Owner::May(_) | Owner::Unknown(_) => End::Uncertain,
        };
    }
    match cx.owners.files.get(path_of(symref)) {
        Some(fo) if fo.expanded => End::Uncertain,
        _ => End::Foreign,
    }
}

/// How many edges cross one owner pair, and the first few as `(file, text)`.
type Crossing = (usize, Vec<(String, String)>);

/// Edges grouped by what they say, before findings are written.
#[derive(Default)]
struct Tally {
    /// Refused owner pairs by reason, with how many edges cross them and the first few as `(file, text)`.
    crossing: BTreeMap<(&'static str, String, String), Crossing>,
    /// Owner pairs a flow joins, as `(subject, object)`.
    declared: BTreeSet<(String, String)>,
    /// Unresolved edges per (reason, owner label) with example texts.
    soft: BTreeMap<(&'static str, String), (Reason, usize, Vec<String>)>,
    /// Callers that already carry an Unresolved for a call: one per caller names the reason.
    callers: BTreeSet<String>,
}

impl Tally {
    fn soft(&mut self, reason: Reason, owner: &str, example: String) {
        let e = self
            .soft
            .entry((reason.code(), owner.to_owned()))
            .or_insert((reason, 0, Vec::new()));
        e.1 += 1;
        if e.2.len() < EXAMPLES {
            e.2.push(example);
        }
    }
}

/// True the first time `edge`'s caller is seen for a call Unresolved (imports are never deduplicated).
fn first_call_of_caller(t: &mut Tally, edge: &StatusEdge) -> bool {
    edge.kind != EdgeKind::Calls || t.callers.insert(edge.from.to_string())
}

pub(crate) fn spell(edge: &StatusEdge) -> String {
    let to = edge
        .to
        .as_ref()
        .map(ToString::to_string)
        .or_else(|| edge.name.clone())
        .unwrap_or_else(|| "?".to_owned());
    format!("{} -> {to}", edge.from)
}

/// Every owner pair some flow joins, as `(subject, object)`: the subject's code may name the object's.
// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
fn declared_pairs(model: &Model) -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    for e in model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Flow)
    {
        if let Some((Some(a), Some(b))) = &e.ends {
            out.insert((a.clone(), b.clone()));
        }
    }
    out
}

/// True for a gap edge that names nothing in the repository: an external import, or a call whose
/// callee has no candidate anywhere (a standard-library or third-party call), so it crosses no owners.
// frob:ticket 01M9KTGG6CFSJ47GMBRH2GX60D
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
pub(crate) fn is_external_gap(edge: &StatusEdge) -> bool {
    match edge.reason {
        Some(GapReason::External) => true,
        Some(GapReason::Unbound) => edge.kind == EdgeKind::Calls,
        _ => false,
    }
}

/// True when `owner` names a node declared `kind test`: its code exercises the design, it is not
/// a component the design moves data through, so its edges need no flow.
// frob:ticket 01M9PV5Z0Z3Y3XYVP4DBKT1VY2
fn is_test_owner(cx: &Cx<'_>, owner: &str) -> bool {
    cx.model.entities.values().any(|e| {
        e.kind == EntityKind::Node
            && e.test_node
            && (e.anchor == owner || e.anchor.strip_prefix("node/") == Some(owner))
    })
}

// frob:ticket 01M9KTGG6CFSJ47GMBRH2GX60D
// frob:ticket 01M9PV5Z0Z3Y3XYVP4DBKT1VY2
// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
fn classify(cx: &Cx<'_>, edge: &StatusEdge, out: &mut Output, t: &mut Tally) {
    out.count(RULE, 1);
    let from = end_of(cx, &edge.from.to_string());
    if matches!(from, End::Foreign) {
        return;
    }
    if matches!(&from, End::Node(n) if is_test_owner(cx, n)) {
        return;
    }
    let owner_label = match &from {
        End::Node(n) => n.as_str(),
        _ => "an uncertain owner",
    };
    let Some(to) = &edge.to else {
        // A gap: nothing can be claimed about the target, except that a package outside the
        // repository is not an edge between owners at all.
        if is_external_gap(edge) {
            return;
        }
        if first_call_of_caller(t, edge) {
            t.soft(Reason::UnresolvedEdge, owner_label, spell(edge));
        }
        return;
    };
    let to_end = end_of(cx, &to.to_string());
    match (&from, to_end) {
        (_, End::Foreign) => {}
        (End::Node(a), End::Node(b)) => {
            if a == &b {
                return;
            }
            let into_test = is_test_owner(cx, &b);
            if !into_test && t.declared.contains(&(a.clone(), b.clone())) {
                return;
            }
            if edge.kind == EdgeKind::Calls && edge.status != EdgeStatus::Must {
                // A May call fans out to every same-named method (a receiver of unknown type, or an
                // ambiguous name): the target is no evidence of an edge, so no target is named.
                if first_call_of_caller(t, edge) {
                    t.soft(
                        Reason::UnresolvedEdge,
                        owner_label,
                        format!(
                            "{} -> <call on a receiver of unknown type or an ambiguous name>",
                            edge.from
                        ),
                    );
                }
                return;
            }
            if edge.status == EdgeStatus::Must {
                let reason = if into_test {
                    "into-test"
                } else if t.declared.contains(&(b.clone(), a.clone())) {
                    "against-direction"
                } else {
                    "undeclared"
                };
                let (n, shown) = t.crossing.entry((reason, a.clone(), b)).or_default();
                *n += 1;
                if shown.len() < EXAMPLES {
                    shown.push((edge.from.path().to_owned(), spell(edge)));
                }
            } else {
                t.soft(Reason::UnresolvedEdge, owner_label, spell(edge));
            }
        }
        _ => t.soft(Reason::MayOnlyOwner, owner_label, spell(edge)),
    }
}

/// The symbol graph of the folded `code`, assembled from the file views the fold already made.
pub fn build_graph(root: &std::path::Path, code: &Code) -> SymbolGraph {
    let files = code
        .files
        .iter()
        .filter_map(|f| f.symbols().cloned())
        .collect();
    let mut deps = CrateDeps::new(root);
    let graph = SymbolGraph::from_files_with_deps(files, &mut deps);
    tracing::info!(
        edges = graph.edges_with_status().len(),
        "symbol graph assembled for SYS013"
    );
    graph
}

/// The sentence that says why one owner pair is refused.
fn why_text(why: &str, a: &str, b: &str) -> String {
    match why {
        "into-test" => format!(
            "reach into a `kind test` node (into-test): nothing may depend on test code, so `{b}` cannot be named by `{a}`"
        ),
        "against-direction" => format!(
            "run against the direction of the flow between them (against-direction): its subject is `{b}`, so `{a}` may not name `{b}`; reverse the flow or remove the dependency"
        ),
        _ => format!("with no flow `flow NAME : {a} calls|reads|writes {b}` (undeclared)"),
    }
}

/// Evaluate SYS013 over the edges of `graph`.
pub fn sys013(cx: &Cx<'_>, out: &mut Output) {
    if !needs_graph(cx.model) {
        // The graph may exist for the CAP rules; with one code-owning node no edge crosses owners.
        return;
    }
    let graph = cx.graph;
    let mut t = Tally {
        declared: declared_pairs(cx.model),
        ..Tally::default()
    };
    let mut seen = BTreeSet::new();
    for edge in graph.edges_with_status().iter().filter(|e| is_subject(e)) {
        if seen.insert((
            edge.from.to_string(),
            edge.to.clone(),
            edge.kind,
            edge.name.clone(),
        )) {
            classify(cx, edge, out, &mut t);
        }
    }
    for ((why, a, b), (n, edges)) in t.crossing {
        let shown = edges
            .iter()
            .map(|(_, e)| e.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        let site = edges.first().map(|(f, _)| f.clone());
        out.fire(
            RULE,
            Severity::Error,
            format!(
                "{n} edge(s) from `{a}` to `{b}` {}: {shown}",
                why_text(why, &a, &b)
            ),
            &format!("edge/{a}->{b}"),
            site.as_deref().map(|f| (f, (0, 0))),
        );
    }
    for ((_, owner), (reason, n, examples)) in t.soft {
        // Required at every trust level (language-v2.md 3.4): an edge the model cannot place is
        // never clean, whatever the trust of the node it starts in.
        crate::caps::emit_unresolved(
            out,
            true,
            RULE,
            reason,
            &format!(
                "{n} edge(s) from {owner} cannot be placed between owners ({}): {}",
                reason.code(),
                examples.join("; ")
            ),
            &format!("edge/{owner}|{}", reason.code()),
            None,
        );
    }
    tracing::info!(
        subjects = out.subjects.get(RULE).copied().unwrap_or(0),
        "SYS013 evaluated"
    );
}
/// The rule id of `public-outside-surface`.
const SURFACE_RULE: &str = "SYS014";

/// True when some node declares a `surface`: the only models SYS014 can apply to.
pub fn has_surface(model: &Model) -> bool {
    model
        .entities
        .values()
        .any(|e| e.kind == EntityKind::Node && !e.surface.is_empty())
}

/// Why SYS014 has no subject, or `None` when a node declares a `surface` and the snapshot has edges.
pub fn sys014_inapplicable(model: &Model, graph: &SymbolGraph) -> Option<&'static str> {
    if !has_surface(model) {
        return Some("no node declares a `surface`, so no symbol has an intended public API");
    }
    (!graph.edges_with_status().iter().any(is_subject))
        .then_some("the snapshot has no import or call edge to check")
}

/// The `surface` selectors of the node `owner`, empty when it writes none.
fn surface_of<'m>(cx: &'m Cx<'_>, owner: &str) -> &'m [gob_walk::Selector] {
    cx.model
        .entities
        .values()
        .find(|e| {
            e.kind == EntityKind::Node
                && (e.anchor == owner || e.anchor.strip_prefix("node/") == Some(owner))
        })
        .map_or(&[], |e| e.surface.as_slice())
}

/// Evaluate SYS014 over the edges of `graph`: a symbol of node N visible outside N and reached by an
/// edge from another node, though N's `surface` does not select it. A node with no `surface` is
/// never checked; an edge that is not Must is Unresolved.
// frob:ticket 01M9XQJ65K88WZ7AKDAZHVPZ1Y
pub fn sys014(cx: &Cx<'_>, out: &mut Output) {
    if !has_surface(cx.model) {
        return;
    }
    let mut crossing: BTreeMap<(String, String), Crossing> = BTreeMap::new();
    let mut soft: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for edge in cx
        .graph
        .edges_with_status()
        .iter()
        .filter(|e| is_subject(e))
    {
        if !seen.insert((edge.from.to_string(), edge.to.clone(), edge.kind)) {
            continue;
        }
        let Some(to) = &edge.to else { continue };
        let (End::Node(a), End::Node(b)) = (
            end_of(cx, &edge.from.to_string()),
            end_of(cx, &to.to_string()),
        ) else {
            continue;
        };
        if a == b || is_test_owner(cx, &a) {
            continue;
        }
        let surface = surface_of(cx, &b);
        if surface.is_empty() {
            continue;
        }
        let Some(rec) = cx.graph.get(to) else {
            continue;
        };
        if rec.visibility == gob_symbols::Visibility::Private {
            continue;
        }
        if surface
            .iter()
            .any(|s| gob_walk::selects_unit_or_enclosing(s, to.path(), to.segments()))
        {
            continue;
        }
        out.count(SURFACE_RULE, 1);
        if edge.status == EdgeStatus::Must {
            let (n, shown) = crossing.entry((a, b)).or_default();
            *n += 1;
            if shown.len() < EXAMPLES {
                shown.push((edge.from.path().to_owned(), spell(edge)));
            }
        } else {
            let e = soft.entry(b).or_default();
            e.0 += 1;
            if e.1.len() < EXAMPLES {
                e.1.push(spell(edge));
            }
        }
    }
    for ((a, b), (n, edges)) in crossing {
        let shown = edges
            .iter()
            .map(|(_, e)| e.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        let site = edges.first().map(|(f, _)| f.clone());
        out.fire(
            SURFACE_RULE,
            Severity::Error,
            format!(
                "{n} edge(s) from `{a}` reach public symbols of `{b}` outside its `surface`: {shown}"
            ),
            &format!("surface/{a}->{b}"),
            site.as_deref().map(|f| (f, (0, 0))),
        );
    }
    for (b, (n, examples)) in soft {
        out.unresolved(
            SURFACE_RULE,
            Reason::UnresolvedEdge,
            &format!(
                "{n} edge(s) into `{b}` outside its `surface` are not proven ({}): {}",
                Reason::UnresolvedEdge.code(),
                examples.join("; ")
            ),
            &format!("surface/{b}"),
            None,
        );
    }
    tracing::info!(
        subjects = out.subjects.get(SURFACE_RULE).copied().unwrap_or(0),
        "SYS014 evaluated"
    );
}
