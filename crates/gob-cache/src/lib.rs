//! SQLite cache, one per repository (docs/design/shared/architecture.md section 3 and 9, D30, ~TSK0M4Y).
//!
//! Stores parse artifacts keyed by (content digest, producer identity),
//! per-file findings keyed by (file digest, rule id, rule version,
//! side-input digest) and repo-scope findings keyed by (graph digest, rule
//! id). Findings and repo-scope rows are additionally scoped by an engine
//! fingerprint (see [`default_engine`] and [`Cache::with_engine`]): a result
//! computed by another binary is a miss, never a stale hit. Payloads are opaque bytes; serialization is the caller's concern.
//! Writes are best-effort: a failure is logged at warn and never surfaces.
//! When the database cannot be opened the cache degrades to a null cache
//! where every read misses and every write is a no-op.
//!
//! Findings, repo-scope and artifact rows are decision-bearing, so the default location is
//! the per-user cache directory (`$XDG_CACHE_HOME/frob/cache/<repo-id>/<product>`), never
//! the work tree or the git dir a checkout can write (security.md 2.2, I4), and every row
//! carries a keyed-blake3 MAC under the machine key: a row with a missing or wrong MAC is
//! deleted and read as a miss. Supersedes the in-tree placement of architecture.md D30/D38.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use gob_trust::{Canonical, CanonicalWriter, MachineKey, Tag, mac_record};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

/// File name of the database inside the cache directory.
pub const DB_FILE: &str = "cache.sqlite";

/// Forward-only migrations; index `i` upgrades schema version `i` to `i + 1`.
const MIGRATIONS: &[&str] = &[
    "
    CREATE TABLE artifacts(
        key TEXT PRIMARY KEY,
        producer TEXT NOT NULL,
        bytes BLOB NOT NULL,
        created_at INTEGER NOT NULL
    );
    CREATE TABLE findings(
        file_digest TEXT NOT NULL,
        rule_id TEXT NOT NULL,
        rule_version INTEGER NOT NULL,
        side_input_digest TEXT NOT NULL,
        payload BLOB NOT NULL,
        PRIMARY KEY (file_digest, rule_id, rule_version, side_input_digest)
    );
    CREATE TABLE repo_rule(
        graph_digest TEXT NOT NULL,
        rule_id TEXT NOT NULL,
        payload BLOB NOT NULL,
        PRIMARY KEY (graph_digest, rule_id)
    );
",
    // Row MACs: a NULL mac (a row written before MACs, or planted) never verifies.
    "
    ALTER TABLE artifacts ADD COLUMN mac BLOB;
    ALTER TABLE findings ADD COLUMN mac BLOB;
    ALTER TABLE repo_rule ADD COLUMN mac BLOB;
",
    // Row dates for `prune --age`: artifacts already carry one; rows written before this are 0
    // (the epoch), so any age prune treats them as old.
    "
    ALTER TABLE findings ADD COLUMN created_at INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE repo_rule ADD COLUMN created_at INTEGER NOT NULL DEFAULT 0;
",
];

/// Domain-separation context of every row MAC.
const MAC_CONTEXT: &str = "gob-cache-row/v1";

/// Cache knobs.
#[derive(Clone, Copy, Debug)]
pub struct CacheConfig {
    /// How long a connection waits on a locked database.
    pub busy_timeout: Duration,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            busy_timeout: Duration::from_secs(5),
        }
    }
}

/// Key of a parse artifact.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ArtifactKey {
    /// Hex blake3 digest of the source content.
    pub content_digest: String,
    /// Producer identity, e.g. adapter id plus schema version.
    pub producer_identity: String,
}

impl ArtifactKey {
    fn row_key(&self) -> String {
        format!("{}:{}", self.content_digest, self.producer_identity)
    }
}

/// Key of a per-file findings entry.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FindingsKey {
    /// Hex blake3 digest of the file.
    pub file_digest: String,
    /// Rule id.
    pub rule_id: String,
    /// Rule version.
    pub rule_version: u32,
    /// Digest of the rule's side inputs (config, etc.).
    pub side_input_digest: String,
}

/// Row counts for `frob doctor`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CacheStats {
    /// True when the cache is the null fallback.
    pub null: bool,
    /// Rows in `artifacts`.
    pub artifacts: u64,
    /// Rows in `findings`.
    pub findings: u64,
    /// Rows in `repo_rule`.
    pub repo_rule: u64,
    /// Bytes held by the `artifacts` rows.
    pub artifact_bytes: u64,
}

/// Rows deleted by [`Cache::prune`], per table.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Pruned {
    /// Rows deleted from `artifacts`.
    pub artifacts: u64,
    /// Rows deleted from `findings`.
    pub findings: u64,
    /// Rows deleted from `repo_rule`.
    pub repo_rule: u64,
}

impl Pruned {
    /// Total rows deleted.
    pub fn total(&self) -> u64 {
        self.artifacts + self.findings + self.repo_rule
    }
}

/// The cache handle; real or null, with one API.
pub struct Cache {
    conn: Option<Mutex<Connection>>,
    key: Option<MachineKey>,
    engine: String,
    clock: std::sync::Arc<dyn gob_time::Clock>,
}

/// Environment variable that, when set to a non-empty value, folds the executable's digest into the engine.
///
/// For rule development: an edited rule whose `version` was not bumped then cannot reuse
/// results cached by an older build.
pub const EXE_IDENTITY_ENV: &str = "FROB_CACHE_EXE_IDENTITY";

/// The engine string for crate `version`, with the executable digest `exe_id` only when strict identity is on.
// frob:ticket 01M4MGNX1RJNX032GWZ1NN2YCK
fn engine_string(version: &str, exe_id: Option<&str>) -> String {
    match exe_id {
        Some(id) => format!("gob-cache/{version}/exe:{id}"),
        None => format!("gob-cache/{version}"),
    }
}

/// The default engine fingerprint of the running binary: the crate version, plus the executable digest on opt-in.
///
/// Every rule result is already keyed by file digest, rule id and rule version, and
/// callers add their extractor version, so the fingerprint need not change on each
/// rebuild. Keying on the executable's bytes made every build of the shared target
/// dir (any worker, any source edit) start with a cold cache: 30k stale rows per
/// build and a 23 percent hit rate. Set [`EXE_IDENTITY_ENV`] to restore per-build
/// scoping while editing rules.
// frob:ticket 01M4MGNX1RJNX032GWZ1NN2YCK
pub fn default_engine() -> &'static str {
    static ENGINE: OnceLock<String> = OnceLock::new();
    ENGINE.get_or_init(|| {
        let strict = std::env::var_os(EXE_IDENTITY_ENV).is_some_and(|v| !v.is_empty());
        let id = strict.then(|| {
            std::env::current_exe()
                .and_then(|exe| exe_digest(&exe))
                .unwrap_or_else(|e| {
                    tracing::warn!(error = %e, "executable unreadable; engine fingerprint is unknown");
                    "unknown".to_owned()
                })
        });
        let engine = engine_string(env!("CARGO_PKG_VERSION"), id.as_deref());
        tracing::debug!(%engine, "default engine fingerprint");
        engine
    })
}

