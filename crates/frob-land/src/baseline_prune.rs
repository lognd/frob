//! Prune `frob-baseline.toml` against a full check run, shared by `frob baseline prune` and `frob land`.
//!
//! A baseline key whose finding no longer occurs is dead weight, and a key the base tip no longer
//! lists must not survive a merge (docs/design/shared/rules.md section 6.1). Land prunes on the merge tree, after
//! the base is merged and the full head check has run, and commits the result so the landed tree
//! carries the shrunken baseline.

// frob:ticket 01M66G70CZQMQ6Y55Y5QJPFKV3

use std::path::Path;

use frob_check::CheckOptions;
use frob_check::baseline_prune::{prune_input, pruned_text};
use frob_ledger::LedgerConfig;
use gob_git::Repo;
use gob_rules::{BASELINE_FILE, BaselineError, PruneInput, PruneReport};

use crate::candidate::Candidate;
use crate::error::{LandError, needs_action};
use crate::git::git;

/// Rule id of a baseline file that cannot be read.
const CODE_BASELINE: &str = "E-LAND-BASELINE";

/// Stage and commit the pruned baseline file on the merge tree.
fn commit_pruned(wt: &Repo, wt_path: &Path, removed: usize) -> Result<(), LandError> {
    stage_baseline(wt, wt_path)?;
    commit_staged(wt, wt_path, removed)
}

/// `git add` the baseline file on the merge tree.
fn stage_baseline(wt: &Repo, wt_path: &Path) -> Result<(), LandError> {
    let add = git(wt, wt_path, &["add", "--", BASELINE_FILE])?;
    if !add.ok() {
        return Err(LandError::Config(format!(
            "git add {BASELINE_FILE} failed: {}",
            add.text
        )));
    }
    Ok(())
}

/// Commit the staged baseline file, naming how many dead keys were pruned.
fn commit_staged(wt: &Repo, wt_path: &Path, removed: usize) -> Result<(), LandError> {
    let message = format!("chore(baseline): prune {removed} dead keys on land");
    let commit = git(
        wt,
        wt_path,
        &[
            "-c",
            "user.name=frob-land",
            "-c",
            "user.email=frob-land@localhost",
            "commit",
            "-m",
            &message,
        ],
    )?;
    if !commit.ok() {
        return Err(LandError::Config(format!(
            "committing the pruned {BASELINE_FILE} failed: {}",
            commit.text
        )));
    }
    Ok(())
}

/// The most `frob-baseline.toml` is read for a prune.
const MAX_BASELINE_BYTES: u64 = 8 * 1024 * 1024;

/// The text of the baseline file at `base_oid`, or `None` when the base has none.
///
/// # Errors
///
/// `E-LAND-BASELINE` when the base does not resolve, the blob is over the cap or is not UTF-8:
/// only a base that really lacks the file reads as having none, so a failed read never skips the base intersection.
// frob:ticket 01M936NA9CHTBP6YXWEX48MGWX
fn base_baseline_text(wt: &Repo, base_oid: &str) -> Result<Option<String>, LandError> {
    let refuse = |why: String| {
        needs_action(
            CODE_BASELINE,
            format!("{BASELINE_FILE} at {base_oid} cannot be read: {why}"),
            "frob refresh, then frob land again",
        )
    };
    match wt.read_blob_at_capped(base_oid, BASELINE_FILE, MAX_BASELINE_BYTES) {
        Ok(Some(bytes)) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|e| refuse(e.to_string())),
        Ok(None) => Ok(None),
        Err(e) => Err(refuse(e.to_string())),
    }
}

/// The baseline file at the base tip `base_oid`, parsed; `None` when the base has none.
///
/// Only the base tip's table is ever honoured by land, so a branch cannot baseline away its own findings (docs/design/shared/rules.md section 6.1).
///
/// # Errors
///
/// `E-LAND-BASELINE` when the base file cannot be read or parsed (merge markers).
// frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
pub(crate) fn base_tip_baseline(
    wt: &Repo,
    base_oid: &str,
) -> Result<Option<gob_rules::Baseline>, LandError> {
    let Some(text) = base_baseline_text(wt, base_oid)? else {
        return Ok(None);
    };
    gob_rules::Baseline::parse(&text).map(Some).map_err(|e| {
        needs_action(
            CODE_BASELINE,
            format!("{BASELINE_FILE} at {base_oid} cannot be parsed: {e}"),
            "repair the baseline on the base branch, then frob land again",
        )
    })
}

/// Drop the findings of `report` the base tip's `baseline` covers; the count dropped.
///
/// Shared by `frob land` and the merge train so both apply the base tip's table the same way.
// frob:ticket 01M9WG2FWK3W8PTCH8T6HA201F
pub(crate) fn mute_report(
    baseline: &gob_rules::Baseline,
    report: &mut frob_check::CheckReport,
) -> usize {
    let before = report.findings.len();
    report.findings.retain(|f| !baseline.covers(f));
    before - report.findings.len()
}

/// Drop the notes the base tip's `baseline` covers (a base set, or findings stored at enqueue).
// frob:ticket 01M9WG2FWK3W8PTCH8T6HA201F
pub(crate) fn mute_notes(
    baseline: &gob_rules::Baseline,
    notes: &mut Vec<crate::ratchet::FindingNote>,
) {
    notes.retain(|n| !baseline.covers_key(&n.rule, &n.fingerprint));
}

