//! The ledger write primitive: commit a set of paths onto a ref by compare-and-swap.

use std::path::Path;
use std::time::Duration;

use gix::bstr::{BString, ByteSlice};
use gix::object::tree::EntryKind;
use gix::refs::Target;
use gix::refs::transaction::{Change, LogChange, PreviousValue, RefEdit, RefLog};
use tracing::{debug, info, warn};

use crate::read::odb_err;
use crate::status::{ChangeKind, TreeRef};
use crate::{GitError, Oid, RelPath, Repo};

// frob:ticket 01M43J70477E91BE3ENHQW1D9E
//
// Retry-policy guarantee (what callers and tests may rely on): the budget is a bounded
// attempt count (`cas_retries + 1`), not a deadline, so it never depends on host speed.
// A loss means another writer held or moved the ref, so the ref's writers as a whole always
// make progress (lock-free), and no accepted commit is ever lost or overwritten. It does NOT
// promise that every one of N racing writers wins: a writer that loses `cas_retries + 1`
// times in a row gets [`GitError::CasExhausted`] and the caller decides whether to retry.
// Jitter only lowers the odds of exhaustion; correctness never depends on it.

/// Backoff window after the first lost compare-and-swap; doubles per loss up to [`BACKOFF_CAP`].
const BACKOFF_BASE: Duration = Duration::from_millis(100);
/// Largest backoff window, so the whole retry budget stays bounded (about 3 s of sleep at 5 retries).
const BACKOFF_CAP: Duration = Duration::from_millis(3200);

/// Index-lock wait granted per attempt of the retry budget: the wait is `(cas_retries + 1)` times this.
const INDEX_LOCK_WAIT_PER_ATTEMPT: Duration = Duration::from_secs(2);

/// How long a checkout sync waits for a held `index.lock`, scaled by the retry budget (`[git] cas_retries`).
fn index_lock_wait(cas_retries: u32) -> Duration {
    INDEX_LOCK_WAIT_PER_ATTEMPT.saturating_mul(cas_retries.saturating_add(1))
}

/// Sleep time for the `retries`-th lost compare-and-swap: full jitter in `[0, min(cap, base * 2^(n-1))]`.
fn backoff_delay(retries: u32) -> Duration {
    let window = gob_time::backoff_ceiling(BACKOFF_BASE, BACKOFF_CAP, retries.saturating_sub(1));
    gob_time::full_jitter(window, retries, "cas")
}

/// Tuning for [`Repo::commit_paths`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitOptions {
    /// Retries after a lost compare-and-swap (`[tickets] cas_retries`); attempts = retries + 1.
    pub cas_retries: u32,
    /// `(name, email)` for author and committer; git config is used when `None`.
    pub author: Option<(String, String)>,
}

impl Default for CommitOptions {
    fn default() -> Self {
        Self {
            cas_retries: 5,
            author: None,
        }
    }
}

/// The result of a successful [`Repo::commit_paths`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitOutcome {
    /// The ref's new tip (the existing tip when the changes were a no-op).
    pub oid: Oid,
    /// How many compare-and-swap attempts were lost before this one won.
    pub retries: u32,
    /// Other checkouts of the ref that were left stale because of local edits.
    pub unsynced: Vec<UnsyncedCheckout>,
}

/// A checkout of the updated ref that could not be synced to the new tip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsyncedCheckout {
    /// Worktree root of the skipped checkout.
    pub path: std::path::PathBuf,
    /// Changed paths whose local edits blocked the sync (they were left untouched).
    pub paths_with_local_edits: Vec<String>,
    /// Changed paths not synced because a later write moved the tip past this one.
    ///
    /// The later writer owns the sync; if it fails, the checkout stays stale at these paths.
    pub paths_superseded: Vec<String>,
}

/// One planned change: blob id and bytes, or deletion.
struct Planned<'a> {
    path: &'a RelPath,
    blob: Option<(Oid, &'a [u8])>,
}

/// A change with owned bytes, as read back from a tree diff.
type OwnedChange = (RelPath, Option<(Oid, Vec<u8>)>);

/// Index-lock wait for ref moves that carry no retry budget.
const DEFAULT_LOCK_WAIT: Duration = Duration::from_secs(10);

/// Borrow `owned` as planned changes.
fn as_planned(owned: &[OwnedChange]) -> Vec<Planned<'_>> {
    owned
        .iter()
        .map(|(path, blob)| Planned {
            path,
            blob: blob.as_ref().map(|(id, b)| (*id, b.as_slice())),
        })
        .collect()
}

impl Repo {
    /// Commit `changes` (`None` deletes) onto `ref_name` without touching any index.
    ///
    /// See [`Self::commit_paths_with`], which this calls with a no-op hook.
    ///
    /// # Errors
    /// See [`Self::commit_paths_with`].
    pub fn commit_paths(
        &self,
        ref_name: &str,
        changes: &[(RelPath, Option<Vec<u8>>)],
        message: &str,
        opts: &CommitOptions,
    ) -> Result<CommitOutcome, GitError> {
        self.commit_paths_with(ref_name, changes, message, opts, &mut |_| {})
    }

