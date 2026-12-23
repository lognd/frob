//! `crunk check`: crunk's driver over the shared [`gob_check`] pipeline and the `gob.sibling/1`
//! document it prints (design: `sibling-contract.md`, `products.md` 1).
//!
//! The run walks the repository, ingests the styles under `crunk.toml` (`crunk-ingest`: CSS and
//! JSX sheets), applies the neutral pipeline groups and the `#[rule]` declarations of the crates
//! listed in [`product_rules`] (`crunk-rules`: WAIVE001, COLOR001-002, CONTRAST001).
//! `crunk:waive` comments with a reason suppress their rule at the declaration they cover, and
//! `[lint]` severities apply to every finding of a catalog rule. New rules are two files in a rule
//! crate; no legacy rule group is left in this crate.
//!
//! # Boundaries
//!
//! No frob crate is a dependency, direct or transitive (a test enforces it with the manifests),
//! so the crunk binary never links frob (boundaries.md).

// frob:ticket 01M43ARVS24254G85TMFYH8FGQ

// A rule crate that is a dependency but not in `product_rules!` is an unused dependency (D107).
#![cfg_attr(not(test), deny(unused_crate_dependencies))]

mod coverage;
pub mod design_cycle;
pub mod gx_pack;
pub mod packs;
mod product;
pub mod product_rules;
pub mod render_ledger;
pub mod report;
pub mod research_pack;
pub mod review;
pub mod route_a11y;
mod rule_decl;
mod scope;
mod select;
pub mod sibling;
mod tailwind;
pub mod tier;
pub mod ugui;
mod walked;
mod web_pack;

/// The crunk-web per-file size cap in bytes (exposed for tests).
#[must_use]
pub fn web_pack_limit() -> usize {
    web_pack::MAX_PACK_FILE_BYTES
}

use std::path::{Path, PathBuf};
use std::time::Instant;

pub use gob_check::{CheckError, CheckReport, FailOn};
pub use product::{Crunk, CrunkInputs, CrunkShared};
pub use sibling::{SCHEMA_VERSION, sibling_document};
pub use tailwind::doctor as tailwind_doctor;
pub use tier::{NotRun, Tier};

use gob_config::ComputeTable;

/// Product name, the stem of `crunk.toml` and of the `.crunk/` state directory.
pub const PRODUCT: &str = "crunk";

/// What a `crunk check` run was asked to do.
#[derive(Debug, Clone, Default)]
pub struct CheckOptions {
    /// Rule families or rule ids to keep; empty keeps everything.
    pub only: Vec<String>,
    /// Overrides `[check] fail_on` of `crunk.toml` when deciding the exit code.
    pub fail_on: Option<FailOn>,
    /// `--base`: the ref `--changed` diffs against; without `--changed` it is only echoed.
    pub base: Option<String>,
    /// `--ticket-scope`: repo-relative files or directories `--changed` narrows to; without it only echoed.
    pub ticket_scope: Option<Vec<String>>,
    // frob:ticket 01M9NMGR5R6MNS1ERN94A2NCW7
    /// `--changed`: changed-only mode. Findings in files outside `--base` (changed since its
    /// merge-base) and `--ticket-scope` are hidden. Off by default: `frob check` always passes
    /// `--base`, and that must never turn the sibling run into a partial one.
    pub changed_only: bool,
    // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
    /// The gate the run is for; a rule runs only at the gates it declares (rules.md 6.1.5).
    pub gate: gob_rules::Gate,
    // frob:ticket 01M7AV37ZMX53C3NNTGFA8TB2V
    /// `--static`: never execute repository JavaScript (Tailwind stays unresolved).
    pub static_tailwind: bool,
    // frob:ticket 01M9R5FJNNZG9SGN75075G7HWS
    /// `--trust-node-tailwind` / `CRUNK_TRUST_NODE_TAILWIND=1`: let `[tailwind] engine = "node"` run.
    pub trust_node_tailwind: bool,
    // frob:ticket 01M912BCVEZBNHAVBT4J83C68P
    /// The clock the date-dependent checks read; `None` reads the system clock once for the run.
    pub clock: Option<std::sync::Arc<dyn gob_time::Clock>>,
}

/// Everything one run produced, enough to build the document and the verbs' views.
pub struct CrunkRun {
    /// Repository root.
    pub root: PathBuf,
    /// The pipeline report.
    pub report: CheckReport,
    /// The `[compute]` knobs in force.
    pub compute: ComputeTable,
    /// Echo of `--ticket-scope`.
    pub ticket_scope: Option<Vec<String>>,
    /// Echo of `--base`.
    pub base: Option<String>,
    /// Wall time of the run in milliseconds.
    pub elapsed_ms: u64,
    /// Non-fatal notes from the pipeline.
    pub warnings: Vec<String>,
    /// The tier the run went up to.
    pub tier: Tier,
    /// Rules above `tier`, listed as not run and never clean.
    pub not_run: Vec<NotRun>,
    /// Ids of rules whose gate scope excludes the run's gate: not in this gate, neither clean nor Unresolved.
    pub not_in_gate: Vec<&'static str>,
}

