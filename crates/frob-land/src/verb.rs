//! The `land` verb.

use frob_ledger::model::Outcome as TicketOutcome;
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use schemars::JsonSchema;
use serde::Serialize;

use crate::error::LandError;
use crate::land::land;
use crate::lock::LandLock;
use crate::plan::{LandOptions, LandOutcome, RetryPolicy};
use crate::train::{
    TrainDropReport, TrainOptions, TrainRunReport, TrainStatusReport, land_train, train_drain,
    train_drop, train_run, train_status,
};

/// Land one or more leased ticket branches onto the base branch, close the tickets and clean up.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "land",
    next = "next",
    topic = "land",
    example = "land <ticket> --dry-run",
    product = "frob",
    idempotent = true,
    dry_run,
    exits(ok, negative, refused, usage, internal)
)]
#[expect(clippy::struct_excessive_bools, reason = "one bool per CLI mode flag")]
pub struct Land {
    opts: LandOptions,
    handles: Vec<String>,
    train: bool,
    enqueue_only: bool,
    relaunch: bool,
    timing: bool,
    offline: Option<String>,
}

/// The flags of `land`, declared once; the help text is the operator-facing contract.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
#[allow(clippy::struct_excessive_bools)] // one bool per CLI flag
// frob:ticket 01M9P6BQPS223C19SWGMWSTFRZ
struct LandArgs {
    #[arg(
        value_name = "TICKET",
        num_args = 0..,
        help = "Full ULID, ~handle or alias, one or more; several land in order, one foreground run, continuing past a refusal; defaults to the ticket leased by this worktree"
    )]
    ticket: Vec<String>,
    #[arg(long, help = "Push the base branch to origin after landing")]
    push: bool,
    #[arg(
        long,
        value_name = "SECS",
        num_args = 0..=1,
        default_missing_value = "30",
        help = "Wait up to this many seconds for the land lock and to retry when the base moves (default 0; a bare --wait waits 30)"
    )]
    wait: Option<u64>,
    #[arg(
        long,
        help = "Land through the batched train: enqueue, then wait for the train to land this ticket"
    )]
    train: bool,
    #[arg(
        long,
        help = "Implies --train: run the ticket-local gates, queue the ticket and return at once; the ticket leaves the WIP count while queued"
    )]
    enqueue_only: bool,
    #[arg(
        long,
        conflicts_with_all = ["train", "enqueue_only"],
        help = "Merge the remote base into the kept branch of a ticket landed locally on a diverged base; never rebases; with --push, checks the result and pushes it to the [sync] remote"
    )]
    relaunch: bool,
    #[arg(long, help = "Keep the worktree and branch after landing")]
    keep_worktree: bool,
    #[arg(long, help = "Report per-stage timings with the slowest stage flagged")]
    profile: bool,
    #[arg(
        long,
        help = "Print every land stage with its seconds and, for check tool stages, whether the memo hit or missed"
    )]
    timing: bool,
    #[arg(
        long,
        help = "Skip the foreground sync and the E-SYNC-STALE gate; needs --reason and warns W-SYNC-OFFLINE"
    )]
    offline: bool,
    #[arg(
        long,
        help = "Close without measured evidence; needs --reason and is audited"
    )]
    no_evidence: bool,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Why no evidence, no changelog note or no regression test is recorded (with --no-evidence, --no-changelog or --no-regression)"
    )]
    reason: Option<String>,
    #[arg(
        long,
        help = "Land despite a red or unreadable base CI; needs --reason and is audited on the ticket"
    )]
    override_base_ci: bool,
    #[arg(
        long,
        help = "Close without a changelog fragment; needs --reason and is audited"
    )]
    no_changelog: bool,
    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    #[arg(
        long,
        value_name = "KIND",
        value_parser = gob_cli::clap::builder::PossibleValuesParser::new(frob_evidence::commit::regression::WAIVER_KINDS),
        help = "Close a bug or incident without a regression test (E-DONE-REGRESSION-MISSING) because none is feasible; KIND says why; needs --reason and is audited as an evidence-bypass event with scope regression"
    )]
    no_regression: Option<String>,
    #[arg(
        long,
        value_name = "VALUE",
        value_parser = gob_cli::clap::builder::PossibleValuesParser::new(TicketOutcome::NAMES),
        help = "Outcome the ticket is closed with (default done)"
    )]
    outcome: Option<String>,
}

