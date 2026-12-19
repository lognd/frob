//! Repository discovery and the gix-backed read APIs.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use gix::bstr::ByteSlice;
use gob_exec::{Limits, Runner};
use tracing::{debug, info};

use crate::{GitError, Oid};

/// Where `HEAD` points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    /// Short branch name, or `None` when detached.
    pub branch: Option<String>,
    /// The commit `HEAD` resolves to, or `None` on an unborn branch.
    pub oid: Option<Oid>,
}

/// One entry of [`Repo::list_worktrees`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeInfo {
    /// Worktree root directory.
    pub path: PathBuf,
    /// Short branch name checked out there, or `None` when detached or unborn.
    pub branch: Option<String>,
}

/// An open repository: one `gix` handle plus the runner used for spawn fallbacks.
///
/// Cloning is cheap and opens nothing: it shares the handle's object database and runner.
#[derive(Clone)]
pub struct Repo {
    pub(crate) gix: gix::Repository,
    pub(crate) runner: Arc<Runner>,
}

impl std::fmt::Debug for Repo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Repo")
            .field("git_dir", &self.gix.git_dir())
            .finish_non_exhaustive()
    }
}

/// Decoded-object cache size for every opened handle (trees and commits re-read by ledger walks).
/// The default most a blob or worktree file is read into memory by the entry points that take no cap
/// (256 MiB); the `_capped` variants take the caller's own limit.
pub const MAX_READ_BYTES: u64 = 256 * 1024 * 1024;

/// The most one [`Repo::read_blobs_capped`] batch reads in total, however small each blob is.
pub const MAX_BATCH_READ_BYTES: u64 = 1024 * 1024 * 1024;

const OBJECT_CACHE_BYTES: usize = 64 * 1024 * 1024;

pub(crate) fn rev_err(spec: &str, e: impl std::fmt::Display) -> GitError {
    GitError::Rev {
        spec: spec.to_owned(),
        detail: e.to_string(),
    }
}

pub(crate) fn odb_err(e: impl std::fmt::Display) -> GitError {
    GitError::Odb(e.to_string())
}

/// Batches smaller than this are read on the calling thread; thread start-up would cost more.
const PARALLEL_MIN_BLOBS: usize = 1024;
/// Upper bound on reader threads, so a many-core host does not oversubscribe the disk cache.
const MAX_READ_THREADS: usize = 8;

/// Refuse the blob `oid` when its header says it is larger than `cap`, before any of it is
/// inflated; the header size is returned so a batch can total it without a second lookup.
fn check_blob_cap(gix: &gix::Repository, oid: &Oid, cap: u64) -> Result<u64, GitError> {
    let size = gix.find_header(*oid).map_err(odb_err)?.size();
    if size > cap {
        return Err(GitError::BlobTooLarge {
            oid: oid.to_string(),
            size,
            cap,
        });
    }
    Ok(size)
}

/// Charge `size` bytes of the blob `oid` against the batch's shared `spent` total, refusing it
/// once the running total would pass `budget` (the error reports the total as `size`).
// frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
fn charge_budget(spent: &AtomicU64, oid: &Oid, size: u64, budget: u64) -> Result<(), GitError> {
    let total = spent
        .fetch_add(size, Ordering::Relaxed)
        .saturating_add(size);
    if total > budget {
        return Err(GitError::BlobTooLarge {
            oid: oid.to_string(),
            size: total,
            cap: budget,
        });
    }
    Ok(())
}

/// Read `oids` in order from `gix` with one reused scratch buffer, refusing any blob over `cap`.
// frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
fn read_blob_run(
    gix: &gix::Repository,
    oids: &[Oid],
    cap: u64,
    spent: &AtomicU64,
    budget: u64,
) -> Result<Vec<Vec<u8>>, GitError> {
    use gix::prelude::FindExt;
    let mut scratch = Vec::new();
    let mut out = Vec::with_capacity(oids.len());
    for oid in oids {
        let size = check_blob_cap(gix, oid, cap)?;
        charge_budget(spent, oid, size, budget)?;
        let data = gix.objects.find(oid, &mut scratch).map_err(odb_err)?;
        if data.kind != gix::object::Kind::Blob {
            return Err(odb_err(format!(
                "object {oid} is a {}, not a blob",
                data.kind
            )));
        }
        out.push(data.data.to_vec());
    }
    Ok(out)
}

