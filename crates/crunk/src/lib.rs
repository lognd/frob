//! The `crunk` product: a [`gob_product::Product`] impl on the shared goblin CLI root.
//!
//! [`cli`] assembles the root; `main` only runs it. The generic `check` (the `gob.sibling/1`
//! document) and `doctor` verbs come from `gob-product`; [`doctor`] holds crunk's own report
//! rows, [`tokens`] exports and checks the generated token files, and the built-in `schema` verb
//! comes from `gob-cli`. Every verb but `doctor` and `init` refuse
//! with `E-NO-CONFIG` (exit 3) when no `crunk.toml` exists. No frob crate is linked (the
//! boundary test in `tests/boundary.rs`).
//!
//! Refusal remedies: where one crunk command fixes the problem (`gallery render`, `gallery triage
//! --port 0`) the refusal carries a structured `RemedyCommand`; the many "fix crunk.toml as
//! described, then rerun" remedies stay text because the fix is a file edit, not a command.

// frob:ticket 01M43ARVS24254G85TMFYH8FGQ
// frob:ticket 01M47QSGHYD2EQ4552V1B4EEQZ
// frob:ticket 01M5EF4AEM3BG06QWEX6081JS9
#![expect(
    clippy::disallowed_methods,
    reason = "confinement allow list: path-to-text conversion pending migration to gob-path"
)]

pub mod baseline_cmd;
pub mod cache;
pub mod diff;
pub mod doctor;
pub mod dtcg;
pub mod edit;
pub mod explain;
pub mod export;
pub mod extract;
pub mod fix;
pub mod fix_engine;
pub mod fmt_cmd;
pub mod gallery;
pub mod groups;
pub mod guidelines;
pub mod init;
pub mod map;
pub mod new;
pub mod next_cmd;
pub mod outline;
pub mod patch;
pub mod preview;
pub mod query;
pub mod rename;
pub mod render;
pub mod render_browser;
pub mod review;
pub mod rewrite;
pub mod rule;
pub mod serve_patch;
pub mod slop_report;
pub mod snapshot;
pub mod stamp;
pub mod status;
pub mod tokens;
pub mod tutorial_cmd;

use std::path::Path;

use gob_cli::clap::ArgMatches;
use gob_cli::{Cli, Context, Outcome};
use gob_product::{CheckOptions, Product, ProductRun};
use serde_json::Value;

/// Product name, also the config file stem (`crunk.toml`).
pub const PRODUCT: &str = crunk_check::PRODUCT;

/// crunk as a [`Product`]: the generic `check` and `doctor` plus [`tokens`].
#[derive(Debug, Clone, Copy, Default)]
pub struct CrunkProduct;

gob_product::register_commands!(CrunkProduct);

// frob:ticket 01M4FD0EP322SV5ZNXD5SQT8RX
gob_cli::inventory::submit! {
    gob_cli::SchemaExtension::new(crunk_spec::schema::schema)
}

/// What `crunk check` analyzes, shown under `check --help` so silence is never read as a pass.
const COVERAGE_HELP: &str = "Coverage: crunk judges design tokens (crunk.toml palettes and token files), CSS literals (COLOR/SPACE/CRAFT rules), scene documents under design/scenes (contrast, target size, focus) and, with [packs] crunk_web = true, markup rules (A11Y/SEO/LAUNCH/WEBPERF) over HTML, CSS and TS. Not analyzed: contrast of plain CSS color/background-color pairs, HTML outside design/scenes, and Tailwind utilities when node is unavailable; each is named in the report warnings as \"not analyzed\".";