impl Command for Land {
    type Data = LandReport;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<LandArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<LandArgs>(m)?;
        if a.ticket.len() > 1 && (a.train || a.enqueue_only || a.relaunch) {
            return Err(CliError::Usage(
                "several tickets cannot be combined with --train, --enqueue-only or --relaunch"
                    .to_owned(),
            ));
        }
        let outcome = match a.outcome.clone() {
            Some(s) => s
                .parse::<TicketOutcome>()
                .map_err(|e| CliError::Usage(format!("--outcome: {e}")))?,
            None => TicketOutcome::Done,
        };
        if let Some(msg) =
            frob_evidence::done::missing_reason(Some(outcome), a.reason.clone().as_deref())
        {
            return Err(CliError::Usage(msg));
        }
        let reason = a.reason.clone().filter(|r| !r.trim().is_empty());
        let (no_evidence, no_changelog) = (a.no_evidence, a.no_changelog);
        let given = |flag: &str| match &reason {
            Some(r) => Ok(r.clone()),
            None => Err(CliError::Usage(format!(
                "{flag} needs --reason <text> saying why"
            ))),
        };
        let override_base_ci = a
            .override_base_ci
            .then(|| given("--override-base-ci"))
            .transpose()?;
        let offline = a.offline.then(|| given("--offline")).transpose()?;
        let claims = frob_evidence::done::guards_apply(Some(outcome));
        if claims
            && !no_evidence
            && !no_changelog
            && a.no_regression.is_none()
            && override_base_ci.is_none()
            && offline.is_none()
            && a.reason.clone().is_some()
        {
            return Err(CliError::Usage(
                "--reason is only used with --no-evidence, --no-changelog, --no-regression, --override-base-ci, --offline or an invalid, duplicate or wont-fix outcome".to_owned(),
            ));
        }
        let no_evidence_reason = no_evidence.then(|| given("--no-evidence")).transpose()?;
        let no_changelog_reason = no_changelog.then(|| given("--no-changelog")).transpose()?;
        // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
        let no_regression = a
            .no_regression
            .clone()
            .map(|kind| given("--no-regression").map(|r| (kind, r)))
            .transpose()?;
        Ok(Self {
            train: a.train || a.enqueue_only,
            enqueue_only: a.enqueue_only,
            relaunch: a.relaunch,
            timing: a.timing,
            offline,
            handles: a.ticket.clone(),
            opts: LandOptions {
                handle: a.ticket.first().cloned(),
                dry_run: false,
                push: a.push,
                wait_secs: a.wait.unwrap_or(0),
                keep_worktree: a.keep_worktree,
                profile: a.profile,
                no_evidence_reason,
                no_changelog_reason,
                no_regression,
                reason: if claims { None } else { reason.clone() },
                outcome,
                retry: RetryPolicy::default(),
                ci_reader: None,
                override_base_ci,
                prechecked: false,
                admit_deferred: false,
                train_tests: None,
                tool_trust: None,
            },
        })
    }

    // frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6
    fn run(&self, ctx: &Context) -> Outcome<LandReport> {
        let next = next_after_land(self.enqueue_only);
        self.landed(ctx).map(|p| p.with_next(next))
    }
}

/// The command after a land: the train's status when the ticket was only queued, else `frob next`.
// frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6
pub(crate) fn next_after_land(enqueue_only: bool) -> gob_diagnostics::RemedyCommand {
    let verb = if enqueue_only { "train status" } else { "next" };
    gob_diagnostics::RemedyCommand::new("frob", verb)
}