impl Repo {
    /// Open the repository containing `cwd`, including from a linked worktree.
    ///
    /// # Errors
    /// [`GitError::Discover`] when `cwd` is not inside a repository.
    pub fn discover(cwd: impl AsRef<Path>) -> Result<Self, GitError> {
        let cwd = cwd.as_ref();
        let gix = gix::discover(cwd).map_err(|e| GitError::Discover {
            path: cwd.to_path_buf(),
            detail: e.to_string(),
        })?;
        debug!(git_dir = ?gix.git_dir(), "repository discovered");
        Ok(Self::from_gix(gix))
    }

    /// Initialise a new non-bare repository at `path` and open it.
    ///
    /// # Errors
    /// [`GitError::Odb`] when git refuses to initialise the directory.
    pub fn init(path: impl AsRef<Path>) -> Result<Self, GitError> {
        let gix = gix::init(path.as_ref()).map_err(odb_err)?;
        info!(path = ?path.as_ref(), "repository initialised");
        Ok(Self::from_gix(gix))
    }

    fn from_gix(mut gix: gix::Repository) -> Self {
        // Ledger walks re-read the same trees and loose objects; cache decoded objects.
        gix.object_cache_size_if_unset(OBJECT_CACHE_BYTES);
        Self {
            gix,
            runner: Arc::new(Runner::new(Limits::default())),
        }
    }

    /// Open a handle with its own index cache.
    ///
    /// gix shares one index snapshot across clones and revalidates it by index
    /// mtime alone, so rapid successive index rewrites (as `commit_paths`
    /// does) can leave it stale; index readers must not use the shared one.
    pub(crate) fn fresh_gix(&self) -> Result<gix::Repository, GitError> {
        let path = self.gix.workdir().unwrap_or_else(|| self.gix.git_dir());
        gix::open(path).map_err(odb_err)
    }

    /// Use `runner` (shared with the rest of the process) for spawn fallbacks.
    #[must_use]
    pub fn with_runner(mut self, runner: Arc<Runner>) -> Self {
        self.runner = runner;
        self
    }

    /// The runner spawn fallbacks go through.
    pub fn runner(&self) -> &Runner {
        &self.runner
    }

    /// The worktree root of this checkout; `None` for a bare repository.
    pub fn work_dir(&self) -> Option<&Path> {
        self.gix.workdir()
    }

    /// The git dir of this checkout (`.git`, or `.git/worktrees/<id>` when linked).
    pub fn git_dir(&self) -> &Path {
        self.gix.git_dir()
    }

    /// The common git dir shared by all worktrees.
    pub fn common_dir(&self) -> &Path {
        self.gix.common_dir()
    }

    /// True when this checkout is a linked worktree rather than the main one.
    pub fn is_linked_worktree(&self) -> bool {
        self.gix.git_dir() != self.gix.common_dir()
    }

    /// Where `HEAD` points.
    ///
    /// # Errors
    /// [`GitError::Ref`] when `HEAD` cannot be read.
    pub fn head(&self) -> Result<Head, GitError> {
        let head = self.gix.head().map_err(|e| GitError::Ref(e.to_string()))?;
        let branch = head
            .referent_name()
            .map(|n| n.shorten().to_str_lossy().into_owned());
        let oid = head.id().map(gix::Id::detach);
        Ok(Head { branch, oid })
    }

    /// The short name of the checked-out branch, or `None` when detached.
    ///
    /// # Errors
    /// [`GitError::Ref`] when `HEAD` cannot be read.
    pub fn current_branch(&self) -> Result<Option<String>, GitError> {
        Ok(self.head()?.branch)
    }

    /// Resolve `spec` (ref, oid, `rev^`, ...) to a commit or object id.
    ///
    /// # Errors
    /// [`GitError::Rev`] when the spec does not resolve.
    pub fn rev_parse(&self, spec: &str) -> Result<Oid, GitError> {
        let id = self
            .gix
            .rev_parse_single(spec)
            .map_err(|e| rev_err(spec, e))?;
        Ok(id.detach())
    }