    /// [`Self::commit_paths_with`] plus `after_cas()`, invoked after the ref moved and before any checkout sync.
    ///
    /// Tests use it to interleave a second writer deterministically.
    ///
    /// # Errors
    /// See [`Self::commit_paths_with`].
    pub fn commit_paths_traced(
        &self,
        ref_name: &str,
        changes: &[(RelPath, Option<Vec<u8>>)],
        message: &str,
        opts: &CommitOptions,
        before_cas: &mut dyn FnMut(u32),
        after_cas: &mut dyn FnMut(),
    ) -> Result<CommitOutcome, GitError> {
        self.commit_inner(
            ref_name, changes, message, opts, before_cas, after_cas, None,
        )
    }

    /// [`Self::commit_paths`] that only commits on top of `expected` (`None` = the ref must not exist).
    ///
    /// For callers whose `changes` were computed from the tree at `expected` (a re-rendered file):
    /// re-applying them over a newer tip would silently drop the newer writer's edits, so a moved ref
    /// is reported instead of retried and the caller re-reads and recomputes.
    ///
    /// # Errors
    /// [`GitError::TipMoved`] when the ref is not at `expected` on any attempt, plus everything
    /// [`Self::commit_paths_with`] returns.
    // frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
    pub fn commit_paths_expecting(
        &self,
        ref_name: &str,
        expected: Option<Oid>,
        changes: &[(RelPath, Option<Vec<u8>>)],
        message: &str,
        opts: &CommitOptions,
    ) -> Result<CommitOutcome, GitError> {
        self.commit_inner(
            ref_name,
            changes,
            message,
            opts,
            &mut |_| {},
            &mut || {},
            Some(expected),
        )
    }

    /// [`Self::commit_paths`] with `before_cas(attempt)` invoked just before each
    /// compare-and-swap; tests use it to force ref churn.
    ///
    /// The new tree is the ref tip's tree plus `changes` (a missing ref gets a
    /// root commit). The ref moves only if it still equals the tip that was read;
    /// otherwise the tip is re-read and the changes re-applied, up to
    /// `opts.cas_retries` times. When `HEAD` of this checkout is symbolic to
    /// `ref_name`, the index entries and worktree files for exactly the
    /// changed paths are then updated (via gix index editing; no `git` spawn).
    /// Every other worktree with `ref_name` checked out is synced the same way
    /// under its own `index.lock`; those blocked by local edits are reported in
    /// [`CommitOutcome::unsynced`] and the commit stands.
    ///
    /// # Errors
    /// [`GitError::CasExhausted`] when every attempt lost the race,
    /// [`GitError::LocalEdits`] when a checked-out path has uncommitted edits,
    /// [`GitError::NoIdentity`] when no author is available, plus object, ref,
    /// index and I/O failures.
    pub fn commit_paths_with(
        &self,
        ref_name: &str,
        changes: &[(RelPath, Option<Vec<u8>>)],
        message: &str,
        opts: &CommitOptions,
        before_cas: &mut dyn FnMut(u32),
    ) -> Result<CommitOutcome, GitError> {
        self.commit_inner(
            ref_name,
            changes,
            message,
            opts,
            before_cas,
            &mut || {},
            None,
        )
    }

