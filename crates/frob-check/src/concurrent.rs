//! The per-worktree guard against stacked full checks: one live `frob check` per checkout.
//!
//! Stacked `frob check --ticket` runs in one worktree starve the shared host, so a full run takes
//! `.frob/check.lock` (JSON: holder pid, start time, argv). A second run while the holder is alive
//! is refused naming all three; a dead holder's lock is reclaimed. `--allow-concurrent` skips the
//! lock and records the override in `.frob/check-overrides.log`.
//!
//! The post-commit hook's detached background check is *speculative* (it only warms the memo). It
//! never blocks an explicit run: an explicit `frob check` that meets a live speculative holder waits
//! for it to finish (the memo it warms makes the explicit run faster), while a speculative run that
//! meets any live holder is refused and exits.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gob_exec::pid_alive;
use serde::{Deserialize, Serialize};

/// Lock file name under `<root>/.frob/`.
const LOCK_FILE: &str = "check.lock";
/// Append-only record of `--allow-concurrent` overrides under `<root>/.frob/`.
const OVERRIDE_LOG: &str = "check-overrides.log";
/// Environment variable the post-commit hook sets on its detached check to mark it speculative.
///
/// The hook script in `frob-worktree` spells the same name; keep the two in step.
pub const SPECULATIVE_ENV: &str = "FROB_SPECULATIVE_CHECK";
/// How long an explicit check waits for a live speculative holder before giving up.
const SUPERSEDE_WAIT: Duration = Duration::from_mins(15);
/// Poll interval while waiting for a speculative holder to finish.
const POLL: Duration = Duration::from_millis(100);
/// Grace for a freshly created lock file whose body is still being written.
const PARTIAL_WRITE_GRACE: Duration = Duration::from_millis(50);
/// Attempts to claim a lock whose stale holder another run may be reclaiming at the same moment.
const CLAIM_ATTEMPTS: usize = 3;
/// How long a lock record stays believable: a full check never runs this long, so an older record
/// (or one whose live-looking pid was forged or reused) is reclaimed.
const MAX_LOCK_AGE: Duration = Duration::from_hours(12);
/// How far past the clock a record's start stamp may sit before it is judged forged.
const CLOCK_SKEW: Duration = Duration::from_hours(1);

/// Who holds the check lock, as written to the lock file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockHolder {
    /// Process id of the holder.
    pub pid: u32,
    /// Unix seconds when the holder took the lock.
    pub started: u64,
    /// The holder's command line.
    pub argv: Vec<String>,
    /// True when the holder is the hook's background check, which explicit runs wait out.
    #[serde(default)]
    pub speculative: bool,
}

/// Whether a check run was asked for (explicit) or started by the post-commit hook (speculative).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// A user, script or agent ran `frob check`.
    Explicit,
    /// The post-commit hook's detached background check.
    Speculative,
}

impl Role {
    /// The role of this process, read from [`SPECULATIVE_ENV`].
    #[must_use]
    pub fn from_env() -> Self {
        if std::env::var_os(SPECULATIVE_ENV).is_some_and(|v| !v.is_empty()) {
            Self::Speculative
        } else {
            Self::Explicit
        }
    }
}

/// Why a full check could not take the worktree lock.
#[derive(Debug, thiserror::Error)]
pub enum LockError {
    /// Another live full check holds the lock.
    #[error(
        "another full `frob check` is already running in this worktree (pid {}, started at unix {}, argv: {})",
        .0.pid, .0.started, .0.argv.join(" ")
    )]
    Held(LockHolder),
    /// The lock file could not be created or read.
    #[error("cannot take the check lock {path:?}: {source}")]
    Io {
        /// The lock file.
        path: PathBuf,
        /// The underlying failure.
        source: std::io::Error,
    },
}

/// Holds `.frob/check.lock` until dropped; `None`-like (no file) when the override skipped it.
#[derive(Debug)]
pub struct CheckLock {
    path: Option<PathBuf>,
    pid: u32,
    /// The `started` stamp of our record, which tells it from a successor's after pid reuse.
    started: u64,
}

