//! In-process git for every goblin.
//!
//! Reads go through `gix` (pinned at 0.87.1; 0.88.0 does not resolve on
//! crates.io at the time of writing). The ledger write primitive
//! [`Repo::commit_paths`] builds a tree from a ref's tip plus the changed
//! paths (never from an index), writes a commit, and moves the ref by
//! compare-and-swap. Annotated tags and first-parent history are in process (`Repo::create_annotated_tag`).
//! Only three operations spawn `git`, through `gob-exec`
//! so the spawn counter sees them: `worktree add`, `merge`, `push`; see
//! [`SpawnClass`]. Design: `docs/design/shared/architecture.md` section 1 to 3, decision D23.

mod backend;
mod content;
mod error;
mod fallback;
mod git_spec;
mod history;
mod history_cache;
mod ledger;
mod read;
mod relpath;
mod remote;
mod run;
mod session;
mod spawn;
mod status;
mod tag;

pub use backend::{GitContentBackend, install_content_backend};
pub use content::{WorktreeReader, WorktreeSource};
pub use error::GitError;
pub use fallback::MergeOutcome;
pub use git_spec::git_spec;
pub use gob_path::PathError;
pub use history::{
    DEFAULT_NOISE, DEFAULT_SKIP_SUBJECTS, HistoryOpts, HistoryWindow, LOG_FORMAT, LogMemo,
    PathChange, REASON_SHALLOW, RawCommit, Transaction, TxKey, follow_renames, parse_log, resolve,
    ticket_of, transactions,
};
pub use history_cache::{
    CODE_CORRUPT, CODE_REBUILT, CODE_VERSION, CODE_WRITE, CacheNote, CacheSource, CachedWindow,
    HistoryCache,
};
pub use ledger::{CommitOptions, CommitOutcome, UnsyncedCheckout};
pub use read::{Head, MAX_BATCH_READ_BYTES, MAX_READ_BYTES, Repo, WorktreeInfo};
pub use relpath::RelPath;
pub use remote::{
    RemoteProbe, RemoteRef, RemoteRun, batch_ssh_command, is_push_rejection, parse_head_symref,
    parse_ls_remote, validate_branch, validate_remote,
};
pub use run::{GitOpts, GitOut, run_git};
pub use session::DiscoverScope;
pub use spawn::SpawnClass;
pub use status::{ChangeKind, ChangedPath, StatusEntry, StatusKind, StatusOptions, TreeRef};
pub use tag::{CommitInfo, TagInfo};

/// A git object id (SHA-1 today); re-exported from gix.
pub use gix::ObjectId as Oid;
