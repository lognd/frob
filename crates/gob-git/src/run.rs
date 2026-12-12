//! The one audited way to spawn a local `git` command, with `index.lock` backoff.
// frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX

use std::path::Path;
use std::time::Duration;

use gob_exec::{Outcome, Runner};

use crate::{GitError, Repo, git_spec};

/// Attempts a git command gets while another process holds a git lock file.
const LOCK_ATTEMPTS: u32 = 8;
/// First backoff ceiling after a lock collision; doubles per attempt up to [`LOCK_BACKOFF_MAX`].
const LOCK_BACKOFF_BASE: Duration = Duration::from_millis(100);
/// Largest backoff ceiling after a lock collision.
const LOCK_BACKOFF_MAX: Duration = Duration::from_secs(2);

/// How one [`Repo::git`] spawn is bounded and configured.
#[derive(Debug, Clone)]
pub struct GitOpts {
    /// Wall-clock limit of one spawn.
    pub timeout: Duration,
    /// Extra environment variables for the child.
    pub env: Vec<(String, String)>,
    /// Retry with backoff while a concurrent writer holds a git lock.
    pub lock_retry: bool,
}

impl GitOpts {
    /// Options with `timeout`, no extra environment and lock retry on.
    pub fn with_timeout(timeout: Duration) -> Self {
        Self {
            timeout,
            env: Vec::new(),
            lock_retry: true,
        }
    }

    /// These options with one more child environment variable.
    #[must_use]
    pub fn env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.to_owned(), value.to_owned()));
        self
    }
}

impl Default for GitOpts {
    fn default() -> Self {
        Self::with_timeout(Duration::from_secs(60))
    }
}

/// The exit code and output of a finished git process.
#[derive(Debug, Clone)]
pub struct GitOut {
    /// Process exit code.
    pub code: i32,
    /// Stdout followed by stderr, secrets redacted; for messages and logs.
    pub text: String,
    /// Stdout alone, exactly as git wrote it (not redacted); the text structured output is parsed from, never logged.
    pub stdout: String,
    /// Stderr alone, as git wrote it.
    pub stderr: String,
}

impl GitOut {
    /// True when git exited zero.
    pub fn ok(&self) -> bool {
        self.code == 0
    }
}

/// True when git's output says it could not take `index.lock` (or another `.lock`) because it exists,
/// or (Windows) could not open a `.git` file a concurrent writer was mid-rename on ("Permission denied").
// frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
pub(crate) fn is_lock_collision(text: &str) -> bool {
    (text.contains(".lock")
        && (text.contains("File exists") || text.contains("another git process")))
        || (text.contains("unable to access") && text.contains("Permission denied"))
}

/// Run `git <args>` in `cwd` on `runner` once.
// frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
fn spawn_once(
    runner: &Runner,
    cwd: &Path,
    args: &[&str],
    opts: &GitOpts,
) -> Result<GitOut, GitError> {
    let mut spec = git_spec(cwd, args, opts.timeout);
    spec.env.extend(opts.env.iter().cloned());
    let joined = args.join(" ");
    tracing::debug!(args = %joined, "git spawn");
    let out = runner.run(&spec).map_err(|e| GitError::Spawn {
        args: joined.clone(),
        detail: e.to_string(),
    })?;
    match out.status {
        Outcome::Exited(code) => Ok(GitOut {
            code,
            text: format!("{}{}", out.stdout, out.stderr),
            stdout: out.stdout_raw,
            stderr: out.stderr,
        }),
        other => Err(GitError::Spawn {
            args: joined,
            detail: format!("{other:?}: {}", out.stderr),
        }),
    }
}

/// Run `git <args>` in `cwd` on `runner`, retrying with backoff while a lock is held when `opts.lock_retry`.
///
/// # Errors
/// [`GitError::Spawn`] when git cannot be spawned or does not exit (timeout, signal); a non-zero exit is `Ok`.
// frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
pub fn run_git(
    runner: &Runner,
    cwd: &Path,
    args: &[&str],
    opts: &GitOpts,
) -> Result<GitOut, GitError> {
    run_git_paced(
        runner,
        cwd,
        args,
        opts,
        (LOCK_BACKOFF_BASE, LOCK_BACKOFF_MAX),
        &std::thread::sleep,
    )
}

