//! `frob test prove` (`docs/design/frob/evidence-classes.md` 4.2 to 4.4): run a regression test on the before tree
//! (the tip with the ticket's non-test hunks reversed) and at the tip, and write one record saying what happened.
//!
//! The before tree lives in a throwaway git worktree under the repository's common dir, with its own target dir, and is
//! removed whatever happens. The user's working tree is never read for content and never written.

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
// frob:ticket 01MB6HQ2HYDZ49XDMMSZQVM0VW

use std::path::{Path, PathBuf};

use frob_ledger::TicketId;

use super::tie::is_ancestor;
use super::{Ctx, context_of, patch_fingerprint};
use crate::error::{EvidenceError, Result};
use crate::provider::{
    Capture, build_failure, build_record, matched_no_tests, pytest_matched_no_tests,
    run_nextest_with_env, run_pytest, split_args,
};
use crate::record::{
    BeforeOutcome, BeforeRun, EvidenceRecord, Provider, RegressionBlock, RegressionTier, digest_hex,
};
use crate::workspace::Workspace;

/// Most times `--repeat` runs a test on either tree.
pub const MAX_REPEAT: u32 = 20;

/// The code of a test that passes on the before tree.
pub const CODE_PASSES_BEFORE: &str = "E-EVIDENCE-REGRESSION-PASSES-BEFORE";
/// The code of a ticket with no non-test hunk to reverse.
pub const CODE_NO_FIX: &str = "E-EVIDENCE-REGRESSION-NO-FIX";
/// The code of a test that did not run and pass at the tip.
pub const CODE_TIP: &str = "E-EVIDENCE-REGRESSION-TIP";
/// The code of a before tree that could not be measured where the fallback is off.
pub const CODE_UNMEASURED: &str = "E-EVIDENCE-REGRESSION-UNMEASURED";
/// The code of a checkout or git failure.
pub const CODE_CHECKOUT: &str = "E-EVIDENCE-REGRESSION-CHECKOUT";

/// What to prove.
#[derive(Debug, Clone)]
pub struct Params {
    /// The exact test id.
    pub test: String,
    /// The test runner (`nextest` or `pytest`).
    pub provider: Provider,
    /// 1-based criteria the record is offered for.
    pub accepts: Vec<usize>,
    /// Runs on each tree (1 to [`MAX_REPEAT`]).
    pub repeat: u32,
    /// Work out the revert and stop: nothing runs and nothing is written.
    pub dry_run: bool,
}

/// How tests are run in a checkout; the real one is [`Runner`].
pub trait Measure {
    /// Run `test` in the checkout at `dir`.
    ///
    /// # Errors
    ///
    /// Whatever the runner refuses with.
    // frob:ticket 01MB6HQ2HYDZ49XDMMSZQVM0VW
    fn measure_test(&self, dir: &Path, test: &str) -> Result<Capture>;
}

/// The provider's own runner, building into a warm target dir of its own.
pub struct Runner<'a> {
    ws: &'a Workspace,
    provider: Provider,
    target: PathBuf,
}

impl<'a> Runner<'a> {
    // frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
    /// A runner for `provider` that builds into `target`.
    #[must_use]
    pub fn new(ws: &'a Workspace, provider: Provider, target: PathBuf) -> Self {
        Self {
            ws,
            provider,
            target,
        }
    }
}

impl Measure for Runner<'_> {
    // frob:ticket 01MB6HQ2HYDZ49XDMMSZQVM0VW
    fn measure_test(&self, dir: &Path, test: &str) -> Result<Capture> {
        match self.provider {
            Provider::Nextest => run_nextest_with_env(
                &self.ws.runner(),
                dir,
                &split_args(&reference(Provider::Nextest, test))?,
                &self.ws.evidence.nextest_profile,
                &[(
                    "CARGO_TARGET_DIR".to_owned(),
                    crate::pathtext::text(&self.target),
                )],
                self.ws.timeout(),
            ),
            Provider::Pytest => run_pytest(
                &self.ws.runner(),
                &self.ws.evidence.allowed_tools,
                dir,
                &self.ws.tests.python,
                &split_args(&reference(Provider::Pytest, test))?,
                self.ws.timeout(),
            ),
            other => Err(refuse(
                CODE_CHECKOUT,
                format!(
                    "`frob test prove` runs nextest or pytest tests, not {}",
                    other.as_str()
                ),
                "name a nextest or pytest test: frob test prove <ticket> --test ID --provider nextest",
            )),
        }
    }
}