impl Land {
    // frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
    // frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
    /// The land itself (one ticket, a batch, the train or a relaunch), before its next step is named.
    fn landed(&self, ctx: &Context) -> Outcome<LandReport> {
        let mut opts = self.opts.clone();
        opts.dry_run = ctx.dry_run;
        let mut warnings = Vec::new();
        // frob:ticket 01M713HQC2TF14B5F316HMYVT3
        if !opts.dry_run {
            let notices = gate_land(ctx, self.offline.as_deref())?;
            warnings.extend(notices);
        }
        if self.handles.len() > 1 {
            return Ok(warnings.into_iter().fold(
                land_batch(&ctx.cwd, &self.handles, &opts, &ctx.clock)?,
                Payload::with_warning,
            ));
        }
        let out = if self.relaunch {
            crate::relaunch::relaunch(&ctx.cwd, &opts, &ctx.clock)?
        } else if self.train {
            let mut train = TrainOptions::new(opts);
            train.enqueue_only = self.enqueue_only;
            land_train(&ctx.cwd, &train, &ctx.clock)?
        } else {
            land(&ctx.cwd, &opts, &ctx.clock)?
        };
        let out = with_profile(out, self.opts.profile);
        let already = out.already;
        warnings.extend(out.warnings.iter().cloned());
        warnings.extend(finding_warnings(
            "pre-existing finding on the base, not blocking",
            &out.pre_existing,
        ));
        warnings.extend(finding_warnings("resolved finding", &out.resolved));
        warnings.extend(finding_warnings(
            "new finding outside the ticket's diff cone, left to the merge train and CI",
            &out.out_of_scope,
        ));
        // frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
        // frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
        warnings.extend(
            out.baseline
                .iter()
                .map(|u| format!("baseline: {}", u.describe())),
        );
        let timed = self.timing.then(|| timing_rows(&out));
        let report = LandReport::One(out);
        let rows = timed.unwrap_or_else(|| crate::land_view::land_rows(&report));
        let mut p = Payload::new(report)
            .with_already(already)
            .with_rendered(rows);
        for w in warnings {
            p = p.with_warning(w);
        }
        Ok(p)
    }
}

/// How many findings of one kind land lists one by one before folding the rest into a count.
const FINDING_LINES: usize = 5;

/// The warning lines for `notes` under `label`: the first [`FINDING_LINES`] one per line, then one line counting the rest (the JSON report keeps every note).
// frob:ticket 01M9P6BRCN6YV3X0T0PAMVE5K3
fn finding_warnings(label: &str, notes: &[crate::ratchet::FindingNote]) -> Vec<String> {
    let mut lines: Vec<String> = notes
        .iter()
        .take(FINDING_LINES)
        .map(|n| {
            format!(
                "{label}: {} {}: {}",
                n.rule,
                n.path.as_deref().unwrap_or("-"),
                n.message
            )
        })
        .collect();
    if notes.len() > FINDING_LINES {
        lines.push(format!(
            "{label}: and {} more (run `frob check` to list them, or `frob land --json` for every one)",
            notes.len() - FINDING_LINES
        ));
    }
    lines
}

/// Sync in the foreground, then refuse with `E-SYNC-STALE` when the ticket view is too old to land from (`CI` tolerates it; `--offline --reason` skips both and returns `W-SYNC-OFFLINE`).
// frob:ticket 01M713HQC2TF14B5F316HMYVT3
// frob:ticket 01M5DBVTN06Y1MBT6EDFKR7TYT
fn gate_land(ctx: &Context, offline: Option<&str>) -> Result<Vec<String>, CliError> {
    let Ok(repo) = gob_git::Repo::discover(&ctx.cwd) else {
        tracing::debug!("freshness gate skipped: not a git repository");
        return Ok(Vec::new());
    };
    let Some(root) = repo.work_dir().map(std::path::Path::to_path_buf) else {
        return Ok(Vec::new());
    };
    let ledger = match frob_worktree::ledger_config(&root) {
        Ok(l) => l,
        Err(e) => {
            tracing::debug!(error = %e, "freshness gate skipped: ledger config unreadable");
            return Ok(Vec::new());
        }
    };
    let stance = offline.map_or(
        frob_ledger::freshness::SyncStance::Online,
        frob_ledger::freshness::SyncStance::Offline,
    );
    let warnings = frob_ledger::freshness::sync_then_gate(
        &repo,
        &root,
        &ledger,
        stance,
        ctx.clock.now().unix(),
    )?;
    tracing::debug!(?stance, warnings = warnings.len(), "land: sync gate passed");
    Ok(warnings)
}

