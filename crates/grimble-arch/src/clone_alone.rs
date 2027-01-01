//! DUP007: a function edited while its structural clone was left alone.
//!
//! The decision here is pure. [`crate::clone_alone_facts`] reads the symbol graph and the base text and hands over
//! [`CloneAloneFacts`]: each unit's statement-shape fingerprint at the base (the same fingerprint `DUP004` and `DUP005`
//! use) and whether its body changed. A class is the units that share a base fingerprint. When exactly one member of a
//! class of two or more changed, that member is reported: the edit may owe its siblings the same fix. When two or more
//! members changed, or none, nothing is reported (the diff is the change under review, so members changed in the same
//! ticket count as changed together). See `docs/design/shared/smell-litmus-research.md` section 3.5.

// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK

use std::collections::BTreeMap;

use gob_rules::UnresolvedReason;

use crate::{ArchReport, DUP_ALONE, Verdict};

/// The Unresolved reason code of a fired finding.
pub const ALONE_REASON: &str = "clone-changed-alone";

/// Siblings named in a message before "and N more".
const LISTED: usize = 6;

/// One fingerprinted unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneUnit {
    /// The unit as written (`path::name`), for the message.
    pub name: String,
    /// The file that holds the unit.
    pub file: String,
    /// Byte range of the unit in its file at the head.
    pub range: (usize, usize),
    /// Statement-shape fingerprint of the unit at the base.
    pub base_shape: u128,
    /// True when the unit's body differs between the base and the head.
    pub changed: bool,
}

/// Everything DUP007 reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CloneAloneFacts {
    /// The fingerprinted units that existed at the base.
    pub units: Vec<CloneUnit>,
}

// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK
/// The finding of one changed unit whose siblings all stayed as they were: a non-required Unresolved, never gating.
fn reported(unit: &CloneUnit, siblings: &[&CloneUnit], shape: u128) -> Verdict {
    let mut listed: Vec<String> = siblings
        .iter()
        .take(LISTED)
        .map(|s| format!("`{}` ({})", s.name, s.file))
        .collect();
    if siblings.len() > LISTED {
        listed.push(format!("and {} more", siblings.len() - LISTED));
    }
    Verdict::unresolved(
        DUP_ALONE,
        UnresolvedReason::Opaque(ALONE_REASON.to_owned()),
        (&unit.file, unit.range),
        format!(
            "`{}` changed while its structural clone{} did not: {}. Apply the same change there, or extract the shared statements into one function. Reported, never gating: if the divergence is deliberate, accept it with a reason, or reshape the code so no clone class remains",
            unit.name,
            if siblings.len() == 1 { "" } else { "s" },
            listed.join(", ")
        ),
        format!("dup007/{}/S:{shape:032x}", unit.name),
    )
}

// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK
/// Run `DUP007` over `facts`, recording the subjects judged and the findings into `report`.
pub fn analyze_clone_alone(facts: &CloneAloneFacts, report: &mut ArchReport) {
    let mut classes: BTreeMap<u128, Vec<&CloneUnit>> = BTreeMap::new();
    for u in &facts.units {
        classes.entry(u.base_shape).or_default().push(u);
    }
    report
        .subjects
        .insert(DUP_ALONE, classes.values().filter(|c| c.len() > 1).count());
    for (shape, members) in classes {
        let mut changed = members.iter().filter(|u| u.changed);
        let (Some(one), None) = (changed.next(), changed.next()) else {
            continue;
        };
        let siblings: Vec<&CloneUnit> = members.iter().copied().filter(|u| !u.changed).collect();
        if !siblings.is_empty() {
            report.findings.push(reported(one, &siblings, shape));
        }
    }
    tracing::debug!(units = facts.units.len(), "DUP007 evaluated");
}

#[cfg(test)]
mod tests {
    use gob_rules::Severity;

    use super::*;

    fn unit(name: &str, shape: u128, changed: bool) -> CloneUnit {
        CloneUnit {
            name: name.to_owned(),
            file: format!("src/{name}.rs"),
            range: (0, 10),
            base_shape: shape,
            changed,
        }
    }

    fn run(units: Vec<CloneUnit>) -> ArchReport {
        let mut r = ArchReport::default();
        analyze_clone_alone(&CloneAloneFacts { units }, &mut r);
        r
    }

    // frob:tests crates/grimble-arch/src/clone_alone.rs::analyze_clone_alone
    // frob:tests crates/grimble-arch/src/clone_alone.rs::reported
    #[test]
    fn a_clone_changed_while_its_sibling_is_untouched_is_a_non_required_unresolved() {
        let r = run(vec![unit("a", 1, true), unit("b", 1, false)]);
        assert_eq!(r.findings.len(), 1, "{r:?}");
        let v = &r.findings[0];
        assert_eq!(v.severity, Severity::Unresolved);
        assert_eq!(
            v.reason,
            Some(UnresolvedReason::Opaque(ALONE_REASON.to_owned()))
        );
        assert_eq!(v.file, "src/a.rs");
        assert!(v.message.contains("`b` (src/b.rs)"), "{}", v.message);
    }

    // frob:tests crates/grimble-arch/src/clone_alone.rs::analyze_clone_alone
    #[test]
    fn siblings_changed_in_the_same_diff_are_clean() {
        assert!(
            run(vec![unit("a", 1, true), unit("b", 1, true)])
                .findings
                .is_empty()
        );
        let three = run(vec![
            unit("a", 1, true),
            unit("b", 1, true),
            unit("c", 1, false),
        ]);
        assert!(three.findings.is_empty());
    }

    // frob:tests crates/grimble-arch/src/clone_alone.rs::analyze_clone_alone
    #[test]
    fn a_unit_with_no_clone_or_no_change_is_clean() {
        assert!(
            run(vec![unit("a", 1, true), unit("b", 2, false)])
                .findings
                .is_empty()
        );
        assert!(
            run(vec![unit("a", 1, false), unit("b", 1, false)])
                .findings
                .is_empty()
        );
    }
}
