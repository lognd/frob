//! The crossing table and the two rules that read the declared flow graph with it (language-v2.md 4, slice L4).
//!
//! The **crossing** of an owner pair `(A, B)` is the set of Must import or call edges from a unit
//! owned at Must by `A` to a unit owned at Must by `B` (flows-v2.md 2: a flow's ends are derived, never
//! written). One table is built from the symbol graph, in sorted order, so nothing a rule prints depends
//! on the order the edges were found in.
//!
//! - FLOW006 `flow-unearned`: a flow between two nodes that own code whose crossing is empty. It is
//!   Unresolved, never clean, when an edge or a file of the subject could be the crossing (a May edge,
//!   a gap, a May-owned end, a file in a language the symbol index does not read).
//! - FLOW007 `flow-dependency-cycle`: a strongly connected component of the declared dependency graph
//!   (every flow, whatever its verb: the subject depends on the object). One finding per component,
//!   naming the cycle and its cheapest cut. It reads declared flows only, so it is never Unresolved.

// frob:ticket 01MA2PM9096HBD96RX665J64MK

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;

use gob_rules::Severity;
use gob_symbols::Status as EdgeStatus;
use grimble_model::ast::EntityKind;

use crate::edges::{End, end_of, is_external_gap, is_subject, needs_graph};
use crate::eval::{Cx, Output};
use crate::model::{Entity, Model};
use crate::types::Reason;

/// How many crossing sites one finding prints.
const SITES: usize = 3;

/// Source languages with no symbol adapter: a node owning one of these files has edges nobody can see.
const BLIND_LANGUAGES: [&str; 14] = [
    "go", "java", "kt", "kts", "c", "cc", "cpp", "h", "hpp", "rb", "php", "swift", "scala", "lua",
];

/// The crossing of every owner pair, and which owners may hide an edge.
#[derive(Debug, Default)]
pub(crate) struct CrossingTable {
    /// Must edges per ordered owner pair, as sorted `path:line: from -> to` sites.
    must: BTreeMap<(String, String), BTreeSet<String>>,
    /// Owners with an edge that is May, a gap, or leaves into a May-owned end.
    open: BTreeSet<String>,
    /// True when an edge starts in code owned at May only: any subject could be it.
    open_any: bool,
    /// Every edge the model cannot place, with the nodes it could end in (dependency claims, CLAIM003).
    hides: Vec<Hide>,
    /// Every edge between two Must-owned nodes (a different pair of owners), for the seam rules.
    pub(crate) edges: Vec<SeamEdge>,
}

/// One edge the model cannot place, kept for the dependency claims.
#[derive(Debug)]
struct Hide {
    /// The node the edge starts in.
    from: String,
    /// The nodes the edge could end in, or `None` when nothing bounds them.
    reach: Option<BTreeSet<String>>,
    /// `path:line: from -> to`.
    site: String,
}

/// One import or call edge between two different nodes, kept for SYS014 and FLOW008 (language-v2 L5).
#[derive(Debug)]
pub(crate) struct SeamEdge {
    /// The referring unit.
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    pub from: String,
    /// The owner of the referring unit.
    pub from_owner: String,
    /// The owner of the target unit.
    pub to_owner: String,
    /// The target unit.
    pub to: gob_symbols::Symref,
    /// True when the edge is Must; a May edge only names a candidate target.
    pub must: bool,
    /// `path:line: from -> to`.
    pub site: String,
    /// True when the edge is an import (a dependency), not a call: it carries no signature.
    pub import: bool,
}

