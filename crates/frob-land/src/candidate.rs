//! Candidate builder of the land train (frob:ticket 01M4Z1MYPEJ6HDVBJVPDVHR8MA).
//!
//! Merges ordered ticket branches into a temp ref `refs/frob/train/<id>` off a
//! base commit. A branch that conflicts is skipped (the train evicts it with git's
//! reason and the rest proceed) and its merge aborted; tickets whose lease scopes overlap are split into separate
//! trains. The temp ref is removed when the [`Candidate`] drops, and is never
//! created when the build fails.

use gob_path::Shown;
use std::path::{Path, PathBuf};

use gob_git::Repo;

use crate::error::LandError;
use crate::git::git;
use crate::hunk_presence;
use crate::lockfile;

/// Namespace of the temp refs a train candidate lives on.
const TRAIN_REF_PREFIX: &str = "refs/frob/train/";
/// Directory (under `<common>/frob/`) of the persistent train checkout; not the `land-base-` prefix the gc sweeps.
const TRAIN_CHECKOUT_DIR: &str = "land-train-checkout";

/// One ticket offered to a candidate: its handle, ticket branch and lease scope globs.
#[derive(Debug, Clone)]
pub struct CandidateMember {
    /// Ticket handle, for logs and reports.
    pub handle: String,
    /// The ticket branch to merge.
    pub branch: String,
    /// The lease scope globs of the ticket.
    pub scope: Vec<String>,
    /// The branch head oid frozen at enqueue; the branch must still equal it to merge.
    pub oid: String,
}

/// A member left out of a candidate and why; it stays queued.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    /// Ticket handle.
    pub handle: String,
    /// Why the merge was skipped (git's output).
    pub reason: String,
}

/// A built candidate: the combined commit, held alive by a temp ref removed on drop.
#[derive(Debug)]
pub struct Candidate {
    /// The candidate commit (the base oid when nothing merged).
    pub oid: String,
    /// Handles merged, in order.
    pub merged: Vec<String>,
    /// Members skipped with reasons.
    pub skipped: Vec<Skipped>,
    ref_name: String,
    primary: PathBuf,
    checkout: PathBuf,
    _guard: std::fs::File,
}

impl Candidate {
    /// The persistent train checkout, left at the candidate commit and locked until `self` drops.
    pub fn checkout(&self) -> &Path {
        &self.checkout
    }

    /// The temp ref holding the candidate commit.
    pub fn ref_name(&self) -> &str {
        &self.ref_name
    }

    /// Prune dead baseline keys on the candidate checkout and move `oid` and the temp ref to the prune commit.
    ///
    /// Returns the report when the baseline changed. frob:ticket 01M66JP3Y9AHPNPNK5S9ZHTAS8
    ///
    /// # Errors
    ///
    /// The baseline cannot be read or committed, or the temp ref cannot move.
    pub fn prune_baseline(
        &mut self,
        repo: &Repo,
        base_oid: &str,
        input: &gob_rules::PruneInput,
    ) -> Result<Option<gob_rules::PruneReport>, LandError> {
        let Some(report) =
            crate::baseline_prune::prune_on_merge_tree(repo, &self.checkout, base_oid, input)?
        else {
            return Ok(None);
        };
        let oid = head(repo, &self.checkout)?;
        let moved = git(repo, &self.primary, &["update-ref", &self.ref_name, &oid])?;
        if !moved.ok() {
            return Err(LandError::Config(format!(
                "could not move {} to the pruned candidate: {}",
                self.ref_name, moved.text
            )));
        }
        tracing::info!(ref_name = %self.ref_name, from = %self.oid, to = %oid, "candidate advanced past the baseline prune");
        self.oid = oid;
        Ok(Some(report))
    }
}

impl Drop for Candidate {
    fn drop(&mut self) {
        delete_ref(&self.primary, &self.ref_name);
    }
}

