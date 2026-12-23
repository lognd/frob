//! The error set of this crate and its mapping to CLI errors.

use std::path::PathBuf;

use gob_cli::{CliError, Refusal, RefusalClass};
use gob_git::GitError;
use gob_lock::{LockError, PlanError};
use gob_symbols::ResolveError;

/// Why collecting inputs, acking or querying failed.
#[derive(Debug, thiserror::Error)]
pub enum AckError {
    /// The repository walk failed.
    #[error("E-ACK-WALK: {0}")]
    Walk(#[from] gob_walk::WalkError),
    /// `frob.lock` could not be read, parsed or written.
    #[error(transparent)]
    Lock(#[from] LockError),
    /// A git operation failed.
    #[error(transparent)]
    Git(#[from] GitError),
    /// A repository path was refused.
    #[error(transparent)]
    Path(#[from] gob_git::PathError),
    /// A target names no symbol, or several.
    #[error("E-ACK-RESOLVE: `{input}`: {source}")]
    Resolve {
        /// What the caller typed.
        input: String,
        /// Why it did not resolve.
        source: ResolveError,
    },
    /// The ack could not be planned: empty selection, or a stale lock not yet migrated.
    #[error(transparent)]
    Plan(#[from] PlanError),
    /// The checkout has no branch to commit `frob.lock` on.
    #[error("E-ACK-DETACHED: HEAD is detached; check out a branch before acking")]
    DetachedHead,
    // frob:ticket 01MA5DE7VZ6XPRTG5Q2SYJ016Y
    /// A drift tier or reviewer check refused the ack.
    #[error("{code}: {message}")]
    Tier {
        /// The stable refusal code (`E-ACK-TIER`, `E-REVIEW-*`).
        code: &'static str,
        /// What was refused and why.
        message: String,
        /// What to do instead.
        remedy: String,
    },
    /// `frob.toml` (or the `--base-ref`) cannot be trusted to set the drift tiers.
    #[error("E-ACK-CONFIG: {0}")]
    Config(String),
    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    /// An `adopt:` dismissal was malformed or names no open gap.
    #[error("E-ACK-ADOPT: {0}")]
    Adopt(String),
    // frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
    /// A flag value or a revoke target that cannot be used.
    #[error("E-ACK-USAGE: {0}")]
    Usage(String),
    /// A file could not be read.
    #[error("E-ACK-IO: read {path}: {source}")]
    Io {
        /// The file.
        path: PathBuf,
        /// The OS error.
        source: std::io::Error,
    },
}

impl From<AckError> for CliError {
    // frob:ticket 01M963JBEE5DG72PB4B6SF4XPN
    fn from(e: AckError) -> Self {
        match &e {
            AckError::Resolve { .. }
            | AckError::Plan(_)
            | AckError::Config(_)
            | AckError::Usage(_)
            | AckError::Adopt(_) => {
                Self::Usage(e.to_string())
            }
            AckError::Tier {
                code, remedy, ..
            } => Refusal::new(*code, RefusalClass::GuardNeedsAction, e.to_string())
                .with_remedy(remedy.as_str())
                .into(),
            AckError::DetachedHead => Refusal::new(
                "E-ACK-DETACHED",
                RefusalClass::GuardNeedsAction,
                e.to_string(),
            )
            .with_remedy("git switch <branch>")
            .into(),
            AckError::Git(GitError::NoIdentity) => Refusal::new(
                GitError::NoIdentity.code(),
                RefusalClass::GuardNeedsAction,
                e.to_string(),
            )
            .with_remedy("run: git config user.name \"Your Name\"  and  git config user.email \"you@example.com\"  (add --global to set them for every repository), then rerun")
            .into(),
            AckError::Git(
                g @ (GitError::LocalEdits { .. } | GitError::CasExhausted { .. }),
            ) => {
                let class = if matches!(g, GitError::CasExhausted { .. }) {
                    RefusalClass::GuardRetryByWaiting
                } else {
                    RefusalClass::GuardNeedsAction
                };
                Refusal::new(g.code(), class, g.to_string()).into()
            }
            _ => Self::internal(e),
        }
    }
}
