//! Stratification of derived relations (docs/design/shared/grl-v2/03-core.md section 4.4).
//!
//! The graph has one node per derived relation (`let`, `table`, aggregate). An edge `from -> to`
//! says `from` reads `to`; it is negative when the read goes through `not`, `forall`, `no` or an
//! aggregate. [`stratify`] gives each node the length of the longest chain of negative edges
//! below it, or the cycle that makes that impossible. This module only judges a graph a caller
//! built; turning source into edges and the GRL024 diagnostic belong to the caller.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// One read of `to` by `from`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    /// The relation that reads.
    pub from: String,
    /// The relation read.
    pub to: String,
    /// Whether the read needs `to` complete (`not`, `forall`, `no`, aggregates).
    pub negative: bool,
}

impl Edge {
    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A positive read.
    pub fn positive(from: &str, to: &str) -> Self {
        Self::new(from, to, false)
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A negative read.
    pub fn negative(from: &str, to: &str) -> Self {
        Self::new(from, to, true)
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// An edge of either sign.
    fn new(from: &str, to: &str, negative: bool) -> Self {
        Self {
            from: from.to_owned(),
            to: to.to_owned(),
            negative,
        }
    }
}

/// Stratum per relation; relations that read nothing negatively sit at 0.
pub type Strata = BTreeMap<String, usize>;

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The strata of `edges`.
///
/// # Errors
///
/// A closed walk containing a negative edge, in order of travel.
pub fn stratify(edges: &[Edge]) -> Result<Strata, Vec<Edge>> {
    if let Some(cycle) = negative_cycle(edges) {
        return Err(cycle);
    }
    Ok(relax(edges))
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// A closed walk that uses a negative edge, if there is one.
pub fn negative_cycle(edges: &[Edge]) -> Option<Vec<Edge>> {
    edges.iter().filter(|e| e.negative).find_map(|neg| {
        let back = path(edges, &neg.to, &neg.from)?;
        let mut cycle = vec![neg.clone()];
        cycle.extend(back);
        Some(cycle)
    })
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The shortest walk from `start` to `goal` (empty when they are the same node).
fn path(edges: &[Edge], start: &str, goal: &str) -> Option<Vec<Edge>> {
    let mut via: BTreeMap<&str, &Edge> = BTreeMap::new();
    let mut seen: BTreeSet<&str> = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        if node == goal {
            return Some(unwind(&via, start, goal));
        }
        for e in edges.iter().filter(|e| e.from == node) {
            if seen.insert(&e.to) {
                via.insert(&e.to, e);
                queue.push_back(&e.to);
            }
        }
    }
    None
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Rebuild the walk `start` to `goal` from the edge that first reached each node.
fn unwind(via: &BTreeMap<&str, &Edge>, start: &str, goal: &str) -> Vec<Edge> {
    let mut walk = Vec::new();
    let mut at = goal;
    while at != start {
        let Some(e) = via.get(at) else { break };
        walk.push((*e).clone());
        at = &e.from;
    }
    walk.reverse();
    walk
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Longest chain of negative edges below each node; terminates because no negative cycle exists.
fn relax(edges: &[Edge]) -> Strata {
    let mut strata: Strata = edges
        .iter()
        .flat_map(|e| [e.from.clone(), e.to.clone()])
        .map(|n| (n, 0))
        .collect();
    for _ in 0..=strata.len() {
        if !raise_once(edges, &mut strata) {
            break;
        }
    }
    strata
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// One pass of `stratum(from) >= stratum(to) + [negative]`; whether anything changed.
fn raise_once(edges: &[Edge], strata: &mut Strata) -> bool {
    let mut changed = false;
    for e in edges {
        let want = strata.get(&e.to).copied().unwrap_or(0) + usize::from(e.negative);
        if let Some(have) = strata.get_mut(&e.from)
            && *have < want
        {
            *have = want;
            changed = true;
        }
    }
    changed
}