/// The record's `--ref` for `test`.
fn reference(provider: Provider, test: &str) -> String {
    match provider {
        Provider::Pytest => format!("'{}'", test.replace('\'', "'\\''")),
        _ => format!("'test(={})'", test.replace('\'', "'\\''")),
    }
}

/// What a proof found.
#[derive(Debug, Clone)]
pub struct Proved {
    /// The tier written (`None` for a dry run).
    pub tier: Option<RegressionTier>,
    /// What the before tree showed (`None` for a dry run).
    pub outcome: Option<BeforeOutcome>,
    /// Why the before tree could not be measured, when it could not.
    pub detail: String,
    /// The files the revert changes.
    pub files: Vec<String>,
    /// Non-test hunks reversed, and test hunks kept.
    pub fix_hunks: usize,
    /// Test hunks kept.
    pub test_hunks: usize,
    /// The commit the test ran at.
    pub tip: String,
    /// Runs on the before tree and failures among them.
    pub before_runs: (u32, u32),
    /// The record written.
    pub record: Option<EvidenceRecord>,
    /// The ledger event of the record.
    pub event: Option<String>,
}

impl Proved {
    // frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
    /// A proof of nothing yet, at `tip`.
    pub(super) fn empty(tip: &str) -> Self {
        Self {
            tier: None,
            outcome: None,
            detail: String::new(),
            files: Vec::new(),
            fix_hunks: 0,
            test_hunks: 0,
            tip: tip.to_owned(),
            before_runs: (0, 0),
            record: None,
            event: None,
        }
    }
}

fn refuse(code: &'static str, message: String, remedy: &str) -> EvidenceError {
    EvidenceError::Regression {
        code,
        message,
        remedy: remedy.to_owned(),
    }
}

/// What one run on a tree showed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Seen {
    /// The test ran and failed.
    Failed,
    /// The test ran and passed.
    Passed,
    /// Nothing built or nothing was measured.
    Broken,
    /// The runner ran but the test is not there.
    Missing,
}

/// Classify one run of `test`.
pub(crate) fn classify(cap: &Capture, test: &str, provider: Provider) -> Seen {
    if cap.failed_tests.iter().any(|t| t == test) {
        return Seen::Failed;
    }
    if cap.tests.iter().any(|t| t == test) {
        return Seen::Passed;
    }
    let none = match provider {
        Provider::Pytest => pytest_matched_no_tests(cap),
        _ => matched_no_tests(cap),
    };
    if !cap.measured
        || build_failure(cap).is_some()
        || (!none && cap.exit_code != Some(0) && cap.tests.is_empty())
    {
        Seen::Broken
    } else {
        Seen::Missing
    }
}

/// The throwaway worktree: removed on drop, so on every exit path.
pub(super) struct Checkout<'a> {
    ctx: &'a Ctx<'a>,
    pub(super) path: PathBuf,
}

impl<'a> Checkout<'a> {
    pub(super) fn git(&self, dir: &Path, args: &[&str]) -> Result<String> {
        let opts = gob_git::GitOpts::with_timeout(std::time::Duration::from_secs(120));
        let run = self.ctx.probe.repo.git(dir, args, &opts)?;
        if run.ok() {
            Ok(run.stdout)
        } else {
            Err(refuse(
                CODE_CHECKOUT,
                format!("git {} failed: {}", args.join(" "), run.text.trim()),
                "check that git works in this repository and that the disk is not full, then rerun",
            ))
        }
    }

    // frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
    fn clear(ctx: &Ctx<'_>, path: &Path) {
        let opts = gob_git::GitOpts::with_timeout(std::time::Duration::from_secs(60));
        let shown = crate::pathtext::text(path);
        if let Err(e) = ctx.probe.repo.git(
            ctx.probe.cwd,
            &["worktree", "remove", "--force", &shown],
            &opts,
        ) {
            tracing::debug!(path = %shown, error = %e, "no prove worktree to remove");
        }
        for attempt in 0..5 {
            if dir_gone(path) {
                break;
            }
            tracing::debug!(attempt, path = %shown, "prove checkout not removable yet");
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        if let Err(e) = ctx
            .probe
            .repo
            .git(ctx.probe.cwd, &["worktree", "prune"], &opts)
        {
            tracing::debug!(error = %e, "prove worktree prune failed");
        }
    }

    pub(super) fn create(ctx: &'a Ctx<'a>, path: PathBuf, tip: &str) -> Result<Self> {
        Self::clear(ctx, &path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                refuse(
                    CODE_CHECKOUT,
                    format!("cannot create {}: {e}", crate::pathtext::text(parent)),
                    "check the disk and permissions",
                )
            })?;
        }
        let made = Self { ctx, path };
        let shown = crate::pathtext::text(&made.path);
        made.git(
            ctx.probe.cwd,
            &["worktree", "add", "--detach", "--force", &shown, tip],
        )?;
        Ok(made)
    }
}