/// `out` with its `profile` filled from its stage timings when `on` (`--profile`).
fn with_profile(mut out: LandOutcome, on: bool) -> LandOutcome {
    if on {
        let mut report = frob_present::ProfileReport::default();
        for s in &out.stages {
            report.push(
                frob_present::StageId::new(format!("land.{}", s.name.replace(':', "."))),
                std::time::Duration::from_millis(s.ms),
                frob_present::Outcome::Ok,
            );
        }
        out.profile = Some(report.view(frob_present::SLOW_SHARE));
    }
    out
}

/// The rows of a land with its stage table replaced by `--timing`: seconds and memo hit or miss per stage.
// frob:ticket 01M6812E685HR5RAYJ4WNXYKAT
fn timing_rows(out: &LandOutcome) -> Vec<String> {
    let mut bare = out.clone();
    bare.stages.clear();
    let mut rows = crate::land_view::land_rows(&LandReport::One(bare));
    rows.push(String::new());
    rows.push("Timing".to_owned());
    for s in &out.stages {
        let (name, memo) = match s.name.strip_suffix(" (cached)") {
            Some(n) => (n, "memo hit"),
            None if s.name.contains("tool:") => (s.name.as_str(), "memo miss"),
            None => (s.name.as_str(), "-"),
        };
        #[expect(clippy::cast_precision_loss, reason = "milliseconds shown as seconds")]
        let secs = s.ms as f64 / 1000.0;
        rows.push(format!("  {name:<32} {secs:>8.3} s  {memo}"));
    }
    tracing::debug!(stages = out.stages.len(), "land: timing rows");
    rows
}

/// The result of `land`: one ticket's outcome, or every ticket's outcome of a batch.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(untagged)]
#[expect(
    clippy::large_enum_variant,
    reason = "built once per run and serialized at once; boxing would change nothing"
)]
pub enum LandReport {
    /// A single-ticket land (the original shape).
    One(LandOutcome),
    /// A several-ticket land, in the order given.
    Batch(BatchReport),
}

/// Every ticket's outcome of a several-ticket land.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BatchReport {
    /// One entry per requested ticket, in order.
    pub tickets: Vec<BatchEntry>,
    /// How many tickets landed (or were already landed).
    pub landed: usize,
    /// How many tickets were refused or failed.
    pub refused: usize,
}

/// One ticket's result inside a batch.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BatchEntry {
    /// The handle exactly as given.
    pub ticket: String,
    /// `landed`, `refused`, `failed` or `skipped`.
    pub status: String,
    /// The land outcome when the ticket landed.
    pub outcome: Option<LandOutcome>,
    /// The refusal code (or `E-INTERNAL`/`E-USAGE`) when it did not.
    pub code: Option<String>,
    /// The refusal message when it did not land.
    pub message: Option<String>,
    /// The exact fixing command, when the refusal names one.
    pub remedy: Option<String>,
}

impl BatchEntry {
    /// An entry for a ticket that did not land, from the error that stopped it.
    fn failed(ticket: &str, status: &str, err: &CliError) -> Self {
        let (code, message, remedy) = match err {
            CliError::Refusal(r) => (r.code.clone(), r.message.clone(), r.remedy.clone()),
            CliError::Usage(m) => ("E-USAGE".to_owned(), m.clone(), None),
            other => ("E-INTERNAL".to_owned(), other.to_string(), None),
        };
        Self {
            ticket: ticket.to_owned(),
            status: status.to_owned(),
            outcome: None,
            code: Some(code),
            message: Some(message),
            remedy,
        }
    }
}

