//! Shared command-line root for the goblins (docs/design/shared/cli-contract.md section 1 to 4).
//!
//! A product builds a [`Cli`] with [`Cli::new`], registers each verb type
//! with [`Cli::register`], and calls [`Cli::run`]. A verb is a type that
//! derives [`Command`](macro@Command) (metadata plus an `inventory` entry that
//! [`all_commands`] lists for reference generation) and implements the
//! [`Command`](trait@Command) trait. Global flags: `--format json|text|auto`
//! (`--json`, `--text` as aliases), `--quiet`, `-v`, `--color`, `--cwd`,
//! `--schema`, and `--dry-run` on verbs that opt in. Results are rendered as
//! the gob-diagnostics envelope (JSON) or a text view of it; the root returns
//! the exit code from the one table in docs/design/shared/cli-contract.md section 2. Nothing in this
//! crate writes to stdout or stderr except `emit` in the private render
//! module.

mod audience;
mod cli;
mod command;
mod context;
mod env;
mod error;
mod explain;
mod flag_docs;
mod meta;
mod presence;
mod render;
mod schema_cmd;
mod serve;

// The derive expands to `::gob_cli::...`, which must resolve in this crate too.
extern crate self as gob_cli;

pub use audience::AGENT_MARKERS;
pub use clap;
pub use cli::{Cli, Guard, Presenter, run_for_test, run_for_test_with_env};
pub use command::{Command, augment, parse};
pub use context::{ColorMode, Context, FormatChoice};
pub use env::Env;
pub use error::{CliError, FindingsFailure, Outcome, Payload};
pub use explain::{ExplainArgs, ExplainData, Page, closest, explain, find, pager_command};
pub use flag_docs::{FlagDoc, FlagDocs};
pub use gob_diagnostics::{ExitCode, Refusal, RefusalClass};
pub use gob_macros::Command;
pub use inventory;
pub use meta::{
    CommandEntry, CommandMeta, Described, all_commands, dangling_deprecations, markdown_verbs,
};
pub use presence::{Presence, is_listed_attester};
pub use schema_cmd::{SchemaCmd, SchemaData, SchemaExtension};
pub use serve::{ServeCmd, ServeError};
