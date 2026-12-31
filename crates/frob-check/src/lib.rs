//! `frob check`: frob's driver over the shared [`gob_check`] pipeline, its verb and
//! its inputs (design: `docs/design/shared/rules.md section 4 and 6`, `docs/design/shared/cli-contract.md` section 2,
//! decisions D27, D30 and D62).
//!
//! The pipeline itself (walk, caches, per-file and repo passes, tool stages,
//! fixes, telemetry, report) lives in `gob-check` and is documented there.
//! This crate supplies what is frob-specific as the [`Frob`] product:
//!
//! - inputs: the symbol graph, the directive scan, `frob.lock`, the ticket
//!   ledger and `[invariants]`, collected once and shared with `frob-ack` and
//!   `frob-obligations` (both crates carry a standalone `collect` that only
//!   their own verbs and tests use; folding them into one input type is left
//!   to the reconciliation ticket);
//! - rules: the obligation file rules, the `frob-obligations`, `frob-ack`,
//!   `frob-tests` and ledger repo groups;
//! - `--ticket` scoping: the lease and ticket file set, `SCOPE001` and
//!   `TICK002`;
//! - exceptions: `frob:accept` and `frob:defer` through `frob-obligations`;
//! - the `check` verb and its JSON data.
//!
//! # `must_measure` rules
//!
//! | Rule | Subjects | Applicable when |
//! |---|---|---|
//! | `REF001` | files examined (needs a ledger) | a ledger is open or `frob.toml` has `[tickets]` |
//! | `TODO002` | tickets in the ledger | the same |
//! | `TICK002` | tickets in the ledger (scoped runs) | the same |
//! | `COV001` | test-capable file nodes in the graph | the walk holds a Rust, Python, C# or TypeScript file |
//!
//! A repository with no ledger configured and no test-capable language is not
//! failed for silence; a configured ledger that cannot be read is.

// A rule crate that is a dependency but not in `product_rules!` is an unused dependency (D107).
#![cfg_attr(not(test), deny(unused_crate_dependencies))]

pub mod adoption;
pub mod baseline_prune;
mod baselined;
mod concurrent;
mod cov_scope;
mod filecheck;
pub mod grl;
pub mod grl_rules;
mod hand_moves;
mod hand_moves_pair;
mod hints;
mod host;
pub mod ladder;
mod ledger_protection;
mod memo;
mod no_detector;
mod options;
mod packs;
pub mod parity;
pub mod parity_fuzz;
pub mod parity_ledger;
mod product;
pub mod product_rules;
pub mod proposals_summary;
mod scope;
mod sibling;
mod snapshot;
mod summary;
pub mod tool_trust;
mod typefacts;
mod verb;
pub mod widen;

use std::path::Path;
use std::sync::Arc;

pub use baselined::BaselinedSection;
pub use concurrent::{LockHolder, live_holder};
pub use gob_check::{
    AppliedFix, CheckError, CheckReport, CheckTable, Counts, FailOn, FileCheck, FixOutcome,
    Perf001, PerfTable, Proc001, Proc002, StageTime, Stats, Timing, Tool001, Tool002, ToolParser,
    ToolStage,
};
pub use grl_rules::GrlTable;
pub use ladder::AdoptionTable;
pub use ledger_protection::{GithubProbe, branch_verdict};
pub use memo::FileToolMemo;
pub use options::CheckOptions;
pub use product::Frob;
pub use scope::TicketScope;
pub use sibling::sibling_configured;
pub use sibling::{ACCEPTED_SIBLING_MAJORS, Sib001};
pub use snapshot::{FrobInputs, FrobShared};
pub use verb::{CHECK_SUMMARY, Check, CheckData, TimingView, register, sibling_explain_hint};

/// A check's context in frob's pipeline.
pub type CheckCtx<'a> = gob_check::CheckCtx<'a, Frob>;

/// A check's thread-safe context in frob's pipeline.
pub type SharedCtx<'a> = gob_check::SharedCtx<'a, Frob>;

/// Run the whole `frob check` for the repository at `root`.
///
/// Drives [`gob_check::run`] with the [`Frob`] product: per-file rules cached
/// per file digest, repo rules per inputs digest, exceptions, then the
/// `[[check.tool]]` stages outside the time budget. With `opts.fix` the
/// Deterministic fixes are written and the pipeline runs once more.
///
/// # Errors
///
/// [`CheckError`] for a bad `frob.toml`, a failed walk, a malformed lock, an
/// unknown `--only` name, an unresolvable `--ticket`, a refused `--fix` or a
/// fix that cannot be written. Findings are never errors.
pub fn run(root: &Path, opts: &CheckOptions) -> Result<CheckReport, CheckError> {
    run_with_diff(root, opts).map(|(report, _)| report)
}