impl CrossingTable {
    /// The Must edges from `a` to `b` as sorted sites; empty when the crossing is empty.
    pub(crate) fn sites(&self, a: &str, b: &str) -> Vec<&str> {
        self.must
            .get(&(a.to_owned(), b.to_owned()))
            .map(|s| s.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    /// How many Must edges cross from `a` to `b`.
    pub(crate) fn count(&self, a: &str, b: &str) -> usize {
        self.must
            .get(&(a.to_owned(), b.to_owned()))
            .map_or(0, BTreeSet::len)
    }

    /// True when an edge the model cannot place exists anywhere: it could end in any node.
    pub(crate) fn any_open(&self) -> bool {
        self.open_any || !self.open.is_empty()
    }

    /// True when an edge the model cannot place could start in `a`.
    pub(crate) fn may_hide_from(&self, a: &str) -> bool {
        self.open_any || self.open.contains(a)
    }

    /// True when an edge the model cannot place starts in `a` and could end in one of `targets`.
    // frob:ticket 01MAFBSYVE3CB8Y3VM60Q6QT2T
    pub(crate) fn may_reach(&self, a: &str, targets: &BTreeSet<String>) -> bool {
        self.open_any || !self.hidden_sites(a, targets, 1).is_empty()
    }

    /// The first `limit` sites of edges starting in `a` that could end in one of `targets`.
    // frob:ticket 01MAFBSYVE3CB8Y3VM60Q6QT2T
    pub(crate) fn hidden_sites(
        &self,
        a: &str,
        targets: &BTreeSet<String>,
        limit: usize,
    ) -> Vec<&str> {
        self.hides
            .iter()
            .filter(|h| h.from == a && h.reach.as_ref().is_none_or(|r| !r.is_disjoint(targets)))
            .map(|h| h.site.as_str())
            .take(limit)
            .collect()
    }

    fn hide(&mut self, from: &End, reach: Option<BTreeSet<String>>, site: String) {
        if let End::Node(n) = from {
            self.hides.push(Hide {
                from: n.clone(),
                reach,
                site,
            });
        }
    }

    fn open_from(&mut self, from: &End) {
        match from {
            End::Node(n) => {
                self.open.insert(n.clone());
            }
            _ => self.open_any = true,
        }
    }
}

/// Build the crossing table of `cx`'s symbol graph.
// frob:ticket 01MA2PM9096HBD96RX665J64MK
// frob:ticket 01MACYTRXHFWNC1X812Y43KZFB
pub(crate) fn build(cx: &Cx<'_>) -> CrossingTable {
    let mut t = CrossingTable::default();
    let mut seen = BTreeSet::new();
    let mut bounds = Bounds::default();
    for edge in cx
        .graph
        .edges_with_status()
        .iter()
        .filter(|e| is_subject(e))
    {
        if !seen.insert((
            edge.from.to_string(),
            edge.to.clone(),
            edge.kind,
            edge.name.clone(),
        )) {
            continue;
        }
        let from = end_of(cx, &edge.from.to_string());
        if matches!(from, End::Foreign) {
            continue;
        }
        let line = edge.line.map_or(String::new(), |l| format!(":{l}"));
        let site = format!("{}{line}: {}", edge.from.path(), crate::edges::spell(edge));
        let Some(to) = &edge.to else {
            if !is_external_gap(edge) {
                t.open_from(&from);
                t.hide(&from, gap_reach(cx, &mut bounds, edge.from.path()), site);
            }
            continue;
        };
        match (&from, end_of(cx, &to.to_string())) {
            (_, End::Foreign) => {}
            (End::Node(a), End::Node(b)) => {
                if a == &b {
                    continue;
                }
                t.edges.push(SeamEdge {
                    from: edge.from.to_string(),
                    from_owner: a.clone(),
                    to_owner: b.clone(),
                    to: to.clone(),
                    must: edge.status == EdgeStatus::Must,
                    site: site.clone(),
                    import: edge.kind == gob_symbols::EdgeKind::Imports,
                });
                if edge.status == EdgeStatus::Must {
                    t.must.entry((a.clone(), b)).or_default().insert(site);
                } else {
                    t.open_from(&from);
                    t.hide(&from, Some(BTreeSet::from([b])), site);
                }
            }
            _ => {
                t.open_from(&from);
                t.hide(&from, None, site);
            }
        }
    }
    t
}

/// What bounds the nodes an unplaced edge could end in, built once per table.
///
/// An import or call is written in one language and names code of that language (a call across
/// languages is a process, FFI or network use, which the capability rules judge, not an edge). A Rust
/// file names only its own crate and the crates it links, so a gap there ends only in a node owning
/// code of those crates. Any other language ends in a node owning a file of the same language, where
/// C and C++ count as one language (one toolchain: a `.cpp` file includes and calls `.c` code).
///
/// Scope of the dependency claims (CLAIM003): they cover same-language code edges. A claim does not
/// see cross-language use (a subprocess, FFI, a socket); the capability rules judge that.
#[derive(Default)]
struct Bounds {
    /// Crate directory to its owners, `None` when one of its units may be owned by anyone.
    crates: Option<BTreeMap<String, Option<BTreeSet<String>>>>,
    /// Language to the owners of its files, `None` when one of them may be owned by anyone.
    langs: Option<BTreeMap<String, Option<BTreeSet<String>>>>,
}

// frob:ticket 01MAFF21ZVCY082R3NKZGKV40K
/// The language bucket of a file: C and C++ share one, every other tag stands alone (the
/// TypeScript adapter already tags JavaScript, JSX and TSX `typescript`).
fn lang_bucket(language: &str) -> &str {
    if language == "cpp" { "c" } else { language }
}

/// The owners of the units of `path`, or `None` when one is owned at May or Unknown, or when the
/// file has no ownership entry (fail closed: nothing bounds it). Unchecked (foreign) units name no node.
// frob:ticket 01MAFBSYVE3CB8Y3VM60Q6QT2T
// frob:ticket 01MAFF21ZVCY082R3NKZGKV40K
fn owners_of_file(cx: &Cx<'_>, path: &str) -> Option<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    let fo = cx.owners.files.get(path)?;
    for u in &fo.units {
        match end_of(cx, u) {
            End::Node(n) => {
                out.insert(n);
            }
            End::Uncertain => return None,
            End::Foreign => {}
        }
    }
    Some(out)
}

/// Fold `owners` into `slot`; `None` is absorbing.
fn merge(slot: &mut Option<BTreeSet<String>>, owners: Option<BTreeSet<String>>) {
    match (slot.as_mut(), owners) {
        (Some(s), Some(o)) => s.extend(o),
        _ => *slot = None,
    }
}

/// The nodes an unplaced edge written in `path` could end in, or `None` when nothing bounds them.
// frob:ticket 01MAFBSYVE3CB8Y3VM60Q6QT2T
// frob:ticket 01MAFF21ZVCY082R3NKZGKV40K
fn gap_reach(cx: &Cx<'_>, bounds: &mut Bounds, path: &str) -> Option<BTreeSet<String>> {
    let info = cx.graph.file_info(path)?;
    if std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("rs"))
    {
        let dirs = cx.graph.rust_reach(path)?;
        let crates = bounds.crates.get_or_insert_with(|| {
            let mut m: BTreeMap<String, Option<BTreeSet<String>>> = BTreeMap::new();
            for (p, _) in cx.graph.files() {
                if let Some(dir) = cx.graph.rust_crate_of(p) {
                    let slot = m
                        .entry(dir.to_owned())
                        .or_insert_with(|| Some(BTreeSet::new()));
                    merge(slot, owners_of_file(cx, p));
                }
            }
            m
        });
        let mut out = Some(BTreeSet::new());
        for d in dirs {
            if let Some(o) = crates.get(&d) {
                merge(&mut out, o.clone());
            }
        }
        return out;
    }
    let langs = bounds.langs.get_or_insert_with(|| {
        let mut m: BTreeMap<String, Option<BTreeSet<String>>> = BTreeMap::new();
        for (p, i) in cx.graph.files() {
            let slot = m
                .entry(lang_bucket(&i.language).to_owned())
                .or_insert_with(|| Some(BTreeSet::new()));
            merge(slot, owners_of_file(cx, p));
        }
        m
    });
    langs.get(lang_bucket(&info.language)).cloned().flatten()
}

/// The resolved, distinct ends of `flow`, when both are nodes.
fn ends_of(flow: &Entity) -> Option<(&str, &str)> {
    match &flow.ends {
        Some((Some(a), Some(b))) if a != b => Some((a.as_str(), b.as_str())),
        _ => None,
    }
}

fn flows(model: &Model) -> impl Iterator<Item = &Entity> {
    model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Flow)
}