impl Drop for Checkout<'_> {
    fn drop(&mut self) {
        Self::clear(self.ctx, &self.path);
    }
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The fingerprint `frob test prove` stores in `regression.patch` for the ticket's non-test hunks as they stand at `tip`; `None` when there are none.
pub(super) fn fix_fingerprint(ctx: &Ctx<'_>, tip: &str) -> Result<Option<String>> {
    let patches = patches(ctx, tip)?;
    let plan = super::revert::plan(&patches, &|path| {
        ctx.probe.out(&["show", &format!("{tip}:{path}")]).ok()
    });
    Ok(patch_fingerprint(&plan.fix_lines).map(|h| h.to_hex().to_string()))
}

/// The patches of the ticket's work, newest first, at zero context.
pub(super) fn patches(ctx: &Ctx<'_>, tip: &str) -> Result<Vec<String>> {
    let mut shas: Vec<String> = Vec::new();
    if !ctx.on_base(tip)
        && let Some(mb) = ctx.probe.repo.merge_base(tip, &ctx.base).ok().flatten()
    {
        let listed = ctx.probe.out(&[
            "log",
            "--first-parent",
            "--format=%H",
            &format!("{mb}..{tip}"),
        ])?;
        shas.extend(listed.lines().map(|l| l.trim().to_owned()));
    }
    for sha in super::changes::commits_of(ctx)? {
        if !shas.contains(&sha) && is_ancestor(ctx, &sha, tip) {
            shas.push(sha);
        }
    }
    shas.iter()
        .map(|sha| {
            ctx.probe.out(&[
                "log",
                "-1",
                "-p",
                "-m",
                "--first-parent",
                "--no-color",
                "--no-ext-diff",
                "--no-renames",
                "-U0",
                "--format=",
                sha,
            ])
        })
        .collect()
}

/// Prove `params.test` for ticket `id` with the provider's own runner.
///
/// # Errors
///
/// A coded [`EvidenceError::Regression`] refusal, [`EvidenceError::RegressionNotInDiff`] for a fallback record the
/// ticket's diff does not support, or the ledger and git failures.
pub fn prove(ws: &Workspace, id: TicketId, handle: &str, params: &Params) -> Result<Proved> {
    let common = ws.ledger.repo().common_dir().join("frob");
    let runner = Runner {
        ws,
        provider: params.provider,
        target: common.join("prove-target"),
    };
    prove_with(ws, id, handle, params, &runner)
}

/// A file to write: its directory, its path and its text.
type Write<'a> = (std::path::PathBuf, std::path::PathBuf, &'a str);

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// What to do to the checkout at `root` for the reverted `files`: the writes (directory, file, text) and the removals.
fn before_tree_plan<'a>(
    root: &Path,
    files: &'a std::collections::BTreeMap<String, Option<String>>,
) -> (Vec<Write<'a>>, Vec<(String, std::path::PathBuf)>) {
    let mut writes = Vec::new();
    let mut removes = Vec::new();
    for (path, content) in files {
        let target = root.join(path);
        match content {
            Some(text) => {
                let dir = target.parent().unwrap_or(root).to_path_buf();
                writes.push((dir, target, text.as_str()));
            }
            None => removes.push((path.clone(), target)),
        }
    }
    (writes, removes)
}

// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
/// Whether `path` is absent or was just removed with everything under it.
fn dir_gone(path: &Path) -> bool {
    !path.exists() || std::fs::remove_dir_all(path).is_ok()
}

/// The refusal for a failed write or removal of `path`.
fn checkout_refusal(path: &str, e: &std::io::Error) -> EvidenceError {
    refuse(
        CODE_CHECKOUT,
        format!("cannot write {path} in the prove checkout: {e}"),
        "check the disk and permissions",
    )
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
/// Write the reverted `files` into the checkout at `root`: a `Some` is the file's before text, a `None` a file the fix created.
fn write_before_tree(
    root: &Path,
    files: &std::collections::BTreeMap<String, Option<String>>,
) -> Result<()> {
    let (writes, removes) = before_tree_plan(root, files);
    write_files(writes)?;
    remove_files(removes)
}

/// Write each planned file, creating its directory first.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn write_files(writes: Vec<Write<'_>>) -> Result<()> {
    for (dir, target, text) in writes {
        std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&target, text))
            .map_err(|e| checkout_refusal(&crate::pathtext::text(&target), &e))?;
    }
    Ok(())
}