/// The hex blake3 digest of the file at `path`, streamed so a large debug binary is never held in memory.
// frob:ticket 01M4GS7C37A8JVNEBMJEWJGM32
fn exe_digest(path: &Path) -> std::io::Result<String> {
    let started = std::time::Instant::now();
    let mut hasher = blake3::Hasher::new();
    hasher.update_reader(std::fs::File::open(path)?)?;
    let digest = hasher.finalize().to_hex().to_string();
    tracing::debug!(path = ?path, elapsed_ms = started.elapsed().as_millis(), "hashed executable");
    Ok(digest)
}

/// The clock a cache uses until [`Cache::with_clock`] replaces it: rows are dated, never compared across runs.
fn default_clock() -> std::sync::Arc<dyn gob_time::Clock> {
    std::sync::Arc::new(gob_time::SystemClock)
}

/// One cache row in its canonical, MAC'd form: table, key fields, then payload.
struct Row<'a> {
    table: &'a str,
    head: &'a [&'a [u8]],
    payload: &'a [u8],
}

impl Canonical for Row<'_> {
    fn write_canonical(&self, w: &mut CanonicalWriter) {
        w.str(self.table);
        for field in self.head {
            w.field(field);
        }
        w.field(self.payload);
    }
}

/// Removes an artifact row only while it still carries the MAC that failed verification.
const DELETE_ARTIFACT: &str = "DELETE FROM artifacts WHERE key = ?1 AND mac IS ?2";

/// Folds `engine` into a stored key so two engines never share a row.
fn scoped(engine: &str, key: &str) -> String {
    format!("{engine}|{key}")
}

// frob:ticket 01M42B6T28RX9PVM3X6TSK0M4Y
fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    // One writer at a time: the version table is created and read inside the write
    // transaction, so two processes opening a fresh shared cache cannot both run the same
    // migration or collide on the table creation.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS schema_version(version INTEGER NOT NULL);")?;
    let current: Option<i64> =
        tx.query_row("SELECT MAX(version) FROM schema_version", [], |r| r.get(0))?;
    let current = usize::try_from(current.unwrap_or(0)).unwrap_or(0);
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(current) {
        tx.execute_batch(sql)?;
        tx.execute("DELETE FROM schema_version", [])?;
        tx.execute(
            "INSERT INTO schema_version(version) VALUES (?1)",
            [i64::try_from(i + 1).unwrap_or(i64::MAX)],
        )?;
        tracing::info!(from = i, to = i + 1, "cache schema migrated");
    }
    tx.commit()
}

/// Retries `op` while SQLite reports BUSY/LOCKED, up to `timeout`.
///
/// Switching a fresh database to WAL fails with BUSY without consulting the busy handler when
/// a peer is mid-switch, so `busy_timeout` alone does not cover a concurrent first open.
// frob:ticket 01M42G1XH9FARCHDA7KCE69AVN
fn retry_busy<T>(
    timeout: Duration,
    mut op: impl FnMut() -> rusqlite::Result<T>,
) -> rusqlite::Result<T> {
    let start = std::time::Instant::now();
    loop {
        match op() {
            Err(rusqlite::Error::SqliteFailure(e, _))
                if matches!(
                    e.code,
                    rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
                ) && start.elapsed() < timeout =>
            {
                tracing::debug!("cache database busy; retrying");
                std::thread::sleep(Duration::from_millis(5));
            }
            other => return other,
        }
    }
}

// frob:ticket 01M41ZSWGC86TY3K0NSA8AMNGF
fn open_conn(dir: &Path, config: CacheConfig) -> Result<Connection, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("create dir: {e}"))?;
    let mut conn = Connection::open(dir.join(DB_FILE)).map_err(|e| format!("open: {e}"))?;
    conn.busy_timeout(config.busy_timeout)
        .map_err(|e| format!("busy_timeout: {e}"))?;
    retry_busy(config.busy_timeout, || {
        conn.pragma_update(None, "journal_mode", "WAL")
    })
    .map_err(|e| format!("wal: {e}"))?;
    // The cache is regenerable, and in WAL mode NORMAL only risks the last commits on power loss:
    // FULL would fsync every one of the thousands of per-file puts of a cold run.
    conn.pragma_update(None, "synchronous", "NORMAL")
        .map_err(|e| format!("synchronous: {e}"))?;
    migrate(&mut conn).map_err(|e| format!("migrate: {e}"))?;
    Ok(conn)
}

/// Environment variable overriding the shared cache's artifact size cap in bytes; `0` disables the cap.
pub const ARTIFACT_CAP_ENV: &str = "FROB_CACHE_MAX_ARTIFACT_BYTES";

/// Default cap on the artifact bytes one shared cache keeps: 4 GiB.
pub const DEFAULT_ARTIFACT_CAP: u64 = 4 * 1024 * 1024 * 1024;

/// Environment variable overriding the per-table row cap of the small tables (findings, repo rules); `0` disables it.
pub const ROW_CAP_ENV: &str = "FROB_CACHE_MAX_ROWS";

/// Default cap on the rows each small table keeps.
pub const DEFAULT_ROW_CAP: u64 = 200_000;

/// Environment variable overriding the age, in days, past which small-table rows are evicted; `0` disables it.
pub const AGE_CAP_ENV: &str = "FROB_CACHE_MAX_AGE_DAYS";

/// Default age cap of the small tables, in days.
pub const DEFAULT_AGE_CAP_DAYS: u64 = 90;

/// Free space below which an eviction is never followed by a vacuum: 16 MiB.
pub const VACUUM_MIN_FREE_BYTES: u64 = 16 * 1024 * 1024;

/// The bounds [`Cache::enforce_bounds`] applies; a `0` field disables that bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// Cap on artifact bytes (see [`ARTIFACT_CAP_ENV`]).
    pub artifact_bytes: u64,
    /// Cap on rows per small table (see [`ROW_CAP_ENV`]).
    pub small_rows: u64,
    /// Age in days past which small rows go (see [`AGE_CAP_ENV`]).
    pub small_age_days: u64,
}