impl Drop for CheckLock {
    fn drop(&mut self) {
        if let Some(path) = &self.path {
            let ours = LockHolder {
                pid: self.pid,
                started: self.started,
                argv: Vec::new(),
                speculative: false,
            };
            release_lock(path, &ours);
        }
    }
}

/// Move the lock file `path` to `grave`, riding out a waiter that momentarily holds it open (Windows).
// frob:ticket 01M9GM7R26RVVRAHX5KET28JAF
fn move_aside(path: &Path, grave: &Path) -> std::io::Result<()> {
    gob_fs::retry_transient(|| std::fs::rename(path, grave))
}

/// Remove the lock file at `path` only while it still holds `ours` (pid and start stamp).
///
/// The file is moved aside and re-read there, like [`discard_stale_lock`], so a successor
/// that reclaimed the name between a read and a remove keeps its fresh lock.
// frob:ticket 01M9GM7R26RVVRAHX5KET28JAF
fn release_lock(path: &Path, ours: &LockHolder) {
    let grave = path.with_extension(format!("release-{}", ours.pid));
    match move_aside(path, &grave) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
        Err(e) => {
            tracing::warn!(lock = ?path, error = %e, "could not release the check lock; it stays until judged stale");
            return;
        }
    }
    // An unreadable or foreign record is put back, never dropped.
    let now = u64::try_from(gob_time::Clock::now(&gob_time::SystemClock).unix()).unwrap_or(0);
    let verdict = judge_grave(read_holder(&grave).as_ref(), Some(ours), now);
    if let Err(e) = settle_grave(path, &grave, verdict) {
        tracing::warn!(lock = ?grave, error = %e, "could not remove the released check lock");
    }
}

/// Write the holder record into the freshly claimed lock file.
fn write_body(mut file: std::fs::File, body: &[u8]) -> std::io::Result<()> {
    file.write_all(body)
}

/// Drop the lock file at `path` when it still holds the record `judged` stale.
///
/// The file is moved aside first and its content re-read there, so a live lock a racing
/// reclaimer created after our judgement is put back instead of deleted. A failure
/// surfaces on the next claim attempt.
// frob:ticket 01M92B4D7ZNKBW5ACK3WAVAEDX
// frob:ticket 01M9GM7R26RVVRAHX5KET28JAF
fn discard_stale_lock(path: &Path, judged: Option<&LockHolder>, now: u64) {
    let grave = path.with_extension(format!("stale-{}", std::process::id()));
    if let Err(e) = move_aside(path, &grave) {
        if e.kind() != std::io::ErrorKind::NotFound {
            tracing::warn!(lock = ?path, error = %e, "could not move the stale check lock aside");
        }
        return;
    }
    let verdict = judge_grave(read_holder(&grave).as_ref(), judged, now);
    if let Err(e) = settle_grave(path, &grave, verdict) {
        tracing::warn!(lock = ?grave, error = %e, "could not settle the moved-aside check lock");
    }
}

/// What to do with a lock file moved aside for discarding.
#[derive(Clone, Copy, PartialEq, Eq)]
enum GraveVerdict {
    /// The record we judged stale: drop it.
    Discard,
    /// A different record: put it back.
    Restore,
}

/// Whether the record `now` read from the moved-aside file is the one `judged` stale.
// frob:ticket 01M92B4CFSD0DS3770736ME0NG
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn judge_grave(seen: Option<&LockHolder>, judged: Option<&LockHolder>, now: u64) -> GraveVerdict {
    if is_judged_record(seen, judged, now) {
        GraveVerdict::Discard
    } else {
        GraveVerdict::Restore
    }
}

/// Whether the `seen` record is the `judged` one (same pid and start), or stale when none was judged.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn is_judged_record(seen: Option<&LockHolder>, judged: Option<&LockHolder>, now: u64) -> bool {
    match (seen, judged) {
        (Some(a), Some(b)) => a.pid == b.pid && a.started == b.started,
        (None, None) => true,
        (Some(a), None) => holder_is_stale(a, now),
        (None, Some(_)) => false,
    }
}