/// Remove each file the fix created.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn remove_files(removes: Vec<(String, std::path::PathBuf)>) -> Result<()> {
    for (path, target) in removes {
        std::fs::remove_file(&target).map_err(|e| checkout_refusal(&path, &e))?;
    }
    Ok(())
}

/// [`prove`] with the test runner given, so a test can stand in for cargo.
///
/// # Errors
///
/// As [`prove`].
pub fn prove_with(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
    params: &Params,
    measure: &dyn Measure,
) -> Result<Proved> {
    let ctx = context_of(&ws.ledger, id)?;
    let tip = ctx.probe.out(&["rev-parse", "HEAD"])?.trim().to_owned();
    let patches = patches(&ctx, &tip)?;
    let plan = super::revert::plan(&patches, &|path| {
        ctx.probe.out(&["show", &format!("{tip}:{path}")]).ok()
    });
    let mut proved = Proved {
        tier: None,
        outcome: None,
        detail: String::new(),
        files: plan.files.keys().cloned().collect(),
        fix_hunks: plan.non_test_hunks,
        test_hunks: plan.test_hunks,
        tip: tip.clone(),
        before_runs: (0, 0),
        record: None,
        event: None,
    };
    if plan.non_test_hunks == 0 {
        return Err(refuse(
            CODE_NO_FIX,
            format!(
                "{handle} has no non-test hunk to reverse ({} commit(s) read, {} test hunk(s)), so there is no before tree to run the test on",
                patches.len(),
                plan.test_hunks
            ),
            &format!(
                "make the fix in a commit that names {handle} (a `Frob-Ticket:` trailer), or close with --no-regression KIND --reason TEXT when the ticket changes nothing a test can see"
            ),
        ));
    }
    if params.dry_run {
        return Ok(proved);
    }
    let common = ws.ledger.repo().common_dir().join("frob");
    let checkout = Checkout::create(&ctx, common.join("prove-checkout"), &tip)?;

    let tip_capture = run_at_tip(&checkout.path, measure, params, handle, &tip)?;

    // The before tree.
    let tip_tree = checkout
        .git(&checkout.path, &["rev-parse", &format!("{tip}^{{tree}}")])?
        .trim()
        .to_owned();
    let before = run_before(ws, &checkout, measure, params, &plan, tip_tree, &mut proved)?;
    drop(checkout);
    proved.before_runs = (before.runs, before.failed);
    proved.outcome = Some(before.outcome);

    let reference = reference(params.provider, &params.test);
    let mut record = build_record(
        &ws.store,
        &ws.scrub(),
        params.provider,
        &reference,
        &tip_capture,
        &params.accepts,
        ws.ledger.clock().now(),
    )?;
    record.head = Some(tip.clone());
    let tier = tier_of(ws, id, handle, params, &before, &proved.detail, &record)?;
    record.regression = Some(RegressionBlock {
        test: params.test.clone(),
        tier,
        patch: (tier == RegressionTier::FailsBefore)
            .then(|| patch_fingerprint(&plan.fix_lines).map(|h| h.to_hex().to_string()))
            .flatten(),
        before: Some(before),
    });
    crate::design::stamp(ws, id, &mut record);
    crate::verbs::tie_check(ws, id, handle, &record)?;
    let appended = crate::events::append(&ws.ledger, id, &record)?;
    tracing::info!(handle, test = %params.test, tier = tier.as_str(), "regression proof recorded");
    proved.tier = Some(tier);
    proved.event = Some(appended.event.to_string());
    proved.record = Some(record);
    Ok(proved)
}

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
// frob:ticket 01MB6HQ2HYDZ49XDMMSZQVM0VW
/// Run the test `params.repeat` times at the tip, which must pass every time: a test that does not pass there proves nothing.
fn run_at_tip(
    dir: &Path,
    measure: &dyn Measure,
    params: &Params,
    handle: &str,
    tip: &str,
) -> Result<Capture> {
    let mut tip_capture = None;
    for run in 1..=params.repeat {
        let cap = measure.measure_test(dir, &params.test)?;
        match classify(&cap, &params.test, params.provider) {
            Seen::Passed => tip_capture = Some(cap),
            other => {
                return Err(refuse(
                    CODE_TIP,
                    format!(
                        "`{}` did not run and pass at {} (run {run} of {}: {})",
                        params.test,
                        short(tip),
                        params.repeat,
                        describe(other)
                    ),
                    &format!(
                        "name a test id exactly as `frob test run` lists it and fix it until it passes: frob test prove {handle} --test <ID>"
                    ),
                ));
            }
        }
    }
    tip_capture.ok_or_else(|| {
        refuse(
            CODE_TIP,
            "the test was not run".to_owned(),
            "run: frob test prove <ticket> --test ID",
        )
    })
}

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
// frob:ticket 01MB6HQ2HYDZ49XDMMSZQVM0VW
/// Revert the fix in the checkout and run the test there: how the before tree behaves (`proved.detail` says why when it could not be measured).
pub(super) fn run_before(
    ws: &Workspace,
    checkout: &Checkout<'_>,
    measure: &dyn Measure,
    params: &Params,
    plan: &super::revert::Plan,
    tip_tree: String,
    proved: &mut Proved,
) -> Result<BeforeRun> {
    let mut before = BeforeRun {
        outcome: BeforeOutcome::TestMissing,
        tree: tip_tree,
        digest: digest_hex(b""),
        runs: 0,
        failed: 0,
    };
    if let Some(why) = &plan.conflict {
        before.outcome = BeforeOutcome::RevertConflict;
        before.digest = digest_hex(why.as_bytes());
        proved.detail.clone_from(why);
    } else {
        write_before_tree(&checkout.path, &plan.files)?;
        checkout.git(&checkout.path, &["add", "-A"])?;
        checkout
            .git(&checkout.path, &["write-tree"])?
            .trim()
            .clone_into(&mut before.tree);
        before.outcome = BeforeOutcome::Passed;
        for _ in 0..params.repeat {
            let cap = measure.measure_test(&checkout.path, &params.test)?;
            before.runs += 1;
            let scrub = ws.scrub();
            before.digest = digest_hex(scrub.apply(&gob_log::redact(&cap.transcript)).as_bytes());
            match classify(&cap, &params.test, params.provider) {
                Seen::Failed => {
                    before.failed += 1;
                    before.outcome = BeforeOutcome::Failed;
                    break;
                }
                Seen::Passed => {}
                Seen::Broken => {
                    before.outcome = BeforeOutcome::BuildFailed;
                    proved.detail = build_failure(&cap).unwrap_or_else(|| {
                        "the before tree did not build or measured nothing".to_owned()
                    });
                    break;
                }
                Seen::Missing => {
                    before.outcome = BeforeOutcome::TestMissing;
                    proved.detail = format!("`{}` is not in the before tree", params.test);
                    break;
                }
            }
        }
    }
    Ok(before)
}

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
// frob:ticket 01MB6HQ2HYDZ49XDMMSZQVM0VW
/// The tier the proof earns from how the before tree behaved, or the refusal when it passes there or cannot be measured and the policy has no fallback.
fn tier_of(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
    params: &Params,
    before: &BeforeRun,
    detail: &str,
    record: &EvidenceRecord,
) -> Result<RegressionTier> {
    match before.outcome {
        BeforeOutcome::Failed => Ok(RegressionTier::FailsBefore),
        BeforeOutcome::Passed => Err(refuse(
            CODE_PASSES_BEFORE,
            format!(
                "`{}` passes on the before tree of {handle} ({} run(s)): it does not detect the bug the fix removes",
                params.test, before.runs
            ),
            &format!(
                "write a test that fails without the fix (add it in the ticket's commits), then run: frob test prove {handle} --test <ID>; for a test that cannot fail, close with --no-regression KIND --reason TEXT"
            ),
        )),
        other => {
            let fallback = frob_pm::PmConfig::load(&ws.root).map_or(true, |pm| {
                crate::done::regression_policy(&ws.root, &ws.ledger.config().ref_name, &pm).2
            });
            if !fallback {
                return Err(refuse(
                    CODE_UNMEASURED,
                    format!(
                        "the before tree of {handle} could not be measured ({}: {}) and [pm.evidence] regression_fallback is `none`",
                        other.as_str(),
                        detail
                    ),
                    &format!(
                        "fix the cause named above and rerun frob test prove {handle} --test <ID>, or close with --no-regression KIND --reason TEXT"
                    ),
                ));
            }
            super::regression::check_added(
                &ws.ledger,
                &ws.store,
                id,
                handle,
                record,
                &params.test,
            )?;
            Ok(RegressionTier::Added)
        }
    }
}