/// True when `anchor` is a node that owns code (not `kind external`, not `kind test`).
fn owns_product_code(model: &Model, anchor: &str) -> bool {
    model
        .entities
        .get(anchor)
        .is_some_and(|n| n.kind == EntityKind::Node && !n.external && !n.test_node && n.owns_code())
}

/// True when a file owned by `node` is in a language no adapter reads: its edges are not known.
pub(crate) fn has_blind_file(cx: &Cx<'_>, node: &str) -> bool {
    use crate::types::Role;
    let Some(n) = cx.model.entities.get(node) else {
        return false;
    };
    let owned = n.clauses_of(Role::Owns).map(|c| c.anchor.as_str());
    owned
        .flat_map(|a| cx.rel.clauses.iter().filter(move |r| r.clause.anchor == a))
        .flat_map(|r| r.paths.iter())
        .filter_map(|p| cx.code.file(p))
        .any(|f| f.unreadable || (f.is_opaque() && BLIND_LANGUAGES.contains(&f.hint.tag())))
}

/// Why FLOW006 has no subject, or `None` when a flow joins two nodes that own code.
// frob:ticket 01MA2PM9096HBD96RX665J64MK
pub fn flow006_inapplicable(model: &Model) -> Option<&'static str> {
    if !needs_graph(model) {
        return Some("the model has fewer than two nodes that own code, so no flow has a crossing");
    }
    let any = flows(model)
        .filter_map(ends_of)
        .any(|(a, b)| owns_product_code(model, a) && owns_product_code(model, b));
    (!any).then_some("no flow joins two nodes that own code")
}

