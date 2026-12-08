//! The one transitive-reachability walk every graph consumer shares.
//!
//! A call graph, a relation, a name index and a reverse-dependency map all ask the same question:
//! which nodes can be reached from these seeds by following successors. [`reachable`] answers it
//! over any node type, so the callers differ only in how they list successors.

// frob:ticket 01M9AEK3FSD5DK067ZDN67GMZQ

use std::collections::{BTreeMap, HashSet, VecDeque};
use std::hash::Hash;

/// Every node reachable from `seeds` by following `successors` one or more steps.
///
/// A seed is in the result only when some walk re-enters it (a cycle) or another seed leads to
/// it; add the seeds yourself when you want them counted. `successors` is called once per
/// distinct node and pushes that node's successors onto the vector it is given. The walk is
/// iterative, so a long chain cannot overflow the stack, and it terminates on cycles.
// frob:ticket 01M9AEK3FSD5DK067ZDN67GMZQ
pub fn reachable<N, I, F>(seeds: I, mut successors: F) -> HashSet<N>
where
    N: Clone + Eq + Hash,
    I: IntoIterator<Item = N>,
    F: FnMut(&N, &mut Vec<N>),
{
    let mut seen: HashSet<N> = HashSet::new();
    let mut expanded: HashSet<N> = HashSet::new();
    let mut stack: Vec<N> = seeds.into_iter().collect();
    let mut next: Vec<N> = Vec::new();
    while let Some(n) = stack.pop() {
        if !expanded.insert(n.clone()) {
            continue;
        }
        next.clear();
        successors(&n, &mut next);
        for m in next.drain(..) {
            seen.insert(m.clone());
            stack.push(m);
        }
    }
    seen
}

/// The best value each node reaches from `seeds`, where a walk carries a value that each edge
/// weakens (a meet) and a node keeps the greatest value any walk brings it.
///
/// Each seed starts with its own value. `step` is called with a node and the value it is reached
/// with, and pushes `(successor, value-through-that-edge)` pairs; a successor is revisited only
/// when a walk brings it a strictly greater value, so the walk terminates on cycles whenever
/// values cannot increase along an edge. Seeds are in the result; unlike [`reachable`], a seed
/// counts as reached.
// frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
pub fn reachable_best<N, V, I, F>(seeds: I, mut step: F) -> BTreeMap<N, V>
where
    N: Clone + Ord,
    V: Copy + Ord,
    I: IntoIterator<Item = (N, V)>,
    F: FnMut(&N, V, &mut Vec<(N, V)>),
{
    let mut best: BTreeMap<N, V> = BTreeMap::new();
    let mut queue: VecDeque<N> = VecDeque::new();
    for (n, v) in seeds {
        if best.get(&n).is_none_or(|b| v > *b) {
            best.insert(n.clone(), v);
            queue.push_back(n);
        }
    }
    let mut next: Vec<(N, V)> = Vec::new();
    while let Some(n) = queue.pop_front() {
        let here = best[&n];
        next.clear();
        step(&n, here, &mut next);
        for (m, v) in next.drain(..) {
            if best.get(&m).is_none_or(|b| v > *b) {
                best.insert(m.clone(), v);
                queue.push_back(m);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The successors of `n` in the fixed test graph `1 -> 2 -> 3 -> 2`, `4 -> 1`.
    fn succ(n: u32, out: &mut Vec<u32>) {
        match n {
            1 | 3 => out.push(2),
            2 => out.push(3),
            4 => out.push(1),
            _ => {}
        }
    }

    /// The nodes reachable from `seeds` in the fixed test graph.
    fn walk(seeds: Vec<u32>) -> HashSet<u32> {
        reachable(seeds, |n, out| succ(*n, out))
    }

    // frob:ticket 01M9AEK3FSD5DK067ZDN67GMZQ
    // frob:tests crates/gob-ir/src/reach.rs::reachable
    #[test]
    fn a_chain_is_followed_to_its_end() {
        let got = walk(vec![4]);
        assert_eq!(got, HashSet::from([1, 2, 3]));
    }

    // frob:ticket 01M9AEK3FSD5DK067ZDN67GMZQ
    // frob:tests crates/gob-ir/src/reach.rs::reachable
    #[test]
    fn a_seed_outside_every_cycle_is_not_in_its_own_result() {
        assert!(!walk(vec![4]).contains(&4));
    }

    // frob:ticket 01M9AEK3FSD5DK067ZDN67GMZQ
    // frob:tests crates/gob-ir/src/reach.rs::reachable
    #[test]
    fn a_seed_on_a_cycle_reaches_itself() {
        assert!(walk(vec![2]).contains(&2));
    }

    // frob:ticket 01M9AEK3FSD5DK067ZDN67GMZQ
    // frob:tests crates/gob-ir/src/reach.rs::reachable
    #[test]
    fn no_seed_reaches_nothing() {
        assert!(walk(vec![]).is_empty());
    }

    // frob:ticket 01M9AEK3FSD5DK067ZDN67GMZQ
    // frob:tests crates/gob-ir/src/reach.rs::reachable
    #[test]
    fn each_node_is_expanded_once() {
        let mut calls = 0;
        let _ = reachable([4, 4, 1], |n, out| {
            calls += 1;
            succ(*n, out);
        });
        assert_eq!(calls, 4);
    }

    /// The successors of `n` with the value an edge gives: a weakening `min` with the edge weight.
    fn weighted(n: u32, v: u8, out: &mut Vec<(u32, u8)>) {
        match n {
            1 => out.extend([(2, v.min(3)), (3, v.min(1))]),
            2 => out.push((3, v.min(2))),
            3 => out.push((1, v.min(9))),
            _ => {}
        }
    }

    // frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
    // frob:tests crates/gob-ir/src/reach.rs::reachable_best
    #[test]
    fn a_node_keeps_the_greatest_value_of_any_path() {
        let got = reachable_best([(1, 9)], |n, v, out| weighted(*n, v, out));
        assert_eq!(got, BTreeMap::from([(1, 9), (2, 3), (3, 2)]));
    }

    // frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
    // frob:tests crates/gob-ir/src/reach.rs::reachable_best
    #[test]
    fn a_seed_is_in_its_own_result_and_a_cycle_terminates() {
        let got = reachable_best([(3, 5)], |n, v, out| weighted(*n, v, out));
        assert_eq!(got.get(&3), Some(&5));
        assert_eq!(got.get(&1), Some(&5));
    }

    // frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
    // frob:tests crates/gob-ir/src/reach.rs::reachable_best
    #[test]
    fn no_seed_reaches_nothing_with_values() {
        assert!(
            reachable_best(Vec::<(u32, u8)>::new(), |n, v, out| weighted(*n, v, out)).is_empty()
        );
    }
}