fn short(sha: &str) -> String {
    sha.chars().take(12).collect()
}

fn describe(seen: Seen) -> &'static str {
    match seen {
        Seen::Failed => "it failed",
        Seen::Passed => "it passed",
        Seen::Broken => "the tests did not build or measured nothing",
        Seen::Missing => "the runner found no such test",
    }
}

/// The registry entries of the prove refusals: `frob explain CODE` prints them.
mod docs {
    macro_rules! doc {
        ($name:ident, $code:literal, $summary:literal) => {
            // frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
            pub(super) const $name: gob_cli::ErrorDoc = gob_cli::ErrorDoc {
                code: $code,
                product: Some("frob"),
                summary: $summary,
                next: "test prove <ticket> --test <ID>",
                topic: "tickets",
            };
        };
    }

    doc!(
        PASSES_BEFORE,
        "E-EVIDENCE-REGRESSION-PASSES-BEFORE",
        "`frob test prove` ran the test on the before tree (the tip with the ticket's non-test hunks reversed) and it passed: the test does not detect the bug. There is no fallback for this outcome; write a test that fails without the fix, or waive with `--no-regression KIND --reason TEXT`."
    );
    doc!(
        NO_FIX,
        "E-EVIDENCE-REGRESSION-NO-FIX",
        "The ticket's commits have no non-test hunk, so there is no before tree to run the test on. Make the fix in a commit that names the ticket, or waive with `--no-regression KIND --reason TEXT`."
    );
    doc!(
        TIP,
        "E-EVIDENCE-REGRESSION-TIP",
        "The test did not run and pass at the tip (HEAD). A regression test must pass with the fix; name the test exactly as `frob test run` lists it and fix it first."
    );
    doc!(
        UNMEASURED,
        "E-EVIDENCE-REGRESSION-UNMEASURED",
        "The before tree could not be measured (it did not build, a hunk did not reverse, or the test is absent there) and `[pm.evidence] regression_fallback` is `none`, so no static `added` record may stand in. Fix the cause, or waive with `--no-regression KIND --reason TEXT`."
    );
    doc!(
        CHECKOUT,
        "E-EVIDENCE-REGRESSION-CHECKOUT",
        "`frob test prove` could not make or use its throwaway checkout under the repository's common dir (`frob/prove-checkout`), or the provider is not nextest or pytest. The checkout is removed on every exit; the user's working tree is never touched."
    );

