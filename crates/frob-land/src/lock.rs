//! The land lock: one `flock` file under the common git dir, with a JSON sidecar naming the holder (frob:ticket 01M4W4R7PNWSRECR99078ATXCB).
//!
//! The sidecar (`land.lock.holder`) records the holder's pid, start time, current
//! stage and last-progress time. Two safety nets keep a wedged land from
//! blocking every other land forever:
//!
//! - a **progress watchdog** thread inside the holder: when no stage has been
//!   marked for [`LockOptions::stall_after`] and the holder is known to have no
//!   live child process (where that cannot be inspected, off Linux, it counts
//!   as busy and the watchdog never fires), it releases the lock and aborts the process;
//! - **stale-holder takeover** in a waiter: a holder whose pid is dead, or whose
//!   progress is older than twice the stall bound (its own watchdog had its
//!   chance), is terminated and, when the lock is still pinned, the lock file is
//!   replaced; every takeover is logged with its reason.

use gob_path::Shown;
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use gob_diagnostics::{Refusal, RefusalClass, RemedyCommand};
use gob_exec::pid_alive;
use gob_time::{Clock, SystemClock};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::LandError;

/// How often a contended lock is retried while waiting.
const POLL: Duration = Duration::from_millis(25);

/// How often a waiter re-reads the holder sidecar to judge it.
const JUDGE_EVERY: Duration = Duration::from_secs(1);

/// How long a terminated holder gets to free the lock before the lock file is replaced.
const KILL_GRACE: Duration = Duration::from_secs(3);

/// Default idle-progress bound of a holder (`FROB_LAND_STALL_SECS` overrides it).
pub const DEFAULT_STALL_AFTER: Duration = Duration::from_mins(20);

/// Environment variable that sets the stall bound in seconds.
pub const STALL_ENV: &str = "FROB_LAND_STALL_SECS";

/// Process exit code of a land aborted by its own watchdog.
pub const EXIT_STALLED: i32 = 75;

/// Stable code of the refusal when the lock is busy.
pub const CODE_LOCKED: &str = "E-LAND-LOCKED";

/// What the sidecar of the land lock holds: who has the lock and how far they got.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct HolderRecord {
    /// Process id of the holder.
    pub pid: u32,
    /// Free text naming the actor and ticket.
    pub holder: String,
    /// Unix seconds when the lock was taken.
    pub started: i64,
    /// The stage the holder last reported (`acquired`, `merge`, `check`, `publish`, ...).
    pub stage: String,
    /// Unix seconds of the last reported progress.
    pub progress: i64,
    /// `debug` or `release`: the profile of the holder's binary.
    pub build: String,
    /// The tool processes the holder is running right now (`grimble graph`, `cargo test`), oldest first.
    // frob:ticket 01MA5508ATAGFPBCYW8558FC21
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<ChildRecord>,
}

/// One tool process a lock holder is running, as the sidecar records it.
// frob:ticket 01MA5508ATAGFPBCYW8558FC21
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChildRecord {
    /// The program and its first argument, e.g. `grimble graph`.
    pub name: String,
    /// The child's process id.
    pub pid: u32,
    /// Unix seconds when it was spawned.
    pub started: i64,
}

impl HolderRecord {
    /// The holder, its stage, ages and the tool it is running, as one line; `now` is unix seconds.
    // frob:ticket 01MA5508ATAGFPBCYW8558FC21
    fn describe(&self, now: i64, alive: bool) -> String {
        let ran = if self.children.is_empty() {
            ", running no tool".to_owned()
        } else {
            let tools: Vec<String> = self
                .children
                .iter()
                .map(|c| {
                    format!(
                        "{} (pid {}, started {}s ago)",
                        c.name,
                        c.pid,
                        now.saturating_sub(c.started)
                    )
                })
                .collect();
            format!(", running {}", tools.join(", "))
        };
        format!(
            "{} (pid {}{}, {} build), stage {}, held {}s, last stage change {}s ago{ran}",
            self.holder,
            self.pid,
            if alive { "" } else { ", DEAD" },
            self.build,
            self.stage,
            now.saturating_sub(self.started),
            now.saturating_sub(self.progress),
        )
    }
}

/// The progress line a caller blocked on the lock prints: who holds it, at which stage, doing what.
// frob:ticket 01MA5508ATAGFPBCYW8558FC21
fn wait_note(waited: Duration, record: Option<&HolderRecord>, now: i64) -> String {
    let who = record.map_or_else(
        || "an unknown land (no holder record)".to_owned(),
        |r| r.describe(now, pid_alive(r.pid)),
    );
    format!(
        "still waiting for the land lock after {}s; held by {who}",
        waited.as_secs()
    )
}

/// A read-out of the land lock for `frob train status`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct LockStatus {
    /// True when some process holds the lock.
    pub held: bool,
    /// The holder's record, when the sidecar could be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<HolderRecord>,
    /// True when the holder's pid is alive.
    pub alive: bool,
    /// Seconds since the lock was taken.
    pub age_secs: i64,
    /// Seconds since the last reported progress.
    pub idle_secs: i64,
    /// One-line human summary.
    pub summary: String,
}

/// What a watchdog does when it declares the holder stalled.
#[derive(Clone)]
pub enum StallAction {
    /// Exit the process with [`EXIT_STALLED`] (the production behaviour).
    ExitProcess,
    /// Call a hook with the stalled stage instead (tests).
    Hook(Arc<dyn Fn(&str) + Send + Sync>),
}

impl std::fmt::Debug for StallAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ExitProcess => f.write_str("ExitProcess"),
            Self::Hook(_) => f.write_str("Hook"),
        }
    }
}

/// How a waiter ends a stale holder; returns true when it was signalled.
pub type Terminator = Arc<dyn Fn(u32) -> bool + Send + Sync>;

