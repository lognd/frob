//! The `[lease]` config table: TTL, lock wait and shared files.

use std::path::Path;

use gob_config::{ConfigError, ConfigTable};

/// The product whose `frob.toml` carries the table.
const PRODUCT: &str = "frob";

/// The well-known generated lockfiles exempt from overlap when `[lease] shared_files` is unset (frob:ticket 01M418TM2GZ24YPQE7ECTKE1J4).
pub const LOCKFILES: [&str; 10] = [
    "Cargo.lock",
    "uv.lock",
    "poetry.lock",
    "package-lock.json",
    "pnpm-lock.yaml",
    "yarn.lock",
    "go.sum",
    "Gemfile.lock",
    "composer.lock",
    "flake.lock",
];

/// The default of `[lease] shared_files`: `**/<lockfile>` for each of [`LOCKFILES`], so any directory matches.
#[must_use]
pub fn default_shared_files() -> Vec<String> {
    LOCKFILES.iter().map(|n| format!("**/{n}")).collect()
}

/// The default of `[lease] generated_files`: the outputs of `gen all` (reference pages and schemas), which every ticket regenerates and a rebase re-derives.
// frob:ticket 01M4GPWWWZFCHYMKYNKB3S3XGJ
#[must_use]
pub fn default_generated_files() -> Vec<String> {
    vec!["docs/reference/**".to_owned(), "docs/schemas/**".to_owned()]
}

/// True when `path` matches the default shared-file patterns (the very ones [`default_shared_files`] returns).
#[must_use]
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
pub fn is_lockfile(path: &str) -> bool {
    default_shared_set().is_match(path)
}

/// The compiled default shared-file patterns, built once.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn default_shared_set() -> &'static gob_walk::PatternSet {
    static SET: std::sync::OnceLock<gob_walk::PatternSet> = std::sync::OnceLock::new();
    SET.get_or_init(|| {
        crate::overlap::glob_set(&default_shared_files())
            .unwrap_or_else(|e| unreachable!("default lockfile patterns are valid globs: {e}"))
    })
}

/// True when every file in an overlap description (`a, b` or `a and b`) is a lockfile.
#[must_use]
pub fn overlap_is_lockfiles(overlap: &str) -> bool {
    let mut parts = overlap
        .split(", ")
        .flat_map(|p| p.split(" and "))
        .peekable();
    parts.peek().is_some() && parts.all(|p| is_lockfile(p.trim()))
}

// frob:ticket 01M4H6M6DYW002R049JG7AD7YA
/// Knobs of the lease store (tickets.md section 3, decision D26).
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "lease", materialize)]
pub struct LeaseConfig {
    /// Seconds a lease stays live after its last renewal (default two hours).
    #[config(default = 7200)]
    pub ttl_secs: u64,
    /// Milliseconds to wait for the lease lock before refusing with a timeout.
    #[config(default = 5000)]
    pub lock_timeout_ms: u64,
    // frob:ticket 01M41ZRNYEWRY4V2MXT3WMXBBJ
    /// Seconds a queued `work --wait` waiter may go without a heartbeat before it is dropped.
    #[config(default = 60)]
    pub waiter_ttl_secs: u64,
    /// Append-shared files exempt from overlap checks; unset means the well-known lockfiles (`Cargo.lock`, `uv.lock`, ...), an explicit list (even `[]`) replaces them.
    #[config(default = default_shared_files())]
    pub shared_files: Vec<String>,
    /// Generated outputs exempt from overlap checks like `shared_files`, so a broad docs lease does not block a ticket that regenerates them; unset means the reference pages and schemas, an explicit list (even `[]`) replaces them.
    // frob:ticket 01M4GPWWWZFCHYMKYNKB3S3XGJ
    #[config(default = default_generated_files())]
    pub generated_files: Vec<String>,
}

impl LeaseConfig {
    /// Load `[lease]` from `<root>/frob.toml` (a missing file means defaults).
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable file, bad TOML, unknown key or mistyped value.
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        Ok(gob_config::load::<Self>(root, PRODUCT)?.value)
    }

    /// Like [`LeaseConfig::load`], but `[lease]` comes from `<rev>:frob.toml` when that blob exists, so a branch cut before a knob changed enforces the current value; a missing blob or unreadable `rev` keeps the file in `root`.
    ///
    /// # Errors
    ///
    /// The [`ConfigError`] for an unreadable or invalid file in `root` or an invalid blob at `rev`.
    // frob:ticket 01M4GWKEMB266C6GTFEP4R3G7W
    pub fn load_repo_wide(root: &Path, rev: &str) -> Result<Self, ConfigError> {
        match gob_git::Repo::discover(root) {
            Ok(repo) => Self::load_repo_wide_in(&repo, root, rev),
            Err(_) => Self::load(root),
        }
    }

    /// [`LeaseConfig::load_repo_wide`] on an already-open `repo` rooted at `root`.
    ///
    /// # Errors
    ///
    /// As [`LeaseConfig::load_repo_wide`].
    // frob:ticket 01M4CTE7T75F9XM8XN1R1VFD4X
    pub fn load_repo_wide_in(
        repo: &gob_git::Repo,
        root: &Path,
        rev: &str,
    ) -> Result<Self, ConfigError> {
        let local = Self::load(root)?;
        let text = match repo.read_blob_at_capped(rev, "frob.toml", gob_fs::MAX_CONFIG_BYTES) {
            Ok(blob) => blob.and_then(|b| String::from_utf8(b).ok()),
            Err(e) => {
                tracing::debug!(rev, error = %e, "base-ref frob.toml unavailable; using the worktree copy");
                None
            }
        };
        let Some(text) = text else { return Ok(local) };
        Ok(gob_config::load_str::<Self>(&text, Path::new(rev))?.value)
    }
}