    gob_cli::error_docs!(PASSES_BEFORE, NO_FIX, TIP, UNMEASURED, CHECKOUT);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cap(tests: &[&str], failed: &[&str], exit: i32, transcript: &str) -> Capture {
        Capture {
            exit_code: Some(exit),
            passed: exit == 0 && failed.is_empty(),
            measured: true,
            tests: tests.iter().map(|t| (*t).to_owned()).collect(),
            failed_tests: failed.iter().map(|t| (*t).to_owned()).collect(),
            non_passing: crate::NonPassing::default(),
            transcript: transcript.to_owned(),
        }
    }

    #[test]
    fn classifies_runs() {
        let p = Provider::Nextest;
        assert_eq!(
            classify(&cap(&["a"], &["a"], 100, ""), "a", p),
            Seen::Failed
        );
        assert_eq!(classify(&cap(&["a"], &[], 0, ""), "a", p), Seen::Passed);
        assert_eq!(
            classify(&cap(&[], &[], 101, "error: could not compile `x`"), "a", p),
            Seen::Broken
        );
        assert_eq!(
            classify(&cap(&[], &[], 4, "no tests to run"), "a", p),
            Seen::Missing
        );
        assert_eq!(classify(&cap(&["b"], &[], 0, ""), "a", p), Seen::Missing);
    }

    #[test]
    fn a_before_run_that_exited_nonzero_with_no_tests_is_broken() {
        assert_eq!(
            classify(&cap(&[], &[], 1, "boom"), "a", Provider::Nextest),
            Seen::Broken
        );
    }

    #[test]
    fn the_reference_quotes_the_test() {
        assert_eq!(reference(Provider::Nextest, "a::b"), "'test(=a::b)'");
        assert_eq!(reference(Provider::Pytest, "t.py::x"), "'t.py::x'");
    }
}
