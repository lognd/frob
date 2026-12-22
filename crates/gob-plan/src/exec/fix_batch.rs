//! Applying a rule's machine fixes as one batch of linear span rewrites
//! (docs/design/shared/grl-v2/03-core.md section 5.2, rules 1 and 2).
//!
//! Every firing binding renders its fixes ([`super::fix::render_fixes`]); only `machine` byte
//! edits join the batch. Two edits that overlap are a critical pair: the later one is rejected
//! and reported, never silently dropped, and the next run picks it up.

// frob:ticket 01MADYTJKVFXH33RCN8T2D1028

use std::ops::Range;

use gob_pattern::grammar::{Edit, apply};

use super::Input;
use super::fix::{FixEdit, FixError, render_fixes};
use super::outcome::{Kind, Outcomes};
use crate::plan::{Applicability, Plan};

/// An edit the batch refused because it overlaps one already accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedFix {
    /// The refused edit's byte range.
    pub range: Range<usize>,
    /// The accepted edit's byte range it clashes with.
    pub with: Range<usize>,
}

/// The result of applying a rule's machine fixes to one source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixBatch {
    /// The source after the accepted edits.
    pub text: String,
    /// How many edits were applied.
    pub applied: usize,
    /// The edits refused for overlapping an earlier one.
    pub rejected: Vec<RejectedFix>,
}

impl FixBatch {
    /// A note naming the next command when edits were refused, else `None`.
    #[must_use]
    pub fn rejection_note(&self) -> Option<String> {
        let n = self.rejected.len();
        (n > 0).then(|| {
            format!(
                "{n} fix edit(s) overlap another and were not applied; run `frob rule test` again on the fixed output, or fix them by hand"
            )
        })
    }
}

/// Whether two byte ranges clash: they share a byte, or both insert at one point.
fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    if a.start == a.end && b.start == b.end {
        return a.start == b.start;
    }
    a.start < b.end && b.start < a.end
}

/// Apply the `machine` byte edits of every firing binding of `outcomes` to `source`.
///
/// Edits are taken in finding order; an identical edit from two bindings is applied once, and a
/// later edit that overlaps an accepted one is rejected and listed in [`FixBatch::rejected`].
///
/// # Errors
/// [`FixError`] when a fix of a firing binding cannot be rendered.
///
/// frob:ticket 01MADYTJKVFXH33RCN8T2D1028
pub fn apply_machine_fixes(
    plan: &Plan,
    input: &Input<'_>,
    outcomes: &Outcomes,
    source: &str,
) -> Result<FixBatch, FixError> {
    let mut accepted: Vec<Edit> = Vec::new();
    let mut rejected = Vec::new();
    for f in outcomes.findings.iter().filter(|f| f.kind == Kind::Fire) {
        let Some(row) = outcomes.rows.get(f.row) else {
            continue;
        };
        for fix in render_fixes(plan, input, row)? {
            let (Some(Applicability::Machine), FixEdit::Edit(e)) = (fix.applicability, fix.edit)
            else {
                continue;
            };
            if accepted
                .iter()
                .any(|a| a.range == e.range && a.text == e.text)
            {
                continue;
            }
            match accepted.iter().find(|a| overlaps(&a.range, &e.range)) {
                Some(a) => rejected.push(RejectedFix {
                    range: e.range,
                    with: a.range.clone(),
                }),
                None => accepted.push(e),
            }
        }
    }
    tracing::debug!(
        applied = accepted.len(),
        rejected = rejected.len(),
        "fix batch built"
    );
    Ok(FixBatch {
        text: apply(source, &accepted),
        applied: accepted.len(),
        rejected,
    })
}
