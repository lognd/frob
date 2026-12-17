//! The prune evidence of one full, unscoped run, shared by every product's `baseline prune`.

// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3

use std::collections::{BTreeMap, BTreeSet};

use gob_rules::{PruneInput, subject_of};

use crate::CheckReport;

/// The prune evidence of one full, unscoped check run: every live fingerprint with its subject
/// text, and every evaluated rule.
// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
#[must_use]
pub fn prune_input(report: &CheckReport) -> PruneInput {
    let mut subjects = BTreeMap::new();
    let live: BTreeSet<String> = report
        .findings
        .iter()
        .chain(report.suppressed.iter().map(|(f, _)| f))
        .map(|f| {
            let key = f.fingerprint.to_hex();
            subjects.entry(key.clone()).or_insert_with(|| subject_of(f));
            key
        })
        .collect();
    let evaluated = report
        .subjects_examined
        .iter()
        .filter(|(_, n)| **n > 0)
        .map(|(rule, _)| rule.clone())
        .collect();
    PruneInput {
        live,
        subjects,
        evaluated,
        full_run: report.scope.is_none(),
    }
}