/// Carry out `verdict` on the moved-aside file `grave` of the lock at `path`.
///
/// # Errors
///
/// A failure to restore the record (the moved-aside file is then kept, never dropped), else the
/// result of removing `grave`.
// frob:ticket 01M92B4D7ZNKBW5ACK3WAVAEDX
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
fn settle_grave(path: &Path, grave: &Path, verdict: GraveVerdict) -> std::io::Result<()> {
    if verdict == GraveVerdict::Restore {
        // Not the record we judged: restore it unless something new already took the name.
        gob_fs::link_no_clobber(grave, path)?;
    }
    gob_fs::retry_transient(|| std::fs::remove_file(grave))
}

/// Whether a lock record no longer deserves its lock at `now` (unix seconds).
///
/// A dead holder, a start stamp past the clock (forged) and a record older than [`MAX_LOCK_AGE`]
/// (a forged or reused pid that looks alive) are all stale, so no record holds the lock forever.
// frob:ticket 01M92B4CFSD0DS3770736ME0NG
fn holder_is_stale(holder: &LockHolder, now: u64) -> bool {
    let future = holder.started > now.saturating_add(CLOCK_SKEW.as_secs());
    let ancient = now.saturating_sub(holder.started) > MAX_LOCK_AGE.as_secs();
    future || ancient || !pid_alive(holder.pid)
}

/// The most a check lock record may hold: a holder is a few fields, so anything larger is not one.
const MAX_HOLDER_BYTES: u64 = 64 * 1024;

fn read_holder(path: &Path) -> Option<LockHolder> {
    let text = gob_fs::read_regular_capped(path, MAX_HOLDER_BYTES).ok()??;
    serde_json::from_str(&text).ok()
}

/// The live full-check holder in the worktree at `root`, or `None` when no lock exists or its holder is stale.
///
/// A holder is stale by the same judgement `acquire` reclaims by (dead pid, forged start stamp,
/// or a record older than the lock age), so a forged or pid-reused lock is not listed as live.
/// Read-only: unlike `acquire` it never reclaims a stale lock.
#[must_use]
// frob:ticket 01M936ER8SDCFC86NMH8ZB97XY
pub fn live_holder(root: &Path) -> Option<LockHolder> {
    let now = u64::try_from(gob_time::Clock::now(&gob_time::SystemClock).unix()).unwrap_or(0);
    live_holder_at(root, now)
}

/// [`live_holder`] judged at `now` (unix seconds).
// frob:ticket 01M936ER8SDCFC86NMH8ZB97XY
fn live_holder_at(root: &Path, now: u64) -> Option<LockHolder> {
    let holder = read_holder(&root.join(".frob").join(LOCK_FILE))?;
    let stale = holder_is_stale(&holder, now);
    tracing::debug!(pid = holder.pid, stale, root = ?root, "check lock inspected");
    (!stale).then_some(holder)
}

/// Take the full-check lock for `root` as process `pid`; refuses within one read when a live holder exists.
///
/// With `allow_concurrent` no lock is taken and the override is appended to the run log. An
/// [`Role::Explicit`] run waits (up to 15 minutes) for a live speculative holder instead of refusing.
///
/// # Errors
///
/// [`LockError::Held`] when a live process holds the lock, [`LockError::Io`] on filesystem failure.
pub fn acquire(
    root: &Path,
    pid: u32,
    argv: &[String],
    allow_concurrent: bool,
    role: Role,
    clock: &dyn gob_time::Clock,
) -> Result<CheckLock, LockError> {
    acquire_waiting(
        root,
        pid,
        argv,
        allow_concurrent,
        role,
        clock,
        SUPERSEDE_WAIT,
    )
}

/// [`acquire`] with an explicit bound on how long an explicit run waits for a speculative holder.
fn acquire_waiting(
    root: &Path,
    pid: u32,
    argv: &[String],
    allow_concurrent: bool,
    role: Role,
    clock: &dyn gob_time::Clock,
    max_wait: Duration,
) -> Result<CheckLock, LockError> {
    let dir = root.join(".frob");
    ensure_state_dir(&dir)?;
    let me = LockHolder {
        pid,
        started: u64::try_from(clock.now().unix()).unwrap_or(0),
        argv: argv.to_vec(),
        speculative: role == Role::Speculative,
    };
    if allow_concurrent {
        record_override(&dir, &me, argv);
        return Ok(CheckLock {
            path: None,
            pid,
            started: me.started,
        });
    }
    claim_loop(&dir.join(LOCK_FILE), &me, role, max_wait)
}