    /// The best common ancestor of `a` and `b`, or `None` when unrelated.
    ///
    /// # Errors
    /// [`GitError::Rev`] when either spec does not resolve.
    pub fn merge_base(&self, a: &str, b: &str) -> Result<Option<Oid>, GitError> {
        let (ia, ib) = (self.rev_parse(a)?, self.rev_parse(b)?);
        match self.gix.merge_base(ia, ib) {
            Ok(id) => Ok(Some(id.detach())),
            Err(gix::repository::merge_base::Error::NotFound { .. }) => Ok(None),
            Err(e) => Err(rev_err(&format!("{a}...{b}"), e)),
        }
    }

    /// Which of `tips` are NOT reachable from `base`, from one hidden-set walk instead of a `merge_base` per tip.
    ///
    /// # Errors
    /// [`GitError::Odb`] on a read failure.
    // frob:ticket 01M9Q0TS5V9HJX1KY3CSDHQA04
    pub fn tips_not_reachable_from(
        &self,
        tips: &[Oid],
        base: Oid,
    ) -> Result<std::collections::HashSet<Oid>, GitError> {
        if tips.is_empty() {
            return Ok(std::collections::HashSet::new());
        }
        let walk = self
            .gix
            .rev_walk(tips.iter().copied())
            .with_hidden([base])
            .all()
            .map_err(odb_err)?;
        let wanted: std::collections::HashSet<Oid> = tips.iter().copied().collect();
        let mut out = std::collections::HashSet::new();
        for info in walk {
            let id = info.map_err(odb_err)?.id;
            if wanted.contains(&id) {
                out.insert(id);
                if out.len() == wanted.len() {
                    break;
                }
            }
        }
        debug!(
            tips = tips.len(),
            unreachable = out.len(),
            "tips checked against base"
        );
        Ok(out)
    }

    /// Commits reachable from `tip` but not from `base`, newest first, at most `limit`, with their subject lines.
    ///
    /// # Errors
    /// [`GitError::Rev`] when either spec does not resolve, [`GitError::Odb`] on a read failure.
    pub fn commits_not_in(
        &self,
        tip: &str,
        base: &str,
        limit: usize,
    ) -> Result<Vec<(Oid, String)>, GitError> {
        let (tip_id, base_id) = (self.rev_parse(tip)?, self.rev_parse(base)?);
        let walk = self
            .gix
            .rev_walk([tip_id])
            .with_hidden([base_id])
            .all()
            .map_err(odb_err)?;
        let mut out = Vec::new();
        for info in walk.take(limit) {
            let info = info.map_err(odb_err)?;
            let commit = self.gix.find_commit(info.id).map_err(odb_err)?;
            let subject = commit
                .message_raw_sloppy()
                .lines()
                .next()
                .unwrap_or_default()
                .to_str_lossy()
                .into_owned();
            out.push((info.id, subject));
        }
        debug!(tip, base, count = out.len(), "commits not in base listed");
        Ok(out)
    }