/// Why FLOW007 has no subject, or `None` when two flows join distinct nodes.
// frob:ticket 01MA2PM9096HBD96RX665J64MK
pub fn flow007_inapplicable(model: &Model) -> Option<&'static str> {
    (flows(model).filter_map(ends_of).count() < 2).then_some(
        "the model declares fewer than two flows between distinct nodes, so no cycle can exist",
    )
}

/// Evaluate FLOW006 and FLOW007.
// frob:ticket 01MA2PM9096HBD96RX665J64MK
// frob:ticket 01MBB7Z2D3KP23TXNTEA7DDKN3
pub fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    // the table `Cx::crossing_table` builds once per bind, shared with the other readers
    let table = cx.crossing_table();
    flow006(cx, table, out);
    flow007(cx, table, out);
    crate::timed("seam-eval", || crate::seam::evaluate(cx, table, out));
    crate::budget::evaluate(cx, table, out);
    crate::dep_claims::evaluate(cx, table, out);
    crate::flow_view::evaluate(cx, table, out);
}

/// FLOW006 over every flow between two nodes that own code.
// frob:ticket 01MA2PM9096HBD96RX665J64MK
fn flow006(cx: &Cx<'_>, table: &CrossingTable, out: &mut Output) {
    if flow006_inapplicable(cx.model).is_some() {
        return;
    }
    for f in flows(cx.model) {
        let Some((a, b)) = ends_of(f) else { continue };
        if !owns_product_code(cx.model, a) || !owns_product_code(cx.model, b) {
            continue;
        }
        out.count("FLOW006", 1);
        if table.count(a, b) > 0 {
            continue;
        }
        let site = Some((f.file.as_str(), (f.span.start, f.span.end)));
        if table.may_hide_from(a) || has_blind_file(cx, a) {
            out.unresolved_required(
                "FLOW006",
                Reason::UnresolvedEdge,
                &format!(
                    "`{}` has no Must edge from `{a}` to `{b}`, but an edge or a file of `{a}` cannot be placed and could be the crossing, so the flow is not known to be unneeded",
                    f.anchor
                ),
                &f.anchor,
                site,
            );
        } else {
            out.fire(
                "FLOW006",
                Severity::Error,
                format!(
                    "`{}` is unearned: no import or call edge runs from code of `{a}` to code of `{b}`; remove the flow",
                    f.anchor
                ),
                &f.anchor,
                site,
            );
        }
    }
}

/// The declared dependency graph: node to the nodes it depends on, and the flows on each pair.
struct Declared<'m> {
    succ: BTreeMap<&'m str, BTreeSet<&'m str>>,
    flows: BTreeMap<(&'m str, &'m str), Vec<&'m Entity>>,
}

fn declared(model: &Model) -> Declared<'_> {
    let mut d = Declared {
        succ: BTreeMap::new(),
        flows: BTreeMap::new(),
    };
    for f in flows(model) {
        let Some((a, b)) = ends_of(f) else { continue };
        d.succ.entry(a).or_default().insert(b);
        d.succ.entry(b).or_default();
        d.flows.entry((a, b)).or_default().push(f);
    }
    d
}

/// Tarjan's strongly connected components of `succ`, each sorted, in sorted order.
fn components<'m>(succ: &BTreeMap<&'m str, BTreeSet<&'m str>>) -> Vec<Vec<&'m str>> {
    struct St<'a, 'm> {
        succ: &'a BTreeMap<&'m str, BTreeSet<&'m str>>,
        index: BTreeMap<&'m str, usize>,
        low: BTreeMap<&'m str, usize>,
        stack: Vec<&'m str>,
        on: BTreeSet<&'m str>,
        out: Vec<Vec<&'m str>>,
    }
    fn go<'m>(s: &mut St<'_, 'm>, v: &'m str) {
        let i = s.index.len();
        s.index.insert(v, i);
        s.low.insert(v, i);
        s.stack.push(v);
        s.on.insert(v);
        for &w in &s.succ[v] {
            if !s.index.contains_key(w) {
                go(s, w);
                let lw = s.low[w];
                let lv = s.low.get_mut(v).expect("visited");
                *lv = (*lv).min(lw);
            } else if s.on.contains(w) {
                let iw = s.index[w];
                let lv = s.low.get_mut(v).expect("visited");
                *lv = (*lv).min(iw);
            }
        }
        if s.low[v] == s.index[v] {
            let mut comp = Vec::new();
            while let Some(w) = s.stack.pop() {
                s.on.remove(w);
                comp.push(w);
                if w == v {
                    break;
                }
            }
            comp.sort_unstable();
            s.out.push(comp);
        }
    }
    let mut s = St {
        succ,
        index: BTreeMap::new(),
        low: BTreeMap::new(),
        stack: Vec::new(),
        on: BTreeSet::new(),
        out: Vec::new(),
    };
    for &v in succ.keys() {
        if !s.index.contains_key(v) {
            go(&mut s, v);
        }
    }
    s.out.sort();
    s.out
}