impl Bounds {
    /// The bounds in force: each environment variable when it parses, else its default.
    // frob:ticket 01MA545JD6NAMJENFNB0Y3M9M5
    #[must_use]
    pub fn from_env() -> Self {
        let get = |name: &str, default: u64| {
            std::env::var(name)
                .ok()
                .and_then(|v| v.trim().parse::<u64>().ok())
                .unwrap_or(default)
        };
        Self {
            artifact_bytes: get(ARTIFACT_CAP_ENV, DEFAULT_ARTIFACT_CAP),
            small_rows: get(ROW_CAP_ENV, DEFAULT_ROW_CAP),
            small_age_days: get(AGE_CAP_ENV, DEFAULT_AGE_CAP_DAYS),
        }
    }
}

/// Product directory name under the per-user cache base that holds every repository's check cache.
pub const SHARED_DIR: &str = "frob";

// frob:ticket 01M4M52WKHGXADHPQ08J1AS8BJ
pub use gob_fs::git_common_dir;

/// The per-user cache directory for the state directory `state_dir` (for example `.frob`) of `root`.
///
/// It is `$XDG_CACHE_HOME/frob/cache/<repo-id>/<name>` (platform equivalents elsewhere), outside
/// the work tree and the git dir, so a repository cannot plant rows there. `<repo-id>` digests the
/// git common dir, so the primary checkout, every ticket worktree and the land ratchet's base
/// worktree share one cache; keys are content digests, so sharing is safe. Outside a git checkout
/// the canonical root is digested instead. `None` when no per-user cache base is derivable.
// frob:ticket 01M3ZX7TWB2H5WHD27FH2DAC49
pub fn shared_dir(root: &Path, state_dir: &str) -> Option<PathBuf> {
    let name = state_dir.trim_matches(|c| c == '.' || c == '/');
    let identity = git_common_dir(root).or_else(|| gob_fs::canonical(root).ok())?;
    let base = match gob_trust::cache_dir(SHARED_DIR) {
        Ok(state) => state.parent()?.to_owned(),
        Err(err) => {
            tracing::warn!(%err, "no per-user cache directory; check cache disabled");
            return None;
        }
    };
    let id = blake3::hash(
        gob_path::Shown::with_home(&identity, None)
            .to_string()
            .as_bytes(),
    )
    .to_hex();
    Some(base.join("cache").join(&id.as_str()[..32]).join(name))
}

/// What [`seed_shared`] did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seeded {
    /// Retained for callers; the shared cache is never seeded.
    AlreadyShared,
    /// No shared location (not a git checkout) or no per-checkout cache to copy.
    NothingToSeed,
    /// Retained for callers; seeding from an in-tree cache no longer happens.
    Copied,
    /// Retained for callers; seeding from an in-tree cache no longer happens.
    Failed,
}

/// Formerly copied the primary's in-tree `<state_dir>/cache.sqlite` into the shared cache; now a logged no-op.
///
/// The in-tree file is writable by the repository, so its rows are untrusted and are never
/// imported (security.md 2.2). The per-user shared cache is common to all worktrees already.
// frob:ticket 01M4DPJJW8D3KXZVTEN5D4WN5G
// frob:ticket 01M3ZX7TWB2H5WHD27FH2DAC49
pub fn seed_shared(primary: &Path, state_dir: &str) -> Seeded {
    tracing::debug!(primary = ?primary, state_dir, "in-tree cache is never imported; not seeding");
    Seeded::NothingToSeed
}

impl Cache {
    /// Opens the per-user shared cache for `root`'s `state_dir`; a null cache when none is derivable.
    ///
    /// Never falls back to `<root>/<state_dir>`: that directory is writable by the repository.
    pub fn open_shared(root: &Path, state_dir: &str) -> Self {
        if let Some(dir) = shared_dir(root, state_dir) {
            tracing::debug!(dir = ?dir, "shared cache selected");
            let cache = Self::open(&dir);
            // frob:ticket 01MA4SS904F5QZ6DRCWEV5XSD7
            cache.enforce_bounds(Bounds::from_env());
            cache
        } else {
            tracing::warn!(root = ?root, "no per-user cache location; using null cache");
            Self::null()
        }
    }

    /// Opens `<dir>/cache.sqlite`, falling back to a null cache on any failure.
    pub fn open(dir: &Path) -> Self {
        Self::open_with(dir, CacheConfig::default())
    }

    /// Like [`Cache::open`] with explicit knobs.
    pub fn open_with(dir: &Path, config: CacheConfig) -> Self {
        let opened = MachineKey::load_or_create()
            .map_err(|e| format!("machine key: {e}"))
            .and_then(|key| open_conn(dir, config).map(|conn| (conn, key)));
        match opened {
            Ok((conn, key)) => {
                tracing::debug!(dir = ?dir, "cache opened");
                Self {
                    conn: Some(Mutex::new(conn)),
                    key: Some(key),
                    engine: default_engine().to_owned(),
                    clock: default_clock(),
                }
            }
            Err(err) => {
                tracing::warn!(dir = ?dir, %err, "cache unavailable; using null cache");
                Self::null()
            }
        }
    }

    /// Returns a cache whose reads all miss and whose writes are no-ops.
    pub fn null() -> Self {
        Self {
            conn: None,
            key: None,
            engine: default_engine().to_owned(),
            clock: default_clock(),
        }
    }

