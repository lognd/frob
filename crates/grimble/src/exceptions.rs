//! `exceptions list`: every exception written in the model and how many findings it parked.

use gob_cli::{CliError, Command, Context, Outcome, Payload};
use grimble_check::{CheckOptions, exceptions_json};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

use crate::workspace::{check_error, locate_root};

/// List the `accept`, `defer` and `hotfix` exceptions of the model with their suppress counts.
#[derive(Debug, Clone, Copy, Default, gob_cli::Command)]
#[command(
    verb = "exceptions list",
    next = "check",
    topic = "debt",
    example = "exceptions list",
    product = "grimble",
    exits(ok, refused, usage, internal)
)]
pub struct ExceptionsList;

/// Output of `exceptions list`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct ExceptionsData {
    /// Number of exceptions.
    pub count: usize,
    /// The records, in the shape of the sibling document's `exceptions` array.
    pub exceptions: Vec<Value>,
}

impl Command for ExceptionsList {
    type Data = ExceptionsData;

    fn from_matches(_matches: &gob_cli::clap::ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    // frob:ticket 01MA5Z1A1D08S6PNV6CN8R19K2
    fn run(&self, ctx: &Context) -> Outcome<ExceptionsData> {
        let root = locate_root(&ctx.cwd);
        list(&root).map(|p| crate::no_model::mark(p, &root))
    }
}

/// The exceptions of the model at `root` as a payload.
// frob:ticket 01MA5Z1A1D08S6PNV6CN8R19K2
fn list(root: &std::path::Path) -> Outcome<ExceptionsData> {
    // Read-only view: leave no telemetry or precision history behind.
    let options = CheckOptions {
        skip_telemetry: true,
        ..CheckOptions::default()
    };
    let run = grimble_check::run(root, &options).map_err(check_error)?;
    let exceptions = exceptions_json(&run);
    tracing::info!(count = exceptions.len(), "exceptions listed");
    Ok(Payload::new(ExceptionsData {
        count: exceptions.len(),
        exceptions,
    }))
}
