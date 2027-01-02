//! The `grimble` product: a [`gob_product::Product`] impl plus its own verbs.
//!
//! [`cli`] assembles the root; `main` only runs it. The generic `check` (the `gob.sibling/1`
//! document) and `doctor` verbs come from `gob-product`; grimble adds [`ack`] (`grimble.lock`),
//! [`init`], [`fmt_cmd`] and [`exceptions`] and holds its own [`doctor`] rows. The built-in
//! `schema` verb comes from `gob-cli`. The `[compute]`, `[packs]`, `[check]` and `[perf]`
//! config tables register through `grimble-check` and `gob-check`. No frob crate is linked (the
//! boundary test in `tests/it/boundary.rs`).

// frob:ticket 01M47QSGHYD2EQ4552V1B4EEQZ
pub mod ack;
pub mod approve;
pub mod approve_flows;
pub mod baseline_cmd;
pub mod config_diff;
pub mod config_for;
pub mod docs_plan;
pub mod doctor;
pub mod exceptions;
mod explain_claim;
pub mod explain_cmd;
mod explain_flow;
pub mod fmt_cmd;
pub mod graph_cmd;
pub mod groups;
pub mod init;
mod links_cmd;
pub mod matrix_cmd;
pub mod next_cmd;
mod no_model;
pub mod plan_view;
pub mod presence;
pub mod rule_cmd;
pub mod serve_mcp;
pub mod serve_tools;
pub mod show_cmd;
pub mod shrink_cmd;
pub mod status_cmd;
pub mod tutorial_cmd;
pub mod vet_cmd;
pub mod vet_refresh;
pub mod vmodel_view;
pub mod vocab_page;
pub mod why_cmd;
mod workspace;

use std::path::Path;

use gob_cli::clap::ArgMatches;
use gob_cli::{Cli, Context, Outcome};
use gob_product::{CheckOptions, Product, ProductRun};
use serde_json::Value;

/// Product name, also the config file stem (`grimble.toml`).
pub const PRODUCT: &str = "grimble";

/// The grimble-only flags of `check`, declared once so no verb reads a flag by string name.
#[derive(Debug, Clone, Copy, clap::Args)]
struct CheckFlags {
    /// Print a compact summary (under 64 KB) instead of the whole document, in text and JSON mode alike.
    #[arg(long)]
    summary: bool,
}

/// Replace the data of a finished `check` with `summary` when one was asked for.
///
/// The gate verdict, the exit code and the warnings are untouched; a gate failure keeps its
/// message and only its data is swapped, so `--summary` is as strict as the full run.
fn with_summary(outcome: Outcome<Value>, summary: Option<Value>) -> Outcome<Value> {
    let Some(summary) = summary else {
        return outcome;
    };
    tracing::debug!("check data replaced by the summary");
    match outcome {
        Ok(mut payload) => {
            payload.data = summary;
            Ok(payload)
        }
        Err(gob_cli::CliError::Gate {
            message, warnings, ..
        }) => Err(gob_cli::CliError::Gate {
            message,
            data: summary,
            warnings,
        }),
        Err(other) => Err(other),
    }
}

/// grimble as a [`Product`]: the generic verbs plus `ack`, `init`, `fmt` and `exceptions list`.
#[derive(Debug, Clone, Copy, Default)]
pub struct GrimbleProduct;

gob_product::register_commands!(GrimbleProduct);

impl Product for GrimbleProduct {
    const NAME: &'static str = PRODUCT;
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const DOCTOR_SUMMARY: &'static str = "Report adapter fidelity per language, how each model file parses and the state of grimble.toml.";
    const REQUIRES_CONFIG: bool = false;

    type CheckData = Value;
    type Doctor = doctor::DoctorData;

