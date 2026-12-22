//! The effects of `frob refactor move` slice R3: read the moved tree, verify the move was pure, and stage the lock
//! and baseline rewrites as `gob_fs::Edit`s for the shared all-or-nothing writer. Decisions live in `refactor_rekey`.

// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV

use std::collections::BTreeMap;
use std::path::Path;

use frob_ack::Inputs;
use gob_cli::Context;
use gob_lock::LockFile;
use gob_rules::{Baseline, baseline_file_name};

use crate::refactor_move::replace_path;
use crate::refactor_rekey::{
    BaselineMove, LockPlan, Moved, baseline_moves, digest_changes, live_subjects, lock_path,
    new_keys, probe, rekeyed_baseline, rekeyed_lock,
};
use crate::refactor_target::Target;

/// Why the rekeys could not be staged.
#[derive(Debug)]
pub enum StageError {
    /// Rows whose digests the move would change (`old -> new`); never rewritten.
    Digest(Vec<String>),
    /// Anything else, as text.
    Other(String),
}

/// Everything the second commit writes, and what became of each baseline key.
#[derive(Debug, Default)]
pub struct Staged {
    /// The lock and baseline rewrites.
    pub edits: Vec<gob_fs::Edit>,
    /// One entry per baseline key that names the moved path.
    pub baseline: Vec<BaselineMove>,
}

/// What a staging run reads.
pub struct Job<'a> {
    /// The repository root.
    pub root: &'a Path,
    /// The moved target (its old path).
    pub target: &'a Target,
    /// The new path.
    pub to: &'a str,
    /// The carried lock keys.
    pub plan: &'a LockPlan,
    /// Digests of the old keys before the move.
    pub pre: &'a BTreeMap<String, String>,
}

/// Wrap an error as [`StageError::Other`].
fn other(e: impl std::fmt::Display) -> StageError {
    StageError::Other(e.to_string())
}

/// `Name <email>` of the git user, else `unknown`.
fn actor(root: &Path) -> String {
    gob_git::Repo::discover(root)
        .ok()
        .and_then(|r| r.config_user())
        .map_or_else(|| "unknown".to_owned(), |(n, e)| format!("{n} <{e}>"))
}

// frob:ticket 01MAED4DHQB57YN0YJZWB7HT0H
/// Fails with the changed rows when the move would change any digest.
fn verify_digests(job: &Job<'_>) -> Result<(), StageError> {
    let inputs = Inputs::collect(job.root).map_err(other)?;
    let post = probe(&inputs, &new_keys(job.plan));
    let bad = digest_changes(job.plan, job.pre, &post);
    if bad.is_empty() {
        Ok(())
    } else {
        Err(StageError::Digest(bad))
    }
}

// frob:ticket 01MAED4DHQB57YN0YJZWB7HT0H
/// The lock edit: verify the digests are unchanged after the move, then re-key.
fn lock_edit(job: &Job<'_>) -> Result<Option<gob_fs::Edit>, StageError> {
    if job.plan.is_empty() {
        return Ok(None);
    }
    verify_digests(job)?;
    rekey_edit(job).map(Some)
}

// frob:ticket 01MAED4DHQB57YN0YJZWB7HT0H
/// The rewritten lock file for the move.
fn rekey_edit(job: &Job<'_>) -> Result<gob_fs::Edit, StageError> {
    let path = lock_path(job.root);
    let lock = LockFile::load(&path).map_err(other)?;
    let at = gob_time::Clock::now(&gob_time::SystemClock).precise();
    let who = Moved {
        actor: &actor(job.root),
        at: &at,
        reason: &format!("frob refactor move {} {}", job.target.path, job.to),
    };
    let after = rekeyed_lock(&lock, job.plan, &who)
        .and_then(|l| l.to_toml().map_err(|e| e.to_string()))
        .map_err(StageError::Other)?;
    let before = gob_fs::read_optional(&path).map_err(other)?;
    Ok(gob_fs::Edit {
        path,
        before,
        after,
    })
}

/// The subject of a baseline key after the move.
fn relocated<'a>(job: &'a Job<'a>) -> impl Fn(&str) -> String + 'a {
    move |s| replace_path(s, &job.target.path, job.to, job.target.is_dir).0
}

/// The baseline edit and per-key outcomes; a full check of the moved tree runs only when a key names the path.
fn baseline_edit(
    ctx: &Context,
    job: &Job<'_>,
) -> Result<(Option<gob_fs::Edit>, Vec<BaselineMove>), StageError> {
    let Ok(baseline) = Baseline::load(job.root) else {
        return Ok((None, Vec::new()));
    };
    let relocate = relocated(job);
    if baseline_moves(&baseline, job.target, &[], &relocate).is_empty() {
        return Ok((None, Vec::new()));
    }
    let report = crate::baseline_cmd::full_run(ctx, job.root).map_err(other)?;
    let findings: Vec<_> = report
        .findings
        .iter()
        .chain(report.suppressed.iter().map(|(f, _)| f))
        .cloned()
        .collect();
    let moves = baseline_moves(&baseline, job.target, &live_subjects(&findings), &relocate);
    if moves.iter().all(|m| m.new.is_none()) {
        return Ok((None, moves));
    }
    let path = job.root.join(baseline_file_name(job.root));
    let before = gob_fs::read_optional(&path).map_err(other)?;
    let after = rekeyed_baseline(&baseline, &moves, &relocate).render();
    Ok((
        Some(gob_fs::Edit {
            path,
            before,
            after,
        }),
        moves,
    ))
}

/// Read the moved tree and stage the lock and baseline rewrites; nothing is written.
///
/// # Errors
///
/// [`StageError::Digest`] when a carried row's digests differ after the move, else [`StageError::Other`].
pub fn stage(ctx: &Context, job: &Job<'_>) -> Result<Staged, StageError> {
    let mut edits: Vec<gob_fs::Edit> = lock_edit(job)?.into_iter().collect();
    let (b_edit, baseline) = baseline_edit(ctx, job)?;
    edits.extend(b_edit);
    Ok(Staged { edits, baseline })
}