/// Create the `.frob` state directory at `dir`, refusing one that is a symlink or other non-directory.
///
/// A linked `.frob` would carry the lock and the override log outside the repository.
///
/// # Errors
///
/// [`LockError::Io`] when `dir` exists but is not itself a directory, or cannot be created.
// frob:ticket 01M92B4CW0ZTP1NDWWWSRA620F
fn ensure_state_dir(dir: &Path) -> Result<(), LockError> {
    let io = |source| LockError::Io {
        path: dir.join(LOCK_FILE),
        source,
    };
    if std::fs::symlink_metadata(dir).is_ok() && !gob_fs::is_real_dir(dir) {
        return Err(io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "{} is a symlink or not a directory; refusing to write check state through it",
                dir.display()
            ),
        )));
    }
    std::fs::create_dir_all(dir).map_err(io)
}

/// Log the `--allow-concurrent` override beside the lock so the bypass leaves a trail.
fn record_override(dir: &Path, me: &LockHolder, argv: &[String]) {
    let line = format!(
        "{} pid {} allow-concurrent: {}\n",
        me.started,
        me.pid,
        argv.join(" ")
    );
    let logged = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(OVERRIDE_LOG))
        .and_then(|mut f| f.write_all(line.as_bytes()));
    if let Err(e) = logged {
        tracing::warn!(error = %e, "could not record the --allow-concurrent override");
    }
    tracing::warn!(
        pid = me.pid,
        "--allow-concurrent: running a full check without the worktree lock"
    );
}

/// What one claim attempt leads to, decided from the create result and the holder found.
enum ClaimStep {
    /// Wait for a speculative holder and try again.
    Wait(u32),
    /// A live holder owns the lock.
    Held(LockHolder),
    /// The lock is stale or unreadable: discard it and try again.
    Reclaim(Option<LockHolder>),
}

/// Pure: whether a holder blocks the claim, is waited on, or is reclaimed.
fn classify_holder(
    holder: Option<LockHolder>,
    stale: bool,
    role: Role,
    before_deadline: bool,
) -> ClaimStep {
    match holder {
        Some(h) if !stale => {
            if role == Role::Explicit && h.speculative && before_deadline {
                ClaimStep::Wait(h.pid)
            } else {
                ClaimStep::Held(h)
            }
        }
        other => ClaimStep::Reclaim(other),
    }
}

/// Reads the holder once more after a grace when the first read found none: the holder may have
/// created the file but not yet written its body.
// frob:ticket 01MB9BT0Z9VK8FQPQVFJND6WW3
fn holder_after_grace(path: &Path, first: Option<LockHolder>) -> Option<LockHolder> {
    if first.is_some() {
        return first;
    }
    std::thread::sleep(PARTIAL_WRITE_GRACE);
    read_holder(path)
}

/// Acts on the step for a taken lock; `Some` ends the claim with that error.
// frob:ticket 01MB9BT0Z9VK8FQPQVFJND6WW3
fn act_on_step(path: &Path, started: u64, step: ClaimStep) -> Option<LockError> {
    match step {
        ClaimStep::Wait(holder) => {
            tracing::info!(
                holder,
                "waiting for the speculative background check to finish"
            );
            std::thread::sleep(POLL);
            None
        }
        ClaimStep::Held(h) => Some(LockError::Held(h)),
        ClaimStep::Reclaim(stale) => {
            tracing::warn!(holder = ?stale, "reclaiming a stale check lock");
            discard_stale_lock(path, stale.as_ref(), started);
            None
        }
    }
}

