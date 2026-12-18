//! Bounded process execution for every goblin.
//!
//! `gob-exec` (with `gob-git`) is the only crate allowed to reference
//! `std::process`; the [`proc001`] scan enforces that. Every spawn goes
//! through a [`Runner`], which bounds concurrency with a semaphore, logs
//! the argv, duration and exit under an `exec.spawn` span, kills the whole
//! process group on timeout, caps captured output, redacts stdout and stderr (stdout also raw, for payload parsing) with
//! [`gob_log::redact`], and counts spawns (see [`SpawnCount`]). A caller that needs only
//! specific variables passes an [`EnvPolicy::Scrub`] allowlist to [`Runner::run_with_env`]; a
//! secret-shaped name is never inherited, only added explicitly per spawn.
//! Design: `docs/design/shared/architecture.md` section 3, `docs/design/shared/architecture.md` section 1.9.

mod cmdline;
mod counter;
mod discover;
mod env;
mod error;
mod liveness;
mod pack;
mod prereq;
pub mod proc001;
mod program;
mod runner;
mod running;
mod semaphore;

pub use cmdline::{Arg, Shell, command_line};
pub use counter::{SpawnCount, assert_spawns};
pub use discover::{
    Origin, Platform, Sibling, beside_dirs, executable_names, find_sibling, path_dirs, plan,
    tool_env_dirs, tool_env_roots,
};
pub use env::{BASELINE, EnvPolicy, is_secret_shaped};
pub use error::ExecError;
pub use liveness::pid_alive;
pub use prereq::{require_sh, sh_available};
// frob:ticket 01M4M52WKHGXADHPQ08J1AS8BJ
pub use gob_fs::{
    Style, canonical, has_dot_component, path_has_dot_component, path_strictly_inside,
    simplify_verbatim, strictly_inside,
};
// frob:ticket 01M3ZX7VPGRERTZNVS5VR437JY
pub use pack::{PACK_ENV, ProcessPack, digest_file, resolve_pack};
pub use program::Program;
pub use runner::{DEFAULT_OUTPUT_CAP, Limits, Outcome, Output, Runner, Spec, set_ambient_env};
pub use running::{RunningChild, running_children};