/// [`run_git`] with an explicit `(base, max)` backoff and an injected `pause_for`, so a test need not wait seconds.
// frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
pub(crate) fn run_git_paced(
    runner: &Runner,
    cwd: &Path,
    args: &[&str],
    opts: &GitOpts,
    (base, max): (Duration, Duration),
    pause_for: &dyn Fn(Duration),
) -> Result<GitOut, GitError> {
    let mut run = spawn_once(runner, cwd, args, opts)?;
    if !opts.lock_retry {
        return Ok(run);
    }
    for attempt in 1..LOCK_ATTEMPTS {
        if run.ok() || !is_lock_collision(&run.text) {
            return Ok(run);
        }
        // Half the ceiling fixed, half jittered, so racing processes spread out.
        let pause = gob_time::equal_jitter(
            gob_time::backoff_ceiling(base, max, attempt),
            attempt,
            "git-lock",
        );
        tracing::warn!(attempt, ?pause, args = %args.join(" "), "git lock held by another process; backing off");
        pause_for(pause);
        run = spawn_once(runner, cwd, args, opts)?;
    }
    if !run.ok() && is_lock_collision(&run.text) {
        tracing::warn!(args = %args.join(" "), "git lock still held after the retry budget");
    }
    Ok(run)
}

impl Repo {
    /// Run `git <args>` in `cwd` through this repository's runner (the spawn counter sees it),
    /// retrying with backoff on a held `index.lock` unless `opts.lock_retry` is off.
    ///
    /// # Errors
    /// [`GitError::Spawn`] when git cannot be spawned or does not exit; a non-zero exit is `Ok` (see [`GitOut::code`]).
    // frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
    pub fn git(&self, cwd: &Path, args: &[&str], opts: &GitOpts) -> Result<GitOut, GitError> {
        run_git(self.runner(), cwd, args, opts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
    // frob:tests crates/gob-git/src/run.rs::run_git_paced
    #[test]
    fn a_git_command_waits_out_a_held_index_lock() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        std::fs::write(dir.path().join("f.txt"), "x\n").expect("file");
        let lock = repo.git_dir().join("index.lock");
        std::fs::write(&lock, b"").expect("lock");
        let opts = GitOpts::default();
        let blocked =
            spawn_once(repo.runner(), dir.path(), &["add", "f.txt"], &opts).expect("spawn");
        assert!(
            !blocked.ok() && is_lock_collision(&blocked.text),
            "{}",
            blocked.text
        );
        // The injected pause stands in for the wait: the other process releases the lock "during" it.
        let release_on_pause = |_: Duration| std::fs::remove_file(&lock).expect("release");
        let run = run_git_paced(
            repo.runner(),
            dir.path(),
            &["add", "f.txt"],
            &opts,
            (Duration::from_millis(50), Duration::from_millis(400)),
            &release_on_pause,
        )
        .expect("git");
        assert!(!lock.exists(), "the pause released the lock");
        assert!(run.ok(), "retried until the lock cleared: {}", run.text);
    }

    // frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
    // frob:tests crates/gob-git/src/run.rs::run_git_paced
    #[test]
    fn lock_retry_off_returns_the_first_collision() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        std::fs::write(dir.path().join("f.txt"), "x\n").expect("file");
        std::fs::write(repo.git_dir().join("index.lock"), b"").expect("lock");
        let opts = GitOpts {
            lock_retry: false,
            ..GitOpts::default()
        };
        let never = |_: Duration| unreachable!("no retry pause");
        let run = run_git_paced(
            repo.runner(),
            dir.path(),
            &["add", "f.txt"],
            &opts,
            (Duration::from_millis(1), Duration::from_millis(2)),
            &never,
        )
        .expect("git");
        assert!(!run.ok());
    }

    // frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
    // frob:tests crates/gob-git/src/run.rs::is_lock_collision
    #[test]
    fn only_lock_collisions_are_retried() {
        assert!(is_lock_collision(
            "fatal: Unable to create '/r/.git/index.lock': File exists."
        ));
        assert!(!is_lock_collision("fatal: not a git repository"));
        assert!(!is_lock_collision(
            "error: Your local changes would be overwritten"
        ));
    }
}
