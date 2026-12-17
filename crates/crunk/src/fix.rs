//! `check --fix [--dry-run]`: apply the Tier A (machine-applicable) fixes of `crunk check`.
//!
//! Only stylesheet sites are fixed; a dry run reports the same diff the real run applies and
//! writes nothing. The engine is [`crate::fix_engine`].

// frob:ticket 01M43ATCQVX9A1TJ6A4AE48FDX

use std::path::Path;

use gob_cli::{Refusal, RefusalClass};
use schemars::JsonSchema;
use serde::Serialize;

/// The diff of one file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FileChange {
    /// File path relative to the repository root.
    pub path: String,
    /// ASCII hunks, one per edit.
    pub diff: String,
}

/// The `fix` section of `check --fix`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FixData {
    /// Whether nothing was written.
    pub dry_run: bool,
    /// Fixes accepted by the planner.
    pub accepted: usize,
    /// Fixes the planner refused (overlap, tier, invalid).
    pub dropped: usize,
    /// Fixes refused because the site is not a stylesheet.
    pub skipped_non_stylesheet: usize,
    /// Rules of fixes skipped as stale or out of range.
    pub skipped: Vec<String>,
    /// Per-file diffs.
    pub files: Vec<FileChange>,
}

// frob:ticket 01MA2PVHT3TA0S6SRYQ1Q38789
/// Apply (or with `dry_run` only compute) the machine-applicable fixes under `root`.
///
/// # Errors
/// A [`Refusal`] when the fix engine fails.
pub fn apply(root: &Path, dry_run: bool) -> Result<FixData, Refusal> {
    let report = crate::fix_engine::run(root, dry_run).map_err(|e| {
        tracing::warn!(error = %e, "fix pass failed");
        Refusal::new("E-FIX", RefusalClass::GuardNeedsAction, e.to_string())
            .with_remedy("resolve the error above, then rerun")
    })?;
    Ok(FixData {
        dry_run: report.dry_run,
        accepted: report.plan.accepted.len(),
        dropped: report.plan.dropped.len(),
        skipped_non_stylesheet: report.skipped_non_stylesheet,
        skipped: report.applied.skipped.clone(),
        files: report
            .applied
            .diffs
            .iter()
            .map(|d| FileChange {
                path: d.path.clone(),
                diff: d.diff.clone(),
            })
            .collect(),
    })
}