/// Tuning of the lock's safety nets.
#[derive(Clone)]
pub struct LockOptions {
    /// Idle-progress bound of a holder; a waiter takes over after twice this.
    pub stall_after: Duration,
    /// How often the watchdog looks.
    pub tick: Duration,
    /// What the watchdog does on a stall.
    pub on_stall: StallAction,
    /// How a waiter ends a stale holder.
    pub terminate: Terminator,
    /// How often a blocked caller prints a progress line naming the holder (zero: never).
    // frob:ticket 01MA5508ATAGFPBCYW8558FC21
    pub note_every: Duration,
}

impl Default for LockOptions {
    fn default() -> Self {
        let stall_after = std::env::var(STALL_ENV)
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map_or(DEFAULT_STALL_AFTER, Duration::from_secs);
        Self {
            stall_after,
            tick: Duration::from_secs(5),
            on_stall: StallAction::ExitProcess,
            terminate: Arc::new(terminate_frob),
            note_every: Duration::from_secs(30),
        }
    }
}

impl std::fmt::Debug for LockOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LockOptions")
            .field("stall_after", &self.stall_after)
            .field("tick", &self.tick)
            .field("on_stall", &self.on_stall)
            .finish_non_exhaustive()
    }
}

/// Progress state shared between the lock handle and its watchdog.
#[derive(Debug)]
struct Shared {
    sidecar: PathBuf,
    record: Mutex<HolderRecord>,
    last: Mutex<Instant>,
    stalled: Mutex<bool>,
}

impl Shared {
    /// Record the tools this process is running now in the sidecar, when they changed.
    // frob:ticket 01MA5508ATAGFPBCYW8558FC21
    fn refresh_children(&self) {
        let unix = SystemClock.now().unix();
        let now: Vec<ChildRecord> = gob_exec::running_children()
            .into_iter()
            .map(|c| ChildRecord {
                started: unix.saturating_sub(i64::try_from(c.age().as_secs()).unwrap_or(0)),
                name: c.name,
                pid: c.pid,
            })
            .collect();
        self.set_children(now);
    }

    /// Record `now` as the tools this process is running in the sidecar, when they changed.
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    fn set_children(&self, now: Vec<ChildRecord>) {
        let mut record = self.record.lock().unwrap_or_else(PoisonError::into_inner);
        if record.children == now || *self.stalled.lock().unwrap_or_else(PoisonError::into_inner) {
            return;
        }
        record.children = now;
        if let Err(e) = self.write(&record) {
            tracing::warn!(error = %e, "land holder sidecar not updated");
        }
    }

    fn write(&self, record: &HolderRecord) -> Result<(), LandError> {
        write_record(&self.sidecar, record)
    }
}

/// The held land lock; released (and its sidecar removed) on drop.
#[derive(Debug)]
pub struct LandLock {
    _file: Arc<File>,
    shared: Arc<Shared>,
    stop: Option<Sender<()>>,
    watchdog: Option<JoinHandle<()>>,
    /// The ticket's waiting registration, kept for as long as the lock is held.
    waiting: Option<WaitingGuard>,
}

/// Stable code of the refusal when the same ticket already has a land waiting or landing.
pub const CODE_ALREADY_WAITING: &str = "E-LAND-ALREADY-WAITING";

/// Directory (under `<common>/frob/`) of the per-ticket waiting registrations.
const WAITING_DIR: &str = "land-waiting";

/// Who is waiting for or holding the land of one ticket.
#[derive(Debug, Serialize, Deserialize)]
struct WaitingRecord {
    /// Process id of the waiting land.
    pid: u32,
    /// Unix seconds when it registered.
    started: i64,
}

/// A ticket's registration as the one waiting land; removed on drop.
// frob:ticket 01MA4TXTQB0WATVR8FBNFACGZQ
#[derive(Debug)]
pub struct WaitingGuard {
    path: PathBuf,
    pid: u32,
}

impl WaitingGuard {
    /// Register this process as the land of `ticket`, refusing when another live process is.
    ///
    /// # Errors
    ///
    /// `E-LAND-ALREADY-WAITING` when a live process already registered `ticket`; I/O failures.
    // frob:ticket 01MA4TXTQB0WATVR8FBNFACGZQ
    pub fn register(common_dir: &Path, ticket: &str) -> Result<Self, LandError> {
        Self::register_with(common_dir, ticket, &pid_alive)
    }

    /// [`WaitingGuard::register`] judging another registration's process by `alive`.
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
    fn register_with(
        common_dir: &Path,
        ticket: &str,
        alive: &dyn Fn(u32) -> bool,
    ) -> Result<Self, LandError> {
        let common_dir = resolve_common_dir(common_dir);
        let dir = common_dir.join("frob").join(WAITING_DIR);
        std::fs::create_dir_all(&dir)
            .map_err(|e| LandError::io(format!("creating {}", Shown::of(&dir)), e))?;
        let name: String = ticket
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let path = dir.join(format!("{name}.json"));
        let me = std::process::id();
        let record = WaitingRecord {
            pid: me,
            started: SystemClock.now().unix(),
        };
        let text = serde_json::to_string(&record)
            .map_err(|e| LandError::Config(format!("encoding the waiting record: {e}")))?;
        for _ in 0..3 {
            match create_record(&path, &text) {
                Ok(()) => return Ok(Self { path, pid: me }),
                Err(Creation::Exists) => replace_stale(&path, ticket, me, alive)?,
                Err(Creation::Failed(e)) => return Err(*e),
            }
        }
        Err(LandError::Config(format!(
            "could not register the waiting land at {}",
            Shown::of(&path)
        )))
    }
}

impl Drop for WaitingGuard {
    // frob:ticket 01MB853VFAF26V6THZEB5YN1JN
    fn drop(&mut self) {
        if self.owns_record() {
            gob_fs::remove_file_if_present(&self.path).ok();
        }
    }
}