// frob:ticket 01M413V8CDKKBSBV8JDV92VDGB
/// [`run`] plus the paths of the `--ticket` branch diff (what SCOPE001 judged), for the text view.
///
/// The set is `None` without `--ticket` or when the diff could not be computed.
///
/// # Errors
///
/// As [`run`].
pub fn run_with_diff(
    root: &Path,
    opts: &CheckOptions,
) -> Result<(CheckReport, Option<std::collections::BTreeSet<String>>), CheckError> {
    run_with_cone(root, opts).map(|(report, diff, _)| (report, diff))
}

// frob:ticket 01M4GRV9YMN2VEPCTMMD5ZJPVH
// frob:ticket 01M9G9VR4M6G6RDX10MY56A1FQ
// frob:ticket 01M9KJCTHFDMDFEDKJ7CAMNK7S
// frob:ticket 01MB74P77QY3V2X2GYWAPFQMSR
/// [`run_with_diff`] plus the `--ticket` affected cone: the ticket's files and their dependents.
///
/// Unresolved calls widen the cone, so a base commit touching none of its paths cannot change the
/// ticket's verdict. Both sets are `None` without `--ticket`.
///
/// # Errors
///
/// As [`run`].
#[allow(
    clippy::type_complexity,
    reason = "the pair of optional path sets reads best inline"
)]
pub fn run_with_cone(
    root: &Path,
    opts: &CheckOptions,
) -> Result<
    (
        CheckReport,
        Option<std::collections::BTreeSet<String>>,
        Option<std::collections::BTreeSet<String>>,
    ),
    CheckError,
> {
    // frob:ticket 01M4Y2XTH8Q817362APA13CTAJ
    let exported = frob_worktree::shared_target::export_shared_target(root);
    tracing::debug!(?exported, "shared cargo target export");
    let mut opts = opts.clone();
    opts.clock
        .get_or_insert_with(|| Arc::new(gob_time::SystemClock::pin()));
    // frob:ticket 01M9KJCTHFDMDFEDKJ7CAMNK7S
    if !opts.skip_tools && opts.tool_trust.is_none() {
        opts.tool_trust = Some(Arc::new(tool_trust_for(root, &opts)));
    }
    let product = Frob::new(opts.clone());
    let mut run_opts = opts.run_options();
    if run_opts.tool_memo.is_none() {
        run_opts.tool_memo =
            FileToolMemo::for_repo(root).map(|m| Arc::new(m) as Arc<dyn gob_check::ToolMemo>);
    }
    // frob:ticket 01M8MR4XGWV1K6RDH1MMPGWX6H
    ensure_trust_base_protected(trust_base(root, &opts))?;
    if let Some(spec) = run_opts.trust_from.as_mut() {
        spec.packs = packs::live_packs(root);
    }
    let mut report = gob_check::run(&product, root, &run_opts)?;
    gob_rules::drop_disabled_product_findings(root, snapshot::PRODUCT, &mut report.findings);
    let cone = product.cone_paths();
    if let Some(c) = &cone {
        cov_scope::retain_touched(&mut report.findings, c);
    }
    Ok((report, product.diff_paths(), cone))
}

// frob:ticket 01MB74P77QY3V2X2GYWAPFQMSR
/// The repository and `--trust-from` ref to check for protection, when both exist.
fn trust_base<'a>(root: &Path, opts: &'a CheckOptions) -> Option<(gob_git::Repo, &'a str)> {
    let base_ref = opts.trust_from.as_deref()?;
    let repo = gob_git::Repo::discover_shared(root).ok()?;
    Some((repo, base_ref))
}

// frob:ticket 01MB74P77QY3V2X2GYWAPFQMSR
/// Refuse a `--trust-from` ref that is not protected; nothing when there is none.
fn ensure_trust_base_protected(base: Option<(gob_git::Repo, &str)>) -> Result<(), CheckError> {
    if let Some((repo, base_ref)) = base {
        gob_check::trust_from::ensure_protected(&repo, base_ref)?;
    }
    Ok(())
}

// frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
/// The trust source of this run's `[[check.tool]]` programs: the stages declared at the `--trust-from` ref when given, else the user store.
///
/// A `frob.toml` that cannot be read at the ref trusts nothing.
fn tool_trust_for(root: &Path, opts: &CheckOptions) -> tool_trust::FrobToolTrust {
    if let Some(base_ref) = opts.trust_from.as_deref() {
        let (declared, setup) = tool_trust::declared_at(root, base_ref);
        return tool_trust::FrobToolTrust::from_base_ref(root, &declared, &setup);
    }
    let now = opts
        .clock
        .as_ref()
        .map_or(0, |c| u64::try_from(c.now().unix()).unwrap_or(0));
    tool_trust::FrobToolTrust::from_user_store(root, now)
}