/// Delete `ref_name`, logging (not failing) when it cannot be removed.
fn delete_ref(primary: &Path, ref_name: &str) {
    let removed = Repo::discover(primary)
        .map_err(|e| e.to_string())
        .and_then(|repo| {
            git(&repo, primary, &["update-ref", "-d", ref_name]).map_err(|e| e.to_string())
        });
    match removed {
        Ok(run) if run.ok() => tracing::info!(ref_name, "train temp ref removed"),
        Ok(run) => tracing::warn!(ref_name, "train temp ref not removed: {}", run.text),
        Err(e) => tracing::warn!(ref_name, "train temp ref not removed: {e}"),
    }
}

/// Split `members` into trains so no train holds two members with overlapping scopes; order is kept.
///
/// # Errors
///
/// A scope glob does not parse.
pub fn partition_trains(
    members: Vec<CandidateMember>,
) -> Result<Vec<Vec<CandidateMember>>, LandError> {
    let mut trains: Vec<Vec<CandidateMember>> = Vec::new();
    'next: for m in members {
        for train in &mut trains {
            if !overlaps_any(train, &m)? {
                train.push(m);
                continue 'next;
            }
        }
        tracing::info!(handle = %m.handle, trains = trains.len() + 1, "scope overlap: member placed in a new train");
        trains.push(vec![m]);
    }
    Ok(trains)
}