impl WaitingGuard {
    // frob:ticket 01MB853VFAF26V6THZEB5YN1JN
    /// Whether the record on disk is still this guard's (a replacement by another process is left alone).
    fn owns_record(&self) -> bool {
        gob_fs::read_regular_capped(&self.path, MAX_SIDECAR_BYTES)
            .ok()
            .flatten()
            .and_then(|t| serde_json::from_str::<WaitingRecord>(t.trim()).ok())
            .is_some_and(|r| r.pid == self.pid)
    }
}

/// Why a waiting record could not be created.
enum Creation {
    /// Another registration already holds the file.
    Exists,
    /// Creating or writing it failed.
    Failed(Box<LandError>),
}

// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
/// Create the waiting record at `path` exclusively and write `text` into it.
fn create_record(path: &Path, text: &str) -> Result<(), Creation> {
    use std::io::Write as _;
    let mut f = match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Err(Creation::Exists),
        Err(e) => {
            return Err(Creation::Failed(Box::new(LandError::io(
                format!("opening {}", Shown::of(path)),
                e,
            ))));
        }
    };
    f.write_all(text.as_bytes()).map_err(|e| {
        Creation::Failed(Box::new(LandError::io(
            format!("writing {}", Shown::of(path)),
            e,
        )))
    })
}

// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
/// Refuse when a live other process holds the registration at `path`; otherwise remove the stale file.
fn replace_stale(
    path: &Path,
    ticket: &str,
    me: u32,
    alive: &dyn Fn(u32) -> bool,
) -> Result<(), LandError> {
    let other = gob_fs::read_regular_capped(path, MAX_SIDECAR_BYTES)
        .ok()
        .flatten()
        .and_then(|t| serde_json::from_str::<WaitingRecord>(t.trim()).ok());
    if let Some(o) = other.filter(|o| o.pid != me && alive(o.pid)) {
        return Err(already_waiting(ticket, &o));
    }
    // Dead, unreadable or ours: a stale registration, replaced.
    gob_fs::remove_file_if_present(path).ok();
    Ok(())
}

/// The refusal for a second land of a ticket whose land is already waiting or running.
fn already_waiting(ticket: &str, other: &WaitingRecord) -> LandError {
    let age = SystemClock.now().unix().saturating_sub(other.started);
    crate::error::needs_action(
        CODE_ALREADY_WAITING,
        format!(
            "a land of {ticket} is already waiting or landing (pid {}, started at unix {}, {age}s ago); a second process would only queue behind it",
            other.pid, other.started
        ),
        format!(
            "wait for pid {} to finish; do not retry (see frob train status for the queue), and rerun frob land only if that process is gone",
            other.pid
        ),
    )
}

impl LandLock {
    /// Keep `guard` registered for as long as the lock is held.
    pub fn keep_waiting(&mut self, guard: WaitingGuard) {
        self.waiting = Some(guard);
    }

    /// Path of the lock file below `common_dir`.
    pub fn path(common_dir: &Path) -> PathBuf {
        common_dir.join("frob").join("land.lock")
    }

    /// Path of the holder sidecar below `common_dir`.
    pub fn sidecar_path(common_dir: &Path) -> PathBuf {
        Self::path(common_dir).with_extension("lock.holder")
    }

    /// Take the lock with default [`LockOptions`], waiting up to `wait` for another land to finish.
    ///
    /// # Errors
    ///
    /// `E-LAND-LOCKED` (retryable) when the wait expires; I/O failures otherwise.
    pub fn acquire(common_dir: &Path, wait: Duration, holder: &str) -> Result<Self, LandError> {
        Self::acquire_with(common_dir, wait, holder, &LockOptions::default())
    }

