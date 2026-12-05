//! The only spawns gob-git makes: `worktree add`, `merge`, `fetch`, `push`, via gob-exec.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gob_exec::Outcome;
use tracing::{debug, info, warn};

use crate::{GitError, Repo, SpawnClass, git_spec};

/// The result of [`Repo::merge_branch`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeOutcome {
    /// The branch is already contained in the worktree's `HEAD`; nothing ran.
    UpToDate,
    /// `HEAD` moved forward to the branch tip.
    FastForward,
    /// A merge commit was created.
    Merged,
    /// The merge stopped with these conflicted paths left in the index.
    Conflicts(Vec<String>),
}

const TIMEOUT: Duration = Duration::from_secs(300);

impl Repo {
    // frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
    fn run_git(
        &self,
        class: SpawnClass,
        cwd: &Path,
        args: &[&str],
    ) -> Result<(i32, String), GitError> {
        debug_assert!(class.is_git());
        let mut spec = git_spec(cwd, args, TIMEOUT);
        if matches!(class, SpawnClass::GitFetch | SpawnClass::GitPush) {
            // a repository-config remote such as `ext::cmd` must not run a program
            spec.env.push(crate::remote::protocol_env());
        }
        let joined = args.join(" ");
        info!(class = class.label(), args = %joined, "spawn fallback");
        let out = self.runner.run(&spec).map_err(|e| GitError::Spawn {
            args: joined.clone(),
            detail: e.to_string(),
        })?;
        match out.status {
            Outcome::Exited(code) => Ok((code, format!("{}{}", out.stdout, out.stderr))),
            other => Err(GitError::Spawn {
                args: joined,
                detail: format!("{other:?}: {}", out.stderr),
            }),
        }
    }

    /// Create a linked worktree at `path` on `branch`, creating the branch from `start_point` when it does not exist.
    ///
    /// Spawns `git worktree add` (class [`SpawnClass::GitWorktreeAdd`]) because
    /// gix 0.87 has no worktree-add write path.
    ///
    /// # Errors
    /// [`GitError::Spawn`] when git is missing or exits non-zero, or when `branch` or
    /// `start_point` is refused before any spawn (an option-like, whitespace or `..` value).
    // frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
    pub fn worktree_add(
        &self,
        path: &Path,
        branch: &str,
        start_point: &str,
    ) -> Result<(), GitError> {
        crate::remote::check_branch(branch)?;
        crate::remote::check_rev_arg("start point", start_point)?;
        let cwd = self.work_dir().unwrap_or_else(|| self.git_dir());
        let p = gob_path::Shown::with_home(path, None).to_string();
        let exists = self
            .gix
            .try_find_reference(&format!("refs/heads/{branch}"))
            .map_err(|e| GitError::Ref(e.to_string()))?
            .is_some();
        let args: Vec<&str> = if exists {
            vec!["worktree", "add", "--", &p, branch]
        } else {
            vec!["worktree", "add", "-b", branch, "--", &p, start_point]
        };
        let (code, text) = self.run_git(SpawnClass::GitWorktreeAdd, cwd, &args)?;
        if code == 0 {
            Ok(())
        } else {
            Err(GitError::Spawn {
                args: args.join(" "),
                detail: text,
            })
        }
    }

    /// Merge `branch` into the checkout at `into_worktree`.
    ///
    /// Containment is decided in-process with gix (no spawn when already
    /// merged). Applying a merge to a worktree and index is outside gix's
    /// write path, so the merge itself is one `git merge --no-edit` spawn
    /// (class [`SpawnClass::GitMerge`]); conflicted paths are then read from the
    /// index stages without a second spawn and the conflicted state is left for the caller.
    ///
    /// # Errors
    /// [`GitError::Spawn`] when git is missing or fails for a reason other than conflicts.
    pub fn merge_branch(
        &self,
        into_worktree: &Path,
        branch: &str,
    ) -> Result<MergeOutcome, GitError> {
        let target = Repo::discover(into_worktree)?;
        let head = target
            .head()?
            .oid
            .ok_or_else(|| GitError::Unsupported("cannot merge into an unborn branch".into()))?;
        let theirs = target.rev_parse(branch)?;
        let base = target
            .gix
            .merge_base(head, theirs)
            .ok()
            .map(gix::Id::detach);
        if base == Some(theirs) {
            debug!(branch, "already up to date");
            return Ok(MergeOutcome::UpToDate);
        }
        let ff = base == Some(head);
        let (code, text) = self.run_git(
            SpawnClass::GitMerge,
            into_worktree,
            &["merge", "--no-edit", "--", branch],
        )?;
        if code == 0 {
            return Ok(if ff {
                MergeOutcome::FastForward
            } else {
                MergeOutcome::Merged
            });
        }
        let conflicts = Repo::discover(into_worktree)?.conflicted_paths()?;
        if conflicts.is_empty() {
            return Err(GitError::Spawn {
                args: format!("merge --no-edit {branch}"),
                detail: text,
            });
        }
        warn!(branch, count = conflicts.len(), "merge left conflicts");
        Ok(MergeOutcome::Conflicts(conflicts))
    }