/// Land `handles` one after another in this process; a refusal is recorded and the next ticket
/// still runs, an internal error stops the batch and marks the rest skipped. Foreground only.
///
/// # Errors
/// A gate failure carrying the full report when any ticket did not land.
pub fn land_batch(
    cwd: &std::path::Path,
    handles: &[String],
    base: &LandOptions,
    clock: &std::sync::Arc<dyn gob_time::Clock>,
) -> Outcome<LandReport> {
    let mut tickets = Vec::with_capacity(handles.len());
    let mut stopped = false;
    for h in handles {
        if stopped {
            tracing::warn!(ticket = %h, "land batch stopped by an internal error; ticket skipped");
            tickets.push(BatchEntry {
                ticket: h.clone(),
                status: "skipped".to_owned(),
                outcome: None,
                code: None,
                message: Some("an earlier ticket failed with an internal error".to_owned()),
                remedy: None,
            });
            continue;
        }
        let mut opts = base.clone();
        opts.handle = Some(h.clone());
        match land(cwd, &opts, clock) {
            Ok(out) => {
                tracing::info!(ticket = %h, already = out.already, "land batch: ticket landed");
                tickets.push(BatchEntry {
                    ticket: h.clone(),
                    status: "landed".to_owned(),
                    outcome: Some(out),
                    code: None,
                    message: None,
                    remedy: None,
                });
            }
            Err(e) => {
                let err: CliError = e.into();
                let refused = matches!(err, CliError::Refusal(_) | CliError::Usage(_));
                stopped = !refused;
                tracing::warn!(ticket = %h, error = %err, refused, "land batch: ticket did not land");
                tickets.push(BatchEntry::failed(
                    h,
                    if refused { "refused" } else { "failed" },
                    &err,
                ));
            }
        }
    }
    let landed = tickets.iter().filter(|t| t.status == "landed").count();
    let report = BatchReport {
        refused: tickets.len() - landed,
        landed,
        tickets,
    };
    if report.refused > 0 {
        let message = format!(
            "{} of {} tickets did not land: {}",
            report.refused,
            report.tickets.len(),
            report
                .tickets
                .iter()
                .filter(|t| t.status != "landed")
                .map(|t| format!("{} {}", t.ticket, t.code.as_deref().unwrap_or("skipped")))
                .collect::<Vec<_>>()
                .join(", ")
        );
        return Err(CliError::Gate {
            message,
            data: serde_json::to_value(LandReport::Batch(report)).map_err(CliError::internal)?,
            warnings: Vec::new(),
        });
    }
    let report = LandReport::Batch(report);
    let rows = crate::land_view::land_rows(&report);
    Ok(Payload::new(report).with_rendered(rows))
}

// frob:ticket 01MA2PVKNN3GZG47E0KHZ5XPY0
/// The land lock's holder, stage and age, read for `train status`.
fn lock_status(ctx: &Context) -> Result<crate::lock::LockStatus, LandError> {
    let repo = gob_git::Repo::discover(&ctx.cwd).map_err(|e| LandError::Config(e.to_string()))?;
    let status = LandLock::status(repo.common_dir(), &*ctx.clock)?;
    tracing::info!(held = status.held, summary = %status.summary, "land lock status");
    Ok(status)
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
/// Show the land train: queue, current candidate, batch size.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "train status",
    next = "train run",
    topic = "menu",
    example = "train status",
    product = "frob",
    idempotent = true,
    exits(ok, refused, internal)
)]
pub struct TrainStatus;

/// No flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct TrainStatusArgs {}

impl Command for TrainStatus {
    type Data = TrainStatusReport;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<TrainStatusArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        gob_cli::parse::<TrainStatusArgs>(m)?;
        Ok(Self)
    }

    fn run(&self, ctx: &Context) -> Outcome<TrainStatusReport> {
        let mut report = train_status(&ctx.cwd, &ctx.clock)?;
        report.lock = Some(lock_status(ctx)?);
        Ok(Payload::new(report))
    }
}