    /// Replaces the clock that dates stored rows (the command's clock; the system clock otherwise).
    #[must_use]
    pub fn with_clock(mut self, clock: std::sync::Arc<dyn gob_time::Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Replaces the engine fingerprint that scopes findings and repo-rule rows.
    #[must_use]
    pub fn with_engine(mut self, engine: impl Into<String>) -> Self {
        self.engine = engine.into();
        tracing::debug!(engine = %self.engine, "cache engine set");
        self
    }

    /// The engine fingerprint scoping findings and repo-rule rows.
    pub fn engine(&self) -> &str {
        &self.engine
    }

    /// True when this is the null fallback.
    pub fn is_null(&self) -> bool {
        self.conn.is_none()
    }

    fn with<T>(&self, op: &str, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Option<T> {
        let conn = self.conn.as_ref()?;
        let guard = conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match f(&guard) {
            Ok(v) => Some(v),
            Err(err) => {
                tracing::warn!(op, %err, "cache operation failed");
                None
            }
        }
    }

    /// The MAC bytes for a row of `table` made of `head` fields then `payload`.
    fn row_mac(&self, table: &str, head: &[&[u8]], payload: &[u8]) -> Option<Vec<u8>> {
        let key = self.key.as_ref()?;
        let row = Row {
            table,
            head,
            payload,
        };
        Some(mac_record(key, MAC_CONTEXT, &row).as_bytes().to_vec())
    }

    /// Reads one `(payload, mac)` row and returns the payload only when its MAC verifies.
    ///
    /// A row with a NULL, malformed or wrong MAC is deleted and reads as a miss, so a planted or
    /// corrupted row is rebuilt rather than trusted. The delete is guarded by the stored MAC (the
    /// statement's last parameter, `mac IS ?n`), so a peer that replaced the row with a valid one
    /// between the read and the delete keeps its row.
    fn get_signed(
        &self,
        table: &str,
        select: &str,
        delete: &str,
        args: &[&dyn rusqlite::ToSql],
        head: &[&[u8]],
    ) -> Option<Vec<u8>> {
        let (payload, stored): (Vec<u8>, Option<Vec<u8>>) = self
            .with(table, |c| {
                c.prepare_cached(select)?
                    .query_row(args, |r| Ok((r.get(0)?, r.get(1)?)))
                    .optional()
            })
            .flatten()?;
        let expected = self.row_mac(table, head, &payload)?;
        let ok = stored
            .as_deref()
            .and_then(|b| <[u8; 32]>::try_from(b).ok())
            .is_some_and(|b| {
                Tag::from(b)
                    == Tag::from(<[u8; 32]>::try_from(expected.as_slice()).unwrap_or([0; 32]))
            });
        if ok {
            return Some(payload);
        }
        tracing::warn!(table, "cache row failed MAC verification; discarded");
        self.discard_unverified(table, delete, args, stored.as_deref());
        None
    }

    /// Deletes the row only while it still carries the `stored` MAC that failed verification.
    fn discard_unverified(
        &self,
        table: &str,
        delete: &str,
        args: &[&dyn rusqlite::ToSql],
        stored: Option<&[u8]>,
    ) {
        let mut guarded = args.to_vec();
        guarded.push(&stored);
        self.with(table, |c| c.prepare_cached(delete)?.execute(&guarded[..]));
    }

    /// Looks up an artifact; any failure reads as a miss.
    pub fn get_artifact(&self, key: &ArtifactKey) -> Option<Vec<u8>> {
        let row_key = key.row_key();
        self.get_signed(
            "artifacts",
            "SELECT bytes, mac FROM artifacts WHERE key = ?1",
            DELETE_ARTIFACT,
            &[&row_key],
            &[row_key.as_bytes(), key.producer_identity.as_bytes()],
        )
    }

    /// Stores an artifact, best-effort.
    pub fn put_artifact(&self, key: &ArtifactKey, bytes: &[u8]) {
        let row_key = key.row_key();
        let mac = self.row_mac(
            "artifacts",
            &[row_key.as_bytes(), key.producer_identity.as_bytes()],
            bytes,
        );
        let done = self.with("put_artifact", |c| {
            c.prepare_cached(
                "INSERT OR REPLACE INTO artifacts(key, producer, bytes, created_at, mac)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?
            .execute(params![
                row_key,
                key.producer_identity,
                bytes,
                self.clock.now().unix(),
                mac
            ])
        });
        if done.is_some() {
            tracing::debug!(key = row_key, len = bytes.len(), "artifact stored");
        }
    }

    /// Evicts the oldest artifacts until the stored artifact bytes fit `max_bytes`; returns the rows deleted.
    ///
    /// Artifacts are the large rows (a binding result runs to tens of megabytes and one is stored per
    /// distinct tree), so they get their own byte cap; the small findings rows are bounded by [`Cache::evict_small_over`]. Rows are
    /// dropped oldest first by `created_at`, ties by key. The null cache evicts nothing.
    // frob:ticket 01MA4SS904F5QZ6DRCWEV5XSD7
    pub fn evict_artifacts_over(&self, max_bytes: u64) -> u64 {
        let cap = i64::try_from(max_bytes).unwrap_or(i64::MAX);
        let evicted = self
            .with("evict_artifacts", |c| {
                let mut total: i64 = c.query_row(
                    "SELECT COALESCE(SUM(length(bytes)), 0) FROM artifacts",
                    [],
                    |r| r.get(0),
                )?;
                if total <= cap {
                    return Ok(0_u64);
                }
                let mut rows = c.prepare(
                    "SELECT key, length(bytes) FROM artifacts ORDER BY created_at ASC, key ASC",
                )?;
                let mut doomed: Vec<String> = Vec::new();
                let mut iter = rows.query([])?;
                while total > cap {
                    let Some(row) = iter.next()? else { break };
                    let len: i64 = row.get(1)?;
                    doomed.push(row.get(0)?);
                    total -= len;
                }
                drop(iter);
                drop(rows);
                let mut gone = 0_u64;
                for key in &doomed {
                    gone += c.execute("DELETE FROM artifacts WHERE key = ?1", params![key])? as u64;
                }
                Ok(gone)
            })
            .unwrap_or(0);
        if evicted > 0 {
            tracing::info!(
                max_bytes,
                evicted,
                "oldest artifacts evicted over the size cap"
            );
        }
        evicted
    }

    /// Applies every bound, then vacuums when that freed enough to matter; never fails.
    ///
    /// Evicts artifacts over `bounds.artifact_bytes`, then small-table rows past the age and row caps,
    /// and vacuums only when something was removed. Any failure (a busy peer, a full disk) is logged
    /// and skipped, so opening a cache never fails because of eviction. A `0` bound is disabled.
    // frob:ticket 01MA545JD6NAMJENFNB0Y3M9M5
    pub fn enforce_bounds(&self, bounds: Bounds) -> u64 {
        let cap = if bounds.artifact_bytes == 0 {
            u64::MAX
        } else {
            bounds.artifact_bytes
        };
        let gone = self.evict_artifacts_over(cap)
            + self.evict_small_over(bounds.small_rows, bounds.small_age_days);
        if gone > 0 {
            self.vacuum_if_reclaimable(VACUUM_MIN_FREE_BYTES, 25);
        }
        gone
    }

    /// Evicts findings and repo-rule rows older than `max_age_days` (`0` = no age bound), then the
    /// oldest rows of each table beyond `max_rows` (`0` = no row bound); returns the rows deleted.
    ///
    /// Rows written before rows were dated (`created_at` 0) count as infinitely old. The null cache
    /// evicts nothing.
    // frob:ticket 01MA545JD6NAMJENFNB0Y3M9M5
    pub fn evict_small_over(&self, max_rows: u64, max_age_days: u64) -> u64 {
        let secs = i64::try_from(max_age_days.saturating_mul(86_400)).unwrap_or(i64::MAX);
        let cutoff = self.clock.now().unix().saturating_sub(secs).max(0);
        let rows = i64::try_from(max_rows).unwrap_or(i64::MAX);
        let gone = self
            .with("evict_small", |c| {
                let mut gone = 0_u64;
                for table in ["findings", "repo_rule"] {
                    if max_age_days > 0 {
                        gone += c.execute(
                            &format!("DELETE FROM {table} WHERE created_at <= ?1"),
                            params![cutoff],
                        )? as u64;
                    }
                    if max_rows > 0 {
                        gone += c.execute(
                            &format!(
                                "DELETE FROM {table} WHERE rowid IN (SELECT rowid FROM {table} \
                                 ORDER BY created_at DESC, rowid DESC LIMIT -1 OFFSET ?1)"
                            ),
                            params![rows],
                        )? as u64;
                    }
                }
                Ok(gone)
            })
            .unwrap_or(0);
        if gone > 0 {
            tracing::info!(gone, max_rows, max_age_days, "small cache rows evicted");
        }
        gone
    }

    /// Size of the database file in bytes (0 for the null cache or on error).
    pub fn db_bytes(&self) -> u64 {
        self.with("db_bytes", |c| {
            let pages: i64 = c.query_row("PRAGMA page_count", [], |r| r.get(0))?;
            let size: i64 = c.query_row("PRAGMA page_size", [], |r| r.get(0))?;
            Ok(u64::try_from(pages.saturating_mul(size)).unwrap_or(0))
        })
        .unwrap_or(0)
    }

    /// Vacuums the database when at least `min_free_bytes` and `min_free_percent` of it is free
    /// pages; returns whether it ran.
    ///
    /// Fails closed: the busy timeout is zeroed for the attempt, so a peer holding the database
    /// makes it skip (and so does any other error) rather than wait. The null cache never vacuums.
    // frob:ticket 01MA545JD6NAMJENFNB0Y3M9M5
    pub fn vacuum_if_reclaimable(&self, min_free_bytes: u64, min_free_percent: u64) -> bool {
        self.with("vacuum", |c| {
            let pages = c
                .query_row("PRAGMA page_count", [], |r| r.get::<_, i64>(0))
                .map(|v| u64::try_from(v).unwrap_or(0))?;
            let free = c
                .query_row("PRAGMA freelist_count", [], |r| r.get::<_, i64>(0))
                .map(|v| u64::try_from(v).unwrap_or(0))?;
            let size = c
                .query_row("PRAGMA page_size", [], |r| r.get::<_, i64>(0))
                .map(|v| u64::try_from(v).unwrap_or(0))?;
            if pages == 0
                || free.saturating_mul(size) < min_free_bytes
                || free.saturating_mul(100) < pages.saturating_mul(min_free_percent)
            {
                return Ok(false);
            }
            let wait: i64 = c.query_row("PRAGMA busy_timeout", [], |r| r.get(0))?;
            c.busy_timeout(Duration::ZERO)?;
            let ran = c
                .execute_batch("VACUUM;")
                .and_then(|()| c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())));
            c.busy_timeout(Duration::from_millis(u64::try_from(wait).unwrap_or(0)))?;
            match ran {
                Ok(()) => {
                    tracing::info!(free_bytes = free * size, "cache vacuumed");
                    Ok(true)
                }
                Err(err) => {
                    tracing::debug!(%err, "cache vacuum skipped");
                    Ok(false)
                }
            }
        })
        .unwrap_or(false)
    }

    /// Looks up per-file findings; any failure reads as a miss.
    pub fn get_findings(&self, key: &FindingsKey) -> Option<Vec<u8>> {
        let side = scoped(&self.engine, &key.side_input_digest);
        let version = key.rule_version.to_string();
        self.get_signed(
            "findings",
            "SELECT payload, mac FROM findings WHERE file_digest = ?1 AND rule_id = ?2
             AND rule_version = ?3 AND side_input_digest = ?4",
            "DELETE FROM findings WHERE file_digest = ?1 AND rule_id = ?2
             AND rule_version = ?3 AND side_input_digest = ?4 AND mac IS ?5",
            &[&key.file_digest, &key.rule_id, &key.rule_version, &side],
            &[
                key.file_digest.as_bytes(),
                key.rule_id.as_bytes(),
                version.as_bytes(),
                side.as_bytes(),
            ],
        )
    }

    /// Stores per-file findings, best-effort.
    pub fn put_findings(&self, key: &FindingsKey, payload: &[u8]) {
        let side = scoped(&self.engine, &key.side_input_digest);
        let version = key.rule_version.to_string();
        let mac = self.row_mac(
            "findings",
            &[
                key.file_digest.as_bytes(),
                key.rule_id.as_bytes(),
                version.as_bytes(),
                side.as_bytes(),
            ],
            payload,
        );
        let done = self.with("put_findings", |c| {
            c.prepare_cached(
                "INSERT OR REPLACE INTO findings(file_digest, rule_id, rule_version,
                 side_input_digest, payload, mac, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?
            .execute(params![
                key.file_digest,
                key.rule_id,
                key.rule_version,
                side,
                payload,
                mac,
                self.clock.now().unix()
            ])
        });
        if done.is_some() {
            tracing::debug!(rule = key.rule_id, len = payload.len(), "findings stored");
        }
    }

    /// Looks up repo-scope findings; any failure reads as a miss.
    pub fn get_repo_rule(&self, graph_digest: &str, rule_id: &str) -> Option<Vec<u8>> {
        let graph = scoped(&self.engine, graph_digest);
        self.get_signed(
            "repo_rule",
            "SELECT payload, mac FROM repo_rule WHERE graph_digest = ?1 AND rule_id = ?2",
            "DELETE FROM repo_rule WHERE graph_digest = ?1 AND rule_id = ?2 AND mac IS ?3",
            &[&graph, &rule_id],
            &[graph.as_bytes(), rule_id.as_bytes()],
        )
    }

    /// Stores repo-scope findings, best-effort.
    pub fn put_repo_rule(&self, graph_digest: &str, rule_id: &str, payload: &[u8]) {
        let graph = scoped(&self.engine, graph_digest);
        let mac = self.row_mac(
            "repo_rule",
            &[graph.as_bytes(), rule_id.as_bytes()],
            payload,
        );
        let done =
            self.with("put_repo_rule", |c| {
                c.prepare_cached(
                "INSERT OR REPLACE INTO repo_rule(graph_digest, rule_id, payload, mac, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?
            .execute(params![graph, rule_id, payload, mac, self.clock.now().unix()])
            });
        if done.is_some() {
            tracing::debug!(rule = rule_id, len = payload.len(), "repo rule stored");
        }
    }

    /// Deletes rows no run of this engine can hit: findings and repo-scope rows of other engines.
    ///
    /// With `all`, every row of every table goes (artifacts are engine independent, so only `all`
    /// touches them). Returns the deleted counts; the null cache prunes nothing.
    // frob:ticket 01M4MD9FEH1F337CTWPZ03B67Y
    pub fn prune(&self, all: bool) -> Pruned {
        let mine = format!("{}|", self.engine);
        let pruned = self
            .with("prune", |c| {
                let stale = |table: &str, col: &str| -> rusqlite::Result<u64> {
                    let n = if all {
                        c.execute(&format!("DELETE FROM {table}"), [])?
                    } else {
                        c.execute(
                            &format!(
                                "DELETE FROM {table} WHERE substr({col}, 1, length(?1)) != ?1"
                            ),
                            params![mine],
                        )?
                    };
                    Ok(n as u64)
                };
                let artifacts = if all {
                    c.execute("DELETE FROM artifacts", [])? as u64
                } else {
                    0
                };
                Ok(Pruned {
                    artifacts,
                    findings: stale("findings", "side_input_digest")?,
                    repo_rule: stale("repo_rule", "graph_digest")?,
                })
            })
            .unwrap_or_default();
        tracing::info!(all, total = pruned.total(), "cache pruned");
        pruned
    }

    /// Deletes every row, in every table, stored more than `days` days ago.
    ///
    /// Rows written before rows were dated count as infinitely old. The null cache prunes nothing.
    // frob:ticket 01M69111N328P45MG4C0NTRDJF
    pub fn prune_older_than(&self, days: u64) -> Pruned {
        let secs = i64::try_from(days.saturating_mul(86_400)).unwrap_or(i64::MAX);
        // Clamped at the epoch so a huge `days` still reaches rows dated 0 (written before rows were dated).
        let cutoff = self.clock.now().unix().saturating_sub(secs).max(0);
        let pruned = self
            .with("prune_older_than", |c| {
                let old = |table: &str| -> rusqlite::Result<u64> {
                    let n = c.execute(
                        &format!("DELETE FROM {table} WHERE created_at <= ?1"),
                        params![cutoff],
                    )?;
                    Ok(n as u64)
                };
                Ok(Pruned {
                    artifacts: old("artifacts")?,
                    findings: old("findings")?,
                    repo_rule: old("repo_rule")?,
                })
            })
            .unwrap_or_default();
        tracing::info!(days, total = pruned.total(), "cache pruned by age");
        pruned
    }

    /// Row counts per table (zeros and `null = true` for the null cache).
    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    pub fn stats(&self) -> CacheStats {
        self.with("stats", |c| {
            let (artifacts, findings, repo_rule, artifact_bytes): (i64, i64, i64, i64) = c
                .query_row(
                    "SELECT (SELECT COUNT(*) FROM artifacts), (SELECT COUNT(*) FROM findings), \
                     (SELECT COUNT(*) FROM repo_rule), \
                     (SELECT COALESCE(SUM(length(bytes)), 0) FROM artifacts)",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )?;
            // COUNT(*) and a sum of lengths are never negative.
            let n = |v: i64| u64::try_from(v).unwrap_or(0);
            Ok(CacheStats {
                null: false,
                artifacts: n(artifacts),
                findings: n(findings),
                repo_rule: n(repo_rule),
                artifact_bytes: n(artifact_bytes),
            })
        })
        .unwrap_or(CacheStats {
            null: true,
            ..CacheStats::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fkey() -> FindingsKey {
        FindingsKey {
            file_digest: "d".into(),
            rule_id: "R1".into(),
            rule_version: 1,
            side_input_digest: "s".into(),
        }
    }

    // frob:tests exe_digest
    // frob:ticket 01M4GS7C37A8JVNEBMJEWJGM32
    // frob:ticket 01MA5CGVGNNG1WDRHDFT5HJ9QA
    #[test]
    fn stats_report_the_artifact_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        assert_eq!(cache.stats().artifact_bytes, 0);
        let key = ArtifactKey {
            content_digest: "d".into(),
            producer_identity: "p".into(),
        };
        cache.put_artifact(&key, &[7_u8; 123]);
        assert_eq!(cache.stats().artifact_bytes, 123);
    }

    #[test]
    fn engine_is_build_independent_unless_strict() {
        let lax = engine_string("1.2.3", None);
        assert_eq!(lax, "gob-cache/1.2.3");
        // Two builds with different bytes share the lax engine and split the strict one.
        assert_ne!(
            engine_string("1.2.3", Some("aa")),
            engine_string("1.2.3", Some("bb"))
        );
        assert_ne!(lax, engine_string("1.2.4", None));
        // The lax default is what an unconfigured process uses.
        if std::env::var_os(EXE_IDENTITY_ENV).is_none() {
            assert_eq!(
                default_engine(),
                engine_string(env!("CARGO_PKG_VERSION"), None)
            );
        }
    }

    #[test]
    fn exe_digest_follows_content_not_path_or_mtime() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        std::fs::write(&a, b"build one").unwrap();
        let first = exe_digest(&a).unwrap();
        // Same bytes at a new path written later (new mtime): same build identity.
        std::fs::copy(&a, &b).unwrap();
        std::fs::File::options()
            .write(true)
            .open(&b)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + Duration::from_secs(1_000_000_000))
            .unwrap();
        assert_eq!(exe_digest(&b).unwrap(), first);
        // Different bytes, even of the same length: a different build.
        std::fs::write(&b, b"build two").unwrap();
        assert_ne!(exe_digest(&b).unwrap(), first);
        assert!(exe_digest(&dir.path().join("missing")).is_err());
    }

    #[test]
    fn findings_miss_when_any_key_part_changes() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        assert!(!cache.is_null());
        let k = fkey();
        cache.put_findings(&k, b"payload");
        assert_eq!(cache.get_findings(&k).as_deref(), Some(&b"payload"[..]));
        let variants = [
            FindingsKey {
                file_digest: "d2".into(),
                ..k.clone()
            },
            FindingsKey {
                rule_id: "R2".into(),
                ..k.clone()
            },
            FindingsKey {
                rule_version: 2,
                ..k.clone()
            },
            FindingsKey {
                side_input_digest: "s2".into(),
                ..k.clone()
            },
        ];
        for v in variants {
            assert!(cache.get_findings(&v).is_none(), "{v:?}");
        }
    }

    // frob:tests crates/gob-cache/src/lib.rs::Cache.prune
    #[test]
    fn prune_drops_other_engines_rows_and_all_drops_everything() {
        let dir = tempfile::tempdir().unwrap();
        let old = Cache::open(dir.path()).with_engine("old");
        let new = Cache::open(dir.path()).with_engine("new");
        old.put_findings(&fkey(), b"a");
        old.put_repo_rule("g", "R", b"b");
        new.put_findings(&fkey(), b"c");
        new.put_artifact(
            &ArtifactKey {
                content_digest: "c".into(),
                producer_identity: "p".into(),
            },
            b"x",
        );
        let stale = new.prune(false);
        assert_eq!(
            (stale.findings, stale.repo_rule, stale.artifacts),
            (1, 1, 0)
        );
        assert_eq!(new.get_findings(&fkey()).as_deref(), Some(&b"c"[..]));
        let all = new.prune(true);
        assert_eq!((all.findings, all.artifacts), (1, 1));
        assert_eq!(new.stats().findings, 0);
        assert_eq!(Cache::null().prune(true), Pruned::default());
    }

    // frob:ticket 01MA4SS904F5QZ6DRCWEV5XSD7
    // frob:tests crates/gob-cache/src/lib.rs::Cache.evict_artifacts_over
    #[test]
    fn eviction_drops_the_oldest_artifacts_until_the_cap_fits() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        let key = |d: &str| ArtifactKey {
            content_digest: d.into(),
            producer_identity: "p".into(),
        };
        for d in ["a", "b", "c"] {
            cache.put_artifact(&key(d), &[0_u8; 100]);
            cache.with("age", |c| {
                c.execute(
                    "UPDATE artifacts SET created_at = ?1 WHERE key LIKE ?2",
                    params![i64::from(d.as_bytes()[0]), format!("{d}:%")],
                )
            });
        }
        assert_eq!(cache.evict_artifacts_over(300), 0);
        assert_eq!(cache.evict_artifacts_over(250), 1);
        assert!(cache.get_artifact(&key("a")).is_none(), "oldest goes first");
        assert!(cache.get_artifact(&key("b")).is_some());
        assert_eq!(cache.evict_artifacts_over(0), 2);
        assert_eq!(cache.stats().artifacts, 0);
        assert_eq!(Cache::null().evict_artifacts_over(0), 0);
    }

    // frob:tests crates/gob-cache/src/lib.rs::Cache.prune_older_than
    #[test]
    fn prune_older_than_zero_days_drops_every_row() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        cache.put_findings(&fkey(), b"a");
        cache.put_repo_rule("g", "R", b"b");
        let gone = cache.prune_older_than(0);
        assert_eq!((gone.findings, gone.repo_rule), (1, 1));
        assert_eq!(cache.stats().findings, 0);
    }