/// True when `m` overlaps any member of `train`, stopping at the first that does.
fn overlaps_any(train: &[CandidateMember], m: &CandidateMember) -> Result<bool, LandError> {
    for t in train {
        if scopes_overlap(&t.scope, &m.scope)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// True when any glob of `a` may overlap any glob of `b` (the one scope-overlap test of the train).
pub(crate) fn scopes_overlap(a: &[String], b: &[String]) -> Result<bool, LandError> {
    for ga in a {
        for gb in b {
            if frob_lease::overlap::globs_overlap(ga, gb)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Build the candidate `id` off `base_oid` by merging `members` sequentially, skipping conflicting ones.
///
/// The merges run in the persistent train checkout (`<common>/frob/land-train-checkout`), locked
/// until the returned [`Candidate`] drops so the caller can check the result there with warm
/// build state. Each member is merged by its frozen oid; a member whose branch moved is skipped.
/// A conflict confined to shared lockfiles is resolved by regeneration; any other conflict skips
/// the member. The temp ref is created last, create-only, so a failure leaves none behind.
///
/// # Errors
///
/// Git could not prepare the checkout or create the temp ref.
pub fn build_candidate(
    repo: &Repo,
    primary: &Path,
    id: &str,
    base_oid: &str,
    members: &[CandidateMember],
) -> Result<Candidate, LandError> {
    let (dir, lock) = checkout_paths(repo.common_dir());
    let guard = crate::git::lock_exclusive(&lock)?;
    prepare_checkout(repo, primary, &dir, base_oid)?;
    let shared_files = lockfile::committed_regenerable(repo, base_oid)?;
    let (merged, skipped) = merge_all(repo, &dir, &shared_files, members)?;
    let oid = head(repo, &dir)?;
    let ref_name = format!("{TRAIN_REF_PREFIX}{id}");
    let zero = "0".repeat(oid.len());
    let set = git(repo, primary, &["update-ref", &ref_name, &oid, &zero])?;
    if !set.ok() {
        return Err(LandError::Config(format!(
            "could not create {ref_name}: {}",
            set.text
        )));
    }
    tracing::info!(%ref_name, %oid, merged = merged.len(), skipped = skipped.len(), "candidate built");
    Ok(Candidate {
        oid,
        merged,
        skipped,
        ref_name,
        primary: primary.to_path_buf(),
        checkout: dir,
        _guard: guard,
    })
}

/// The persistent train checkout and its lock file under the git common dir.
fn checkout_paths(common: &Path) -> (PathBuf, PathBuf) {
    let frob = common.join("frob");
    (
        frob.join(TRAIN_CHECKOUT_DIR),
        frob.join(format!("{TRAIN_CHECKOUT_DIR}.lock")),
    )
}

// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
/// Detach the train checkout at `dir` to `oid`, aborting any merge left in it; false when git could not move it.
fn move_train_checkout(repo: &Repo, dir: &Path, oid: &str) -> bool {
    git(repo, dir, &["merge", "--abort"]).ok();
    git(
        repo,
        dir,
        &["checkout", "--detach", "--force", "--quiet", oid],
    )
    .as_ref()
    .is_ok_and(crate::git::GitRun::ok)
}

// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
/// The cleanup after a reuse attempt: a reused checkout loses untracked files; an unusable one is unregistered.
fn tidy_train_checkout(
    repo: &Repo,
    primary: &Path,
    dir: &Path,
    text: &str,
    oid: &str,
    (present, reused): (bool, bool),
) {
    match (present, reused) {
        (true, true) => {
            git(repo, dir, &["clean", "-fdq"]).ok();
            tracing::info!(oid, dir = %Shown::of(dir), "train checkout reused");
        }
        (true, false) => {
            tracing::warn!(dir = %Shown::of(dir), "train checkout unusable; recreating");
            git(repo, primary, &["worktree", "remove", "--force", text]).ok();
        }
        (false, _) => {}
    }
}

/// Move the persistent train checkout to `oid`, creating it on first use or when unusable.
// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
fn prepare_checkout(repo: &Repo, primary: &Path, dir: &Path, oid: &str) -> Result<(), LandError> {
    let text = Shown::with_home(dir, None).to_string();
    let present = dir.join(".git").exists();
    let reused = present && move_train_checkout(repo, dir, oid);
    tidy_train_checkout(repo, primary, dir, &text, oid, (present, reused));
    if reused {
        return Ok(());
    }
    gob_fs::remove_dir_all_if_present(dir).ok();
    git(repo, primary, &["worktree", "prune"]).ok();
    let add = git(
        repo,
        primary,
        &["worktree", "add", "--detach", "--force", &text, oid],
    )?;
    if !add.ok() {
        return Err(LandError::Config(format!(
            "could not create the train checkout at {oid}: {}",
            add.text
        )));
    }
    tracing::info!(oid, dir = %Shown::of(dir), "train checkout created");
    Ok(())
}

/// Merge `members` one by one in `dir`; returns the merged handles and the skips.
fn merge_all(
    repo: &Repo,
    dir: &Path,
    shared_files: &lockfile::Regenerable,
    members: &[CandidateMember],
) -> Result<(Vec<String>, Vec<Skipped>), LandError> {
    let mut merged = Vec::new();
    let mut skipped = Vec::new();
    for m in members {
        if let Some(reason) = moved_branch(repo, dir, m)? {
            tracing::warn!(handle = %m.handle, "skipped: {reason}");
            skipped.push(Skipped {
                handle: m.handle.clone(),
                reason,
            });
            continue;
        }
        let pre = head(repo, dir)?;
        let outcome = match merge_one(repo, dir, shared_files, m)? {
            // frob:ticket 01M5EBD69XGVCXJST8HDSMXVR6
            Ok(()) => verify_member(repo, dir, &pre, m)?,
            err => err,
        };
        match outcome {
            Ok(()) => {
                tracing::info!(handle = %m.handle, "merged into candidate");
                merged.push(m.handle.clone());
            }
            Err(reason) => {
                tracing::warn!(handle = %m.handle, "skipped: {reason}");
                skipped.push(Skipped {
                    handle: m.handle.clone(),
                    reason,
                });
            }
        }
    }
    Ok((merged, skipped))
}

// frob:ticket 01M5EBD69XGVCXJST8HDSMXVR6
// frob:ticket 01M93G1T86BKJHB6WPSF72BEMA
/// After merging `m` onto the candidate tip `pre`: skip it (candidate reset to `pre`) if the merge dropped its own hunks.
///
/// A reset that fails is an error: the skipped member's lossy merge would stay in the candidate.
fn verify_member(
    repo: &Repo,
    dir: &Path,
    pre: &str,
    m: &CandidateMember,
) -> Result<Result<(), String>, LandError> {
    let merged = head(repo, dir)?;
    if merged == pre {
        return Ok(Ok(()));
    }
    let dropped = hunk_presence::dropped_hunks(repo, dir, pre, &m.oid, &merged)?;
    if dropped.is_empty() {
        return Ok(Ok(()));
    }
    reset_candidate(repo, dir, pre, m)?;
    tracing::warn!(handle = %m.handle, hunks = dropped.len(), "candidate merge dropped member hunks; skipped");
    let detail: Vec<String> = dropped
        .iter()
        .map(|d| format!("{} `{}`", d.path, d.lines.join("` / `")))
        .collect();
    Ok(Err(format!(
        "merging into the candidate dropped its own lines: {}",
        detail.join("; ")
    )))
}

// frob:ticket 01M93G1T86BKJHB6WPSF72BEMA
/// Hard-reset the candidate checkout to `pre`, undoing the merge of the skipped member `m`; a failed reset is an error.
fn reset_candidate(
    repo: &Repo,
    dir: &Path,
    pre: &str,
    m: &CandidateMember,
) -> Result<(), LandError> {
    let reset = git(repo, dir, &["reset", "--hard", pre])?;
    if reset.ok() {
        return Ok(());
    }
    Err(LandError::Config(format!(
        "could not reset the candidate to {pre} after skipping {}: {}",
        m.handle, reset.text
    )))
}

/// Why `m` must not merge: its branch no longer points at the oid frozen at enqueue.
fn moved_branch(repo: &Repo, dir: &Path, m: &CandidateMember) -> Result<Option<String>, LandError> {
    let now = git(
        repo,
        dir,
        &[
            "rev-parse",
            "--verify",
            &format!("refs/heads/{}^{{commit}}", m.branch),
        ],
    )?;
    if now.ok() && now.stdout == m.oid {
        return Ok(None);
    }
    Ok(Some(format!(
        "branch {} moved since enqueue; re-run frob land",
        m.branch
    )))
}

/// Merge the frozen oid of `m`; the inner error is the reason it was skipped (merge aborted).
fn merge_one(
    repo: &Repo,
    dir: &Path,
    shared_files: &lockfile::Regenerable,
    m: &CandidateMember,
) -> Result<Result<(), String>, LandError> {
    let run = git(
        repo,
        dir,
        &[
            "-c",
            "user.name=frob",
            "-c",
            "user.email=frob@localhost",
            "merge",
            "--no-edit",
            &m.oid,
        ],
    )?;
    if run.ok() {
        return Ok(Ok(()));
    }
    if let Some(resolved) = try_regenerate(repo, dir, shared_files, m)? {
        return Ok(resolved);
    }
    git(repo, dir, &["merge", "--abort"]).ok();
    Ok(Err(run.text))
}

/// Resolve a conflicted merge by regenerating lockfiles; `None` when other files conflict too.
fn try_regenerate(
    repo: &Repo,
    dir: &Path,
    shared_files: &lockfile::Regenerable,
    m: &CandidateMember,
) -> Result<Option<Result<(), String>>, LandError> {
    let paths = conflicted_paths(repo, dir)?;
    if !lockfile::all_regenerable(shared_files, &paths)? {
        return Ok(None);
    }
    Ok(Some(
        match lockfile::resolve(repo, dir, &m.handle, shared_files, &paths) {
            Ok(_) => Ok(()),
            // `resolve` aborted the merge itself.
            Err(e) => Err(e.to_string()),
        },
    ))
}

/// The paths still unmerged in `dir` after a conflicted merge.
fn conflicted_paths(repo: &Repo, dir: &Path) -> Result<Vec<String>, LandError> {
    let listed = git(repo, dir, &["diff", "--name-only", "--diff-filter=U"])?;
    Ok(listed.stdout.lines().map(str::to_owned).collect())
}

/// The oid of `HEAD` in `dir`.
fn head(repo: &Repo, dir: &Path) -> Result<String, LandError> {
    let run = git(repo, dir, &["rev-parse", "HEAD"])?;
    if run.ok() {
        Ok(run.stdout)
    } else {
        Err(LandError::Config(format!("rev-parse HEAD: {}", run.text)))
    }
}

#[cfg(test)]
mod tests;
