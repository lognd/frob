//! CYCLE001: import cycles between crates (or files outside any crate).

// frob:ticket 01M3Z7141TW2H3HXJRK1QBHP7T
// frob:ticket 01M7BJPF2BB15JWV88XXFEA9MD

use std::collections::{BTreeMap, BTreeSet};

use gob_rules::{Severity, UnresolvedReason};
use gob_symbols::{EdgeKind, Status, SymbolGraph};

use crate::dead::{in_test, test_scaffolding};
use crate::{CYCLE, Verdict};

/// Node-index adjacency: `adj[n]` is the sorted successors of node `n`.
type Adj = Vec<BTreeSet<usize>>;

/// Strongly connected components with more than one node, each sorted (iterative Tarjan).
fn cycles(adj: &Adj) -> Vec<BTreeSet<usize>> {
    let n = adj.len();
    let mut index = vec![usize::MAX; n];
    let mut low = vec![0; n];
    let mut on = vec![false; n];
    let mut stack = Vec::new();
    let mut next = 0;
    let mut out = Vec::new();
    for root in 0..n {
        if index[root] != usize::MAX {
            continue;
        }
        let mut work = vec![(root, adj[root].iter().copied().collect::<Vec<_>>(), 0usize)];
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on[root] = true;
        while let Some((v, succ, i)) = work.last_mut() {
            let v = *v;
            if let Some(&w) = succ.get(*i) {
                *i += 1;
                if index[w] == usize::MAX {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on[w] = true;
                    work.push((w, adj[w].iter().copied().collect(), 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
            } else {
                work.pop();
                if let Some((p, _, _)) = work.last() {
                    low[*p] = low[*p].min(low[v]);
                }
                if low[v] == index[v] {
                    let mut comp = BTreeSet::new();
                    while let Some(w) = stack.pop() {
                        on[w] = false;
                        comp.insert(w);
                        if w == v {
                            break;
                        }
                    }
                    if comp.len() > 1 {
                        out.push(comp);
                    }
                }
            }
        }
    }
    out
}

/// True when an edge leaves test or bench code: a test unit, a unit under `tests/`, or a unit under a
/// `benches/` directory. Cargo builds benches with dev-dependencies and allows a crate to dev-depend
/// on one that depends on it, so such an edge never makes a build cycle.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn is_dev_edge(from: &str, tests: &BTreeSet<String>, parents: &BTreeMap<String, String>) -> bool {
    grimble_bind::eval::is_test_unit(from) || is_bench_unit(from) || in_test(from, tests, parents)
}

/// True when the unit's file sits under a `benches/` directory (a Cargo bench target).
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn is_bench_unit(from: &str) -> bool {
    let path = from.split("::").next().unwrap_or(from);
    path.split('/').rev().skip(1).any(|seg| seg == "benches")
}

/// Findings for import cycles, and the number of nodes examined.
// frob:ticket 01M9PYC8VAYV24XZ358BVMPZGJ
pub(crate) fn check(
    graph: &SymbolGraph,
    crates: &BTreeMap<String, String>,
) -> (Vec<Verdict>, usize) {
    let node_of = |file: &str| crates.get(file).cloned().unwrap_or_else(|| file.to_owned());
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut first_file: Vec<String> = Vec::new();
    let mut intern = |name: String, file: &str| -> usize {
        let next = ids.len();
        let id = *ids.entry(name).or_insert(next);
        if id == first_file.len() {
            first_file.push(file.to_owned());
        } else if file < first_file[id].as_str() {
            file.clone_into(&mut first_file[id]);
        }
        id
    };
    let (tests, parents) = test_scaffolding(graph);
    let mut must: Vec<(usize, usize)> = Vec::new();
    let mut may: Vec<(usize, usize)> = Vec::new();
    let mut may_site: BTreeMap<(usize, usize), String> = BTreeMap::new();
    for e in graph.edges_with_status() {
        if !matches!(
            e.kind,
            EdgeKind::Imports | EdgeKind::Calls | EdgeKind::References
        ) {
            continue;
        }
        let Some(to) = &e.to else { continue };
        let from = e.from.to_string();
        if is_dev_edge(&from, &tests, &parents) {
            tracing::debug!(%from, "CYCLE001 skips a dev-dependency edge from test code");
            continue;
        }
        let a = intern(node_of(e.from.path()), e.from.path());
        let b = intern(node_of(to.path()), to.path());
        if a == b {
            continue;
        }
        match e.status {
            Status::Must => must.push((a, b)),
            Status::May => {
                may.push((a, b));
                let site = may_site
                    .entry((a, b))
                    .or_insert_with(|| e.from.path().to_owned());
                if e.from.path() < site.as_str() {
                    e.from.path().clone_into(site);
                }
            }
            Status::Unknown => {}
        }
    }
    let mut names = vec![String::new(); ids.len()];
    for (name, &i) in &ids {
        names[i].clone_from(name);
    }
    let crate_names: BTreeSet<&String> = crates.values().collect();
    let rootless: Vec<bool> = names.iter().map(|n| !crate_names.contains(n)).collect();
    let findings = findings_of(&names, &rootless, &first_file, &must, &may, &may_site);
    tracing::debug!(
        nodes = names.len(),
        cycles = findings.len(),
        "CYCLE001 evaluated"
    );
    (findings, names.len())
}

// frob:ticket 01M9PYC8VAYV24XZ358BVMPZGJ
/// Cycle findings over interned `must` and `may` edges; May edges touching a file outside any crate
/// (`rootless[node]`) are ignored, since such a file is its own node and a possible edge there proves nothing.
fn findings_of(
    names: &[String],
    rootless: &[bool],
    first_file: &[String],
    must: &[(usize, usize)],
    may: &[(usize, usize)],
    may_site: &BTreeMap<(usize, usize), String>,
) -> Vec<Verdict> {
    let mut strict: Adj = vec![BTreeSet::new(); names.len()];
    for &(a, b) in must {
        strict[a].insert(b);
    }
    let mut loose = strict.clone();
    for &(a, b) in may {
        if rootless[a] || rootless[b] {
            tracing::debug!(from = %names[a], to = %names[b], "CYCLE001 skips a May edge at a file outside any crate");
            continue;
        }
        loose[a].insert(b);
    }
    let sure = cycles(&strict);
    let mut findings = Vec::new();
    for comp in &sure {
        findings.push(report(comp, names, first_file, None));
    }
    for comp in cycles(&loose) {
        if !sure.contains(&comp) {
            findings.push(report_may(
                &comp, names, first_file, &strict, &loose, may_site,
            ));
        }
    }
    findings
}

/// Shortest path `from` to `to` over `adj`, staying inside `comp`, as node indices including both ends.
// frob:ticket 01M9PYC8VAYV24XZ358BVMPZGJ
fn shortest_path(adj: &Adj, comp: &BTreeSet<usize>, from: usize, to: usize) -> Option<Vec<usize>> {
    let mut prev: BTreeMap<usize, usize> = BTreeMap::new();
    let mut queue = std::collections::VecDeque::from([from]);
    let mut seen = BTreeSet::from([from]);
    while let Some(v) = queue.pop_front() {
        if v == to {
            let mut path = vec![v];
            let mut at = v;
            while let Some(&p) = prev.get(&at) {
                path.push(p);
                at = p;
            }
            path.reverse();
            return Some(path);
        }
        for &w in &adj[v] {
            if comp.contains(&w) && seen.insert(w) {
                prev.insert(w, v);
                queue.push_back(w);
            }
        }
    }
    None
}

/// A May-only component narrowed to its shortest cycle through a May edge: names the cycle and the
/// May edge to resolve, anchored at the file holding that edge.
// frob:ticket 01M9PYC8VAYV24XZ358BVMPZGJ
fn report_may(
    comp: &BTreeSet<usize>,
    names: &[String],
    first_file: &[String],
    strict: &Adj,
    loose: &Adj,
    may_site: &BTreeMap<(usize, usize), String>,
) -> Verdict {
    let mut best: Option<(Vec<usize>, (usize, usize))> = None;
    for &a in comp {
        for &b in &loose[a] {
            if !comp.contains(&b) || strict[a].contains(&b) {
                continue;
            }
            let Some(path) = shortest_path(loose, comp, b, a) else {
                continue;
            };
            if best.as_ref().is_none_or(|(c, _)| path.len() + 1 < c.len()) {
                let mut cycle = vec![a];
                cycle.extend(path);
                best = Some((cycle, (a, b)));
            }
        }
    }
    let Some((cycle, (a, b))) = best else {
        return report(comp, names, first_file, Some(UnresolvedReason::EdgeMay));
    };
    let route: Vec<&str> = cycle.iter().map(|&i| names[i].as_str()).collect();
    let file = may_site
        .get(&(a, b))
        .map_or(first_file[a].as_str(), String::as_str);
    Verdict::unresolved(
        CYCLE,
        UnresolvedReason::EdgeMay,
        (file, (0, 0)),
        format!(
            "possible import cycle {} (resolve the May import edge {} -> {} in {file})",
            route.join(" -> "),
            names[a],
            names[b],
        ),
        format!("cycle/{}", route[..route.len() - 1].join(",")),
    )
}

/// One cycle finding naming every member.
fn report(
    comp: &BTreeSet<usize>,
    names: &[String],
    first_file: &[String],
    reason: Option<UnresolvedReason>,
) -> Verdict {
    let members: Vec<&str> = comp.iter().map(|&i| names[i].as_str()).collect();
    let anchor = format!("cycle/{}", members.join(","));
    let file = comp
        .iter()
        .map(|&i| first_file[i].as_str())
        .min()
        .unwrap_or("");
    let site = (file, (0, 0));
    match reason {
        None => Verdict::fire(
            CYCLE,
            Severity::Error,
            site,
            format!("import cycle between {}", members.join(", ")),
            anchor,
        ),
        Some(r) => Verdict::unresolved(
            CYCLE,
            r,
            site,
            format!(
                "possible import cycle between {} (needs a May import edge)",
                members.join(", ")
            ),
            anchor,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    fn files(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("f{i}.rs")).collect()
    }

    /// Node 0 is a file outside any crate; the rest are crates.
    fn rootless(n: usize) -> Vec<bool> {
        (0..n).map(|i| i == 0).collect()
    }

    // frob:ticket 01M9PYC8VAYV24XZ358BVMPZGJ
    #[test]
    fn test_units_are_dev_edges() {
        // frob:tests crates/grimble-arch/src/cycle.rs::is_dev_edge
        let none = BTreeSet::new();
        let parents = BTreeMap::new();
        assert!(is_dev_edge("crates/a/tests/it.rs::case", &none, &parents));
        assert!(!is_dev_edge("crates/a/src/lib.rs::run", &none, &parents));
        let marked = BTreeSet::from(["crates/a/src/lib.rs::tests".to_owned()]);
        let child = BTreeMap::from([(
            "crates/a/src/lib.rs::tests.case".to_owned(),
            "crates/a/src/lib.rs::tests".to_owned(),
        )]);
        assert!(is_dev_edge(
            "crates/a/src/lib.rs::tests.case",
            &marked,
            &child
        ));
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn bench_units_are_dev_edges() {
        // frob:tests crates/grimble-arch/src/cycle.rs::is_bench_unit
        assert!(is_bench_unit("crates/a/benches/ic.rs::run"));
        assert!(is_bench_unit("crates/a/benches/ic.rs"));
        assert!(!is_bench_unit("crates/a/src/benches.rs::run"));
        assert!(!is_bench_unit("crates/a/src/lib.rs::benches"));
        let none = BTreeSet::new();
        assert!(is_dev_edge(
            "crates/a/benches/ic.rs::check_cold",
            &none,
            &BTreeMap::new()
        ));
    }

    // frob:ticket 01M9PYC8VAYV24XZ358BVMPZGJ
    #[test]
    fn may_cycle_through_a_crateless_file_is_ignored() {
        // frob:tests crates/grimble-arch/src/cycle.rs::findings_of
        let n = names(&["loose.rs", "a", "b"]);
        let may = [(0, 1), (1, 2), (2, 0)];
        assert!(findings_of(&n, &rootless(3), &files(3), &[], &may, &BTreeMap::new()).is_empty());
    }

    // frob:ticket 01M9PYC8VAYV24XZ358BVMPZGJ
    #[test]
    fn may_cycle_between_crates_is_unresolved() {
        // frob:tests crates/grimble-arch/src/cycle.rs::findings_of
        let n = names(&["loose.rs", "a", "b"]);
        let may = [(1, 2), (2, 1), (0, 1)];
        let found = findings_of(&n, &rootless(3), &files(3), &[], &may, &BTreeMap::new());
        assert_eq!(found.len(), 1);
    }

    // frob:ticket 01M9PYC8VAYV24XZ358BVMPZGJ
    #[test]
    fn must_cycle_between_crates_is_reported() {
        // frob:tests crates/grimble-arch/src/cycle.rs::findings_of
        let n = names(&["loose.rs", "a", "b"]);
        let must = [(1, 2), (2, 1)];
        let found = findings_of(
            &n,
            &rootless(3),
            &files(3),
            &must,
            &[(0, 1)],
            &BTreeMap::new(),
        );
        assert_eq!(found.len(), 1);
    }

    // frob:ticket 01M9PYC8VAYV24XZ358BVMPZGJ
    #[test]
    fn must_cycle_through_a_crateless_file_is_still_reported() {
        // frob:tests crates/grimble-arch/src/cycle.rs::findings_of
        let n = names(&["loose.rs", "a"]);
        let found = findings_of(
            &n,
            &rootless(2),
            &files(2),
            &[(0, 1), (1, 0)],
            &[],
            &BTreeMap::new(),
        );
        assert_eq!(found.len(), 1);
    }

    // frob:ticket 01M9PYC8VAYV24XZ358BVMPZGJ
    #[test]
    fn may_cycle_names_the_one_edge_and_its_file() {
        // frob:tests crates/grimble-arch/src/cycle.rs::report_may
        let n = names(&["x", "a", "b", "c", "d"]);
        let may = [(1, 2), (2, 1), (2, 3), (3, 4), (4, 2)];
        let sites = BTreeMap::from([((1, 2), "crates/a/src/lib.rs".to_owned())]);
        let found = findings_of(&n, &rootless(5), &files(5), &[], &may, &sites);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].file, "crates/a/src/lib.rs");
        assert!(
            found[0].message.contains("a -> b -> a"),
            "{}",
            found[0].message
        );
        assert!(!found[0].message.contains("-> d"), "{}", found[0].message);
    }
}
