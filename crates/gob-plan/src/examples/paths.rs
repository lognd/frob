//! The transitive closure behind `model.flow_paths`.
//!
//! GRL has no recursion and no `reaches` over a side relation (grl-spec 1, rule 8), so the closure
//! is a derived relation: E+ of the `model.flows` edges, computed here by a breadth-first search
//! per source. It is finite by construction (a node enters a source's reached set once), so a
//! cycle terminates. The diagonal is left out: a path from a node back to itself is not a
//! dependency of the node on another node, and the model checker's `never A depends on B` judges
//! only `A != B`.

// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Every `(from, to)` with `from != to` joined by a chain of one or more `edges`, sorted.
pub fn flow_paths(edges: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut next: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for &(a, b) in edges {
        next.entry(a).or_default().push(b);
    }
    let mut out = Vec::new();
    for &from in next.keys() {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut queue = VecDeque::from([from]);
        while let Some(n) = queue.pop_front() {
            for &m in next.get(n).into_iter().flatten() {
                if seen.insert(m) {
                    queue.push_back(m);
                }
            }
        }
        seen.remove(from);
        out.extend(seen.into_iter().map(|to| (from.to_owned(), to.to_owned())));
    }
    out
}

/// One row of `model.attr_paths`: `key`, the two ends of a flow path and the whole-number value each end declares for `key`.
pub type AttrPath = (String, String, String, i64, i64);

// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
/// Every flow path whose two ends both declare a whole-number value for the same attribute key, so an
/// ordering between the ends is a plain comparison of two columns (GRL cannot join two side relations
/// inside a quantifier). A value that is not a whole number gives no row, never a zero.
pub fn attr_paths(paths: &[(String, String)], attrs: &[(&str, &str, &str)]) -> Vec<AttrPath> {
    let number = |node: &str, key: &str| -> Vec<i64> {
        attrs
            .iter()
            .filter(|(n, k, _)| *n == node && *k == key)
            .filter_map(|(_, _, v)| v.trim().parse().ok())
            .collect()
    };
    let mut keys: Vec<&str> = attrs.iter().map(|(_, k, _)| *k).collect();
    keys.sort_unstable();
    keys.dedup();
    let mut out = Vec::new();
    for key in keys {
        for (from, to) in paths {
            for a in number(from, key) {
                for b in number(to, key) {
                    out.push((key.to_owned(), from.clone(), to.clone(), a, b));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::flow_paths;

    // frob:tests flow_paths
    #[test]
    fn a_chain_reaches_transitively_and_a_cycle_terminates_without_the_diagonal() {
        let got = flow_paths(&[("a", "b"), ("b", "c"), ("c", "b")]);
        let want: Vec<(String, String)> = [("a", "b"), ("a", "c"), ("b", "c"), ("c", "b")]
            .iter()
            .map(|&(x, y)| (x.to_owned(), y.to_owned()))
            .collect();
        assert_eq!(got, want);
        assert!(flow_paths(&[]).is_empty());
    }

    // frob:tests attr_paths
    #[test]
    fn attr_paths_join_a_path_to_the_two_whole_number_values() {
        use super::attr_paths;
        let paths = [
            ("a".to_owned(), "b".to_owned()),
            ("a".to_owned(), "c".to_owned()),
        ];
        let attrs = [
            ("a", "layer", "2"),
            ("b", "layer", "10"),
            ("c", "layer", "x"),
            ("b", "owner", "t"),
        ];
        let got = attr_paths(&paths, &attrs);
        assert_eq!(
            got,
            [("layer".to_owned(), "a".to_owned(), "b".to_owned(), 2, 10)]
        );
    }
}