// frob:ticket 01M963KZVFZHWGSBY45G8CFCYM
/// The crunk-only `check --gate` and `check --report` flags.
#[derive(Debug, Clone, gob_cli::clap::Args)]
#[allow(clippy::struct_excessive_bools)]
#[command(about = None, long_about = None, after_help = COVERAGE_HELP)]
struct GateArgs {
    #[arg(
        long,
        value_name = "GATE",
        value_parser = ["local", "ci", "release"],
        help = "Judge for this gate (default local, or ci when CI=true); human-review rules run only at release"
    )]
    gate: Option<String>,
    // frob:ticket 01M4CXTBPEVSYD93X6S90ZRDZ9
    #[arg(
        long,
        value_name = "REPORT",
        value_parser = ["slop", "markdown", "json"],
        help = "Add a named report to the document: slop (signals with evidence and tier), markdown (text under report_markdown) or json (the v2 machine report under report)"
    )]
    report: Option<String>,
    // frob:ticket 01M4MD9FEH1F337CTWPZ03B67Y
    #[arg(
        long,
        help = "Add the contrast table (every declared role pair in every mode) under contrast"
    )]
    contrast: bool,
    // frob:ticket 01M5XDC5WFWYYNXBCXRNGXAEYS
    #[arg(
        long,
        value_name = "TIER",
        value_parser = ["T0", "T1", "T2", "T3", "T4"],
        default_value = "T1",
        help = "Run rules up to this tier; rules above it are listed under not_run, never clean"
    )]
    tier: String,
    // frob:ticket 01M7AV37ZMX53C3NNTGFA8TB2V
    #[arg(
        long = "static",
        help = "Never execute repository JavaScript: Tailwind is not run and its utilities stay Unresolved"
    )]
    static_tailwind: bool,
    // frob:ticket 01M9R5FJNNZG9SGN75075G7HWS
    #[arg(
        long = "trust-node-tailwind",
        help = "Allow `[tailwind] engine = \"node\"` to execute the repository's Tailwind JavaScript (also CRUNK_TRUST_NODE_TAILWIND=1); only for repositories you trust"
    )]
    trust_node_tailwind: bool,
    // frob:ticket 01M9NMGR5R6MNS1ERN94A2NCW7
    #[arg(
        long,
        help = "Changed-only: report only findings in files changed since the merge-base with --base REF and/or under --ticket-scope PATH (an unknown ref is an error; project-level findings stay)"
    )]
    changed: bool,
    // frob:ticket 01MA2PVHT3TA0S6SRYQ1Q38789
    #[arg(
        long,
        help = "Apply the machine-applicable (Tier A) stylesheet fixes first, then check; the fixes are reported under fix"
    )]
    fix: bool,
    // frob:ticket 01MA2PVHT3TA0S6SRYQ1Q38789
    #[arg(
        long,
        requires = "fix",
        help = "With --fix: compute the same diff and write nothing"
    )]
    dry_run: bool,
}

// frob:ticket 01M9R5FJNNZG9SGN75075G7HWS
/// Whether the user trusts this run with repository JavaScript: the flag or the environment.
fn trusts_node_tailwind(args: Option<&GateArgs>) -> bool {
    args.is_some_and(|a| a.trust_node_tailwind)
        || std::env::var("CRUNK_TRUST_NODE_TAILWIND").is_ok_and(|v| v == "1")
}