/// Prune the baseline of a land-train candidate: one full unscoped check of the candidate tree, then the merge-tree prune.
///
/// Skipped (no check run) when the candidate carries no baseline file. frob:ticket 01M66JP3Y9AHPNPNK5S9ZHTAS8
///
/// # Errors
///
/// The check cannot run, or the baseline cannot be pruned or committed.
pub fn prune_candidate(
    repo: &Repo,
    candidate: &mut Candidate,
    base_oid: &str,
    ledger: &LedgerConfig,
) -> Result<Option<PruneReport>, LandError> {
    let dir = candidate.checkout().to_path_buf();
    if !dir.join(BASELINE_FILE).is_file() {
        tracing::debug!("no baseline file on the train candidate; nothing to prune");
        return Ok(None);
    }
    crate::ratchet::isolate_build_dir(&dir);
    let head = frob_check::run(
        &dir,
        &CheckOptions {
            ledger: Some(ledger.clone()),
            skip_telemetry: true,
            skip_tools: true,
            ..CheckOptions::default()
        },
    )
    .map_err(|e| LandError::Config(e.to_string()))?;
    let pruned = candidate.prune_baseline(repo, base_oid, &prune_input(&head))?;
    tracing::info!(
        removed = pruned.as_ref().map_or(0, |r| r.removed.len()),
        "train candidate baseline prune done"
    );
    Ok(pruned)
}

/// Prune the baseline in the worktree against the merge-tree check `input` and commit the result; the report when it changed.
pub(crate) fn prune_on_merge_tree(
    wt: &Repo,
    wt_path: &Path,
    base_oid: &str,
    input: &PruneInput,
) -> Result<Option<PruneReport>, LandError> {
    let file = wt_path.join(BASELINE_FILE);
    // A symlink could name any file the process can read, and the pruned text is committed: never follow one.
    if std::fs::symlink_metadata(&file).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(needs_action(
            CODE_BASELINE,
            format!("{BASELINE_FILE} is a symlink on the merge tree and cannot be pruned"),
            format!("replace {BASELINE_FILE} with a regular file, commit, then frob land again"),
        ));
    }
    let head_text = match gob_fs::read_regular_capped(&file, MAX_BASELINE_BYTES) {
        Ok(Some(text)) => text,
        Ok(None) => {
            tracing::debug!("no baseline file on the merge tree; nothing to prune");
            return Ok(None);
        }
        Err(e) => {
            return Err(needs_action(
                CODE_BASELINE,
                format!("{BASELINE_FILE} cannot be read on the merge tree: {e}"),
                format!(
                    "fix {BASELINE_FILE} (a regular UTF-8 file under 8 MiB), commit, then frob land again"
                ),
            ));
        }
    };
    let base_text = base_baseline_text(wt, base_oid)?;
    let refuse = |e: BaselineError| {
        needs_action(
            CODE_BASELINE,
            format!("{BASELINE_FILE} cannot be pruned on the merge tree: {e}"),
            format!("fix {BASELINE_FILE} (resolve merge markers), commit, then frob land again"),
        )
    };
    let Some((text, report)) =
        pruned_text(&head_text, base_text.as_deref(), input).map_err(refuse)?
    else {
        tracing::debug!("baseline already minimal on the merge tree");
        return Ok(None);
    };
    gob_fs::write_atomic(&file, text.as_bytes())
        .map_err(|e| LandError::io(format!("writing {BASELINE_FILE}"), e))?;
    commit_pruned(wt, wt_path, report.removed.len())?;
    tracing::info!(
        removed = report.removed.len(),
        tables_deleted = report.tables_deleted.len(),
        "baseline pruned on the merge tree"
    );
    Ok(Some(report))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M936NA9CHTBP6YXWEX48MGWX
    // frob:tests crates/frob-land/src/baseline_prune.rs::base_baseline_text
    #[test]
    fn a_base_that_does_not_resolve_is_refused_not_read_as_having_no_baseline() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        let err = base_baseline_text(&repo, "refs/heads/nope").expect_err("refused");
        assert!(err.to_string().contains(CODE_BASELINE), "{err}");
    }

    fn input() -> PruneInput {
        PruneInput {
            live: std::collections::BTreeSet::new(),
            evaluated: std::collections::BTreeSet::new(),
            full_run: true,
        }
    }

    // frob:tests crates/frob-land/src/baseline_prune.rs::prune_on_merge_tree
    #[test]
    fn an_oversized_baseline_is_refused_not_read() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        std::fs::File::create(dir.path().join(BASELINE_FILE))
            .expect("create")
            .set_len(MAX_BASELINE_BYTES + 1)
            .expect("sparse");
        let err = prune_on_merge_tree(&repo, dir.path(), "HEAD", &input()).expect_err("refused");
        assert!(err.to_string().contains(CODE_BASELINE), "{err}");
    }

    #[cfg(unix)]
    // frob:tests crates/frob-land/src/baseline_prune.rs::prune_on_merge_tree
    #[test]
    fn a_symlinked_baseline_is_refused_not_followed() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        let outside = tempfile::tempdir().expect("outside");
        std::fs::write(outside.path().join("secret.toml"), "x = 1\n").expect("secret");
        std::os::unix::fs::symlink(
            outside.path().join("secret.toml"),
            dir.path().join(BASELINE_FILE),
        )
        .expect("link");
        let err = prune_on_merge_tree(&repo, dir.path(), "HEAD", &input()).expect_err("refused");
        assert!(err.to_string().contains("symlink"), "{err}");
    }
}