/// The shortest path from `from` back to `to` inside `comp`, neighbours taken in sorted order.
fn path_back<'m>(
    succ: &BTreeMap<&'m str, BTreeSet<&'m str>>,
    comp: &BTreeSet<&'m str>,
    from: &'m str,
    to: &'m str,
) -> Vec<&'m str> {
    let mut prev: BTreeMap<&str, &str> = BTreeMap::new();
    let mut queue = VecDeque::from([from]);
    let mut seen = BTreeSet::from([from]);
    while let Some(cur) = queue.pop_front() {
        if cur == to {
            break;
        }
        for &next in succ[cur].iter().filter(|next| comp.contains(*next)) {
            if seen.insert(next) {
                prev.insert(next, cur);
                queue.push_back(next);
            }
        }
    }
    let mut path = vec![to];
    let mut at = to;
    while at != from {
        let Some(&before) = prev.get(at) else { break };
        path.push(before);
        at = before;
    }
    path.reverse();
    path
}

/// The short name of a node anchor: `node/x` is `x`.
fn short(anchor: &str) -> &str {
    anchor.strip_prefix("node/").unwrap_or(anchor)
}

/// FLOW007 over the strongly connected components of the declared graph.
// frob:ticket 01MA2PM9096HBD96RX665J64MK
fn flow007(cx: &Cx<'_>, table: &CrossingTable, out: &mut Output) {
    if flow007_inapplicable(cx.model).is_some() {
        return;
    }
    let d = declared(cx.model);
    out.count("FLOW007", d.flows.values().map(Vec::len).sum());
    for comp in components(&d.succ).into_iter().filter(|c| c.len() > 1) {
        let set: BTreeSet<&str> = comp.iter().copied().collect();
        // The cheapest cut: the pair inside the component with the fewest crossing edges; the names
        // break ties, so the choice never depends on the order edges or flows were found in.
        let cut = d
            .flows
            .keys()
            .filter(|(a, b)| set.contains(a) && set.contains(b))
            .min_by_key(|(a, b)| (table.count(a, b), *a, *b))
            .copied()
            .expect("a component of two nodes holds a flow");
        let (a, b) = cut;
        let mut names: Vec<&str> = d.flows[&cut].iter().map(|f| f.anchor.as_str()).collect();
        names.sort_unstable();
        let route = path_back(&d.succ, &set, b, a);
        let cycle = std::iter::once(a)
            .chain(route.iter().copied())
            .map(short)
            .collect::<Vec<_>>()
            .join(" => ");
        let count = table.count(a, b);
        let sites = table.sites(a, b);
        let shown = if sites.is_empty() {
            "no crossing edge".to_owned()
        } else {
            let more = sites.len().saturating_sub(SITES);
            let mut listed = sites[..sites.len().min(SITES)].join("; ");
            if more > 0 {
                write!(listed, "; and {more} more").ok();
            }
            format!("{count} crossing edge(s): {listed}")
        };
        let first = d.flows[&cut]
            .iter()
            .min_by_key(|f| &f.anchor)
            .expect("a pair holds a flow");
        out.fire(
            "FLOW007",
            Severity::Error,
            format!(
                "the declared dependency graph has a cycle {cycle}; cheapest cut: remove `{}` ({shown}). Data cycles are legal, a dependency cycle is not",
                names.join("`, `")
            ),
            &format!(
                "cycle/{}",
                comp.iter().map(|n| short(n)).collect::<Vec<_>>().join("+")
            ),
            Some((first.file.as_str(), (first.span.start, first.span.end))),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::lang_bucket;

    // frob:ticket 01MAFF21ZVCY082R3NKZGKV40K
    // frob:tests crates/grimble-bind/src/crossing.rs::lang_bucket
    #[test]
    fn c_and_cpp_share_a_bucket_and_other_tags_stand_alone() {
        assert_eq!(lang_bucket("cpp"), lang_bucket("c"));
        assert_ne!(lang_bucket("python"), lang_bucket("rust"));
        assert_eq!(lang_bucket("typescript"), "typescript");
    }
}
