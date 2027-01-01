//! STAB001: a crate depends on a less stable crate (Martin's stable-dependencies principle).

// frob:ticket 01MB9EG7NZ769G7WM67N43JYD5

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_rules::UnresolvedReason;
use gob_symbols::CrateDeps;

use crate::{STAB, Verdict};

/// Smallest instability gap that counts as a violation, whatever the crate's size.
const MIN_DELTA: f64 = 0.10;

/// Crate directory to the crate directories it depends on directly.
pub type CrateEdges = BTreeMap<String, BTreeSet<String>>;

/// A crate count as a float (counts stay far below `u32::MAX`).
fn as_f64(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// One crate's fan-in, fan-out and instability.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Coupling {
    /// Afferent coupling: crates that depend on this one.
    ca: usize,
    /// Efferent coupling: crates this one depends on.
    ce: usize,
}

impl Coupling {
    /// Instability `Ce / (Ca + Ce)`; a crate with no edge is 0 (it is never judged).
    fn instability(self) -> f64 {
        let total = self.ca + self.ce;
        if total == 0 {
            0.0
        } else {
            as_f64(self.ce) / as_f64(total)
        }
    }

    /// The allowed gap: `max(0.10, 1 / (Ca + Ce))`, so removing any one edge of the dependent cannot flip a finding.
    fn delta(self) -> f64 {
        let total = self.ca + self.ce;
        if total == 0 {
            MIN_DELTA
        } else {
            MIN_DELTA.max(1.0 / as_f64(total))
        }
    }
}

/// Fan-in and fan-out of every crate that has a dependency edge inside `edges`.
fn couplings(edges: &CrateEdges) -> BTreeMap<&str, Coupling> {
    let mut out: BTreeMap<&str, Coupling> = BTreeMap::new();
    for (from, tos) in edges {
        for to in tos.iter().filter(|t| *t != from) {
            out.entry(from.as_str())
                .or_insert(Coupling { ca: 0, ce: 0 })
                .ce += 1;
            out.entry(to.as_str())
                .or_insert(Coupling { ca: 0, ce: 0 })
                .ca += 1;
        }
    }
    out
}

/// Findings for every edge `A -> B` with `I(B) > I(A) + delta(A)`, and the number of edges examined.
pub(crate) fn check(edges: &CrateEdges) -> (Vec<Verdict>, usize) {
    let cp = couplings(edges);
    let mut findings = Vec::new();
    let mut examined = 0;
    for (from, tos) in edges {
        for to in tos.iter().filter(|t| *t != from) {
            examined += 1;
            let (a, b) = (cp[from.as_str()], cp[to.as_str()]);
            let gap = b.instability() - a.instability();
            if gap > a.delta() {
                findings.push(report(from, to, (a, b), gap));
            }
        }
    }
    tracing::debug!(
        edges = examined,
        findings = findings.len(),
        "STAB001 evaluated"
    );
    (findings, examined)
}

/// The Unresolved reason code of a fired STAB001 finding.
pub const UNSTABLE_REASON: &str = "unstable-dependency";

/// The finding for the edge `from -> to`, anchored at the manifest of `from`.
///
/// A non-required Unresolved, never gating: the thresholds are not yet calibrated against real repositories.
// frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
fn report(from: &str, to: &str, (a, b): (Coupling, Coupling), gap: f64) -> Verdict {
    let file = if from.is_empty() {
        "Cargo.toml".to_owned()
    } else {
        format!("{from}/Cargo.toml")
    };
    Verdict::unresolved(
        STAB,
        UnresolvedReason::Opaque(UNSTABLE_REASON.to_owned()),
        (&file, (0, 0)),
        format!(
            "{from} (instability {:.2}, Ca {}, Ce {}) depends on the less stable {to} (instability {:.2}, Ca {}, Ce {}): gap {gap:.2} exceeds the allowed {:.2}. Reported, never gating: move the needed part into a stabler crate, invert the dependency or accept the edge with a reason",
            a.instability(),
            a.ca,
            a.ce,
            b.instability(),
            b.ca,
            b.ce,
            a.delta(),
        ),
        format!("stab/{from}->{to}"),
    )
}