/// True when `<root>/crunk.toml` exists (the one file that marks a crunk project).
pub fn has_config(root: &Path) -> bool {
    root.join(format!("{PRODUCT}.toml")).is_file()
}

/// Run `crunk check` for the repository at `root`.
///
/// # Errors
///
/// [`CheckError`] for a bad `crunk.toml` or `frob.toml` table, a failed walk or an unknown
/// `--only` name. Findings are never errors.
pub fn run(root: &Path, opts: &CheckOptions) -> Result<CrunkRun, CheckError> {
    run_to_tier(root, opts, Tier::default())
}

// frob:ticket 01M5XCXV02ZVYV71DFY08R5Y3H
/// Drop the findings of rules that do not run at `gate` and return those rules' ids, sorted.
fn not_in_gate<'a>(
    defs: impl Iterator<Item = &'a gob_rules::RuleDef>,
    gate: gob_rules::Gate,
    findings: &mut Vec<gob_rules::Finding>,
) -> Vec<&'static str> {
    let settings = gob_rules::RuleSettings::default();
    let mut out: Vec<&'static str> = defs
        .filter(|d| !gob_rules::rule_in_gate(d, &settings, gate))
        .map(|d| d.id)
        .collect();
    out.sort_unstable();
    findings.retain(|f| out.binary_search(&f.rule.as_str()).is_err());
    tracing::info!(
        gate = gate.as_str(),
        rules = out.len(),
        "rules not in this gate"
    );
    out
}

// frob:ticket 01M9GPE1GWNAP3S1A683ZH1993
/// Run `crunk check` up to `tier`; rules declared above it are listed in [`CrunkRun::not_run`].
///
/// # Errors
///
/// As [`run`].
// frob:ticket 01M9R5FJNNZG9SGN75075G7HWS
// frob:ticket 01M9NMGR5R6MNS1ERN94A2NCW7
pub fn run_to_tier(root: &Path, opts: &CheckOptions, tier: Tier) -> Result<CrunkRun, CheckError> {
    let started = Instant::now();
    // frob:ticket 01M912BCVEZBNHAVBT4J83C68P
    let clock = opts
        .clock
        .clone()
        .unwrap_or_else(|| std::sync::Arc::new(gob_time::SystemClock::pin()));
    let crunk = Crunk {
        static_tailwind: opts.static_tailwind,
        trust_node_tailwind: opts.trust_node_tailwind,
        clock: Some(clock),
    };
    let only = select::normalize(root, &opts.only)?;
    let (compute, source) = ComputeTable::load_for_product(root, PRODUCT)?;
    tracing::debug!(source, "crunk compute knobs resolved");
    let run_opts = gob_check::RunOptions {
        only: only.clone(),
        fail_on: opts.fail_on,
        ..gob_check::RunOptions::default()
    };
    // frob:ticket 01M9NMGR5R6MNS1ERN94A2NCW7
    let scope = if opts.changed_only {
        scope::Scope::resolve(root, opts.base.as_deref(), opts.ticket_scope.as_deref())?
    } else {
        scope::Scope::default()
    };
    let mut report = gob_check::run(&crunk, root, &run_opts)?;
    let hidden = scope.apply(&mut report);
    // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
    let not_in_gate = not_in_gate(
        gob_check::Product::rule_set(&crunk).defs(),
        opts.gate,
        &mut report.findings,
    );
    // frob:ticket 01M5XCXV02ZVYV71DFY08R5Y3H
    let not_run = tier::not_run(gob_check::Product::rule_set(&crunk).defs(), tier, &only);
    tier::retain_decided(&mut report.findings, &not_run);
    let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    tracing::info!(
        findings = report.findings.len(),
        suppressed = report.suppressed.len(),
        elapsed_ms,
        "crunk check finished"
    );
    Ok(CrunkRun {
        root: root.to_path_buf(),
        warnings: {
            let mut warnings = report.warnings.clone();
            if !opts.changed_only && opts.ticket_scope.is_some() {
                warnings.push(
                    "--ticket-scope was given but crunk does not narrow by it without --changed; the whole project was checked"
                        .to_owned(),
                );
            }
            if let Some(label) = report.scope.as_ref().filter(|_| hidden > 0) {
                warnings.push(format!(
                    "{label}: {hidden} finding(s) in files outside the scope are hidden; run without --base/--ticket-scope for the whole project"
                ));
            }
            warnings
        },
        report,
        compute,
        tier,
        not_run,
        not_in_gate,
        ticket_scope: opts.ticket_scope.clone(),
        base: opts.base.clone(),
        elapsed_ms,
    })
}
