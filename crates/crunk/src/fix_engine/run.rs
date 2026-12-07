//! Running a fix pass: check, collect, plan, apply.

use std::collections::HashMap;
use std::path::Path;

use gob_fix::{ApplyReport, Edit, Mode, Plan, Snapshot, Tier};
use gob_rules::Finding;
use gob_text::FileInterner;

use super::collect::collect;

/// Why a fix pass failed.
#[derive(Debug, thiserror::Error)]
pub enum FixError {
    /// The check that finds the fixable sites failed.
    #[error("{0}")]
    Check(#[from] crunk_check::CheckError),
    /// A file could not be read, or written atomically.
    #[error("{0}")]
    Apply(#[from] gob_fix::FixError),
}

/// What one fix pass planned and did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FixReport {
    /// The accepted and dropped fixes.
    pub plan: Plan,
    /// Per-file outcomes, diffs and the journal.
    pub applied: ApplyReport,
    /// Fixes refused because an edit was outside a stylesheet.
    pub skipped_non_stylesheet: usize,
    /// Whether nothing was written because this was a dry run.
    pub dry_run: bool,
}

/// Whether `edit` may not be applied: its file could not be read (absent, a link, not a regular
/// file, over the design-file cap, or not UTF-8), or it lands inside a multi-byte character. An
/// edit past the end of a readable file is for the planner to judge.
fn refused(edit: &Edit, text_of: &HashMap<String, Option<String>>) -> bool {
    let Some(Some(text)) = text_of.get(&edit.path) else {
        return true;
    };
    edit.end <= text.len()
        && edit.start <= edit.end
        && !(text.is_char_boundary(edit.start) && text.is_char_boundary(edit.end))
}

/// Plan and apply the Tier A fixes of `findings` under `root`.
///
/// Files are snapshotted from disk now, so a file edited since the check that produced
/// `findings` is refused rather than corrupted.
///
/// # Errors
/// [`FixError::Apply`] on an unreadable or unwritable file.
pub fn apply_findings(
    root: &Path,
    findings: &[Finding],
    files: &FileInterner,
    dry_run: bool,
) -> Result<FixReport, FixError> {
    let mut collected = collect(findings, files);
    let mut snapshot = Snapshot::new();
    let mut text_of: HashMap<String, Option<String>> = HashMap::new();
    for fix in &collected.fixes {
        for edit in &fix.edits {
            if text_of.contains_key(&edit.path) {
                continue;
            }
            let text = crunk_spec::read_design_file(&root.join(&edit.path)).ok();
            if let Some(text) = &text {
                snapshot.record(&edit.path, text.as_bytes());
            }
            text_of.insert(edit.path.clone(), text);
        }
    }
    collected.fixes.retain(|fix| {
        let refuse = fix.edits.iter().any(|e| refused(e, &text_of));
        if refuse {
            tracing::warn!(rule = %fix.rule, "fix on an unreadable, oversized, non-UTF-8 or character-splitting edit; dropped");
        }
        !refuse
    });
    let plan = gob_fix::plan(collected.fixes, Tier::A);
    let mode = if dry_run { Mode::DryRun } else { Mode::Write };
    let applied = gob_fix::apply(&plan, root, &snapshot, mode)?;
    tracing::info!(
        accepted = plan.accepted.len(),
        dropped = plan.dropped.len(),
        files = applied.diffs.len(),
        dry_run,
        "crunk fix pass finished"
    );
    Ok(FixReport {
        plan,
        applied,
        skipped_non_stylesheet: collected.skipped_non_stylesheet,
        dry_run,
    })
}

/// Run `crunk check` for `root`, then apply (or with `dry_run` only diff) its Tier A fixes.
///
/// # Errors
/// [`FixError`] when the check or the apply fails.
pub fn run(root: &Path, dry_run: bool) -> Result<FixReport, FixError> {
    let run = crunk_check::run(root, &crunk_check::CheckOptions::default())?;
    apply_findings(root, &run.report.findings, &run.report.files, dry_run)
}
