//! Recording a claim in the ledger (`distributed-tickets.md` section 3.3.2).
//!
//! After the claim branch push, `work` appends a `lease` event (`take`,
//! `move` or `renew`) naming the actor, this clone, the agent label, the
//! branch and the observed oid, then pushes the ledger. The push is best
//! effort: a failure leaves the event local for the next sync to push, so the
//! claim itself (the branch) is never undone by a ledger hiccup.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use frob_ledger::claim_hold::{ClaimStamp, claim_event};
use frob_ledger::event::LeaseOp;
use frob_ledger::{EventId, Ledger, RefMode, TicketId};
use gob_git::{RemoteRun, Repo};

use crate::claim::{Publication, sync_settings};
use crate::error::WorktreeError;

/// File under `<common_dir>/frob/` holding this clone's id.
const CLONE_ID_FILE: &str = "clone-id";

/// Where this clone's id lives.
fn clone_id_path(repo: &Repo) -> PathBuf {
    repo.common_dir().join("frob").join(CLONE_ID_FILE)
}

/// The id saved in `path`, `None` when the file is missing, unreadable or blank.
fn read_saved(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Create `path` exclusively holding `id`, so of several racing creators exactly one succeeds.
///
/// # Errors
/// [`std::io::ErrorKind::AlreadyExists`] when another creator won; any other I/O failure.
fn create_exclusive(path: &Path, id: &str) -> std::io::Result<()> {
    // A path without a parent is a bare name: the empty directory is the current one and exists.
    fs::create_dir_all(path.parent().unwrap_or_else(|| Path::new("")))?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(format!("{id}\n").as_bytes())
}

/// How many times to re-read a file another creator may still be writing.
const READ_ATTEMPTS: u32 = 200;

/// The id a racing creator saved at `path`, re-read while it may still be mid-write.
fn await_saved(path: &Path) -> Option<String> {
    for _ in 0..READ_ATTEMPTS {
        if let Some(id) = read_saved(path) {
            return Some(id);
        }
        std::thread::yield_now();
    }
    None
}

/// This clone's stable id, minted and saved on first use; never derived from a path or host name.
///
/// The id file is created exclusively, so concurrent first calls agree on one id: the loser of the
/// race reads the winner's. A blank file (a crash between create and write) is replaced atomically.
/// When the id cannot be saved a fresh one is returned each call (logged), which only weakens the audit trail.
// frob:ticket 01MB99PBY3RCXY6YXMTWCB48ZT
#[must_use]
pub fn clone_id(repo: &Repo) -> String {
    let path = clone_id_path(repo);
    if let Some(id) = read_saved(&path) {
        return id;
    }
    let id = EventId::mint().to_string();
    let created = create_exclusive(&path, &id);
    let claim = id_claim(created);
    settle_clone_id(&path, id, claim)
}

/// Who owns the id file after the exclusive create.
enum IdClaim {
    /// This call created the file.
    Won,
    /// The file already existed: a winner saved, or a blank file is left.
    Lost,
    /// The file could not be created.
    Failed(std::io::Error),
}

/// Classify the result of the exclusive create; pure.
// frob:ticket 01MB99PBY3RCXY6YXMTWCB48ZT
fn id_claim(created: std::io::Result<()>) -> IdClaim {
    match created {
        Ok(()) => IdClaim::Won,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => IdClaim::Lost,
        Err(e) => IdClaim::Failed(e),
    }
}

/// Act on the claim: keep the minted id, adopt the winner's, or replace a blank file.
// frob:ticket 01MB99PBY3RCXY6YXMTWCB48ZT
fn settle_clone_id(path: &Path, id: String, claim: IdClaim) -> String {
    match claim {
        IdClaim::Won => {
            tracing::info!(clone_id = %id, "minted clone id");
            id
        }
        IdClaim::Lost => {
            if let Some(winner) = await_saved(path) {
                return winner;
            }
            match gob_fs::write_atomic(path, format!("{id}\n").as_bytes()) {
                Ok(()) => tracing::info!(clone_id = %id, "replaced a blank clone id file"),
                Err(e) => {
                    tracing::warn!(error = %e, "could not save the clone id; using a one-off");
                }
            }
            id
        }
        IdClaim::Failed(e) => {
            tracing::warn!(error = %e, "could not save the clone id; using a one-off");
            id
        }
    }
}

/// Which lease op a publication outcome records, `None` when nothing was claimed (lost, or unpublished until a sync).
#[must_use]
pub fn op_for(published: &Publication) -> Option<LeaseOp> {
    match published {
        Publication::Published | Publication::LocalOnly => Some(LeaseOp::Take),
        Publication::Resumed => Some(LeaseOp::Renew),
        Publication::Moved { .. } => Some(LeaseOp::Move),
        Publication::Unpublished(_) | Publication::Lost { .. } => None,
    }
}

/// Everything the claim event needs besides the ledger: who, where and at which oid.
#[derive(Debug, Clone, Copy)]
pub struct Claimed<'a> {
    /// The ticket.
    pub id: TicketId,
    /// The claim branch name.
    pub branch: &'a str,
    /// The oid the branch was observed at.
    pub observed: &'a str,
    /// The `FROB_AGENT` label, `None` for a human.
    pub agent: Option<&'a str>,
}

