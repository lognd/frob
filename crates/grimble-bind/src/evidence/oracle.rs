//! The oracle reach check of a differential runner (evidence-strength.md 4.2): the runner must reach both
//! its `oracle` and what it `compares`, and the two must not share code.
//!
//! A differential test is only independent evidence when the oracle is a second implementation. A unit both
//! sides reach (other than the standard library, which is not in the graph, and `[evidence] shared` globs) is
//! a path by which one bug makes both sides agree, so it is decided `No`. A gap on either walk is `Unknown`.

// frob:ticket 01M9X0DR2MYFTZ6NM2JFKPF7ZV

use std::collections::BTreeSet;

use gob_walk::{Dialect, Pattern};

use super::Reach;
use super::reach::{CallIndex, Component};
use crate::eval::path_of;

/// At most this many shared units are named in a message.
const NAMED: usize = 3;

/// The units in both `a` and `b` that no `shared` glob covers, sorted.
// frob:ticket 01M9X0DR2MYFTZ6NM2JFKPF7ZV
fn overlap(a: &[String], b: &[String], shared: &[String]) -> Vec<String> {
    let pats: Vec<Pattern> = shared
        .iter()
        .filter_map(|g| Pattern::new(g, Dialect::PathSegments).ok())
        .collect();
    let b: BTreeSet<&String> = b.iter().collect();
    a.iter()
        .filter(|u| b.contains(u))
        .filter(|u| !pats.iter().any(|p| p.is_match(path_of(u))))
        .cloned()
        .collect()
}

/// The verdict of the runner's own walk to one end, `None` when it reaches it.
fn misses(v: Component, end: &str, role: &str) -> Option<Component> {
    match v {
        Component::Yes => None,
        Component::No(w) => Some(Component::No(format!(
            "the runner does not reach its {role} {end}: {w}"
        ))),
        Component::Unknown(w) | Component::Opaque(w) => Some(Component::Unknown(w)),
    }
}

impl Reach<'_> {
    /// Does `runner` reach `oracle` and `compares`, with no unit both of them reach?
    ///
    /// `No` is decided (an end is not reached, or the two share a unit); `Unknown` when a gap or a budget could
    /// hide either, so the finding is Unresolved, never clean.
    // frob:ticket 01M9X0DR2MYFTZ6NM2JFKPF7ZV
    pub(crate) fn oracle(
        &self,
        index: &CallIndex,
        runner: &str,
        oracle: &str,
        compares: &str,
    ) -> Component {
        let ends = [(oracle, "oracle"), (compares, "compares")];
        let mut unknown: Option<Component> = None;
        for (end, role) in ends {
            let v = self.component(index, runner, &BTreeSet::from([end]));
            match misses(v, end, role) {
                Some(c @ Component::No(_)) => return c,
                Some(c) => unknown = unknown.or(Some(c)),
                None => {}
            }
        }
        let (ro, go) = self.reached(&BTreeSet::from([oracle]));
        let (rc, gc) = self.reached(&BTreeSet::from([compares]));
        let shared = overlap(&ro, &rc, self.code.shared());
        if !shared.is_empty() {
            let named: Vec<&str> = shared.iter().take(NAMED).map(String::as_str).collect();
            return Component::No(format!(
                "the oracle {oracle} and {compares} both reach {} (of {}), so they do not check each other; list a common helper under `[evidence] shared` only when it cannot hide a shared bug",
                named.join(", "),
                shared.len()
            ));
        }
        unknown
            .or(go.or(gc).map(Component::Unknown))
            .unwrap_or(Component::Yes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| (*s).to_owned()).collect()
    }

    // frob:tests crates/grimble-bind/src/evidence/oracle.rs::overlap
    #[test]
    fn a_shared_glob_exempts_its_files_and_nothing_else() {
        let a = v(&["a.rs::x", "u/log.rs::log", "u/log.rs::fmt", "c.rs::y"]);
        let b = v(&["u/log.rs::log", "c.rs::y", "b.rs::z"]);
        assert_eq!(
            overlap(&a, &b, &v(&["u/**"])),
            v(&["c.rs::y"]),
            "only the unit outside the glob remains"
        );
        assert_eq!(overlap(&a, &b, &[]).len(), 2);
    }
}