/// The Cargo dependency edges between the crate directories `dirs` of the work tree `root`, from their manifests.
///
/// Only a crate with a `Cargo.toml` is a node, and only a path or workspace dependency on another listed crate is an edge.
pub fn manifest_edges(root: &Path, deps: &mut CrateDeps, dirs: &BTreeSet<String>) -> CrateEdges {
    let cargo: BTreeSet<&String> = dirs
        .iter()
        .filter(|d| root.join(d).join("Cargo.toml").is_file())
        .collect();
    let mut edges = CrateEdges::new();
    for dir in &cargo {
        let tos: BTreeSet<String> = deps
            .normal_deps(dir)
            .into_iter()
            .filter(|d| cargo.contains(d))
            .collect();
        if !tos.is_empty() {
            edges.insert((*dir).clone(), tos);
        }
    }
    edges
}

#[cfg(test)]
mod tests {
    use gob_rules::Severity;

    use super::*;

    fn edges(list: &[(&str, &[&str])]) -> CrateEdges {
        list.iter()
            .map(|(f, ts)| {
                (
                    (*f).to_owned(),
                    ts.iter().map(|t| (*t).to_owned()).collect(),
                )
            })
            .collect()
    }

    // frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
    #[test]
    fn instability_and_delta_follow_martin() {
        // frob:tests crates/grimble-arch/src/stab.rs::Coupling::instability
        // frob:tests crates/grimble-arch/src/stab.rs::Coupling::delta
        let c = Coupling { ca: 8, ce: 4 };
        assert!((c.instability() - 1.0 / 3.0).abs() < 1e-9);
        assert!((c.delta() - 0.10).abs() < 1e-9);
        let small = Coupling { ca: 1, ce: 3 };
        assert!((small.delta() - 0.25).abs() < 1e-9);
    }

    // frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
    #[test]
    fn a_stable_chain_is_clean() {
        // frob:tests crates/grimble-arch/src/stab.rs::check
        let (found, n) = check(&edges(&[("a", &["b"])]));
        assert!(found.is_empty());
        assert_eq!(n, 1);
    }

    // frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
    #[test]
    fn a_stable_crate_depending_on_an_unstable_one_fires() {
        // frob:tests crates/grimble-arch/src/stab.rs::check
        // a: Ca 3, Ce 1 (I 0.25); b: Ca 1, Ce 3 (I 0.75); gap 0.5 > delta 0.25.
        let e = edges(&[
            ("p", &["a"]),
            ("q", &["a"]),
            ("r", &["a"]),
            ("a", &["b"]),
            ("b", &["x", "y", "z"]),
        ]);
        let (found, _) = check(&e);
        let hit: Vec<_> = found.iter().filter(|v| v.anchor == "stab/a->b").collect();
        assert_eq!(hit.len(), 1, "{found:?}");
        assert_eq!(hit[0].file, "a/Cargo.toml");
        assert!(hit[0].message.contains("gap 0.50"), "{}", hit[0].message);
        assert_eq!(hit[0].severity, Severity::Unresolved, "{:?}", hit[0]);
        assert_eq!(
            hit[0].reason,
            Some(UnresolvedReason::Opaque(UNSTABLE_REASON.to_owned()))
        );
    }

    // frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
    #[test]
    fn a_gap_inside_delta_is_not_reported() {
        // frob:tests crates/grimble-arch/src/stab.rs::check
        // a: Ca 1, Ce 1 (I 0.5, delta 0.5); b: Ca 1, Ce 3 (I 0.75): gap 0.25 is inside.
        let e = edges(&[("p", &["a"]), ("a", &["b"]), ("b", &["x", "y", "z"])]);
        let (found, _) = check(&e);
        assert!(found.iter().all(|v| v.anchor != "stab/a->b"), "{found:?}");
    }
}