/// Append the claim's `lease` event `op` and push the ledger; returns a warning when the push did not land.
///
/// # Errors
/// [`WorktreeError`] when the event cannot be appended or the actor is unknown.
// frob:ticket 01M5DBVSNP24G2WVGGSHP5YGDE
pub fn record(
    ledger: &Ledger,
    op: LeaseOp,
    claimed: &Claimed<'_>,
) -> Result<Option<String>, WorktreeError> {
    let actor = ledger.actor()?;
    let clone = clone_id(ledger.repo());
    let body = claim_event(
        op,
        &ClaimStamp {
            actor: &actor,
            clone_id: &clone,
            agent: claimed.agent,
            branch: claimed.branch,
            observed: claimed.observed,
        },
    );
    ledger.append(claimed.id, body)?;
    tracing::info!(ticket = %claimed.id, ?op, branch = claimed.branch, observed = claimed.observed, "claim recorded in the ledger");
    Ok(push_ledger(ledger))
}

/// Push the orphan ledger branch to the remote as a compare-and-swap against the last fetched tip.
///
/// Returns a warning when the push did not land (the event stays local and the next sync pushes it); `None` on
/// success, when no remote is configured, or when the ledger is not an orphan branch (it then rides the base).
#[must_use]
pub fn push_ledger(ledger: &Ledger) -> Option<String> {
    let cfg = ledger.config();
    if cfg.mode != RefMode::Orphan {
        tracing::debug!(mode = ?cfg.mode, "ledger is not an orphan branch; not pushed with the claim");
        return None;
    }
    let repo = ledger.repo();
    let (remote, timeout) = sync_settings(repo);
    if repo.remote_url(&remote).is_none() {
        tracing::debug!(remote, "no remote configured; ledger stays local");
        return None;
    }
    let ours = format!("refs/heads/{}", cfg.branch);
    let expected = repo
        .rev_parse(&format!("refs/remotes/{remote}/{}", cfg.branch))
        .ok()
        .map(|o| o.to_string());
    let run = match repo.push_cas(&remote, &ours, &ours, expected.as_deref(), timeout) {
        Ok(run) => run,
        Err(e) => {
            tracing::warn!(error = %e, "ledger push could not start");
            return Some(format!(
                "the ledger push could not start ({e}); a sync will push it"
            ));
        }
    };
    match run {
        RemoteRun::Done => {
            tracing::info!(remote, branch = %cfg.branch, "ledger pushed after the claim");
            None
        }
        other => {
            tracing::warn!(outcome = ?other, "ledger push after the claim did not land");
            Some("the claim event is recorded locally; a sync will push the ledger".to_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> (tempfile::TempDir, Repo) {
        let dir = tempfile::tempdir().unwrap();
        let repo = Repo::init(dir.path()).unwrap();
        (dir, repo)
    }

    // frob:tests clone_id
    #[test]
    fn concurrent_first_calls_agree_on_one_id() {
        let (dir, repo) = fresh();
        let ids: Vec<String> = std::thread::scope(|s| {
            let calls: Vec<_> = (0..8)
                .map(|_| s.spawn(|| clone_id(&Repo::discover(dir.path()).unwrap())))
                .collect();
            calls.into_iter().map(|c| c.join().unwrap()).collect()
        });
        assert!(ids.iter().all(|i| *i == ids[0]), "{ids:?}");
        assert_eq!(clone_id(&repo), ids[0]);
    }

    // frob:tests clone_id
    #[test]
    fn a_blank_id_file_is_replaced_and_then_kept() {
        let (_dir, repo) = fresh();
        let path = clone_id_path(&repo);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "\n").unwrap();
        let id = clone_id(&repo);
        assert_eq!(fs::read_to_string(&path).unwrap(), format!("{id}\n"));
        assert_eq!(clone_id(&repo), id);
    }

    // frob:tests create_exclusive
    #[test]
    fn the_second_exclusive_create_loses_and_leaves_the_first() {
        let (dir, _repo) = fresh();
        let path = dir.path().join("id");
        create_exclusive(&path, "first").unwrap();
        let err = create_exclusive(&path, "second").unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&path).unwrap(), "first\n");
    }
}