    /// The contents of `path` at `rev`, or `None` when absent there.
    ///
    /// # Errors
    /// [`GitError::Rev`] when `rev` does not resolve; [`GitError::Odb`] on read failure;
    /// [`GitError::BlobTooLarge`] past [`MAX_READ_BYTES`].
    // frob:ticket 01M91GHTHD2TSJ533YXS83PNXB
    pub fn read_blob_at(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, GitError> {
        self.read_blob_at_capped(rev, path, MAX_READ_BYTES)
    }

    /// [`Self::read_blob_at`], refusing a blob larger than `cap` bytes before inflating it.
    ///
    /// # Errors
    /// As [`Self::read_blob_at`], plus [`GitError::BlobTooLarge`] when the blob exceeds `cap`.
    pub fn read_blob_at_capped(
        &self,
        rev: &str,
        path: &str,
        cap: u64,
    ) -> Result<Option<Vec<u8>>, GitError> {
        let tree = self.tree_of(&self.rev_parse(rev)?)?;
        let entry = tree.lookup_entry_by_path(path).map_err(odb_err)?;
        let Some(entry) = entry else { return Ok(None) };
        if !entry.mode().is_blob() {
            return Ok(None);
        }
        check_blob_cap(&self.gix, &entry.object_id(), cap)?;
        let blob = self.gix.find_blob(entry.object_id()).map_err(odb_err)?;
        Ok(Some(blob.data.clone()))
    }

    /// Every blob below the tree `spec` names, as `(path relative to that tree, blob id)` sorted by path, from one tree walk.
    ///
    /// Read the contents with [`Self::read_blob`]; neither call re-resolves a revision or a path.
    ///
    /// # Errors
    /// [`GitError::Rev`] when `spec` does not resolve; [`GitError::Odb`] on read failure.
    pub fn blobs_at(&self, spec: &str) -> Result<Vec<(String, Oid)>, GitError> {
        let tree = self.tree_of(&self.rev_parse(spec)?)?;
        let blobs: Vec<(String, Oid)> = Self::flatten_tree(&tree)?
            .into_iter()
            .map(|(path, (oid, _))| (path, oid))
            .collect();
        debug!(spec, count = blobs.len(), "blobs listed by one tree walk");
        Ok(blobs)
    }

    /// The contents of the blob `oid`, with no tree lookup.
    ///
    /// # Errors
    /// [`GitError::Odb`] when the object is missing or not a blob; [`GitError::BlobTooLarge`] past
    /// [`MAX_READ_BYTES`].
    // frob:ticket 01M91GHTHD2TSJ533YXS83PNXB
    pub fn read_blob(&self, oid: &Oid) -> Result<Vec<u8>, GitError> {
        self.read_blob_capped(oid, MAX_READ_BYTES)
    }

    /// [`Self::read_blob`], refusing a blob larger than `cap` bytes before inflating it.
    ///
    /// # Errors
    /// As [`Self::read_blob`], plus [`GitError::BlobTooLarge`] when the blob exceeds `cap`.
    pub fn read_blob_capped(&self, oid: &Oid, cap: u64) -> Result<Vec<u8>, GitError> {
        check_blob_cap(&self.gix, oid, cap)?;
        let blob = self.gix.find_blob(*oid).map_err(odb_err)?;
        Ok(blob.data.clone())
    }

    /// The contents of every blob in `oids`, in the same order, identical to calling [`Self::read_blob`] per id.
    ///
    /// Each worker reuses one scratch buffer, so a blob costs one exact-size allocation instead of
    /// an object wrapper plus a copy, and large batches are inflated by several threads at once
    /// (inflate dominates a packed ledger read). This is the hot path of ledger reindex.
    ///
    /// # Errors
    /// [`GitError::Odb`] when any object is missing or not a blob, [`GitError::BlobTooLarge`] for one
    /// past [`MAX_READ_BYTES`]; nothing is returned partially.
    // frob:ticket 01M5JCT8CXN20B2GJHAE5JDHHC
    // frob:ticket 01M91GHTHD2TSJ533YXS83PNXB
    pub fn read_blobs(&self, oids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError> {
        self.read_blobs_capped(oids, MAX_READ_BYTES)
    }

    /// [`Self::read_blobs`], refusing any blob larger than `cap` bytes before inflating it.
    ///
    /// # Errors
    /// As [`Self::read_blobs`], plus [`GitError::BlobTooLarge`] when any blob exceeds `cap`.
    pub fn read_blobs_capped(&self, oids: &[Oid], cap: u64) -> Result<Vec<Vec<u8>>, GitError> {
        self.read_blobs_budgeted(oids, cap, MAX_BATCH_READ_BYTES)
    }

    /// [`Self::read_blobs_capped`] with an explicit `budget`: the blobs of one batch together may
    /// not exceed `budget` bytes (by header size, checked before inflating), however many there are.
    ///
    /// # Errors
    /// As [`Self::read_blobs_capped`], plus [`GitError::BlobTooLarge`] (reporting the running
    /// total as its size and `budget` as its cap) when the batch passes the budget.
    // frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
    pub fn read_blobs_budgeted(
        &self,
        oids: &[Oid],
        cap: u64,
        budget: u64,
    ) -> Result<Vec<Vec<u8>>, GitError> {
        let spent = AtomicU64::new(0);
        let workers = worker_count(
            oids.len(),
            std::thread::available_parallelism().map_or(1, std::num::NonZero::get),
        );
        if workers <= 1 {
            return read_blob_run(&self.gix, oids, cap, &spent, budget);
        }
        let shared = self.gix.clone().into_sync();
        let chunk = oids.len().div_ceil(workers);
        let parts: Vec<Result<Vec<Vec<u8>>, GitError>> = std::thread::scope(|scope| {
            let handles: Vec<_> = oids
                .chunks(chunk)
                .map(|part| {
                    let shared = &shared;
                    let spent = &spent;
                    scope.spawn(move || {
                        read_blob_run(&shared.to_thread_local(), part, cap, spent, budget)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
                .collect()
        });
        let mut out = Vec::with_capacity(oids.len());
        for part in parts {
            out.extend(part?);
        }
        debug!(
            count = out.len(),
            workers, "blobs read in one parallel batch"
        );
        Ok(out)
    }

    /// Peel a commit, tag or tree id to its tree.
    pub(crate) fn tree_of(&self, id: &Oid) -> Result<gix::Tree<'_>, GitError> {
        let obj = self.gix.find_object(*id).map_err(odb_err)?;
        obj.peel_to_tree().map_err(odb_err)
    }

    /// Every worktree (main first), with its checked-out branch.
    ///
    /// # Errors
    /// [`GitError::Io`] when the worktree list cannot be read.
    pub fn list_worktrees(&self) -> Result<Vec<WorktreeInfo>, GitError> {
        let info_of = |repo: &gix::Repository, path: PathBuf| WorktreeInfo {
            path,
            branch: repo.head().ok().and_then(|h| {
                h.referent_name()
                    .map(|n| n.shorten().to_str_lossy().into_owned())
            }),
        };
        let mut out = Vec::new();
        let main = self
            .gix
            .main_repo()
            .map_err(|e| GitError::Odb(e.to_string()))?;
        if let Some(w) = main.workdir() {
            out.push(info_of(&main, w.to_path_buf()));
        }
        for proxy in self
            .gix
            .worktrees()
            .map_err(|e| GitError::io("listing worktrees", e))?
        {
            let Ok(base) = proxy.base() else { continue };
            let Ok(repo) = proxy.into_repo_with_possibly_inaccessible_worktree() else {
                continue;
            };
            out.push(info_of(&repo, base));
        }
        debug!(count = out.len(), "worktrees listed");
        Ok(out)
    }

    /// The configured fetch URL of the remote `name`, or `None` when there is no such remote.
    pub fn remote_url(&self, name: &str) -> Option<String> {
        let key = format!("remote.{name}.url");
        let url = self
            .gix
            .config_snapshot()
            .string(&key)
            .map(|u| u.to_str_lossy().into_owned());
        debug!(remote = name, found = url.is_some(), "remote url read");
        url
    }

    // frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
    /// The value of config `key` (such as `user.name`) as git resolves it, or `None` when unset or empty.
    pub fn config_value(&self, key: &str) -> Option<String> {
        self.gix
            .config_snapshot()
            .string(key)
            .map(|v| v.to_str_lossy().into_owned())
            .filter(|v| !v.trim().is_empty())
    }

    /// The identity git would commit as, when both parts are known.
    ///
    /// Resolved the way git does: `GIT_AUTHOR_*` then `GIT_COMMITTER_*` from the environment, then
    /// `user.name` / `user.email` from config, and for the email also the `EMAIL` variable last.
    /// An empty variable counts as unset.
    // frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
    pub fn config_user(&self) -> Option<(String, String)> {
        let cfg = self.gix.config_snapshot();
        let conf = |key: &str| cfg.string(key).map(|v| v.to_str_lossy().into_owned());
        identity_with(
            |key| std::env::var(key).ok(),
            conf("user.name"),
            conf("user.email"),
        )
    }

    /// The repository's default branch (short name), detected the way a newcomer would expect.
    ///
    /// In order: the branch `refs/remotes/origin/HEAD` points at, then `init.defaultBranch` from
    /// config, then whichever of `main` and `master` exists locally; `None` when none applies.
    // frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
    pub fn default_branch(&self) -> Option<String> {
        let origin_head = self
            .gix
            .try_find_reference("refs/remotes/origin/HEAD")
            .ok()
            .flatten()
            .and_then(|r| match r.target() {
                gix::refs::TargetRef::Symbolic(name) => {
                    Some(name.as_bstr().to_str_lossy().into_owned())
                }
                gix::refs::TargetRef::Object(_) => None,
            });
        let init = self
            .gix
            .config_snapshot()
            .string("init.defaultBranch")
            .map(|v| v.to_str_lossy().into_owned());
        let found = pick_default_branch(origin_head.as_deref(), init.as_deref(), |b| {
            self.gix
                .try_find_reference(&format!("refs/heads/{b}"))
                .ok()
                .flatten()
                .is_some()
        });
        debug!(found = ?found, "default branch detected");
        found
    }
}

/// The default branch from `origin_head` (a full `refs/remotes/origin/<b>` name), else `init_default`, else `main` or `master` when `exists`.
// frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
pub(crate) fn pick_default_branch(
    origin_head: Option<&str>,
    init_default: Option<&str>,
    exists: impl Fn(&str) -> bool,
) -> Option<String> {
    if let Some(b) = origin_head
        .and_then(|h| h.strip_prefix("refs/remotes/origin/"))
        .filter(|b| !b.is_empty())
    {
        return Some(b.to_owned());
    }
    if let Some(b) = init_default.map(str::trim).filter(|b| !b.is_empty()) {
        return Some(b.to_owned());
    }
    ["main", "master"]
        .into_iter()
        .find(|b| exists(b))
        .map(str::to_owned)
}

/// How many threads read a batch of `blobs` on a host with `cores` cores: one below the parallel threshold, else the cores up to [`MAX_READ_THREADS`].
///
/// The deterministic half of "a batch is cheaper than per-blob reads": the tests assert this
/// choice instead of racing a clock.
// frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
pub(crate) fn worker_count(blobs: usize, cores: usize) -> usize {
    if blobs < PARALLEL_MIN_BLOBS {
        1
    } else {
        cores.clamp(1, MAX_READ_THREADS)
    }
}

/// The identity from `env` (`GIT_AUTHOR_*`, `GIT_COMMITTER_*`), else the configured `name` / `email`, else (email only) `EMAIL`.
// frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
fn identity_with(
    env: impl Fn(&str) -> Option<String>,
    name: Option<String>,
    email: Option<String>,
) -> Option<(String, String)> {
    let set = |keys: &[&str]| {
        keys.iter()
            .find_map(|k| env(k).filter(|v| !v.trim().is_empty()))
    };
    let name = set(&["GIT_AUTHOR_NAME", "GIT_COMMITTER_NAME"]).or(name)?;
    let email = set(&["GIT_AUTHOR_EMAIL", "GIT_COMMITTER_EMAIL"])
        .or(email)
        .or_else(|| set(&["EMAIL"]))?;
    Some((name, email))
}

#[cfg(test)]
mod default_branch_tests {
    use super::pick_default_branch;

    // frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
    // frob:tests crates/gob-git/src/read.rs::pick_default_branch
    #[test]
    fn origin_head_wins_then_init_default_then_main_or_master() {
        let none = |_: &str| false;
        assert_eq!(
            pick_default_branch(Some("refs/remotes/origin/trunk"), Some("master"), none).as_deref(),
            Some("trunk")
        );
        assert_eq!(
            pick_default_branch(None, Some("master"), |b| b == "main").as_deref(),
            Some("master")
        );
        assert_eq!(
            pick_default_branch(None, None, |b| b == "main").as_deref(),
            Some("main")
        );
        assert_eq!(
            pick_default_branch(None, Some("  "), |b| b == "master").as_deref(),
            Some("master")
        );
        assert_eq!(pick_default_branch(None, None, none), None);
    }

    // frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
    // frob:tests crates/gob-git/src/read.rs::Repo.default_branch
    #[test]
    fn origin_head_symref_is_read_from_the_repository() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = crate::Repo::init(dir.path()).expect("init");
        let remotes = repo.git_dir().join("refs/remotes/origin");
        std::fs::create_dir_all(&remotes).expect("mkdir");
        std::fs::write(remotes.join("HEAD"), "ref: refs/remotes/origin/trunk\n").expect("symref");
        drop(repo);
        let repo = crate::Repo::discover(dir.path()).expect("discover");
        assert_eq!(repo.default_branch().as_deref(), Some("trunk"));
    }
}

#[cfg(test)]
mod identity_tests {
    use super::{MAX_READ_THREADS, PARALLEL_MIN_BLOBS, identity_with, worker_count};
    use std::collections::BTreeMap;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> + use<> {
        let map: BTreeMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |k| map.get(k).cloned()
    }

    fn cfg(name: &str, email: &str) -> (Option<String>, Option<String>) {
        (Some(name.to_owned()), Some(email.to_owned()))
    }

    // frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
    // frob:tests crates/gob-git/src/read.rs::worker_count
    #[test]
    fn a_batch_past_the_threshold_is_read_by_several_threads_and_a_small_one_by_one() {
        assert_eq!(worker_count(PARALLEL_MIN_BLOBS - 1, 16), 1);
        assert_eq!(worker_count(PARALLEL_MIN_BLOBS, 1), 1);
        assert_eq!(worker_count(PARALLEL_MIN_BLOBS, 0), 1);
        assert_eq!(worker_count(PARALLEL_MIN_BLOBS, 2), 2);
        assert_eq!(worker_count(PARALLEL_MIN_BLOBS, 1024), MAX_READ_THREADS);
    }

    // frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
    // frob:tests crates/gob-git/src/read.rs::identity_with
    #[test]
    fn env_alone_is_an_identity() {
        let got = identity_with(
            env(&[("GIT_AUTHOR_NAME", "A"), ("GIT_AUTHOR_EMAIL", "a@x")]),
            None,
            None,
        );
        assert_eq!(got, Some(("A".into(), "a@x".into())));
    }

    // frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
    // frob:tests crates/gob-git/src/read.rs::identity_with
    #[test]
    fn config_alone_is_still_an_identity() {
        let (n, e) = cfg("C", "c@x");
        assert_eq!(
            identity_with(env(&[]), n, e),
            Some(("C".into(), "c@x".into()))
        );
    }

    // frob:ticket 01M96QZRZFV86E4CAGGVB1TGKD
    // frob:tests crates/gob-git/src/read.rs::identity_with
    #[test]
    fn no_env_and_no_config_is_no_identity() {
        assert_eq!(identity_with(env(&[]), None, None), None);
    }

    // frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
    // frob:tests crates/gob-git/src/read.rs::identity_with
    #[test]
    fn env_beats_config_author_beats_committer_and_empty_is_unset() {
        let (n, e) = cfg("C", "c@x");
        let got = identity_with(
            env(&[
                ("GIT_COMMITTER_NAME", "Cm"),
                ("GIT_COMMITTER_EMAIL", "cm@x"),
                ("GIT_AUTHOR_NAME", "Au"),
                ("GIT_AUTHOR_EMAIL", "  "),
            ]),
            n,
            e,
        );
        assert_eq!(got, Some(("Au".into(), "cm@x".into())));
    }

    // frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
    // frob:tests crates/gob-git/src/read.rs::identity_with
    #[test]
    fn the_email_variable_is_the_last_resort_for_the_email_only() {
        let got = identity_with(env(&[("EMAIL", "v@x")]), Some("N".into()), None);
        assert_eq!(got, Some(("N".into(), "v@x".into())));
        assert_eq!(identity_with(env(&[("EMAIL", "v@x")]), None, None), None);
    }

    // frob:ticket 01M96QZRZFV86E4CAGGVB1TGKD
    // frob:tests crates/gob-git/src/read.rs::identity_with
    #[test]
    fn config_beats_the_email_variable() {
        let (n, e) = cfg("C", "c@x");
        let got = identity_with(env(&[("EMAIL", "v@x")]), n, e);
        assert_eq!(got, Some(("C".into(), "c@x".into())), "config beats EMAIL");
    }
}