    /// Paths with unmerged (stage > 0) index entries.
    fn conflicted_paths(&self) -> Result<Vec<String>, GitError> {
        use gix::bstr::ByteSlice;
        let index = self
            .gix
            .open_index()
            .map_err(|e| GitError::Index(e.to_string()))?;
        let mut v: Vec<String> = index
            .entries()
            .iter()
            .filter(|e| e.stage_raw() != 0)
            .map(|e| crate::status::path_key(e.path(&index).as_bytes()))
            .collect();
        v.dedup();
        Ok(v)
    }

    /// Push `refspec` to `remote`.
    ///
    /// Spawns `git push` (class [`SpawnClass::GitPush`]); gix has no push transport.
    ///
    /// # Errors
    /// [`GitError::Spawn`] when git is missing or the push is rejected.
    // frob:ticket 01M8MR4X2T05MNY56DRJ45Q4M7
    // frob:ticket 01M91R3CYHZKMNNJK27QH11ZB9
    pub fn push(&self, remote: &str, refspec: &str) -> Result<(), GitError> {
        crate::remote::check_remote(remote)?;
        crate::remote::check_refspec(refspec)?;
        let cwd: PathBuf = self
            .work_dir()
            .unwrap_or_else(|| self.git_dir())
            .to_path_buf();
        let (code, text) =
            self.run_git(SpawnClass::GitPush, &cwd, &["push", "--", remote, refspec])?;
        if code == 0 {
            Ok(())
        } else {
            Err(GitError::Spawn {
                args: format!("push {remote} {refspec}"),
                detail: text,
            })
        }
    }

    /// Fetch `branch` of `remote` into `refs/remotes/<remote>/<branch>`, shallowly when this repository is shallow.
    ///
    /// Spawns `git fetch` (class [`SpawnClass::GitFetch`]); a shallow or single-branch
    /// clone has no tracking ref for other branches until this runs. The ref is
    /// force-updated; no tags are fetched.
    ///
    /// # Errors
    /// [`GitError::Spawn`] when git is missing, the remote is unreachable or the branch is not on it.
    // frob:ticket 01M8MR4X2T05MNY56DRJ45Q4M7
    pub fn fetch_branch(&self, remote: &str, branch: &str) -> Result<(), GitError> {
        crate::remote::check_remote(remote)?;
        crate::remote::check_branch(branch)?;
        let cwd: PathBuf = self
            .work_dir()
            .unwrap_or_else(|| self.git_dir())
            .to_path_buf();
        let refspec = format!("+refs/heads/{branch}:refs/remotes/{remote}/{branch}");
        let mut args = vec!["fetch", "--no-tags", "--quiet"];
        if self.is_shallow() {
            args.push("--depth=1");
        }
        args.push("--");
        args.push(remote);
        args.push(&refspec);
        let (code, text) = self.run_git(SpawnClass::GitFetch, &cwd, &args)?;
        if code == 0 {
            info!(remote, branch, "fetched ticket branch");
            Ok(())
        } else {
            warn!(remote, branch, "fetch failed");
            Err(GitError::Spawn {
                args: args.join(" "),
                detail: text,
            })
        }
    }

    /// True when this repository is a shallow clone (its common dir has a `shallow` file).
    #[must_use]
    pub fn is_shallow(&self) -> bool {
        self.common_dir().join("shallow").is_file()
    }
}