    /// Take the lock, waiting up to `wait`, with a watchdog and stale-holder takeover per `opts`.
    ///
    /// `holder` is recorded in the sidecar so a refused caller can name who has it.
    ///
    /// # Errors
    ///
    /// `E-LAND-LOCKED` (retryable) when the wait expires; I/O failures otherwise.
    pub fn acquire_with(
        common_dir: &Path,
        wait: Duration,
        holder: &str,
        opts: &LockOptions,
    ) -> Result<Self, LandError> {
        let common_dir = resolve_common_dir(common_dir);
        let common_dir = common_dir.as_path();
        let path = Self::path(common_dir);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| LandError::io(format!("creating {}", Shown::of(dir)), e))?;
        }
        let sidecar = Self::sidecar_path(common_dir);
        let mut file = open_lock(&path)?;
        let start = Instant::now();
        let mut last_judged: Option<Instant> = None;
        let mut taken_over: Option<(u32, Instant)> = None;
        let mut last_note = Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => break,
                Err(TryLockError::WouldBlock) => {
                    if start.elapsed() >= wait {
                        return Err(locked_refusal(&path, &sidecar));
                    }
                    if !opts.note_every.is_zero() && last_note.elapsed() >= opts.note_every {
                        last_note = Instant::now();
                        // frob:ticket 01MA5508ATAGFPBCYW8558FC21
                        tracing::warn!(
                            "{}",
                            wait_note(
                                start.elapsed(),
                                read_record(&sidecar).as_ref(),
                                SystemClock.now().unix()
                            )
                        );
                    }
                    if last_judged.is_none_or(|t| t.elapsed() >= JUDGE_EVERY) {
                        last_judged = Some(Instant::now());
                        file = judge_holder(&path, &sidecar, file, opts, &mut taken_over)?;
                    }
                    std::thread::sleep(POLL);
                }
                Err(TryLockError::Error(e)) => {
                    return Err(LandError::io(format!("locking {}", Shown::of(&path)), e));
                }
            }
        }
        let now = SystemClock.now().unix();
        let record = HolderRecord {
            pid: std::process::id(),
            holder: holder.to_owned(),
            started: now,
            stage: "acquired".to_owned(),
            progress: now,
            build: build_profile().to_owned(),
            children: Vec::new(),
        };
        write_record(&sidecar, &record)?;
        tracing::info!(lock = %Shown::of(&path), holder, build = %record.build, "land lock taken");
        let file = Arc::new(file);
        let shared = Arc::new(Shared {
            sidecar,
            record: Mutex::new(record),
            last: Mutex::new(Instant::now()),
            stalled: Mutex::new(false),
        });
        let (stop, rx) = mpsc::channel::<()>();
        let watchdog = spawn_watchdog(file.clone(), shared.clone(), rx, opts.clone());
        Ok(Self {
            _file: file,
            shared,
            stop: Some(stop),
            watchdog,
            waiting: None,
        })
    }

    /// Report that the land entered `stage`: refreshes the sidecar and the watchdog's clock.
    pub fn progress(&self, stage: &str) {
        let mut record = self
            .shared
            .record
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if *self
            .shared
            .stalled
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
        {
            return;
        }
        stage.clone_into(&mut record.stage);
        record.progress = SystemClock.now().unix();
        *self
            .shared
            .last
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Instant::now();
        tracing::info!(stage, pid = record.pid, "land progress");
        if let Err(e) = self.shared.write(&record) {
            tracing::warn!(error = %e, "land holder sidecar not updated");
        }
        drop(record);
        self.shared.refresh_children();
    }

    /// True when the current holder could be the land that settles `handle`: the lock is free (nobody
    /// to wait for), the holder names the ticket or the land train, or no holder record is readable.
    ///
    /// A refused land uses this to decide whether queueing on the lock can change its answer.
    // frob:ticket 01MA5C1Y5MFENN7SRV9796GTPV
    #[must_use]
    pub fn holder_may_settle(common_dir: &Path, handle: &str) -> bool {
        let Ok(status) = Self::status(common_dir, &SystemClock) else {
            return true;
        };
        if !status.held {
            return true;
        }
        status.record.is_none_or(|r| {
            r.holder.contains(handle) || r.holder.contains("driving the land train")
        })
    }

    /// Read the lock's state without taking it: who holds it, at which stage, for how long.
    ///
    /// A free lock has no holder: a sidecar left behind by a crashed land names nobody, so `alive`,
    /// `age_secs` and `idle_secs` are all zero then.
    ///
    /// # Errors
    ///
    /// I/O failures opening the lock file.
    // frob:ticket 01M93FYZPMQVTM8D94QR85FC99
    pub fn status(common_dir: &Path, clock: &dyn Clock) -> Result<LockStatus, LandError> {
        let common_dir = resolve_common_dir(common_dir);
        let common_dir = common_dir.as_path();
        let path = Self::path(common_dir);
        let record = read_record(&Self::sidecar_path(common_dir));
        let held = match OpenOptions::new().write(true).open(&path) {
            Ok(file) => match file.try_lock() {
                Ok(()) => {
                    file.unlock().ok();
                    false
                }
                Err(TryLockError::WouldBlock) => true,
                Err(TryLockError::Error(e)) => {
                    return Err(LandError::io(format!("locking {}", Shown::of(&path)), e));
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => return Err(LandError::io(format!("opening {}", Shown::of(&path)), e)),
        };
        let record = record.filter(|_| held);
        let now = clock.now().unix();
        let alive = record.as_ref().is_some_and(|r| pid_alive(r.pid));
        let (age_secs, idle_secs) = record.as_ref().map_or((0, 0), |r| {
            (
                now.saturating_sub(r.started),
                now.saturating_sub(r.progress),
            )
        });
        let summary = match (&record, held) {
            (_, false) => "the land lock is free".to_owned(),
            (Some(r), true) => format!("held by {}", r.describe(now, alive)),
            (None, true) => "held by an unknown land (no holder record)".to_owned(),
        };
        Ok(LockStatus {
            held,
            record,
            alive,
            age_secs,
            idle_secs,
            summary,
        })
    }
}

impl Drop for LandLock {
    // frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(handle) = self.watchdog.take() {
            handle.join().ok();
        }
        drop(self.waiting.take());
        if released_by_watchdog(&self.shared) {
            tracing::warn!("land lock was already released by the watchdog");
            return;
        }
        remove_sidecar(&self.shared.sidecar);
        tracing::info!("land lock released");
    }
}

/// Whether the watchdog already released the lock.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn released_by_watchdog(shared: &Shared) -> bool {
    *shared
        .stalled
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Remove the lock's sidecar file; a failure is only logged.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn remove_sidecar(sidecar: &Path) {
    if let Err(e) = std::fs::remove_file(sidecar) {
        tracing::debug!(error = %e, "land lock sidecar not removed");
    }
}

/// `release` or `debug`, by how this crate was compiled (the binary that holds the lock).
fn build_profile() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}

/// True when this binary is an unoptimized debug build, which lands several times slower.
#[must_use]
pub fn is_debug_build() -> bool {
    cfg!(debug_assertions)
}

/// Resolve `common_dir` to an absolute path without `..` segments (frob:ticket ~GB5GKJM).
///
/// A linked worktree reports its common dir as `.git/worktrees/<id>/../..`; that path stops
/// resolving once the worktree's admin dir is removed mid-land, so the holder sidecar could no
/// longer be written. Falls back to the given path when it cannot be canonicalized.
fn resolve_common_dir(common_dir: &Path) -> PathBuf {
    match gob_exec::canonical(common_dir) {
        Ok(resolved) => {
            if resolved != common_dir {
                tracing::debug!(given = %Shown::of(common_dir), resolved = %Shown::of(&resolved), "land lock common dir resolved");
            }
            resolved
        }
        Err(e) => {
            tracing::warn!(dir = %Shown::of(common_dir), error = %e, "land lock common dir not canonicalized; using it as given");
            common_dir.to_path_buf()
        }
    }
}

