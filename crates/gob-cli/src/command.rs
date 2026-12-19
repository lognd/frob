//! The [`Command`] trait and its type-erased registration.

use clap::ArgMatches;
use gob_rules::Finding;
use schemars::JsonSchema;
use serde::Serialize;

use crate::context::Context;
use crate::error::{CliError, FindingsFailure, Outcome, clear_notes, take_notes};
use crate::meta::{CommandMeta, Described};

/// A verb: parse its flags, run, return typed data.
///
/// Derive [`Described`] with `#[derive(Command)]` for the metadata, implement
/// this trait for the behavior, and register it with
/// [`Cli::register`](crate::Cli::register).
pub trait Command: Described + Sized + 'static {
    /// The `data` payload type; its JSON schema backs `--schema`.
    type Data: Serialize + JsonSchema;

    /// Add this verb's own flags and positionals to its clap command.
    #[must_use]
    fn configure(cmd: clap::Command) -> clap::Command {
        cmd
    }

    /// Build the verb from its parsed flags.
    ///
    /// # Errors
    ///
    /// [`CliError::Usage`] when the flags are inconsistent in a way clap
    /// cannot express.
    fn from_matches(matches: &ArgMatches) -> Result<Self, CliError>;

    /// Execute against the resolved global flags.
    ///
    /// # Errors
    ///
    /// Any [`CliError`]; the root maps it to an exit code and an envelope.
    fn run(&self, ctx: &Context) -> Outcome<Self::Data>;
}

/// Add the flags and positionals declared by the `#[derive(clap::Args)]` struct `A` to `cmd`.
///
/// Use it as the body of [`Command::configure`] so each flag is declared once, on the struct.
#[must_use]
pub fn augment<A: clap::Args>(cmd: clap::Command) -> clap::Command {
    // Derive resets `about`/`long_about` from the struct docs; the verb's CommandMeta owns them.
    let about = cmd.get_about().cloned();
    let long_about = cmd.get_long_about().cloned();
    let mut cmd = A::augment_args(cmd);
    if let Some(a) = about {
        cmd = cmd.about(a);
    }
    if let Some(l) = long_about {
        cmd = cmd.long_about(l);
    }
    cmd
}

/// Read the `#[derive(clap::Args)]` struct `A` from the parsed `matches`, with no string lookups.
///
/// Use it as the first line of [`Command::from_matches`]; cross-flag checks follow it.
///
/// # Errors
///
/// [`CliError::Usage`] when clap cannot build `A` from the matches.
pub fn parse<A: clap::FromArgMatches>(matches: &ArgMatches) -> Result<A, CliError> {
    A::from_arg_matches(matches).map_err(|e| {
        tracing::debug!(error = %e, "verb flags did not convert");
        CliError::Usage(e.to_string())
    })
}

/// A verb result with the data already serialized.
#[derive(Debug)]
pub(crate) struct Erased {
    pub data: serde_json::Value,
    pub findings: Vec<Finding>,
    pub warnings: Vec<String>,
    pub already: bool,
    pub rendered: Option<Vec<String>>,
    pub freshness: Option<gob_diagnostics::EnvelopeFreshness>,
    pub next_command: Option<gob_diagnostics::RemedyCommand>,
}

/// One registered verb with its type-erased entry points.
#[derive(Clone)]
pub(crate) struct Registered {
    pub meta: &'static CommandMeta,
    pub configure: fn(clap::Command) -> clap::Command,
    pub run: fn(&ArgMatches, &Context) -> Result<Erased, CliError>,
    pub schema: fn() -> serde_json::Value,
}

impl Registered {
    /// Erase `C`: its flags, runner and schema become plain function pointers.
    pub(crate) fn of<C: Command>() -> Self {
        Self {
            meta: &<C as Described>::META,
            configure: C::configure,
            run: |matches, ctx| {
                clear_notes();
                let verb = C::from_matches(matches)?;
                let payload = verb.run(ctx)?;
                let data = serde_json::to_value(&payload.data).map_err(CliError::internal)?;
                let mut warnings = payload.warnings;
                warnings.extend(take_notes());
                if data.get("ok") == Some(&serde_json::Value::Bool(false)) {
                    return Err(data_not_ok(C::META.verb, data, &payload.findings, warnings));
                }
                Ok(Erased {
                    data,
                    findings: payload.findings,
                    warnings,
                    already: payload.already,
                    rendered: payload.rendered,
                    freshness: payload.freshness,
                    next_command: payload.next_command,
                })
            },
            schema: || {
                serde_json::to_value(schemars::schema_for!(C::Data))
                    .unwrap_or_else(|e| unreachable!("schema values convert to JSON: {e}"))
            },
        }
    }
}

// frob:ticket 01M9735FKZQYEXEMFNAGXCKZ2P
/// One `CODE message` line per entry of the `issues` and `pm_issues` arrays in a verb's data, so the text view lists what the summary points at.
fn data_issue_lines(data: &serde_json::Value) -> Vec<String> {
    ["issues", "pm_issues"]
        .iter()
        .filter_map(|key| data.get(key)?.as_array())
        .flatten()
        .filter_map(|i| {
            let code = i.get("code")?.as_str()?;
            let message = i.get("message")?.as_str()?;
            Some(format!("{code} {message}"))
        })
        .collect()
}

// frob:ticket 01M4FG552GZ9FMB000B76AS8XH
/// The failure for a verb whose own `data.ok` is false: the envelope `ok` may not contradict it (docs/design/shared/cli-contract.md section 2).
///
/// Data, findings and warnings are kept; the exit is 1 like any other gate that found problems.
fn data_not_ok(
    verb: &str,
    data: serde_json::Value,
    findings: &[Finding],
    warnings: Vec<String>,
) -> CliError {
    let sources = gob_diagnostics::MemorySources::new();
    let registry = gob_rules::Registry::global();
    let records: Vec<_> = findings
        .iter()
        .map(|f| gob_diagnostics::FindingRecord::from_finding(f, &sources, registry))
        .collect();
    let detail = findings
        .iter()
        .map(|f| format!("{} {}", f.rule, f.message))
        .chain(data_issue_lines(&data))
        .collect::<Vec<_>>()
        .join("\n");
    tracing::info!(
        verb,
        findings = records.len(),
        "data.ok is false; envelope ok follows"
    );
    CliError::Findings(Box::new(FindingsFailure {
        // frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
        summary: if records.is_empty() {
            format!(
                "{verb} reports ok: false; the problems are in `data` (issues, pm_issues), not findings"
            )
        } else {
            format!("{verb} reports ok: false ({} finding(s))", records.len())
        },
        detail,
        detail_on_stdout: false,
        data,
        findings: records,
        warnings,
        next_command: None,
    }))
}
