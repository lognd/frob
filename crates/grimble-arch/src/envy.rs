//! COH005: a unit that reaches into other types' members far more than its own (feature envy).
//!
//! The decision here is pure. `grimble-check` reads the per-unit accesses of the symbol graph, drops the units the
//! rule excludes (test code, `frob:shell` and dispatcher units, impls of foreign traits) and hands over
//! [`EnvyFacts`]; nothing in this module touches the graph or the file system. The thresholds follow
//! `docs/design/shared/smell-litmus-research.md` section 3.7 (Lanza and Marinescu, PMD GodClassRule):
//!
//! - ATFD, the distinct foreign members accessed, is more than 5
//! - LAA, own accesses over own plus foreign accesses, is below one third
//! - FDP, the distinct foreign modules touched, is at most 5
//!
//! Accesses whose owner is unresolved or external (declared outside the repository) are excluded from the
//! denominator, so a maybe-access is never the basis of a finding, and are counted in the message.

// frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV

use std::collections::{BTreeMap, BTreeSet};

use gob_rules::UnresolvedReason;

use crate::{ArchReport, COH_ENVY, Verdict};

/// The Unresolved reason code of a fired envy finding.
pub const ENVY_REASON: &str = "feature-envy";

/// A unit needs at least this many resolved accesses before it is judged.
pub const MIN_ACCESSES: usize = 6;

/// A unit must access more than this many distinct foreign members.
pub const ATFD_OVER: usize = 5;

/// A unit may touch at most this many foreign modules (more is a coordinator, not an envious unit).
pub const FDP_MAX: usize = 5;

/// One foreign access of a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignAccess {
    /// The module (file) declaring the type that owns the member.
    pub module: String,
    /// The member accessed (`field`, `CONST`, `method`).
    pub member: String,
}

/// The accesses of one unit that the rule may judge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvyUnit {
    /// The unit as written (`path::name`), for the message and the anchor.
    pub name: String,
    /// The file that holds the unit.
    pub file: String,
    /// Byte range of the unit in its file.
    pub range: (usize, usize),
    /// Accesses to the unit's own type.
    pub own: usize,
    /// Accesses to other repository types, one per access.
    pub foreign: Vec<ForeignAccess>,
    /// Accesses whose owner the repository cannot prove; excluded from the denominator.
    pub unresolved: usize,
    /// Accesses to types declared outside the repository; excluded from the denominator.
    pub external: usize,
}

/// Everything COH005 reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnvyFacts {
    /// The units that survived the exclusions.
    pub units: Vec<EnvyUnit>,
}

/// The measures behind one unit.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Measures {
    /// Distinct foreign members.
    atfd: usize,
    /// Foreign accesses.
    foreign: usize,
    /// Own accesses.
    own: usize,
    /// Distinct foreign modules.
    fdp: usize,
    /// The foreign module accessed most (ties go to the smallest name) and how often.
    envied: (String, usize),
}

impl EnvyUnit {
    /// The counts of this unit, `None` when it has no foreign access.
    fn measures(&self) -> Option<Measures> {
        let members: BTreeSet<(&str, &str)> = self
            .foreign
            .iter()
            .map(|a| (a.module.as_str(), a.member.as_str()))
            .collect();
        let mut by_module: BTreeMap<&str, usize> = BTreeMap::new();
        for a in &self.foreign {
            *by_module.entry(a.module.as_str()).or_default() += 1;
        }
        let (module, count) = by_module
            .iter()
            .max_by(|(ma, ca), (mb, cb)| ca.cmp(cb).then(mb.cmp(ma)))
            .map(|(m, c)| ((*m).to_owned(), *c))?;
        Some(Measures {
            atfd: members.len(),
            foreign: self.foreign.len(),
            own: self.own,
            fdp: by_module.len(),
            envied: (module, count),
        })
    }
}

impl Measures {
    /// True when the unit is envious: ATFD over 5, LAA under one third (integer comparison), FDP at most 5.
    fn envious(&self) -> bool {
        let all = self.own + self.foreign;
        all >= MIN_ACCESSES && self.atfd > ATFD_OVER && self.own * 3 < all && self.fdp <= FDP_MAX
    }
}

/// The finding of one envious unit: a non-required Unresolved, never gating.
// frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV
fn reported(unit: &EnvyUnit, m: &Measures) -> Verdict {
    let excluded = match (unit.unresolved, unit.external) {
        (0, 0) => String::new(),
        (u, e) => {
            format!(" ({u} unresolved and {e} external accesses are excluded from the count)")
        }
    };
    Verdict::unresolved(
        COH_ENVY,
        UnresolvedReason::Opaque(ENVY_REASON.to_owned()),
        (&unit.file, unit.range),
        format!(
            "`{}` reaches into other types more than its own: {} foreign members accessed (ATFD), {} of {} accesses are its own (LAA under 1/3), {} foreign modules (FDP){excluded}. It envies `{}` most ({} accesses): consider moving the code there. Reported, never gating: move the unit, mark it `frob:shell` if it is a mapper or adapter, or accept it with a reason",
            unit.name,
            m.atfd,
            m.own,
            m.own + m.foreign,
            m.fdp,
            m.envied.0,
            m.envied.1
        ),
        format!("coh005/{}", unit.name),
    )
}