/// The flags shared by the driving train verbs.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
// frob:ticket 01M9P6BQPS223C19SWGMWSTFRZ
struct TrainDriveArgs {
    #[arg(
        long,
        value_name = "SECS",
        num_args = 0..=1,
        default_missing_value = "30",
        help = "Wait up to this many seconds for the land lock (default 0; a bare --wait waits 30)"
    )]
    wait: Option<u64>,
}

/// The driving options the train verbs build.
fn drive_opts(a: &TrainDriveArgs) -> TrainOptions {
    TrainOptions::new(LandOptions {
        wait_secs: a.wait.unwrap_or(0),
        ..LandOptions::default()
    })
}

/// Run one round of the land train over the queued tickets.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "train run",
    next = "train status",
    topic = "menu",
    example = "train run",
    product = "frob",
    idempotent = true,
    exits(ok, refused, internal)
)]
pub struct TrainRun {
    opts: TrainOptions,
}

impl Command for TrainRun {
    type Data = TrainRunReport;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<TrainDriveArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self {
            opts: drive_opts(&gob_cli::parse::<TrainDriveArgs>(m)?),
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<TrainRunReport> {
        Ok(Payload::new(train_run(&ctx.cwd, &self.opts, &ctx.clock)?))
    }
}

/// Run land train rounds until the queue is empty.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "train drain",
    next = "train status",
    topic = "menu",
    example = "train drain",
    product = "frob",
    idempotent = true,
    exits(ok, refused, internal)
)]
pub struct TrainDrain {
    opts: TrainOptions,
}

impl Command for TrainDrain {
    type Data = TrainRunReport;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<TrainDriveArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        Ok(Self {
            opts: drive_opts(&gob_cli::parse::<TrainDriveArgs>(m)?),
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<TrainRunReport> {
        Ok(Payload::new(train_drain(&ctx.cwd, &self.opts, &ctx.clock)?))
    }
}

// frob:ticket 01M51CKH0VJ2AVAWHG8WA6YETF
/// Remove one queue entry of the land train with a reason.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "train drop",
    next = "train status",
    topic = "menu",
    example = "train drop <ticket> --reason \"<why>\"",
    product = "frob",
    idempotent = false,
    exits(ok, refused, usage, internal)
)]
pub struct TrainDrop {
    ticket: String,
    reason: String,
}

/// The arguments of `train drop`.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct TrainDropArgs {
    #[arg(
        value_name = "TICKET",
        help = "Full ULID, ~handle or alias of the queued ticket"
    )]
    ticket: String,
    #[arg(
        long,
        help = "Why the ticket leaves the queue; recorded on the ticket and in its train result"
    )]
    reason: String,
}