/// The `--tier` choice as a [`crunk_check::Tier`]; the value parser has already vetted it.
fn parse_tier(args: Option<&GateArgs>) -> crunk_check::Tier {
    args.and_then(|a| a.tier.parse().ok()).unwrap_or_default()
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
/// The registry entry of `E-NO-CONFIG` as crunk raises it: `crunk explain E-NO-CONFIG` prints it.
pub const NO_CONFIG: gob_cli::ErrorDoc = gob_cli::ErrorDoc {
    code: gob_product::workspace::CODE_NO_CONFIG,
    product: Some(PRODUCT),
    summary: "A verb that reads crunk.toml ran in a project without one.",
    next: "init",
    topic: "first",
};

gob_cli::error_docs!(NO_CONFIG);

impl Product for CrunkProduct {
    const NAME: &'static str = PRODUCT;
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const DOCTOR_SUMMARY: &'static str =
        "Report the crunk version, the repository root and the state of crunk.toml.";
    const REQUIRES_CONFIG: bool = true;
    // `explain` answers rule pages, error codes and verbs anywhere; its token view checks for crunk.toml itself.
    const NO_CONFIG_VERBS: &'static [&'static str] = &["explain", "init", "next", "tutorial"];

    type CheckData = Value;
    type Doctor = doctor::DoctorData;

    fn has_config(root: &Path) -> bool {
        crunk_check::has_config(root)
    }

    // frob:ticket 01M9R5FJNNZG9SGN75075G7HWS
    fn check(
        ctx: &Context,
        root: &Path,
        opts: &CheckOptions,
        matches: &ArgMatches,
    ) -> Outcome<Value> {
        // frob:ticket 01M4CXTBPEVSYD93X6S90ZRDZ9
        let gate_args = gob_cli::parse::<GateArgs>(matches).ok();
        let tier = parse_tier(gate_args.as_ref());
        tracing::debug!(%tier, "crunk check tier");
        let report_kind = gate_args.as_ref().and_then(|a| a.report.clone());
        let want_contrast = gate_args.as_ref().is_some_and(|a| a.contrast);
        let slop = report_kind.as_deref() == Some("slop");
        let only = if slop {
            vec![slop_report::FAMILY.to_owned()]
        } else {
            opts.only.clone()
        };
        // frob:ticket 01MA2PVHT3TA0S6SRYQ1Q38789
        let fixed = match gate_args.as_ref().filter(|a| a.fix) {
            Some(a) => Some(fix::apply(root, a.dry_run)?),
            None => None,
        };
        let run = crunk_check::run_to_tier(
            root,
            &crunk_check::CheckOptions {
                only,
                fail_on: opts.fail_on,
                base: opts.base.clone(),
                ticket_scope: opts.ticket_scope.clone(),
                // frob:ticket 01M9NMGR5R6MNS1ERN94A2NCW7
                changed_only: gate_args.as_ref().is_some_and(|a| a.changed),
                // frob:ticket 01M7AV37ZMX53C3NNTGFA8TB2V
                static_tailwind: gate_args.as_ref().is_some_and(|a| a.static_tailwind),
                // frob:ticket 01M9R5FJNNZG9SGN75075G7HWS
                trust_node_tailwind: trusts_node_tailwind(gate_args.as_ref()),
                // frob:ticket 01M912BCVEZBNHAVBT4J83C68P
                clock: None,
                // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
                gate: match gob_cli::parse::<GateArgs>(matches)
                    .ok()
                    .and_then(|a| a.gate)
                    .as_deref()
                {
                    Some(word) => gob_rules::Gate::resolve(gob_rules::Gate::parse(word), None),
                    None => gob_rules::Gate::resolve(None, std::env::var("CI").ok().as_deref()),
                },
            },
            tier,
        )
        .map(|run| {
            let mut document = crunk_check::sibling_document(&run);
            if let Some(fixed) = &fixed {
                document["fix"] = serde_json::to_value(fixed).unwrap_or(Value::Null);
            }
            match report_kind.as_deref() {
                Some("markdown") => {
                    document["report_markdown"] =
                        Value::String(crunk_check::report::markdown(&run, &document));
                }
                Some("json") => {
                    document["report"] = crunk_check::report::report_v2(&run, &document);
                }
                _ => {}
            }
            if want_contrast {
                match crunk_check::report::contrast(&run) {
                    Ok(table) => document["contrast"] = table,
                    Err(err) => {
                        tracing::warn!(%err, "contrast table skipped");
                        document["contrast"] = serde_json::json!({"error": err});
                    }
                }
            }
            if slop {
                let entries =
                    crunk_rules::registry::entries(crunk_check::product_rules::RULE_INDEXES);
                document["slop_report"] = slop_report::build(&run, &entries);
            }
            ProductRun {
                report: run.report,
                document,
                warnings: run.warnings,
            }
        });
        gob_product::sibling_check(Self::NAME, ctx, run)
    }

    // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
    fn configure_check(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<GateArgs>(gob_product::shared_flags(cmd))
    }

    // frob:ticket 01M9PTHNQM23CTDTGPB4EV85AA
    fn doctor(_ctx: &Context, root: &Path, _matches: &ArgMatches) -> Outcome<doctor::DoctorData> {
        let report = doctor::report(root);
        if report.data.config.is_problem() {
            let message = format!("doctor: problems: config: {}", report.data.config.status);
            let data = serde_json::to_value(&report.data).map_err(gob_cli::CliError::internal)?;
            return Err(gob_cli::CliError::Gate {
                message,
                data,
                warnings: report.warnings,
            });
        }
        Ok(report)
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    fn register(cli: Cli) -> Cli {
        gob_cli::register_verbs!(
            baseline_cmd::register(cli).with_groups(groups::GROUPS),
            next_cmd::Next,
            fmt_cmd::Fmt,
            tokens::Tokens,
            tutorial_cmd::Tutorial,
            cache::CacheLs,
            cache::CachePrune,
            review::Review,
            review::Approve,
            status::Status,
            status::HandoffReady,
            query::Query,
            map::Map,
            outline::Outline,
            guidelines::Guidelines,
            explain::Explain,
            rule::RuleList,
            preview::Preview,
            diff::Diff,
            render::Render,
            snapshot::Snapshot,
            init::Init,
            gallery::GalleryCheck,
            gallery::GalleryEnumerate,
            gallery::GalleryRender,
            gallery::GalleryTriage,
            dtcg::ImportDtcg,
            dtcg::ExportDtcg,
            export::ExportCss,
            export::ExportTailwind,
            export::ExportUss,
            export::ExportCsharp,
            export::ExportFigmaVariables,
            rename::Rename,
            edit::Edit,
            new::New,
            stamp::Stamp,
            extract::ExtractToken,
        )
    }
}

/// The fully registered `crunk` command-line root.
pub fn cli() -> Cli {
    gob_product::cli::<CrunkProduct>()
}

#[cfg(test)]
mod tier_tests {
    use super::cli;
    use gob_cli::run_for_test;
    use serde_json::Value;
    use std::path::Path;

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = crunk_spec::presets::preset("default").expect("default preset");
        std::fs::write(dir.path().join("crunk.toml"), spec).expect("write config");
        dir
    }

    /// Exit code, parsed stdout and stdout plus stderr text.
    fn check(dir: &Path, extra: &[&str]) -> (i32, Value, String) {
        let mut args = vec!["check", "--json"];
        args.extend_from_slice(extra);
        let (code, out, err) = run_for_test(&cli(), &args, dir);
        (
            code,
            serde_json::from_str(&out).unwrap_or(Value::Null),
            format!("{out}{err}"),
        )
    }

    // frob:tests crates/crunk/src/lib.rs::cli
    #[test]
    fn tier_defaults_to_t1() {
        let dir = project();
        let (_, env, _) = check(dir.path(), &[]);
        assert_eq!(env["data"]["not_run"]["tier"], "T1", "{env}");
    }

    // frob:tests crates/crunk/src/lib.rs::cli
    #[test]
    fn a_valid_tier_is_passed_through() {
        let dir = project();
        let (_, env, _) = check(dir.path(), &["--tier", "T0"]);
        assert_eq!(env["data"]["not_run"]["tier"], "T0", "{env}");
    }

    // frob:tests crates/crunk/src/lib.rs::cli
    #[test]
    fn an_invalid_tier_exits_two_listing_the_choices() {
        let dir = project();
        let (code, _, err) = check(dir.path(), &["--tier", "T9"]);
        assert_eq!(code, 2, "{err}");
        assert!(err.contains("T0") && err.contains("T4"), "{err}");
    }
}
