//! The few git commands the pass spawns, through the repository's own runner.
// frob:ticket 01M424QEMYGC9VZZYX9BZXZK29

use gob_path::Shown;
use std::path::Path;
use std::time::Duration;

use gob_git::{GitOpts, Repo};

/// Wall-clock limit of one git spawn.
const TIMEOUT: Duration = Duration::from_secs(60);

/// Run `git <args>` in `cwd`: `(exit code, stdout then stderr)`.
///
/// # Errors
///
/// The runner's error text when git cannot be spawned or is killed by the timeout.
// frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
pub fn git(repo: &Repo, cwd: &Path, args: &[&str]) -> Result<(i32, String), String> {
    tracing::debug!(args = %args.join(" "), cwd = %Shown::of(cwd), "gc git spawn");
    let out = repo
        .git(cwd, args, &GitOpts::with_timeout(TIMEOUT))
        .map_err(|e| e.to_string())?;
    Ok((out.code, out.text))
}
