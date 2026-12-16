//! Per-unit completeness facts and the reach closure over `Must` edges (code-proofs.md section 7,
//! slice 2; CAP 6.1).
//!
//! A hole, a skipped file, an unowned or dropped unit, an open or name-only edge, an
//! `unbounded-effect/opaque-value` and an unexpanded macro site are each a fact on the unit that carries it.
//! [`ScopeFacts::certificate`] walks the units reached from a root over `Must` edges only and turns
//! the facts of that scope into premises P1-P4 and P6. A fact is never dropped: an edge that is
//! not `Must` is recorded as a gap on its caller, so removing a `Must` edge cannot make a scope
//! look closed. Premises this slice does not compute stay `Unresolved(no-fact-kind)`.

// frob:ticket 01M9YVKWAGA943TQYK34H9PN04

use std::collections::{BTreeMap, BTreeSet};

use crate::proof::{Certificate, Premise, PremiseId, Reason};

/// One way a unit's summary can be incomplete.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gap {
    /// A syntax error left a `hole` inside the unit (P1, `parse-hole`).
    ParseHole,
    /// The unit's file was skipped without a finding (P2, `skipped-file`).
    SkippedFile,
    /// No owner covers the unit (P2, `unowned`).
    Unowned,
    /// A test-path rule dropped an edge of the unit (P2, `dropped-by-path`).
    DroppedByTestPath,
    /// A call whose callee is unknown (P3, `open-edge`).
    OpenEdge,
    /// A call resolved by name only (P3, `name-only`).
    NameOnlyEdge,
    /// A function value that may be called elsewhere (P3, `function-value`).
    FunctionValue,
    /// A computed call, the stand-in atom `unbounded-effect/opaque-value` (P6, `dynamic`).
    UnboundedEffect,
    /// A macro invocation that was not expanded (P4, `macro-body`).
    UnexpandedMacro,
}

impl Gap {
    /// The premise this gap leaves unresolved.
    // frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
    pub fn premise(self) -> PremiseId {
        match self {
            Self::ParseHole => PremiseId::Parsed,
            Self::SkippedFile | Self::Unowned | Self::DroppedByTestPath => PremiseId::Owned,
            Self::OpenEdge | Self::NameOnlyEdge | Self::FunctionValue => PremiseId::CallClosed,
            Self::UnexpandedMacro => PremiseId::ImplicitCallClosed,
            Self::UnboundedEffect => PremiseId::NotDynamic,
        }
    }

    /// The reason keyword printed by `explain proof`.
    // frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
    pub fn reason(self) -> &'static str {
        match self {
            Self::ParseHole => "parse-hole",
            Self::SkippedFile => "skipped-file",
            Self::Unowned => "unowned",
            Self::DroppedByTestPath => "dropped-by-path",
            Self::OpenEdge => "open-edge",
            Self::NameOnlyEdge => "name-only",
            Self::FunctionValue => "function-value",
            Self::UnboundedEffect => "dynamic",
            Self::UnexpandedMacro => "macro-body",
        }
    }
}

/// The units of one analysis, their gaps and their `Must` call edges.
#[derive(Clone, Debug, Default)]
pub struct ScopeFacts {
    gaps: BTreeMap<String, Vec<(Gap, Option<String>)>>,
    must: BTreeMap<String, BTreeSet<String>>,
}

impl ScopeFacts {
    /// An empty set of facts.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a unit with no gap (so it can be a root or a callee).
    pub fn unit(&mut self, unit: &str) {
        self.gaps.entry(unit.to_string()).or_default();
    }

    /// Record a gap on `unit`, with the site it was found at.
    pub fn gap(&mut self, unit: &str, gap: Gap, site: Option<&str>) {
        self.gaps
            .entry(unit.to_string())
            .or_default()
            .push((gap, site.map(str::to_string)));
    }

