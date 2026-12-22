//! The primal graph of a rule and its two cheap measures: an elimination-order width bound and
//! an acyclicity test (docs/design/shared/grl-v2/03-core.md section 4.2).

use std::collections::{BTreeMap, BTreeSet};

use super::collect::Collected;

/// Variables as vertices; an edge between two variables that share an atom.
pub(super) type Primal = BTreeMap<String, BTreeSet<String>>;

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Build the primal graph over the declared variables only.
pub(super) fn primal(c: &Collected) -> Primal {
    let mut g: Primal = c
        .declared
        .iter()
        .map(|v| (v.clone(), BTreeSet::new()))
        .collect();
    for atom in &c.atoms {
        let vars: Vec<&String> = atom
            .vars
            .iter()
            .filter(|v| c.declared.contains(*v))
            .collect();
        for (i, a) in vars.iter().enumerate() {
            for b in &vars[i + 1..] {
                connect(&mut g, a, b);
            }
        }
    }
    g
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Add the undirected edge `a - b`.
fn connect(g: &mut Primal, a: &str, b: &str) {
    g.entry(a.to_owned()).or_default().insert(b.to_owned());
    g.entry(b.to_owned()).or_default().insert(a.to_owned());
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Upper bound on width: eliminate the least-connected variable until none is left and return the
/// largest bag (the variable plus its neighbours). An empty graph has width 0.
pub(super) fn width(g: &Primal) -> usize {
    let mut g = g.clone();
    let mut widest = 0;
    while let Some(v) = least_connected(&g) {
        let nbrs: Vec<String> = g.remove(&v).unwrap_or_default().into_iter().collect();
        widest = widest.max(nbrs.len() + 1);
        detach(&mut g, &v);
        fill(&mut g, &nbrs);
    }
    widest
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The vertex with the fewest neighbours; ties go to the first name.
fn least_connected(g: &Primal) -> Option<String> {
    g.iter()
        .min_by_key(|(_, n)| n.len())
        .map(|(v, _)| v.clone())
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Remove `v` from every neighbour list.
fn detach(g: &mut Primal, v: &str) {
    for n in g.values_mut() {
        n.remove(v);
    }
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Make the neighbours of an eliminated variable pairwise adjacent.
fn fill(g: &mut Primal, nbrs: &[String]) {
    for (i, a) in nbrs.iter().enumerate() {
        for b in &nbrs[i + 1..] {
            connect(g, a, b);
        }
    }
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Whether the graph is a forest.
pub(super) fn is_forest(g: &Primal) -> bool {
    let edges: usize = g.values().map(BTreeSet::len).sum::<usize>() / 2;
    edges + components(g) == g.len()
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The number of connected components.
fn components(g: &Primal) -> usize {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut count = 0;
    for start in g.keys() {
        if seen.insert(start) {
            count += 1;
            visit(g, start, &mut seen);
        }
    }
    count
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Mark everything reachable from `start`.
fn visit<'a>(g: &'a Primal, start: &'a str, seen: &mut BTreeSet<&'a str>) {
    let mut stack = vec![start];
    while let Some(v) = stack.pop() {
        for n in g.get(v).into_iter().flatten() {
            if seen.insert(n) {
                stack.push(n);
            }
        }
    }
}