/// Handles a taken lock file: reads its holder, judges it and acts. `Ok(true)` means a reclaim
/// happened and consumed an attempt.
// frob:ticket 01MB9BT0Z9VK8FQPQVFJND6WW3
fn contend(path: &Path, me: &LockHolder, role: Role, deadline: Instant) -> Result<bool, LockError> {
    let holder = holder_after_grace(path, read_holder(path));
    let stale = holder.as_ref().map(|h| holder_is_stale(h, me.started));
    let before_deadline = Instant::now() < deadline;
    let step = classify_holder(holder, stale.unwrap_or(true), role, before_deadline);
    let reclaimed = matches!(step, ClaimStep::Reclaim(_));
    match act_on_step(path, me.started, step) {
        Some(e) => Err(e),
        None => Ok(reclaimed),
    }
}

/// The result of one claim attempt.
enum Claim {
    /// The lock is ours.
    Got(CheckLock),
    /// A stale lock was discarded; an attempt is used up.
    Reclaimed,
    /// A speculative holder was waited on.
    Waited,
}

/// Acts on one create result: a won create writes the body and returns the lock; a taken file is
/// contended; anything else is an I/O error. `Reclaimed` and `Waited` mean try again.
// frob:ticket 01MB9BT0Z9VK8FQPQVFJND6WW3
fn settle_create(
    created: std::io::Result<std::fs::File>,
    path: &Path,
    me: &LockHolder,
    role: Role,
    deadline: Instant,
    body: &[u8],
) -> Result<Claim, LockError> {
    let io = |source| LockError::Io {
        path: path.to_path_buf(),
        source,
    };
    match created {
        Ok(f) => {
            write_body(f, body).map_err(io)?;
            tracing::debug!(lock = ?path, pid = me.pid, "took the check lock");
            let lock = CheckLock {
                path: Some(path.to_path_buf()),
                pid: me.pid,
                started: me.started,
            };
            Ok(Claim::Got(lock))
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let reclaimed = contend(path, me, role, deadline)?;
            Ok(if reclaimed {
                Claim::Reclaimed
            } else {
                Claim::Waited
            })
        }
        Err(e) => Err(io(e)),
    }
}

/// Claim the lock file at `path` for `me`, waiting on a speculative holder and reclaiming stale ones.
// frob:ticket 01MB9BT0Z9VK8FQPQVFJND6WW3
fn claim_loop(
    path: &Path,
    me: &LockHolder,
    role: Role,
    max_wait: Duration,
) -> Result<CheckLock, LockError> {
    let body = serde_json::to_vec(me).expect("LockHolder serializes");
    let deadline = Instant::now() + max_wait;
    let mut attempts = 0;
    while attempts < CLAIM_ATTEMPTS {
        let created = OpenOptions::new().write(true).create_new(true).open(path);
        match settle_create(created, path, me, role, deadline, &body)? {
            Claim::Got(lock) => return Ok(lock),
            Claim::Reclaimed => attempts += 1,
            Claim::Waited => {}
        }
    }
    Err(LockError::Io {
        path: path.to_path_buf(),
        source: std::io::Error::other("lock contended by concurrent reclaimers"),
    })
}

#[cfg(test)]
mod tests {
    use super::{
        LOCK_FILE, LockError, LockHolder, Role, acquire, acquire_waiting, discard_stale_lock,
        ensure_state_dir, holder_is_stale, live_holder_at,
    };
    use std::io::Read as _;
    use std::time::Duration;

    // frob:tests crates/frob-check/src/concurrent.rs::Role.from_env
    #[test]
    fn from_env_reads_the_speculative_marker() {
        let expected = if std::env::var_os(super::SPECULATIVE_ENV).is_some_and(|v| !v.is_empty()) {
            Role::Speculative
        } else {
            Role::Explicit
        };
        assert_eq!(Role::from_env(), expected);
    }

    fn clock() -> gob_time::FixedClock {
        gob_time::FixedClock::new(gob_time::Stamp::from_unix(1_000_000))
    }