    // frob:tests crates/gob-cache/src/lib.rs::Cache.prune_older_than
    #[test]
    fn prune_older_than_reaches_undated_rows_whatever_the_age() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        cache.put_findings(&fkey(), b"a");
        let undated = cache.with("undate", |c| {
            c.execute("UPDATE findings SET created_at = 0", [])
        });
        assert_eq!(undated, Some(1));
        assert_eq!(cache.prune_older_than(u64::MAX).findings, 1);
    }

    // frob:tests crates/gob-cache/src/lib.rs::Cache.prune_older_than
    #[test]
    fn prune_older_than_keeps_rows_newer_than_the_cutoff() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        cache.put_findings(&fkey(), b"a");
        assert_eq!(cache.prune_older_than(1), Pruned::default());
        assert_eq!(cache.stats().findings, 1);
        assert_eq!(Cache::null().prune_older_than(0), Pruned::default());
    }

    #[test]
    fn artifacts_and_repo_rules_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        let k = ArtifactKey {
            content_digest: "c".into(),
            producer_identity: "p1".into(),
        };
        cache.put_artifact(&k, b"ast");
        assert_eq!(cache.get_artifact(&k).as_deref(), Some(&b"ast"[..]));
        let other = ArtifactKey {
            producer_identity: "p2".into(),
            ..k.clone()
        };
        assert!(cache.get_artifact(&other).is_none());
        cache.put_repo_rule("g", "R", b"x");
        assert!(cache.get_repo_rule("g", "R").is_some());
        assert!(cache.get_repo_rule("g2", "R").is_none());
        let s = cache.stats();
        assert_eq!(
            (s.null, s.artifacts, s.findings, s.repo_rule),
            (false, 1, 0, 1)
        );
    }

    #[test]
    fn engines_never_share_findings_or_repo_rules() {
        let dir = tempfile::tempdir().unwrap();
        let a = Cache::open(dir.path()).with_engine("engine-a");
        a.put_findings(&fkey(), b"from-a");
        a.put_repo_rule("g", "R", b"from-a");
        let b = Cache::open(dir.path()).with_engine("engine-b");
        assert!(b.get_findings(&fkey()).is_none());
        assert!(b.get_repo_rule("g", "R").is_none());
        b.put_findings(&fkey(), b"from-b");
        b.put_repo_rule("g", "R", b"from-b");
        // The same fingerprint still hits, and each engine sees its own result.
        let a2 = Cache::open(dir.path()).with_engine("engine-a");
        assert_eq!(a2.get_findings(&fkey()).as_deref(), Some(&b"from-a"[..]));
        assert_eq!(a2.get_repo_rule("g", "R").as_deref(), Some(&b"from-a"[..]));
        assert_eq!(b.get_findings(&fkey()).as_deref(), Some(&b"from-b"[..]));
        assert_eq!(b.get_repo_rule("g", "R").as_deref(), Some(&b"from-b"[..]));
    }

    #[test]
    fn persists_across_reopen() {
        let dir = tempfile::tempdir().unwrap();
        Cache::open(dir.path()).put_findings(&fkey(), b"p");
        assert!(Cache::open(dir.path()).get_findings(&fkey()).is_some());
    }

    #[test]
    fn null_cache_when_dir_is_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("not-a-dir");
        std::fs::write(&file, "x").unwrap();
        let cache = Cache::open(&file);
        assert!(cache.is_null());
        cache.put_findings(&fkey(), b"p");
        assert!(cache.get_findings(&fkey()).is_none());
        assert!(cache.stats().null);
    }

    #[test]
    fn migrates_from_empty_db() {
        let dir = tempfile::tempdir().unwrap();
        // An existing but empty database file (no tables at all).
        Connection::open(dir.path().join(DB_FILE)).unwrap();
        let cache = Cache::open(dir.path());
        assert!(!cache.is_null());
        cache.put_repo_rule("g", "R", b"x");
        let v: i64 = cache
            .with("v", |c| {
                c.query_row("SELECT MAX(version) FROM schema_version", [], |r| r.get(0))
            })
            .unwrap();
        assert_eq!(usize::try_from(v).unwrap(), MIGRATIONS.len());
    }

    // frob:ticket 01M3ZX7TWB2H5WHD27FH2DAC49
    // frob:tests crates/gob-cache/src/lib.rs::Cache.get_findings
    // frob:tests crates/gob-cache/src/lib.rs::Cache.put_artifact
    // frob:tests crates/gob-cache/src/lib.rs::Cache.stats
    #[test]
    fn a_row_with_a_wrong_or_missing_mac_is_discarded() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        cache.put_findings(&fkey(), b"good");
        assert_eq!(cache.get_findings(&fkey()).as_deref(), Some(&b"good"[..]));
        // Tampered payload under the old MAC.
        cache
            .with("t", |c| {
                c.execute("UPDATE findings SET payload = x'00'", [])
            })
            .unwrap();
        assert!(cache.get_findings(&fkey()).is_none());
        assert_eq!(cache.stats().findings, 0, "the bad row is deleted");
        // A planted row with no MAC at all.
        cache
            .with("t", |c| {
                c.execute(
                    "INSERT INTO findings VALUES ('d','R1',1,?1,x'01',NULL,0)",
                    [scoped(cache.engine(), "s")],
                )
            })
            .unwrap();
        assert!(cache.get_findings(&fkey()).is_none());
        cache.put_artifact(
            &ArtifactKey {
                content_digest: "c".into(),
                producer_identity: "p".into(),
            },
            b"a",
        );
        cache
            .with("t", |c| c.execute("UPDATE artifacts SET bytes = x'02'", []))
            .unwrap();
        let k = ArtifactKey {
            content_digest: "c".into(),
            producer_identity: "p".into(),
        };
        assert!(cache.get_artifact(&k).is_none());
        cache.put_repo_rule("g", "R", b"x");
        cache
            .with("t", |c| {
                c.execute("UPDATE repo_rule SET payload = x'03'", [])
            })
            .unwrap();
        assert!(cache.get_repo_rule("g", "R").is_none());
    }

    // frob:ticket 01M3ZX7TWB2H5WHD27FH2DAC49
    // frob:tests crates/gob-cache/src/lib.rs::Cache.get_artifact
    #[test]
    fn a_peers_valid_row_survives_a_discard_decided_on_the_stale_one() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        let k = ArtifactKey {
            content_digest: "c".into(),
            producer_identity: "p".into(),
        };
        // This reader saw a row with no MAC, then a peer replaced it with a valid one.
        cache.put_artifact(&k, b"peer");
        cache.discard_unverified("artifacts", DELETE_ARTIFACT, &[&k.row_key()], None);
        assert_eq!(cache.get_artifact(&k).as_deref(), Some(&b"peer"[..]));
    }

    // frob:tests crates/gob-cache/src/lib.rs::Cache.engine
    #[test]
    fn engine_accessor_returns_the_fingerprint() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        assert!(cache.engine().starts_with("gob-cache/"));
    }

    fn aged_small_rows(cache: &Cache, n: usize) {
        for i in 0..n {
            let k = FindingsKey {
                file_digest: format!("f{i}"),
                ..fkey()
            };
            cache.put_findings(&k, b"p");
            cache.put_repo_rule(&format!("g{i}"), "R", b"p");
        }
        cache.with("age", |c| {
            c.execute("UPDATE findings SET created_at = rowid", [])?;
            c.execute("UPDATE repo_rule SET created_at = rowid", [])
        });
    }

    // frob:ticket 01MA545JD6NAMJENFNB0Y3M9M5
    // frob:tests crates/gob-cache/src/lib.rs::Cache.evict_small_over
    #[test]
    fn small_tables_evict_by_row_cap_and_by_age() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        aged_small_rows(&cache, 10);
        // Row cap keeps the newest 4 of each table; zero disables the bound.
        assert_eq!(cache.evict_small_over(0, 0), 0);
        assert_eq!(cache.evict_small_over(4, 0), 12);
        let s = cache.stats();
        assert_eq!((s.findings, s.repo_rule), (4, 4));
        let kept = FindingsKey {
            file_digest: "f9".into(),
            ..fkey()
        };
        assert!(cache.get_findings(&kept).is_some(), "newest survives");
        // Rows are dated 1..=10 and the clock is far past that: an age bound drops them all.
        assert_eq!(cache.evict_small_over(0, 1), 8);
        assert_eq!(cache.stats().findings, 0);
        assert_eq!(Cache::null().evict_small_over(1, 1), 0);
    }

    // frob:ticket 01MA545JD6NAMJENFNB0Y3M9M5
    // frob:tests crates/gob-cache/src/lib.rs::Cache.vacuum_if_reclaimable
    #[test]
    fn vacuum_shrinks_the_file_after_eviction_and_skips_when_not_worth_it() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        for i in 0..40 {
            cache.put_artifact(
                &ArtifactKey {
                    content_digest: format!("c{i}"),
                    producer_identity: "p".into(),
                },
                &vec![7_u8; 100_000],
            );
        }
        let before = cache.db_bytes();
        // Nothing free yet: no vacuum.
        assert!(!cache.vacuum_if_reclaimable(0, 10));
        let bounds = Bounds {
            artifact_bytes: 100_000,
            small_rows: 0,
            small_age_days: 0,
        };
        assert_eq!(cache.enforce_bounds(bounds), 39);
        // enforce_bounds uses the 16 MiB floor, so the 3.9 MB freed is not vacuumed.
        assert_eq!(cache.db_bytes(), before);
        assert!(!cache.vacuum_if_reclaimable(VACUUM_MIN_FREE_BYTES, 25));
        assert!(cache.vacuum_if_reclaimable(1, 25));
        assert!(
            cache.db_bytes() < before / 4,
            "{} vs {before}",
            cache.db_bytes()
        );
        let on_disk = std::fs::metadata(dir.path().join(DB_FILE)).unwrap().len();
        assert!(on_disk < before / 4, "{on_disk} vs {before}");
        assert!(!Cache::null().vacuum_if_reclaimable(0, 0));
    }

    // frob:ticket 01MA545JD6NAMJENFNB0Y3M9M5
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    #[test]
    fn vacuum_skips_while_a_peer_holds_the_database_and_opens_never_fail() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path());
        for i in 0..20 {
            cache.put_artifact(
                &ArtifactKey {
                    content_digest: format!("c{i}"),
                    producer_identity: "p".into(),
                },
                &vec![7_u8; 100_000],
            );
        }
        cache.evict_artifacts_over(0);
        // A peer connection holds the write lock.
        let peer = Connection::open(dir.path().join(DB_FILE)).unwrap();
        peer.execute_batch("BEGIN IMMEDIATE;").unwrap();
        // The vacuum runs with a zero busy timeout, so a held lock is a refusal, not a wait.
        assert!(!cache.vacuum_if_reclaimable(1, 1), "fails closed");
        peer.execute_batch("COMMIT;").unwrap();
        drop(peer);
        // Concurrent opens each enforcing bounds all get a live cache.
        let path = dir.path().to_owned();
        let handles: Vec<_> = (0..6)
            .map(|_| {
                let p = path.clone();
                std::thread::spawn(move || {
                    let c = Cache::open(&p);
                    c.enforce_bounds(Bounds {
                        artifact_bytes: 1,
                        small_rows: 1,
                        small_age_days: 1,
                    });
                    c.is_null()
                })
            })
            .collect();
        for h in handles {
            assert!(!h.join().unwrap(), "open must survive concurrent eviction");
        }
    }
}