    /// Record a `Must` edge. A callee never recorded as a unit is reached all the same and is
    /// reported `Unowned`: a `Must` edge into nothing is a unit the analysis does not know.
    pub fn must_edge(&mut self, from: &str, to: &str) {
        self.unit(from);
        self.must
            .entry(from.to_string())
            .or_default()
            .insert(to.to_string());
    }

    /// Every unit reached from `root` over `Must` edges, `root` included. Terminates on cycles:
    /// a unit enters the set once.
    pub fn reach(&self, root: &str) -> BTreeSet<String> {
        self.reach_all(&[root.to_string()])
    }

    /// Every unit reached from any of `roots` over `Must` edges, the roots included.
    // frob:ticket 01M9YWFADKKEPWXS5JFC4DGNK3
    pub fn reach_all(&self, roots: &[String]) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut todo = roots.to_vec();
        while let Some(u) = todo.pop() {
            if !seen.insert(u.clone()) {
                continue;
            }
            if let Some(next) = self.must.get(&u) {
                todo.extend(next.iter().filter(|n| !seen.contains(*n)).cloned());
            }
        }
        seen
    }

    /// The certificate for `claim` on `root`: P1-P3 from the gaps of the reached units, P4 and P6
    /// unresolved with the reason of the first gap found. A premise with no gap holds only for P1,
    /// P2 and P3; P4 and P6 need fact kinds not computed yet, so they stay `no-fact-kind` and no
    /// certificate from this function is proven.
    pub fn certificate(&self, claim: &str, root: &str) -> Certificate {
        self.certificate_over(claim, root, &[root.to_string()])
    }

    /// [`Self::certificate`] for a subject whose scope has several root units (every unit a node
    /// owns). An empty `roots` is an empty scope; it still never proves, because P4 and P6 stay
    /// `no-fact-kind`.
    // frob:ticket 01M9YWFADKKEPWXS5JFC4DGNK3
    // frob:ticket 01M9Z2KWK2VX1S5T1RR8WHXWGG
    pub fn certificate_over(&self, claim: &str, root: &str, roots: &[String]) -> Certificate {
        let scope = self.reach_all(roots);
        // Every gap of the premise over the scope, in unit then recording order; the first is the
        // one a single-reason premise used to report.
        let found = |id: PremiseId| -> Vec<Reason> {
            let mut out = Vec::new();
            for u in &scope {
                match self.gaps.get(u) {
                    None if id == PremiseId::Owned => out.push(Reason {
                        kind: Gap::Unowned.reason(),
                        site: Some(u.clone()),
                    }),
                    None => {}
                    Some(list) => out.extend(list.iter().filter(|(g, _)| g.premise() == id).map(
                        |(g, site)| Reason {
                            kind: g.reason(),
                            site: Some(site.clone().unwrap_or_else(|| u.clone())),
                        },
                    )),
                }
            }
            out
        };
        let premises = PremiseId::ALL
            .iter()
            .map(|id| {
                let reasons = found(*id);
                let p = match id {
                    _ if !reasons.is_empty() => Premise::unresolved_all(reasons),
                    PremiseId::Parsed | PremiseId::Owned | PremiseId::CallClosed => {
                        Premise::holds()
                    }
                    _ => Premise::unresolved("no-fact-kind", None),
                };
                (*id, p)
            })
            .collect();
        tracing::debug!(claim, root, units = scope.len(), "completeness certificate");
        Certificate::from_premises(claim, root, premises)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reason(c: &Certificate, id: PremiseId) -> Option<&'static str> {
        c.premises()
            .iter()
            .find(|(p, _)| *p == id)
            .and_then(|(_, p)| p.reason().map(|r| r.kind))
    }

    #[test]
    fn closure_over_a_three_cycle_terminates() {
        let mut f = ScopeFacts::new();
        f.must_edge("a", "b");
        f.must_edge("b", "c");
        f.must_edge("c", "a");
        assert_eq!(f.reach("a").len(), 3);
        assert_eq!(f.reach("a"), f.reach("c"));
    }

    #[test]
    fn a_clean_closed_scope_holds_p1_to_p3_but_is_not_proven() {
        let mut f = ScopeFacts::new();
        f.must_edge("a", "b");
        f.unit("b");
        let c = f.certificate("idempotent", "a");
        assert!(reason(&c, PremiseId::Parsed).is_none());
        assert!(reason(&c, PremiseId::Owned).is_none());
        assert!(reason(&c, PremiseId::CallClosed).is_none());
        assert_eq!(reason(&c, PremiseId::EffectKnown), Some("no-fact-kind"));
        assert!(c.proven().is_none());
    }

    // frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
    #[test]
    fn each_gap_reports_its_premise_and_site() {
        for g in [
            Gap::ParseHole,
            Gap::SkippedFile,
            Gap::Unowned,
            Gap::DroppedByTestPath,
            Gap::OpenEdge,
            Gap::NameOnlyEdge,
            Gap::FunctionValue,
            Gap::UnboundedEffect,
            Gap::UnexpandedMacro,
        ] {
            let mut f = ScopeFacts::new();
            f.must_edge("a", "b");
            f.gap("b", g, Some("b.py:3"));
            let c = f.certificate("never", "a");
            let r = c
                .premises()
                .iter()
                .find(|(id, _)| *id == g.premise())
                .and_then(|(_, p)| p.reason())
                .expect("unresolved");
            assert_eq!(r.kind, g.reason());
            assert_eq!(r.site.as_deref(), Some("b.py:3"));
            assert!(c.proven().is_none());
        }
    }

    #[test]
    fn a_gap_outside_the_reach_is_not_in_scope() {
        let mut f = ScopeFacts::new();
        f.unit("a");
        f.gap("elsewhere", Gap::ParseHole, None);
        let c = f.certificate("never", "a");
        assert!(reason(&c, PremiseId::Parsed).is_none());
    }

    #[test]
    fn a_callee_nobody_recorded_is_unowned() {
        let mut f = ScopeFacts::new();
        f.must_edge("a", "ghost");
        let c = f.certificate("never", "a");
        assert_eq!(reason(&c, PremiseId::Owned), Some("unowned"));
    }

    #[test]
    fn a_must_edge_to_a_recorded_unit_closes_the_call_premise() {
        let mut f = ScopeFacts::new();
        f.must_edge("a", "b");
        f.unit("b");
        assert!(reason(&f.certificate("never", "a"), PremiseId::CallClosed).is_none());
    }

    #[test]
    fn demoting_a_must_edge_to_an_open_edge_never_closes_the_scope() {
        let mut g = ScopeFacts::new();
        g.unit("a");
        g.unit("b");
        g.gap("a", Gap::OpenEdge, Some("a.py:1"));
        let c = g.certificate("never", "a");
        assert_eq!(reason(&c, PremiseId::CallClosed), Some("open-edge"));
        assert!(c.proven().is_none());
    }

    #[test]
    fn a_premise_carries_every_reason_in_order_without_duplicates() {
        let mut g = ScopeFacts::new();
        g.unit("a");
        g.gap("a", Gap::Unowned, Some("s1"));
        g.gap("a", Gap::DroppedByTestPath, Some("s2"));
        g.gap("a", Gap::Unowned, Some("s1"));
        g.gap("a", Gap::SkippedFile, None);
        let c = g.certificate("never", "a");
        let (_, p) = c
            .premises()
            .iter()
            .find(|(i, _)| *i == PremiseId::Owned)
            .unwrap();
        let kinds: Vec<_> = p.reasons().iter().map(|r| r.kind).collect();
        assert_eq!(kinds, ["unowned", "dropped-by-path", "skipped-file"]);
        assert_eq!(p.reason().map(|r| r.kind), Some("unowned"));
        assert!(!p.is_holding());
    }
}