impl Command for TrainDrop {
    type Data = TrainDropReport;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<TrainDropArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<TrainDropArgs>(m)?;
        if a.reason.trim().is_empty() {
            return Err(CliError::Usage("--reason must not be empty".to_owned()));
        }
        Ok(Self {
            ticket: a.ticket,
            reason: a.reason,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<TrainDropReport> {
        Ok(Payload::new(train_drop(
            &ctx.cwd,
            &self.ticket,
            &self.reason,
            &ctx.clock,
        )?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::StageTiming;

    fn outcome() -> LandOutcome {
        let opts = LandOptions::default();
        let mut o = crate::land::blank_outcome(
            "01M5EFE44WSM03AW4771Y53GFT".parse().unwrap(),
            "~1Y53GFT",
            "main",
            &opts,
        );
        o.stages = vec![
            StageTiming::new("merge", std::time::Duration::from_millis(100)),
            StageTiming::new("check:tool:clippy", std::time::Duration::from_millis(900)),
        ];
        o
    }

    // frob:tests crates/frob-land/src/verb.rs::with_profile
    #[test]
    fn land_profile_is_present_only_with_the_flag() {
        assert!(with_profile(outcome(), false).profile.is_none());
        let view = with_profile(outcome(), true).profile.unwrap();
        assert_eq!(view.stages[0].stage, "land.merge");
        assert_eq!(view.stages[1].stage, "land.check.tool.clippy");
        assert!(view.stages[1].slow);
    }

    // frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6
    // frob:tests crates/frob-land/src/verb.rs::next_after_land
    #[test]
    fn a_land_points_at_next() {
        assert_eq!(next_after_land(false).render(), "frob next");
    }

    // frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6
    // frob:tests crates/frob-land/src/verb.rs::next_after_land
    #[test]
    fn a_queued_land_points_at_the_train_status() {
        assert_eq!(next_after_land(true).render(), "frob train status");
    }

    /// The `--wait` seconds `land` parses from `argv`.
    fn parsed_wait(argv: &[&str]) -> Option<u64> {
        let cmd = gob_cli::augment::<LandArgs>(gob_cli::clap::Command::new("land"));
        let m = cmd.try_get_matches_from(argv).expect("parses");
        gob_cli::parse::<LandArgs>(&m).expect("converts").wait
    }

    // frob:ticket 01M9P6BQPS223C19SWGMWSTFRZ
    // frob:tests crates/frob-land/src/verb.rs::Land
    #[test]
    fn a_bare_wait_takes_the_default_and_a_value_is_kept() {
        assert_eq!(parsed_wait(&["land"]), None);
        assert_eq!(parsed_wait(&["land", "--wait"]), Some(30));
        assert_eq!(parsed_wait(&["land", "--wait", "--push"]), Some(30));
        assert_eq!(parsed_wait(&["land", "--wait", "7"]), Some(7));
    }

    // frob:tests crates/frob-land/src/verb.rs::finding_warnings
    #[test]
    fn many_findings_fold_into_a_count_after_the_first_few() {
        let note = |i: usize| crate::ratchet::FindingNote {
            fingerprint: format!("f{i}"),
            rule: "R1".to_owned(),
            path: Some(format!("a{i}.rs")),
            message: "m".to_owned(),
        };
        let few: Vec<_> = (0..FINDING_LINES).map(note).collect();
        assert_eq!(finding_warnings("x", &few).len(), FINDING_LINES);
        let many: Vec<_> = (0..300).map(note).collect();
        let lines = finding_warnings("x", &many);
        assert_eq!(lines.len(), FINDING_LINES + 1);
        assert!(lines[FINDING_LINES].contains("and 295 more"), "{lines:?}");
        assert!(finding_warnings("x", &[]).is_empty());
    }

    /// How many of `table`'s rows contain `needle`.
    fn rows_containing(table: &[String], needle: &str) -> usize {
        table.iter().filter(|r| r.contains(needle)).count()
    }

    // frob:tests crates/frob-land/src/verb.rs::timing_rows
    #[test]
    fn land_timing_lists_every_tool_stage_once_with_memo_state() {
        let mut o = outcome();
        o.stages.push(StageTiming::new(
            "check:tool:ruff (cached)",
            std::time::Duration::from_millis(5),
        ));
        let rows = timing_rows(&o);
        let at = rows.iter().position(|r| r == "Timing").expect("table");
        let table = &rows[at + 1..];
        assert_eq!(rows_containing(table, "check:tool:clippy"), 1);
        assert_eq!(rows_containing(table, "check:tool:ruff"), 1);
        assert_eq!(rows_containing(table, "merge"), 1);
        assert!(
            table
                .iter()
                .any(|r| r.contains("clippy") && r.contains("0.900 s") && r.ends_with("memo miss"))
        );
        assert!(
            table
                .iter()
                .any(|r| r.contains("ruff") && r.ends_with("memo hit"))
        );
        assert_eq!(
            rows.iter()
                .filter(|r| r.contains("check:tool:clippy"))
                .count(),
            1
        );
    }
}