fn open_lock(path: &Path) -> Result<File, LandError> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(|e| LandError::io(format!("opening {}", Shown::of(path)), e))
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// Who holds the lock: the sidecar's record described, its raw text, or a generic name.
fn describe_holder(sidecar: &Path) -> String {
    read_record(sidecar).map_or_else(
        || {
            gob_fs::read_regular_capped(sidecar, MAX_SIDECAR_BYTES)
                .ok()
                .flatten()
                .map_or_else(|| "another land".to_owned(), |s| s.trim().to_owned())
        },
        |r| r.describe(SystemClock.now().unix(), pid_alive(r.pid)),
    )
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
fn locked_refusal(path: &Path, sidecar: &Path) -> LandError {
    let who = describe_holder(sidecar);
    tracing::warn!(lock = %Shown::of(path), holder = %who, "land lock is held");
    LandError::Refused(
        Refusal::new(
            CODE_LOCKED,
            RefusalClass::GuardRetryByWaiting,
            format!("the land lock is held by {who}"),
        )
        .with_command(RemedyCommand::new("frob", "land").flag("wait", "<secs>")),
    )
}

/// Atomically replace the sidecar with `record`.
fn write_record(sidecar: &Path, record: &HolderRecord) -> Result<(), LandError> {
    let text = serde_json::to_string(record)
        .map_err(|e| LandError::Config(format!("encoding the holder record: {e}")))?;
    gob_fs::write_atomic(sidecar, format!("{text}\n").as_bytes())
        .map_err(|e| LandError::io(format!("writing {}", Shown::of(sidecar)), e))
}

/// The most a holder sidecar is read.
const MAX_SIDECAR_BYTES: u64 = 64 * 1024;

fn read_record(sidecar: &Path) -> Option<HolderRecord> {
    let text = gob_fs::read_regular_capped(sidecar, MAX_SIDECAR_BYTES).ok()??;
    serde_json::from_str(text.trim()).ok()
}

/// What a waiter that judged a holder stale does when it looks again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Takeover {
    /// The grace is still running.
    Wait,
    /// The judged holder still pins the lock past the grace: replace the lock file.
    Replace,
    /// The sidecar now names another holder: the judgement no longer applies.
    Forget,
}

/// The next step of a takeover judged against `judged` that began `since` ago, with `current` now in the sidecar.
///
/// Only the holder that was judged stale may have its lock file replaced; a successor that
/// legitimately took the lock after the old holder died is never evicted by a stale judgement.
// frob:ticket 01M936G84P44950ZZ24Z8NT3D4
fn takeover_step(judged: u32, since: Duration, current: u32) -> Takeover {
    if judged != current {
        Takeover::Forget
    } else if since >= KILL_GRACE {
        Takeover::Replace
    } else {
        Takeover::Wait
    }
}

/// Carry out `step` for a takeover of `judged` while `pid` is in the sidecar: wait, forget the judgement, or replace the lock file.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn apply_takeover(
    step: Takeover,
    judged: u32,
    pid: u32,
    (path, sidecar): (&Path, &Path),
    file: File,
    taken_over: &mut Option<(u32, Instant)>,
) -> Result<File, LandError> {
    match step {
        Takeover::Wait => {}
        Takeover::Forget => {
            tracing::info!(
                judged,
                now = pid,
                "the judged holder is gone and another holds the lock; takeover dropped"
            );
            *taken_over = None;
        }
        Takeover::Replace => {
            tracing::warn!(
                pid,
                "stale holder still pins the lock; replacing the lock file"
            );
            *taken_over = None;
            return replace_lock(path, sidecar, &file);
        }
    }
    Ok(file)
}

/// Judge the current holder; terminate a stale one and, when it still pins the lock, replace the lock file.
// frob:ticket 01M936G84P44950ZZ24Z8NT3D4
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn judge_holder(
    path: &Path,
    sidecar: &Path,
    file: File,
    opts: &LockOptions,
    taken_over: &mut Option<(u32, Instant)>,
) -> Result<File, LandError> {
    let Some(record) = read_record(sidecar) else {
        return Ok(file);
    };
    let idle = u64::try_from(SystemClock.now().unix().saturating_sub(record.progress)).unwrap_or(0);
    let alive = pid_alive(record.pid);
    // A holder whose children cannot be inspected (non-Linux) counts as busy: never steal on a guess.
    let busy = alive && !matches!(probe_children(record.pid), ChildProbe::None);
    // Saturating: `FROB_LAND_STALL_SECS=18446744073709551615` must not overflow the doubling.
    let stale = alive && !busy && Duration::from_secs(idle) >= opts.stall_after.saturating_mul(2);
    if let Some((judged, at)) = *taken_over {
        let step = takeover_step(judged, at.elapsed(), record.pid);
        return apply_takeover(step, judged, record.pid, (path, sidecar), file, taken_over);
    }
    if !alive {
        tracing::warn!(pid = record.pid, stage = %record.stage, "land lock holder is dead but the lock is pinned; taking over");
        *taken_over = Some((
            record.pid,
            Instant::now()
                .checked_sub(KILL_GRACE)
                .unwrap_or_else(Instant::now),
        ));
    } else if stale {
        tracing::warn!(
            pid = record.pid,
            stage = %record.stage,
            idle_secs = idle,
            "land lock holder made no progress for twice the stall bound; terminating it"
        );
        let signalled = (opts.terminate)(record.pid);
        tracing::warn!(
            pid = record.pid,
            signalled,
            "stale holder terminate attempted"
        );
        *taken_over = Some((record.pid, Instant::now()));
    }
    Ok(file)
}

/// Replace the lock file with a fresh inode so a pinned old one no longer blocks; only when `file` is still the one at `path`.
///
/// Off Unix there is no cheap file identity, so nothing is removed (a waiter could delete a lock another waiter just took); the terminated holder's lock dies with its handle.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn replace_lock(path: &Path, sidecar: &Path, file: &File) -> Result<File, LandError> {
    #[cfg(unix)]
    {
        // Move the file aside first, then compare identity on the moved file: a lock a
        // racing waiter created at `path` after our check is never the one deleted.
        let grave = path.with_extension(format!("stale-{}", std::process::id()));
        // A failed rename leaves nothing to retire: the lock is reopened either way.
        let _ = std::fs::rename(path, &grave).map(|()| {
            let ours = grave_is_ours(&grave, file);
            retire_grave(path, sidecar, &grave, ours);
        });
    }
    #[cfg(not(unix))]
    let _ = (file, sidecar);
    open_lock(path)
}