/// Run `COH005` over `facts`, recording the subjects judged and the findings into `report`.
// frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV
pub fn analyze_envy(facts: &EnvyFacts, report: &mut ArchReport) {
    if facts.units.is_empty() {
        report.not_applicable.insert(
            COH_ENVY,
            "no Rust unit with resolved member accesses to judge".to_owned(),
        );
        return;
    }
    report.subjects.insert(COH_ENVY, facts.units.len());
    for unit in &facts.units {
        if let Some(m) = unit.measures().filter(Measures::envious) {
            report.findings.push(reported(unit, &m));
        }
    }
    tracing::debug!(units = facts.units.len(), "COH005 evaluated");
}

#[cfg(test)]
mod tests {
    use gob_rules::Severity;

    use super::*;

    fn unit(own: usize, foreign: &[(&str, &str)]) -> EnvyUnit {
        EnvyUnit {
            name: "src/a.rs::f".to_owned(),
            file: "src/a.rs".to_owned(),
            range: (0, 10),
            own,
            foreign: foreign
                .iter()
                .map(|(m, f)| ForeignAccess {
                    module: (*m).to_owned(),
                    member: (*f).to_owned(),
                })
                .collect(),
            unresolved: 0,
            external: 0,
        }
    }

    fn run(u: EnvyUnit) -> ArchReport {
        let mut r = ArchReport::default();
        analyze_envy(&EnvyFacts { units: vec![u] }, &mut r);
        r
    }

    const SIX: [(&str, &str); 6] = [
        ("b.rs", "a"),
        ("b.rs", "b"),
        ("b.rs", "c"),
        ("b.rs", "d"),
        ("b.rs", "e"),
        ("c.rs", "f"),
    ];

    // frob:tests crates/grimble-arch/src/envy.rs::analyze_envy
    // frob:tests crates/grimble-arch/src/envy.rs::reported
    #[test]
    fn an_envious_unit_is_a_non_required_unresolved_naming_the_envied_module() {
        let r = run(unit(1, &SIX));
        assert_eq!(r.findings.len(), 1, "{r:?}");
        let v = &r.findings[0];
        assert_eq!(v.severity, Severity::Unresolved);
        assert_eq!(
            v.reason,
            Some(UnresolvedReason::Opaque(ENVY_REASON.to_owned()))
        );
        assert!(
            v.message.contains("`b.rs`") && v.message.contains("5 accesses"),
            "{}",
            v.message
        );
        assert_eq!(r.subjects.get(COH_ENVY), Some(&1));
    }

    // frob:tests crates/grimble-arch/src/envy.rs::analyze_envy
    #[test]
    fn a_unit_that_mostly_uses_its_own_members_is_clean() {
        assert!(run(unit(5, &SIX)).findings.is_empty());
    }

    // frob:tests crates/grimble-arch/src/envy.rs::analyze_envy
    #[test]
    fn five_distinct_foreign_members_are_not_enough() {
        assert!(run(unit(0, &SIX[..5])).findings.is_empty());
        // Repeats of one member raise the access count but not ATFD.
        let mut many = SIX[..5].to_vec();
        many.extend([("b.rs", "a"), ("b.rs", "a")]);
        assert!(run(unit(0, &many)).findings.is_empty());
    }

    // frob:tests crates/grimble-arch/src/envy.rs::analyze_envy
    #[test]
    fn a_unit_touching_more_than_five_modules_is_a_coordinator_not_envious() {
        let many: Vec<(String, String)> = (0..6)
            .map(|i| (format!("m{i}.rs"), "x".to_owned()))
            .collect();
        let refs: Vec<(&str, &str)> = many.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        assert!(run(unit(0, &refs)).findings.is_empty());
    }

    // frob:tests crates/grimble-arch/src/envy.rs::analyze_envy
    #[test]
    fn unresolved_and_external_accesses_are_excluded_and_reported() {
        // Own 2, foreign 6: LAA 2/8 fires. Unresolved accesses would lift LAA above 1/3 if they counted as own.
        let mut u = unit(2, &SIX);
        u.unresolved = 40;
        u.external = 3;
        let r = run(u);
        assert_eq!(r.findings.len(), 1);
        assert!(
            r.findings[0]
                .message
                .contains("40 unresolved and 3 external"),
            "{}",
            r.findings[0].message
        );
    }

    // frob:tests crates/grimble-arch/src/envy.rs::analyze_envy
    #[test]
    fn no_units_is_not_applicable() {
        let mut r = ArchReport::default();
        analyze_envy(&EnvyFacts::default(), &mut r);
        assert!(r.not_applicable.contains_key(COH_ENVY));
    }
}