    /// Drop `guard` on a background thread after `delay`.
    fn release_after<T: Send + 'static>(guard: T, delay: Duration) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            drop(guard);
        })
    }

    fn argv() -> Vec<String> {
        vec!["frob".into(), "check".into()]
    }

    /// Take the lock under `dir` as this process, as a live run would.
    fn held_lock(dir: &std::path::Path) -> impl Sized {
        acquire(
            dir,
            std::process::id(),
            &argv(),
            false,
            Role::Explicit,
            &clock(),
        )
        .unwrap()
    }

    // frob:ticket 01M936ER8SDCFC86NMH8ZB97XY
    // frob:tests crates/frob-check/src/concurrent.rs::live_holder
    #[test]
    fn live_holder_reports_a_fresh_lock() {
        let dir = tempfile::tempdir().unwrap();
        let _lock = held_lock(dir.path());
        assert!(live_holder_at(dir.path(), 1_000_000 + 60).is_some());
    }

    // frob:ticket 01M936ER8SDCFC86NMH8ZB97XY
    // frob:tests crates/frob-check/src/concurrent.rs::live_holder
    #[test]
    fn live_holder_ignores_a_lock_older_than_the_lock_age() {
        let dir = tempfile::tempdir().unwrap();
        let _lock = held_lock(dir.path());
        let aged = 1_000_000 + super::MAX_LOCK_AGE.as_secs() + 1;
        assert!(live_holder_at(dir.path(), aged).is_none());
    }

    // frob:tests crates/frob-check/src/concurrent.rs::acquire
    #[test]
    fn live_holder_refuses_second_run_naming_pid() {
        let dir = tempfile::tempdir().unwrap();
        let first = acquire(
            dir.path(),
            std::process::id(),
            &argv(),
            false,
            Role::Explicit,
            &clock(),
        )
        .unwrap();
        let err = acquire(dir.path(), 4242, &argv(), false, Role::Explicit, &clock()).unwrap_err();
        let LockError::Held(h) = &err else {
            panic!("expected Held, got {err}");
        };
        assert_eq!(h.pid, std::process::id());
        assert!(err.to_string().contains(&std::process::id().to_string()));
        assert!(err.to_string().contains("frob check"));
        drop(first);
        assert!(!dir.path().join(".frob").join(LOCK_FILE).exists());
        acquire(dir.path(), 4242, &argv(), false, Role::Explicit, &clock()).unwrap();
    }

    // frob:tests crates/frob-check/src/concurrent.rs::acquire
    #[cfg(target_os = "linux")]
    #[test]
    fn stale_lock_from_dead_pid_is_reclaimed() {
        let dir = tempfile::tempdir().unwrap();
        let dead = u32::MAX - 1;
        let stale = acquire(dir.path(), dead, &argv(), false, Role::Explicit, &clock()).unwrap();
        std::mem::forget(stale);
        let lock = acquire(
            dir.path(),
            std::process::id(),
            &argv(),
            false,
            Role::Explicit,
            &clock(),
        )
        .unwrap();
        assert!(dir.path().join(".frob").join(LOCK_FILE).exists());
        drop(lock);
        assert!(!dir.path().join(".frob").join(LOCK_FILE).exists());
    }

    // frob:tests crates/frob-check/src/concurrent.rs::acquire
    #[allow(
        clippy::disallowed_methods,
        reason = "test reads run state, not walked content"
    )]
    #[test]
    fn allow_concurrent_skips_lock_and_logs() {
        let dir = tempfile::tempdir().unwrap();
        let _held = acquire(
            dir.path(),
            std::process::id(),
            &argv(),
            false,
            Role::Explicit,
            &clock(),
        )
        .unwrap();
        let _second = acquire(dir.path(), 4242, &argv(), true, Role::Explicit, &clock()).unwrap();
        let mut log = String::new();
        std::fs::File::open(dir.path().join(".frob/check-overrides.log"))
            .unwrap()
            .read_to_string(&mut log)
            .unwrap();
        assert!(log.contains("allow-concurrent"));
    }

    // frob:tests crates/frob-check/src/concurrent.rs::release_lock
    #[test]
    fn dropping_a_lock_keeps_a_successor_record_with_the_same_pid() {
        let dir = tempfile::tempdir().unwrap();
        let pid = std::process::id();
        let lock = acquire(dir.path(), pid, &argv(), false, Role::Explicit, &clock()).unwrap();
        let path = dir.path().join(".frob").join(LOCK_FILE);
        // A successor with a reused pid but a later start now owns the file.
        let successor = LockHolder {
            pid,
            started: 2_000_000,
            argv: argv(),
            speculative: false,
        };
        std::fs::write(&path, serde_json::to_vec(&successor).unwrap()).unwrap();
        drop(lock);
        let kept = super::read_holder(&path).expect("the successor's lock survives");
        assert_eq!(kept.started, 2_000_000);
    }

    // frob:tests crates/frob-check/src/concurrent.rs::release_lock
    #[test]
    fn dropping_a_lock_removes_our_own_record() {
        let dir = tempfile::tempdir().unwrap();
        let lock = acquire(
            dir.path(),
            std::process::id(),
            &argv(),
            false,
            Role::Explicit,
            &clock(),
        )
        .unwrap();
        let path = dir.path().join(".frob").join(LOCK_FILE);
        assert!(path.exists());
        drop(lock);
        assert!(!path.exists());
        assert!(
            !path
                .with_extension(format!("release-{}", std::process::id()))
                .exists()
        );
    }

    // frob:tests crates/frob-check/src/concurrent.rs::acquire
    #[test]
    fn explicit_run_waits_for_a_live_speculative_holder() {
        let dir = tempfile::tempdir().unwrap();
        let spec = acquire(
            dir.path(),
            std::process::id(),
            &argv(),
            false,
            Role::Speculative,
            &clock(),
        )
        .unwrap();
        let releaser = release_after(spec, Duration::from_millis(300));
        // Before the fix this was refused with Held (E-CHECK-CONCURRENT).
        let lock = acquire_waiting(
            dir.path(),
            4242,
            &argv(),
            false,
            Role::Explicit,
            &clock(),
            Duration::from_secs(30),
        );
        releaser.join().unwrap();
        assert!(
            lock.is_ok(),
            "explicit run must outwait the speculative one"
        );
    }

    // frob:tests crates/frob-check/src/concurrent.rs::acquire
    #[test]
    fn speculative_run_never_waits_and_explicit_holders_are_not_waited_on() {
        let dir = tempfile::tempdir().unwrap();
        let _explicit = acquire(
            dir.path(),
            std::process::id(),
            &argv(),
            false,
            Role::Explicit,
            &clock(),
        )
        .unwrap();
        let spec = acquire(
            dir.path(),
            4242,
            &argv(),
            false,
            Role::Speculative,
            &clock(),
        );
        assert!(matches!(spec, Err(LockError::Held(_))));
        let other = acquire_waiting(
            dir.path(),
            4243,
            &argv(),
            false,
            Role::Explicit,
            &clock(),
            Duration::from_secs(30),
        );
        assert!(matches!(other, Err(LockError::Held(_))));
    }

    // frob:tests crates/frob-check/src/concurrent.rs::acquire
    #[test]
    fn explicit_wait_is_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let _spec = acquire(
            dir.path(),
            std::process::id(),
            &argv(),
            false,
            Role::Speculative,
            &clock(),
        )
        .unwrap();
        let r = acquire_waiting(
            dir.path(),
            4242,
            &argv(),
            false,
            Role::Explicit,
            &clock(),
            Duration::from_millis(250),
        );
        assert!(matches!(r, Err(LockError::Held(_))));
    }

    #[test]
    fn speculative_env_name_matches_the_hook() {
        assert_eq!(super::SPECULATIVE_ENV, "FROB_SPECULATIVE_CHECK");
    }

    // frob:tests crates/frob-check/src/concurrent.rs::discard_stale_lock
    // frob:ticket 01M8NH6JFJKK0WCQ7D0M6PDBFT
    #[test]
    fn reclaiming_a_stale_record_keeps_a_live_lock_that_replaced_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(LOCK_FILE);
        let judged = LockHolder {
            pid: u32::MAX - 1,
            started: 1,
            argv: argv(),
            speculative: false,
        };
        let live = LockHolder {
            pid: std::process::id(),
            started: 2,
            argv: argv(),
            speculative: false,
        };
        std::fs::write(&path, serde_json::to_vec(&live).unwrap()).unwrap();
        discard_stale_lock(&path, Some(&judged), 1_000_000);
        assert!(path.exists(), "the live lock must survive the reclaim");
        discard_stale_lock(&path, Some(&live), 1_000_000);
        assert!(!path.exists(), "the judged record is removed");
    }

    // frob:tests crates/frob-check/src/concurrent.rs::holder_is_stale
    // frob:ticket 01M92B4CFSD0DS3770736ME0NG
    #[test]
    fn an_over_age_or_future_record_is_stale_even_with_a_live_pid() {
        let record = |started| LockHolder {
            pid: std::process::id(),
            started,
            argv: argv(),
            speculative: false,
        };
        let now = 10_000_000;
        assert!(holder_is_stale(&record(now - 13 * 3600), now));
        assert!(holder_is_stale(&record(now + 2 * 3600), now));
        assert!(!holder_is_stale(&record(now - 60), now));
    }

    // frob:tests crates/frob-check/src/concurrent.rs::acquire
    // frob:ticket 01M92B4CFSD0DS3770736ME0NG
    #[test]
    fn a_forged_live_pid_record_with_an_ancient_stamp_is_reclaimed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join(".frob")).unwrap();
        let forged = LockHolder {
            pid: std::process::id(),
            started: 1,
            argv: argv(),
            speculative: false,
        };
        let path = dir.path().join(".frob").join(LOCK_FILE);
        std::fs::write(&path, serde_json::to_vec(&forged).unwrap()).unwrap();
        let lock = acquire(dir.path(), 4242, &argv(), false, Role::Explicit, &clock());
        assert!(lock.is_ok(), "an ancient record must not hold the lock");
    }

    // frob:tests crates/frob-check/src/concurrent.rs::acquire
    // frob:ticket 01M92B4CFSD0DS3770736ME0NG
    #[test]
    fn an_unparsable_lock_file_is_reclaimed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join(".frob")).unwrap();
        std::fs::write(dir.path().join(".frob").join(LOCK_FILE), "not json").unwrap();
        let lock = acquire(dir.path(), 4242, &argv(), false, Role::Explicit, &clock());
        assert!(lock.is_ok());
    }

    // frob:tests crates/frob-check/src/concurrent.rs::ensure_state_dir
    // frob:ticket 01M92B4CW0ZTP1NDWWWSRA620F
    #[test]
    fn a_state_dir_that_is_a_file_or_link_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join(".frob");
        std::fs::write(&state, "x").unwrap();
        let err = ensure_state_dir(&state).unwrap_err();
        assert!(err.to_string().contains("refusing"), "{err}");
        std::fs::remove_file(&state).unwrap();
        ensure_state_dir(&state).unwrap();
        assert!(state.is_dir());
    }

    // frob:tests crates/frob-check/src/concurrent.rs::ensure_state_dir
    // frob:ticket 01M92B4CW0ZTP1NDWWWSRA620F
    #[cfg(unix)]
    #[test]
    fn a_symlinked_state_dir_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let state = dir.path().join(".frob");
        std::os::unix::fs::symlink(outside.path(), &state).unwrap();
        let err = acquire(dir.path(), 4242, &argv(), false, Role::Explicit, &clock()).unwrap_err();
        assert!(matches!(err, LockError::Io { .. }));
        assert!(!outside.path().join(LOCK_FILE).exists());
    }

    // frob:tests crates/frob-check/src/concurrent.rs::settle_grave
    // frob:ticket 01M92B4D7ZNKBW5ACK3WAVAEDX
    #[test]
    fn a_restore_that_cannot_link_keeps_the_grave_and_reports() {
        let dir = tempfile::tempdir().unwrap();
        let grave = dir.path().join("grave");
        std::fs::write(&grave, "{}").unwrap();
        let path = dir.path().join("no-such-dir").join(LOCK_FILE);
        let r = super::settle_grave(&path, &grave, super::GraveVerdict::Restore);
        assert!(r.is_err());
        assert!(
            grave.exists(),
            "the record is kept when it cannot be put back"
        );
    }
}