/// True when the moved-aside lock file `grave` is the same inode as `file`.
#[cfg(unix)]
fn grave_is_ours(grave: &Path, file: &File) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (std::fs::metadata(grave), file.metadata()) {
        (Ok(a), Ok(b)) => a.ino() == b.ino() && a.dev() == b.dev(),
        _ => false,
    }
}

/// Drop our own moved-aside lock (and its sidecar), or put back one that is someone else's live lock.
#[cfg(unix)]
// frob:ticket 01M92B4D7ZNKBW5ACK3WAVAEDX
fn retire_grave(path: &Path, sidecar: &Path, grave: &Path, ours: bool) {
    if !ours {
        // Someone else's live lock: put it back (only when nothing new took its place).
        if let Err(e) = gob_fs::link_no_clobber(grave, path) {
            tracing::warn!(lock = %Shown::of(grave), error = %e, "could not restore a live land lock; keeping the moved-aside file");
            return;
        }
    }
    if let Err(e) = std::fs::remove_file(grave) {
        tracing::warn!(lock = %Shown::of(grave), error = %e, "moved-aside land lock not removed");
    }
    if ours && let Err(e) = gob_fs::remove_file_if_present(sidecar) {
        tracing::warn!(sidecar = %Shown::of(sidecar), error = %e, "stale land lock sidecar not removed");
    }
}

/// What a probe of a process's children found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChildProbe {
    /// At least one live child.
    Children,
    /// Inspected and none.
    None,
    /// The platform cannot say (no `/proc` children list).
    Unknown,
}

/// Look for live children of process `pid` (any thread's children list non-empty); only Linux can tell.
fn probe_children(pid: u32) -> ChildProbe {
    if !cfg!(target_os = "linux") {
        return ChildProbe::Unknown;
    }
    let Ok(tasks) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
        return ChildProbe::Unknown;
    };
    let mut unknown = false;
    for t in tasks.flatten() {
        match std::fs::read_to_string(t.path().join("children")) {
            Ok(s) if !s.trim().is_empty() => return ChildProbe::Children,
            Ok(_) => {}
            Err(_) => unknown = true,
        }
    }
    if unknown {
        ChildProbe::Unknown
    } else {
        ChildProbe::None
    }
}

/// True unless `pid` is known to have no children: where that cannot be told (non-Linux) the process counts as busy, the same rule `judge_holder` applies to a waiter, so a long check stage is never aborted on a guess.
fn may_have_live_children(pid: u32) -> bool {
    probe_children(pid) != ChildProbe::None
}

/// True when `exe` (a process's executable path) is the `frob` binary itself: the file name is exactly `frob`
/// (or `frob.exe`), not a name that merely contains it.
// frob:ticket 01M9KM67RG482V4Q7MXKBNZ5HD
fn is_frob_exe(exe: &Path) -> bool {
    exe.file_name()
        .is_some_and(|n| n == "frob" || n == "frob.exe")
}

/// Default terminator: SIGKILL a process whose executable is the frob binary (Linux only), never this process.
// frob:ticket 01M9KM67RG482V4Q7MXKBNZ5HD
fn terminate_frob(pid: u32) -> bool {
    // A holder record is data a peer may have damaged: pid 0 names this process group, pid 1 init
    // and anything past i32::MAX is no pid, so none is ever signalled.
    if pid == std::process::id() || !i32::try_from(pid).is_ok_and(|p| p > 1) {
        return false;
    }
    // Only Linux can say what a pid runs; elsewhere a pid is never signalled on a guess (on Windows the
    // Git Bash `kill` does not even share the Windows pid space).
    if !cfg!(target_os = "linux") {
        tracing::warn!(
            pid,
            "cannot verify the stale holder's identity here; not killing"
        );
        return false;
    }
    let exe = std::fs::read_link(format!("/proc/{pid}/exe")).unwrap_or_default();
    if !is_frob_exe(&exe) {
        tracing::warn!(pid, exe = %Shown::of(&exe), "stale holder is not a frob binary; not killing");
        return false;
    }
    let spec = gob_exec::Spec {
        program: gob_exec::Program::Tool {
            name: "kill".to_owned(),
        },
        args: vec!["-KILL".to_owned(), pid.to_string()],
        cwd: None,
        env: Vec::new(),
        timeout: Duration::from_secs(10),
        capture: true,
    };
    gob_exec::Runner::new(gob_exec::Limits { jobs: 1 })
        .run(&spec)
        .is_ok_and(|o| matches!(o.status, gob_exec::Outcome::Exited(0)))
}

// frob:ticket 01MB853VFAF26V6THZEB5YN1JN
/// Mark the land stalled and release its lock (sidecar removed, file unlocked); the stage it stalled in.
fn release_stalled(shared: &Shared, file: &File, idle: Duration) -> String {
    let stage = shared
        .record
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .stage
        .clone();
    tracing::error!(%stage, ?idle, "land made no progress; the watchdog is releasing the lock and aborting");
    *shared
        .stalled
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = true;
    std::fs::remove_file(&shared.sidecar).ok();
    file.unlock().ok();
    stage
}