    fn check(
        ctx: &Context,
        root: &Path,
        opts: &CheckOptions,
        matches: &ArgMatches,
    ) -> Outcome<Value> {
        // frob:ticket 01M4HEMDB8A1X1RQFNVJB1G32M
        let summarize = gob_cli::parse::<CheckFlags>(matches)?.summary;
        let run = grimble_check::run(
            root,
            &grimble_check::CheckOptions {
                only: opts.only.clone(),
                fail_on: opts.fail_on,
                base: opts.base.clone(),
                ticket_scope: opts.ticket_scope.clone(),
                skip_telemetry: false,
            },
        )
        .map(|run| {
            let document = grimble_check::sibling_document(&run);
            let summary =
                summarize.then(|| grimble_check::summary_with_matrix(&document, &run.matrix));
            let mut warnings = run.warnings;
            // frob:ticket 01M406M2HX6Z6SEGM6HRPQKHAV
            if let Some(base) = opts.base.as_deref() {
                warnings.extend(vet_cmd::check_warnings(root, base));
            }
            (
                ProductRun {
                    report: run.report,
                    document,
                    warnings,
                },
                summary,
            )
        });
        let (run, summary) = match run {
            Ok((run, summary)) => (Ok(run), summary),
            Err(e) => (Err(e), None),
        };
        // frob:ticket 01MA5Z1A1D08S6PNV6CN8R19K2
        let outcome = gob_product::sibling_check(Self::NAME, ctx, run);
        with_summary(outcome.map(|p| no_model::mark(p, root)), summary)
    }

    fn configure_check(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<CheckFlags>(gob_product::shared_flags(cmd))
    }

    fn doctor(_ctx: &Context, root: &Path, _matches: &ArgMatches) -> Outcome<doctor::DoctorData> {
        doctor::report(root)
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    fn register(cli: Cli) -> Cli {
        gob_cli::register_verbs!(
            baseline_cmd::register(cli).with_groups(groups::GROUPS),
            next_cmd::Next,
            ack::Ack,
            approve::Approve,
            // frob:ticket 01M3ZX7ZD77ZW385N5B992NX3A
            explain_cmd::Explain,
            tutorial_cmd::Tutorial,
            init::Init,
            fmt_cmd::Fmt,
            // frob:ticket 01M3ZX7K04VN51PGCXT9DCYMWB
            config_for::ConfigFor,
            // frob:ticket 01MAFZ4E1R8GHF1WN3K9WVJV9T
            config_for::ConfigDiffVerb,
            exceptions::ExceptionsList,
            // frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
            docs_plan::DocsPlan,
            // frob:ticket 01M406M2HX6Z6SEGM6HRPQKHAV
            vet_cmd::Vet,
            // frob:ticket 01M6R956D5SKEVNBREQM8X95K5
            vet_refresh::VetRefresh,
            // frob:ticket 01M5A5F8CN6EKHGV1C4QZCQZMP
            shrink_cmd::Shrink,
            // frob:ticket 01M4GYBTXAPBEX9QYWYX5FKR67
            status_cmd::Status,
            // frob:ticket 01M4FDBBXG990QVX35HERF5VCQ
            graph_cmd::Graph,
            // frob:ticket 01M5A75BY0FCJY0YXHRN8ZASNE
            // frob:ticket 01M5XNNJXHY369P16NZJMQ3SX6
            why_cmd::Why,
            // frob:ticket 01M6PYY41NPK1CHN3RZ9C821MB
            show_cmd::Show,
            show_cmd::Trace,
            rule_cmd::RuleTest,
            rule_cmd::RuleCheck,
            rule_cmd::RuleWordList,
            rule_cmd::RuleWordShow,
            rule_cmd::RuleFmt,
            // frob:ticket 01M3ZX7HCQYMTNB9S8ANCZA04W
            rule_cmd::RuleNew,
            rule_cmd::RuleWhy,
            // frob:ticket 01MADYTJKVFXH33RCN8T2D1028
            rule_cmd::RuleFix,
        )
    }
}

/// The fully registered `grimble` command-line root.
pub fn cli() -> Cli {
    gob_product::cli::<GrimbleProduct>()
}