    #[expect(
        clippy::too_many_arguments,
        clippy::option_option,
        reason = "the private worker behind every commit entry point; `expect` is None (no check), Some(None) (the ref must not exist) or Some(Some(tip))"
    )]
    fn commit_inner(
        &self,
        ref_name: &str,
        changes: &[(RelPath, Option<Vec<u8>>)],
        message: &str,
        opts: &CommitOptions,
        before_cas: &mut dyn FnMut(u32),
        after_cas: &mut dyn FnMut(),
        expect: Option<Option<Oid>>,
    ) -> Result<CommitOutcome, GitError> {
        let full = full_ref_name(ref_name);
        let (name, email) = opts
            .author
            .clone()
            .or_else(|| self.config_user())
            .ok_or(GitError::NoIdentity)?;
        let sig = gix::actor::Signature {
            name: name.into(),
            email: email.into(),
            time: gix::date::Time::now_utc(),
        };
        let planned = self.plan(changes)?;
        let checked_out = self.is_checked_out(&full)?;
        let attempts = opts.cas_retries.saturating_add(1);
        let lock_wait = index_lock_wait(opts.cas_retries);
        let mut retries = 0;
        // Every tip tree this write has built on: a checkout may still show any of them
        // while the winner of a lost CAS has not synced yet, and that is not a local edit.
        let mut seen_bases: Vec<Oid> = Vec::new();
        for attempt in 0..attempts {
            let tip = self.read_ref(&full)?;
            debug!(ref_name = %full, attempt, tip = ?tip, "cas attempt");
            if let Some(want) = expect
                && want != tip
            {
                debug!(ref_name = %full, ?want, ?tip, "ref moved since the changes were computed");
                return Err(GitError::TipMoved { ref_name: full });
            }
            let base_tree = match tip {
                Some(t) => self.tree_of(&t)?.id,
                None => Oid::empty_tree(self.gix.object_hash()),
            };
            // frob:ticket 01M4DPJMH0KAMV38DMWTXC59AG
            // Re-checked on every attempt: edits can land while a lost CAS backs off.
            seen_bases.push(base_tree);
            if checked_out {
                let blocked = self.check_local_edits(&planned, &seen_bases)?;
                if let Some(path) = blocked.into_iter().next() {
                    return Err(GitError::LocalEdits { path });
                }
            }
            let new_tree = self.build_tree(base_tree, &planned)?;
            if new_tree == base_tree
                && let Some(t) = tip
            {
                info!(ref_name = %full, tip = %t, "no tree change; ledger commit skipped");
                return Ok(CommitOutcome {
                    oid: t,
                    retries,
                    unsynced: Vec::new(),
                });
            }
            let commit = gix::objs::Commit {
                tree: new_tree,
                parents: tip.into_iter().collect(),
                author: sig.clone(),
                committer: sig.clone(),
                encoding: None,
                message: message.into(),
                extra_headers: Vec::new(),
            };
            let new_id = self.gix.write_object(&commit).map_err(odb_err)?.detach();
            before_cas(attempt);
            match self.cas(&full, tip, new_id, &sig, message) {
                Ok(()) => {
                    info!(ref_name = %full, oid = %new_id, retries, paths = planned.len(), "ledger commit");
                    after_cas();
                    let mut unsynced = Vec::new();
                    if checked_out {
                        unsynced.extend(self.sync_own(&full, &planned, base_tree, lock_wait)?);
                    }
                    unsynced
                        .extend(self.sync_other_checkouts(&full, &planned, base_tree, lock_wait));
                    return Ok(CommitOutcome {
                        oid: new_id,
                        retries,
                        unsynced,
                    });
                }
                Err(CasError::Lost(why)) => {
                    retries += 1;
                    if attempt + 1 < attempts {
                        let pause = backoff_delay(retries);
                        debug!(ref_name = %full, attempt, %why, ?pause, "cas lost; backing off before re-reading tip");
                        std::thread::sleep(pause);
                    } else {
                        debug!(ref_name = %full, attempt, %why, "cas lost on the final attempt");
                    }
                }
                Err(CasError::Fatal(e)) => return Err(e),
            }
        }
        warn!(ref_name = %full, attempts, "cas retries exhausted");
        Err(GitError::CasExhausted {
            ref_name: full,
            attempts,
        })
    }

    /// Create `ref_name` at `oid` only if it does not exist yet (compare-and-swap on absence); no checkout is touched.
    ///
    /// # Errors
    /// [`GitError::NoIdentity`] without an author, [`GitError::CasExhausted`] when the ref appeared
    /// meanwhile, plus ref failures.
    pub fn create_ref(&self, ref_name: &str, oid: Oid, message: &str) -> Result<(), GitError> {
        let full = full_ref_name(ref_name);
        let (name, email) = self.config_user().ok_or(GitError::NoIdentity)?;
        let sig = gix::actor::Signature {
            name: name.into(),
            email: email.into(),
            time: gix::date::Time::now_utc(),
        };
        match self.cas(&full, None, oid, &sig, message) {
            Ok(()) => {
                info!(ref_name = %full, %oid, "ref created");
                Ok(())
            }
            Err(CasError::Lost(why)) => {
                warn!(ref_name = %full, %why, "ref already exists");
                Err(GitError::CasExhausted {
                    ref_name: full,
                    attempts: 1,
                })
            }
            Err(CasError::Fatal(e)) => Err(e),
        }
    }

    /// Move `ref_name` from `expected` (`None` = must not exist) to `new` by compare-and-swap.
    ///
    /// Used to fast-forward a ref to a fetched commit; the caller has already proved `new` descends from `expected`.
    /// When the ref is checked out in a worktree, only the changed paths are written to its files and index
    /// (the same sync a ledger commit performs), and a path with local edits refuses the move.
    ///
    /// # Errors
    /// [`GitError::LocalEdits`] when a checkout of the ref has local edits at a changed path,
    /// [`GitError::CasExhausted`] when the ref moved meanwhile, [`GitError::NoIdentity`] without an author.
    // frob:ticket 01M5CW049SPSRGGP5ENQD7BPB3
    // frob:ticket 01M5D6XE4EXTZ0N4GFR7WV749G
    pub fn update_ref_cas(
        &self,
        ref_name: &str,
        expected: Option<Oid>,
        new: Oid,
        message: &str,
    ) -> Result<(), GitError> {
        let full = full_ref_name(ref_name);
        let sig = self.signature(None)?;
        let old_tree = match expected {
            Some(t) => self.tree_of(&t)?.id,
            None => Oid::empty_tree(self.gix.object_hash()),
        };
        let owned = self.changes_between(old_tree, self.tree_of(&new)?.id)?;
        let planned = as_planned(&owned);
        let checked_out = self.is_checked_out(&full)?;
        self.refuse_local_edits(checked_out, &planned, old_tree)?;
        match self.cas(&full, expected, new, &sig, message) {
            Ok(()) => {
                info!(ref_name = %full, from = ?expected, to = %new, "ref moved by cas");
                self.sync_checkouts(&full, checked_out, &planned, old_tree, DEFAULT_LOCK_WAIT);
                Ok(())
            }
            Err(CasError::Lost(why)) => {
                warn!(ref_name = %full, %why, "ref cas lost");
                Err(GitError::CasExhausted {
                    ref_name: full,
                    attempts: 1,
                })
            }
            Err(CasError::Fatal(e)) => Err(e),
        }
    }

    /// Write a two-parent merge commit (`ours`, `theirs`) whose tree is `ours` plus `changes`, and move `ref_name` from `ours` to it by compare-and-swap.
    ///
    /// Cost is proportional to the changed paths: the tree is edited, never rebuilt. One attempt only,
    /// because `changes` were computed against `ours`; the caller re-integrates after a loss.
    ///
    /// # Errors
    /// [`GitError::CasExhausted`] when the ref
    /// is no longer at `ours`, [`GitError::NoIdentity`] without an author, plus object and ref failures.
    /// A checkout of the ref is synced path by path; [`GitError::LocalEdits`] when it has local edits at a changed path.
    // frob:ticket 01M5CW049SPSRGGP5ENQD7BPB3
    // frob:ticket 01M5D6XE4EXTZ0N4GFR7WV749G
    pub fn commit_merge(
        &self,
        ref_name: &str,
        ours: Oid,
        theirs: Oid,
        changes: &[(RelPath, Option<Vec<u8>>)],
        message: &str,
        opts: &CommitOptions,
    ) -> Result<Oid, GitError> {
        let full = full_ref_name(ref_name);
        let sig = self.signature(opts.author.clone())?;
        let planned = self.plan(changes)?;
        let base_tree = self.tree_of(&ours)?.id;
        let checked_out = self.is_checked_out(&full)?;
        self.refuse_local_edits(checked_out, &planned, base_tree)?;
        let tree = self.build_tree(base_tree, &planned)?;
        let commit = gix::objs::Commit {
            tree,
            parents: vec![ours, theirs].into(),
            author: sig.clone(),
            committer: sig.clone(),
            encoding: None,
            message: message.into(),
            extra_headers: Vec::new(),
        };
        let new_id = self.gix.write_object(&commit).map_err(odb_err)?.detach();
        match self.cas(&full, Some(ours), new_id, &sig, message) {
            Ok(()) => {
                info!(ref_name = %full, %new_id, %ours, %theirs, paths = planned.len(), "merge commit");
                self.sync_checkouts(
                    &full,
                    checked_out,
                    &planned,
                    base_tree,
                    index_lock_wait(opts.cas_retries),
                );
                Ok(new_id)
            }
            Err(CasError::Lost(why)) => {
                warn!(ref_name = %full, %why, "merge cas lost");
                Err(GitError::CasExhausted {
                    ref_name: full,
                    attempts: 1,
                })
            }
            Err(CasError::Fatal(e)) => Err(e),
        }
    }

    /// The author/committer signature: `author` or the git config user, stamped now.
    fn signature(
        &self,
        author: Option<(String, String)>,
    ) -> Result<gix::actor::Signature, GitError> {
        let (name, email) = author
            .or_else(|| self.config_user())
            .ok_or(GitError::NoIdentity)?;
        Ok(gix::actor::Signature {
            name: name.into(),
            email: email.into(),
            time: gix::date::Time::now_utc(),
        })
    }

    fn plan<'a>(
        &self,
        changes: &'a [(RelPath, Option<Vec<u8>>)],
    ) -> Result<Vec<Planned<'a>>, GitError> {
        let mut seen = std::collections::BTreeSet::new();
        let mut out = Vec::with_capacity(changes.len());
        for (path, bytes) in changes {
            if !seen.insert(path.as_str()) {
                return Err(GitError::BadPath(format!("{path} given twice")));
            }
            let blob = match bytes {
                Some(b) => Some((
                    self.gix.write_blob(b).map_err(odb_err)?.detach(),
                    b.as_slice(),
                )),
                None => None,
            };
            out.push(Planned { path, blob });
        }
        Ok(out)
    }

    /// Every path that differs between two trees, as owned (path, blob id and bytes or deletion) entries.
    fn changes_between(&self, old: Oid, new: Oid) -> Result<Vec<OwnedChange>, GitError> {
        let mut out = Vec::new();
        for c in self.diff_names(&TreeRef::Oid(old), &TreeRef::Oid(new))? {
            let path = RelPath::new(c.path)?;
            let blob = match c.kind {
                ChangeKind::Deleted => None,
                ChangeKind::Added | ChangeKind::Modified => {
                    let entry = self
                        .gix
                        .find_tree(new)
                        .map_err(odb_err)?
                        .lookup_entry_by_path(path.as_str())
                        .map_err(odb_err)?;
                    match entry {
                        Some(e) if e.mode().is_blob() => {
                            let id = e.object_id();
                            Some((id, self.read_blob(&id)?))
                        }
                        _ => None,
                    }
                }
            };
            out.push((path, blob));
        }
        debug!(paths = out.len(), "changes between trees computed");
        Ok(out)
    }

    /// Refuse a ref move whose changed paths collide with local edits in the checkout.
    fn refuse_local_edits(
        &self,
        checked_out: bool,
        planned: &[Planned<'_>],
        old_tree: Oid,
    ) -> Result<(), GitError> {
        if !checked_out {
            return Ok(());
        }
        match self
            .check_local_edits(planned, &[old_tree])?
            .into_iter()
            .next()
        {
            Some(path) => Err(GitError::LocalEdits { path }),
            None => Ok(()),
        }
    }

    /// After a ref move, bring this checkout (when it has the ref) and every other one up to the new tip; failures are logged, never undone.
    fn sync_checkouts(
        &self,
        full: &str,
        checked_out: bool,
        planned: &[Planned<'_>],
        old_tree: Oid,
        lock_wait: Duration,
    ) {
        if checked_out {
            match self.sync_own(full, planned, old_tree, lock_wait) {
                Ok(None) => {}
                Ok(Some(left)) => warn!(?left, "own checkout left behind after a ref move"),
                Err(e) => warn!(error = %e, "own checkout not synced after a ref move"),
            }
        }
        for left in self.sync_other_checkouts(full, planned, old_tree, lock_wait) {
            warn!(?left, "checkout left stale after a ref move");
        }
    }

    fn is_checked_out(&self, full: &str) -> Result<bool, GitError> {
        let head = self.gix.head().map_err(|e| GitError::Ref(e.to_string()))?;
        Ok(self.work_dir().is_some()
            && head
                .referent_name()
                .is_some_and(|n| n.as_bstr() == full.as_bytes().as_bstr()))
    }

    fn read_ref(&self, full: &str) -> Result<Option<Oid>, GitError> {
        let r = self
            .gix
            .try_find_reference(full)
            .map_err(|e| GitError::Ref(e.to_string()))?;
        let Some(mut r) = r else { return Ok(None) };
        let id = r.peel_to_id().map_err(|e| GitError::Ref(e.to_string()))?;
        Ok(Some(id.detach()))
    }

    fn build_tree(&self, base: Oid, planned: &[Planned<'_>]) -> Result<Oid, GitError> {
        let mut editor = self.gix.edit_tree(base).map_err(odb_err)?;
        let base_tree = self.gix.find_tree(base).map_err(odb_err)?;
        for p in planned {
            match &p.blob {
                Some((id, _)) => {
                    let exec = base_tree
                        .lookup_entry_by_path(p.path.as_str())
                        .map_err(odb_err)?
                        .is_some_and(|e| e.mode().kind() == EntryKind::BlobExecutable);
                    let kind = if exec {
                        EntryKind::BlobExecutable
                    } else {
                        EntryKind::Blob
                    };
                    editor.upsert(p.path.as_str(), kind, *id).map_err(odb_err)?;
                }
                None => {
                    editor.remove(p.path.as_str()).map_err(odb_err)?;
                }
            }
        }
        Ok(editor.write().map_err(odb_err)?.detach())
    }

    // frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
    fn cas(
        &self,
        full: &str,
        expected: Option<Oid>,
        new: Oid,
        sig: &gix::actor::Signature,
        message: &str,
    ) -> Result<(), CasError> {
        let subject = message.lines().next().unwrap_or("");
        let edit = RefEdit {
            change: Change::Update {
                log: LogChange {
                    mode: RefLog::AndReference,
                    force_create_reflog: false,
                    message: format!("commit: {subject}").into(),
                },
                expected: expected.map_or(PreviousValue::MustNotExist, |t| {
                    PreviousValue::MustExistAndMatch(Target::Object(t))
                }),
                new: Target::Object(new),
            },
            name: full
                .try_into()
                .map_err(|e: gix::validate::reference::name::Error| {
                    CasError::Fatal(GitError::Ref(e.to_string()))
                })?,
            deref: false,
        };
        let mut attempt = 1;
        loop {
            let mut buf = gix::date::parse::TimeBuf::default();
            match self
                .gix
                .edit_references_as([edit.clone()], Some(sig.to_ref(&mut buf)))
            {
                Ok(_) => return Ok(()),
                // A reader holding the ref or its lock makes Windows refuse the rename for a
                // moment; the transaction left the ref untouched, so it is simply run again.
                Err(e) if is_transient_edit(&e, cfg!(windows)) && attempt < gob_fs::ATTEMPTS => {
                    debug!(ref_name = %full, attempt, error = %e, "transient ref write error; retrying");
                    std::thread::sleep(gob_fs::backoff(attempt));
                    attempt += 1;
                }
                Err(e) => return Err(classify(&e)),
            }
        }
    }

    /// List the paths whose staged or on-disk content differs from both old and new content.
    fn check_local_edits(
        &self,
        planned: &[Planned<'_>],
        bases: &[Oid],
    ) -> Result<Vec<String>, GitError> {
        let mut blocked = Vec::new();
        let trees = bases
            .iter()
            .map(|b| self.gix.find_tree(*b).map_err(odb_err))
            .collect::<Result<Vec<_>, _>>()?;
        let fresh = self.fresh_gix()?;
        let index = fresh
            .index_or_empty()
            .map_err(|e| GitError::Index(e.to_string()))?;
        // One shared filter pipeline for every planned path.
        self.with_worktree_reader(|reader| -> Result<(), GitError> {
            for p in planned {
                let mut olds = Vec::with_capacity(trees.len());
                for tree in &trees {
                    olds.push(
                        tree.lookup_entry_by_path(p.path.as_str())
                            .map_err(odb_err)?
                            .map(|e| e.object_id()),
                    );
                }
                let new = p.blob.as_ref().map(|(id, _)| *id);
                let staged = index.entry_by_path(p.path.as_str().into()).map(|e| e.id);
                // Shared normalization: filters applied, symlinks hashed as their target string.
                let disk = match reader.read(p.path.as_str())? {
                    Some(bytes) => Some(
                        gix::objs::compute_hash(
                            self.gix.object_hash(),
                            gix::object::Kind::Blob,
                            &bytes,
                        )
                        .map_err(odb_err)?,
                    ),
                    None => None,
                };
                if [staged, disk]
                    .iter()
                    .any(|s| *s != new && !olds.contains(s))
                {
                    warn!(path = %p.path, "local edits block ledger checkout update");
                    blocked.push(p.path.to_string());
                }
            }
            Ok(())
        })??;
        Ok(blocked)
    }

    /// Sync this checkout; `Some` names the paths left behind because a later write superseded them.
    fn sync_own(
        &self,
        full: &str,
        planned: &[Planned<'_>],
        base_tree: Oid,
        lock_wait: Duration,
    ) -> Result<Option<UnsyncedCheckout>, GitError> {
        let superseded = self.sync_checkout(full, planned, base_tree, lock_wait)?;
        if superseded.is_empty() {
            return Ok(None);
        }
        warn!(
            ?superseded,
            "own checkout left behind the tip at superseded paths"
        );
        Ok(self.work_dir().map(|path| UnsyncedCheckout {
            path: path.to_path_buf(),
            paths_with_local_edits: Vec::new(),
            paths_superseded: superseded,
        }))
    }

    /// Sync every other worktree that has `full` checked out; report those blocked by local edits.
    ///
    /// Failures here never undo the commit: they are logged and, where a checkout
    /// is known to be stale, reported in the returned list.
    fn sync_other_checkouts(
        &self,
        full: &str,
        planned: &[Planned<'_>],
        old_tree: Oid,
        lock_wait: Duration,
    ) -> Vec<UnsyncedCheckout> {
        let mut unsynced = Vec::new();
        let worktrees = match self.list_worktrees() {
            Ok(w) => w,
            Err(e) => {
                warn!(error = %e, "could not list worktrees; other checkouts not synced");
                return unsynced;
            }
        };
        let me = self.work_dir().and_then(|p| gob_exec::canonical(p).ok());
        let short = full.strip_prefix("refs/heads/");
        for w in worktrees {
            if w.branch.as_deref() != short || short.is_none() {
                continue;
            }
            let Ok(canon) = gob_exec::canonical(&w.path) else {
                debug!(path = ?w.path, "worktree directory missing; skipped");
                continue;
            };
            if Some(&canon) == me.as_ref() {
                continue;
            }
            match self.sync_one_other(full, &w.path, planned, old_tree, lock_wait) {
                Ok((blocked, superseded)) if blocked.is_empty() && superseded.is_empty() => {
                    info!(path = ?w.path, "checkout synced to new tip");
                }
                Ok((blocked, superseded)) => {
                    warn!(path = ?w.path, ?blocked, ?superseded, "checkout left stale");
                    unsynced.push(UnsyncedCheckout {
                        path: w.path,
                        paths_with_local_edits: blocked,
                        paths_superseded: superseded,
                    });
                }
                Err(e) => warn!(path = ?w.path, error = %e, "checkout sync failed"),
            }
        }
        unsynced
    }

    /// Sync the checkout at `path`; returns (paths blocked by local edits, paths superseded by a newer tip).
    fn sync_one_other(
        &self,
        full: &str,
        path: &Path,
        planned: &[Planned<'_>],
        old_tree: Oid,
        lock_wait: Duration,
    ) -> Result<(Vec<String>, Vec<String>), GitError> {
        let gix = gix::open(path).map_err(odb_err)?;
        let other = Repo {
            gix,
            runner: self.runner.clone(),
        };
        let blocked = other.check_local_edits(planned, &[old_tree])?;
        // frob:ticket 01M42MGNZZ1BY6YCG49BDHEZAT
        // Sync every unblocked path so a blocked sibling never
        // leaves the new paths staged-deleted in the other checkout.
        let free: Vec<Planned<'_>> = planned
            .iter()
            .filter(|p| !blocked.iter().any(|b| b == p.path.as_str()))
            .map(|p| Planned {
                path: p.path,
                blob: p.blob,
            })
            .collect();
        let superseded = if free.is_empty() {
            Vec::new()
        } else {
            other.sync_checkout(full, &free, old_tree, lock_wait)?
        };
        Ok((blocked, superseded))
    }

    /// Write files and stage entries for exactly the changed paths; nothing else in the index moves.
    ///
    /// Under `index.lock` the ref tip is re-read and any path whose tip blob is no longer the
    /// one being written is skipped: a later writer owns it and syncs it itself, so applying
    /// this older write would leave worktree and index behind HEAD.
    /// Returns the superseded paths that were skipped, so the caller can report them.
    // frob:ticket 01M4CTDZFRZP5SBAB0X84HHHVK
    // frob:ticket 01MB853VFAF26V6THZEB5YN1JN
    fn sync_checkout(
        &self,
        full: &str,
        planned: &[Planned<'_>],
        old_tree: Oid,
        lock_wait: Duration,
    ) -> Result<Vec<String>, GitError> {
        let mut superseded = Vec::new();
        let root = self.work_dir().expect("checked_out implies a worktree");
        let old = self.gix.find_tree(old_tree).map_err(odb_err)?;
        // Hold index.lock across read-modify-write so concurrent ledger writers
        // (and git itself) cannot lose each other's entries.
        let lock = gix::lock::File::acquire_to_update_resource(
            self.gix.index_path(),
            gix::lock::acquire::Fail::AfterDurationWithBackoff(lock_wait),
            None,
        )
        .map_err(|e| {
            warn!(wait = ?lock_wait, error = %e, "index.lock stayed held past the retry budget");
            GitError::Index(e.to_string())
        })?;
        let mut index = match self.gix.open_index() {
            Ok(i) => i,
            Err(_) => gix::index::File::from_state(
                gix::index::State::new(self.gix.object_hash()),
                self.gix.index_path(),
            ),
        };
        let tip_tree = match self.read_ref(full)? {
            Some(t) => Some(self.gix.find_tree(self.tree_of(&t)?.id).map_err(odb_err)?),
            None => None,
        };
        for p in planned {
            let at_tip = match &tip_tree {
                Some(t) => t
                    .lookup_entry_by_path(p.path.as_str())
                    .map_err(odb_err)?
                    .map(|e| e.object_id()),
                None => None,
            };
            if at_tip != p.blob.map(|(id, _)| id) {
                info!(path = %p.path, "tip moved past this write; checkout sync skipped for path");
                superseded.push(p.path.to_string());
                continue;
            }
            // frob:ticket 01M91GHT3W1984VZD0BQ0XV075
            if crosses_link(root, p.path)? {
                warn!(path = %p.path, "a linked directory lies on the path; checkout sync skipped for path");
                superseded.push(p.path.to_string());
                continue;
            }
            let rel: &BString = &p.path.as_str().into();
            let disk = root.join(p.path.as_str());
            index.remove_entries(|_, path, _| path == rel.as_bstr());
            match &p.blob {
                Some((id, bytes)) => {
                    let exec = old
                        .lookup_entry_by_path(p.path.as_str())
                        .map_err(odb_err)?
                        .is_some_and(|e| e.mode().kind() == EntryKind::BlobExecutable);
                    write_file(&disk, bytes, exec)?;
                    let md = gix::index::fs::Metadata::from_path_no_follow(&disk)
                        .map_err(|e| GitError::io(format!("stat {}", p.path), e))?;
                    let stat = gix::index::entry::Stat::from_fs(&md)
                        .map_err(|e| GitError::Index(e.to_string()))?;
                    let mode = if exec {
                        gix::index::entry::Mode::FILE_EXECUTABLE
                    } else {
                        gix::index::entry::Mode::FILE
                    };
                    index.dangerously_push_entry(
                        stat,
                        *id,
                        gix::index::entry::Flags::empty(),
                        mode,
                        rel.as_bstr(),
                    );
                }
                None => remove_checkout_file(&disk, p.path.as_str())?,
            }
        }
        index.sort_entries();
        index.remove_tree();
        write_index(&mut index, lock)?;
        debug!(
            paths = planned.len(),
            skipped = superseded.len(),
            "checkout index and worktree updated"
        );
        Ok(superseded)
    }
}

// frob:ticket 01MB853VFAF26V6THZEB5YN1JN
/// Delete the checked-out file at `disk` (`path` in messages); one already absent is fine.
fn remove_checkout_file(disk: &Path, path: &str) -> Result<(), GitError> {
    match std::fs::remove_file(disk) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            tracing::debug!(path, "file already absent on disk");
        }
        Err(e) => return Err(GitError::io(format!("removing {path}"), e)),
    }
    Ok(())
}

/// Serialise `index` into the held `index.lock` and atomically commit it.
fn write_index(index: &mut gix::index::File, lock: gix::lock::File) -> Result<(), GitError> {
    let mut w = std::io::BufWriter::new(lock);
    index
        .write_to(&mut w, gix::index::write::Options::default())
        .map_err(|e| GitError::Index(e.to_string()))?;
    let lock = w
        .into_inner()
        .map_err(|e| GitError::io("flushing index.lock", e.into_error()))?;
    lock.commit().map_err(|e| GitError::Index(e.to_string()))?;
    Ok(())
}

/// Whether a directory on the way from `root` to `rel` is a link (a symlink, or on Windows a junction).
///
/// A write or delete through a linked directory lands wherever the link points, possibly outside the
/// checkout, so the path is not synced. The file itself may be a link: replacing or removing it
/// touches the link, never its target.
// frob:ticket 01M91GHT3W1984VZD0BQ0XV075
fn crosses_link(root: &Path, rel: &RelPath) -> Result<bool, GitError> {
    let mut dir = root.to_path_buf();
    let mut names: Vec<&str> = rel.as_str().split('/').collect();
    names.pop();
    for name in names {
        dir.push(name);
        match std::fs::symlink_metadata(&dir) {
            Ok(m) if m.file_type().is_symlink() => return Ok(true),
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(GitError::io(format!("stat {rel}"), e)),
        }
    }
    Ok(false)
}

// frob:ticket 01M91GHT3W1984VZD0BQ0XV075
fn write_file(path: &Path, bytes: &[u8], exec: bool) -> Result<(), GitError> {
    gob_fs::ensure_parent(path).map_err(|e| {
        GitError::io(
            format!("mkdir for {}", gob_path::Shown::with_home(path, None)),
            e,
        )
    })?;
    gob_fs::write_atomic(path, bytes).map_err(|e| {
        GitError::io(
            format!("writing {}", gob_path::Shown::with_home(path, None)),
            e,
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if exec { 0o755 } else { 0o644 };
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).map_err(|e| {
            GitError::io(
                format!("chmod {}", gob_path::Shown::with_home(path, None)),
                e,
            )
        })?;
    }
    #[cfg(not(unix))]
    let _ = exec;
    Ok(())
}

/// Accept `main` as shorthand for `refs/heads/main`.
fn full_ref_name(name: &str) -> String {
    if name.starts_with("refs/") {
        name.to_owned()
    } else {
        format!("refs/heads/{name}")
    }
}

enum CasError {
    Lost(String),
    Fatal(GitError),
}

/// The OS error under a failed ref transaction, when the failure is a file operation (the lock
/// rename, a delete, a preprocessing step), not a compare-and-swap mismatch.
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
fn edit_io_error(e: &gix::reference::edit::Error) -> Option<&std::io::Error> {
    use gix::reference::edit::Error as E;
    use gix::refs::file::transaction::commit::Error as C;
    use gix::refs::file::transaction::prepare::Error as P;
    match e {
        E::FileTransactionPrepare(P::Io(io) | P::PreprocessingFailed(io)) => Some(io),
        E::FileTransactionCommit(
            C::LockCommit { source, .. }
            | C::PreprocessingFailed { source }
            | C::DeleteReference { err: source, .. },
        ) => Some(source),
        _ => None,
    }
}

/// True when the ref transaction failed on a sharing violation or access denied that clears on its own.
///
/// `windows` is a parameter so a test simulates the Windows codes on any host.
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
fn is_transient_edit(e: &gix::reference::edit::Error, windows: bool) -> bool {
    edit_io_error(e)
        .is_some_and(|io| gob_fs::is_transient_code(io.kind(), io.raw_os_error(), windows))
}

/// Split a failed ref transaction into "someone else moved the ref" and real failures.
fn classify(e: &gix::reference::edit::Error) -> CasError {
    use gix::reference::edit::Error as E;
    use gix::refs::file::transaction::prepare::Error as P;
    match e {
        E::FileTransactionPrepare(
            p @ (P::ReferenceOutOfDate { .. }
            | P::MustNotExist { .. }
            | P::MustExist { .. }
            | P::LockAcquire { .. }),
        ) => CasError::Lost(p.to_string()),
        _ => CasError::Fatal(GitError::Ref(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gix::reference::edit::Error as E;
    use gix::refs::file::transaction::commit::Error as C;

    fn lock_commit(source: std::io::Error) -> E {
        E::FileTransactionCommit(C::LockCommit {
            source,
            full_name: BString::from("refs/heads/x"),
        })
    }

    // frob:tests crates/gob-git/src/ledger.rs::is_transient_edit
    // frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
    #[test]
    fn a_sharing_violation_on_the_lock_rename_is_transient_on_windows_only() {
        let e = lock_commit(std::io::Error::from_raw_os_error(32));
        assert!(is_transient_edit(&e, true));
        assert!(!is_transient_edit(&e, false));
    }

    // frob:tests crates/gob-git/src/ledger.rs::is_transient_edit
    // frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
    #[test]
    fn access_denied_on_the_lock_rename_is_transient_but_a_missing_path_is_not() {
        let denied = lock_commit(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
        assert!(is_transient_edit(&denied, true));
        let gone = lock_commit(std::io::Error::from(std::io::ErrorKind::NotFound));
        assert!(!is_transient_edit(&gone, true));
    }

    // frob:tests crates/gob-git/src/ledger.rs::edit_io_error
    // frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
    #[test]
    fn a_compare_and_swap_mismatch_carries_no_os_error() {
        use gix::refs::file::transaction::prepare::Error as P;
        let e = E::FileTransactionPrepare(P::MustExist {
            full_name: BString::from("refs/heads/x"),
            expected: Target::Object(gix::ObjectId::null(gix::hash::Kind::Sha1)),
        });
        assert!(edit_io_error(&e).is_none());
        assert!(!is_transient_edit(&e, true));
    }
}