/// Start the watchdog thread; none when the stall bound is zero.
// frob:ticket 01MB853VFAF26V6THZEB5YN1JN
fn spawn_watchdog(
    file: Arc<File>,
    shared: Arc<Shared>,
    rx: mpsc::Receiver<()>,
    opts: LockOptions,
) -> Option<JoinHandle<()>> {
    if opts.stall_after.is_zero() {
        return None;
    }
    std::thread::Builder::new()
        .name("land-watchdog".to_owned())
        .spawn(move || {
            loop {
                match rx.recv_timeout(opts.tick) {
                    Err(RecvTimeoutError::Timeout) => {
                        tracing::trace!("land watchdog tick");
                        shared.refresh_children();
                    }
                    Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
                }
                let idle = shared
                    .last
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .elapsed();
                if idle < opts.stall_after || may_have_live_children(std::process::id()) {
                    continue;
                }
                let stage = release_stalled(&shared, &file, idle);
                match &opts.on_stall {
                    StallAction::ExitProcess => std::process::exit(EXIT_STALLED),
                    StallAction::Hook(hook) => hook(&stage),
                }
                return;
            }
        })
        .map_err(|e| tracing::error!(error = %e, "land watchdog not started"))
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    // frob:ticket 01MA4TXTQB0WATVR8FBNFACGZQ
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/frob-land/src/lock.rs::WaitingGuard.register
    // frob:tests crates/frob-land/src/lock.rs::WaitingGuard.register_with
    #[test]
    fn a_second_land_of_a_waiting_ticket_refuses_and_a_dead_registration_is_replaced() {
        let dir = tempfile::tempdir().expect("tmp");
        let common = dir.path();
        let first = WaitingGuard::register(common, "~ABC").expect("first");
        // Another live process registered: a refusal naming it.
        let other: u32 = 4_242_424;
        let other_alive = std::cell::Cell::new(true);
        let alive = |pid: u32| pid == other && other_alive.get();
        let file = common.join("frob").join(WAITING_DIR).join("_ABC.json");
        let rec = |pid: u32| format!("{{\"pid\":{pid},\"started\":5}}");
        std::fs::write(&file, rec(other)).expect("write");
        let err = WaitingGuard::register_with(common, "~ABC", &alive).expect_err("refused");
        let refusal = err.refusal().expect("a refusal");
        assert_eq!(refusal.code, CODE_ALREADY_WAITING);
        assert!(refusal.message.contains(&other.to_string()));
        assert!(
            WaitingGuard::register_with(common, "~OTHER", &alive).is_ok(),
            "other ticket"
        );
        // The other process is gone: its registration is stale.
        other_alive.set(false);
        let again = WaitingGuard::register_with(common, "~ABC", &alive).expect("stale replaced");
        drop(again);
        assert!(!file.exists(), "released");
        drop(first);
    }

    // frob:ticket 01M9KM67RG482V4Q7MXKBNZ5HD
    // frob:tests crates/frob-land/src/lock.rs::is_frob_exe
    #[test]
    fn only_the_frob_binary_itself_passes_the_identity_check() {
        assert!(is_frob_exe(Path::new("bin/frob")));
        assert!(is_frob_exe(Path::new("bin/frob.exe")));
        assert!(!is_frob_exe(Path::new("bin/frobnicate")));
        assert!(!is_frob_exe(Path::new("frob/bin/other")));
        assert!(!is_frob_exe(Path::new("")));
    }

    // frob:ticket 01M9KM67RG482V4Q7MXKBNZ5HD
    // frob:tests crates/frob-land/src/lock.rs::terminate_frob
    #[cfg(not(target_os = "linux"))]
    #[test]
    fn terminate_frob_refuses_where_identity_cannot_be_checked() {
        assert!(!terminate_frob(4_000_000));
    }

    /// A sidecar naming this (alive) process as a holder idle for an hour, plus the open lock file.
    fn stale_self_holder(dir: &Path) -> (PathBuf, File) {
        let sidecar = dir.join("sidecar.json");
        let record = HolderRecord {
            pid: std::process::id(),
            holder: "x".to_owned(),
            started: 0,
            stage: "check".to_owned(),
            progress: SystemClock.now().unix() - 3_600,
            build: "debug".to_owned(),
            children: Vec::new(),
        };
        write_record(&sidecar, &record).expect("record");
        let file = open_lock(&dir.join("lock")).expect("lock");
        (sidecar, file)
    }

    fn opts_with(stall_after: Duration, flag: Arc<AtomicBool>) -> LockOptions {
        LockOptions {
            stall_after,
            tick: Duration::from_secs(1),
            on_stall: StallAction::Hook(Arc::new(|_| {})),
            terminate: Arc::new(move |_| {
                flag.store(true, Ordering::SeqCst);
                true
            }),
            note_every: Duration::ZERO,
        }
    }

    // frob:tests crates/frob-land/src/lock.rs::LandLock
    // frob:ticket 01M7X35VPCNR2WS06MG6J290GY
    #[test]
    fn a_stall_bound_of_u64_max_does_not_overflow_the_judgement() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (sidecar, file) = stale_self_holder(dir.path());
        let killed = Arc::new(AtomicBool::new(false));
        let opts = opts_with(Duration::from_secs(u64::MAX), killed.clone());
        let mut taken = None;
        judge_holder(&dir.path().join("lock"), &sidecar, file, &opts, &mut taken)
            .expect("judged without panicking");
        assert!(!killed.load(Ordering::SeqCst), "an hour idle is not stale");
    }

    // frob:tests crates/frob-land/src/lock.rs::LandLock
    // frob:ticket 01M7X35VPCNR2WS06MG6J290GY
    #[test]
    fn a_holder_whose_children_cannot_be_inspected_is_never_terminated() {
        if cfg!(target_os = "linux") {
            return;
        }
        assert_eq!(probe_children(std::process::id()), ChildProbe::Unknown);
        let dir = tempfile::tempdir().expect("tempdir");
        let (sidecar, file) = stale_self_holder(dir.path());
        let killed = Arc::new(AtomicBool::new(false));
        let opts = opts_with(Duration::from_secs(1), killed.clone());
        let mut taken = None;
        judge_holder(&dir.path().join("lock"), &sidecar, file, &opts, &mut taken).expect("judged");
        assert!(!killed.load(Ordering::SeqCst), "unknown means busy");
        assert!(taken.is_none());
    }

    // frob:ticket 01M93FYZPMQVTM8D94QR85FC99
    // frob:tests crates/frob-land/src/lock.rs::LandLock.status
    #[test]
    fn a_free_lock_reports_no_live_holder_from_a_leftover_sidecar() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(LandLock::path(dir.path()).parent().expect("parent"))
            .expect("mkdir");
        let record = HolderRecord {
            pid: std::process::id(),
            holder: "x".to_owned(),
            started: 5,
            stage: "check".to_owned(),
            progress: 6,
            build: "debug".to_owned(),
            children: Vec::new(),
        };
        write_record(&LandLock::sidecar_path(dir.path()), &record).expect("record");
        let status = LandLock::status(dir.path(), &SystemClock::pin()).expect("status");
        assert!(!status.held && !status.alive, "{}", status.summary);
    }

    // frob:ticket 01MA5508ATAGFPBCYW8558FC21
    // frob:tests crates/frob-land/src/lock.rs::wait_note
    #[test]
    fn the_wait_note_names_the_holder_its_stage_and_the_running_tool() {
        let record = HolderRecord {
            pid: std::process::id(),
            holder: "bob landing ~X".to_owned(),
            started: 100,
            stage: "check".to_owned(),
            progress: 150,
            build: "release".to_owned(),
            children: vec![ChildRecord {
                name: "grimble graph".to_owned(),
                pid: 77,
                started: 160,
            }],
        };
        let note = wait_note(Duration::from_secs(61), Some(&record), 1_300);
        for part in [
            "after 61s",
            "bob landing ~X",
            "stage check",
            "held 1200s",
            "grimble graph (pid 77, started 1140s ago)",
        ] {
            assert!(note.contains(part), "{part} missing from {note}");
        }
        assert!(wait_note(Duration::ZERO, None, 0).contains("unknown land"));
        let idle = HolderRecord {
            children: Vec::new(),
            ..record
        };
        assert!(wait_note(Duration::ZERO, Some(&idle), 1_300).contains("running no tool"));
    }

    // frob:ticket 01MA5508ATAGFPBCYW8558FC21
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/frob-land/src/lock.rs::LandLock.status
    // frob:tests crates/frob-land/src/lock.rs::Shared.set_children
    #[test]
    fn the_holder_sidecar_and_status_show_the_tool_the_holder_is_running() {
        let dir = tempfile::tempdir().expect("tempdir");
        let opts = LockOptions {
            stall_after: Duration::from_secs(3_600),
            tick: Duration::from_secs(3_600),
            on_stall: StallAction::Hook(Arc::new(|_| {})),
            terminate: Arc::new(|_| false),
            note_every: Duration::ZERO,
        };
        let lock = LandLock::acquire_with(dir.path(), Duration::ZERO, "me", &opts).expect("lock");
        lock.progress("check");
        lock.shared.set_children(vec![ChildRecord {
            name: "grimble graph".to_owned(),
            pid: 77,
            started: 0,
        }]);
        let st = LandLock::status(dir.path(), &SystemClock).expect("status");
        assert!(
            st.summary.contains("running grimble graph"),
            "{}",
            st.summary
        );
        assert!(st.summary.contains("stage check"), "{}", st.summary);
        drop(lock);
    }

    // frob:tests crates/frob-land/src/lock.rs::terminate_frob
    #[test]
    fn a_damaged_holder_pid_is_never_signalled() {
        assert!(!terminate_frob(0));
        assert!(!terminate_frob(1));
        assert!(!terminate_frob(u32::MAX));
        assert!(!terminate_frob(std::process::id()));
    }

    // frob:tests crates/frob-land/src/lock.rs::may_have_live_children
    // frob:ticket 01M8NH6J09XHQDGBS122VDAKX1
    #[test]
    fn the_watchdog_treats_unknown_children_as_busy() {
        let expected = probe_children(std::process::id()) != ChildProbe::None;
        assert_eq!(may_have_live_children(std::process::id()), expected);
        if !cfg!(target_os = "linux") {
            assert!(may_have_live_children(std::process::id()));
        }
    }

    // frob:tests crates/frob-land/src/lock.rs::replace_lock
    // frob:ticket 01M8NH6JFJKK0WCQ7D0M6PDBFT
    #[cfg(unix)]
    #[test]
    fn replacing_the_lock_keeps_a_lock_file_that_is_not_ours() {
        use std::os::unix::fs::MetadataExt;
        let dir = tempfile::tempdir().expect("tempdir");
        let lock = dir.path().join("lock");
        let sidecar = dir.path().join("sidecar.json");
        let ours = open_lock(&lock).expect("ours");
        // A racing waiter replaced the lock with its own file.
        std::fs::remove_file(&lock).expect("remove");
        let theirs = open_lock(&lock).expect("theirs");
        let theirs_ino = theirs.metadata().expect("meta").ino();
        replace_lock(&lock, &sidecar, &ours).expect("replace");
        assert_eq!(
            std::fs::metadata(&lock).expect("kept").ino(),
            theirs_ino,
            "the other waiter's lock must survive"
        );
        // Now replace our own: the inode changes.
        let again = open_lock(&lock).expect("reopen");
        let before = again.metadata().expect("meta").ino();
        let fresh = replace_lock(&lock, &sidecar, &again).expect("replace");
        assert_ne!(fresh.metadata().expect("meta").ino(), before);
    }

    // frob:ticket 01M936G84P44950ZZ24Z8NT3D4
    // frob:tests crates/frob-land/src/lock.rs::takeover_step
    #[test]
    fn a_takeover_never_replaces_the_lock_of_a_different_holder() {
        assert_eq!(takeover_step(7, KILL_GRACE, 8), Takeover::Forget);
        assert_eq!(takeover_step(7, KILL_GRACE, 7), Takeover::Replace);
    }

    // frob:ticket 01M936G84P44950ZZ24Z8NT3D4
    // frob:tests crates/frob-land/src/lock.rs::takeover_step
    #[test]
    fn a_takeover_waits_out_the_grace() {
        assert_eq!(takeover_step(7, Duration::ZERO, 7), Takeover::Wait);
    }
}
