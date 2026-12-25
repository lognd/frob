//! `frob test prove`: run a regression test on the before tree and at the tip, and record what that showed
//! (design: `evidence-classes.md` 4.2 to 4.4; the proof itself is `frob_evidence::commit::prove`).

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59

use frob_evidence::commit::audit;
use frob_evidence::commit::prove::{self, MAX_REPEAT, Params};
use frob_evidence::record::{BeforeOutcome, Provider, RegressionTier};
use frob_evidence::{EvidenceError, Workspace};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use gob_diagnostics::RemedyCommand;
use schemars::JsonSchema;
use serde::Serialize;

/// Prove that a ticket's regression test fails without the fix and passes with it: `frob test prove <ticket> --test ID`.
///
/// The before tree is the tip with the ticket's non-test hunks reversed, made in a throwaway git worktree under the
/// repository's common dir (`frob/prove-checkout`, its own target dir) that is removed whatever happens; your working
/// tree is never touched. The test runs there, then at the tip, and one record is appended to the ticket: tier
/// `fails-before` when it failed on the before tree. A test that passes there is refused
/// (E-EVIDENCE-REGRESSION-PASSES-BEFORE). When the before tree cannot be measured (it does not build, a hunk does not
/// reverse, the test is absent) `[pm.evidence] regression_fallback = "added"` writes the static tier `added` with the
/// outcome kept. It is not part of the merge train or required CI: run it yourself before `frob ticket close`.
///
/// `frob test prove --audit` is the scheduled replay: on a clean runner it re-runs the newest `[pm.evidence]
/// audit_sample` `fails-before` records (is the named test still failing with the ticket's hunks reversed?), writes one
/// note per decisive replay and leaves the rest to `frob ticket doctor`, which reports a test that passes there as
/// E-DOCTOR-REGRESSION-UNPROVEN. It reopens nothing and never fails the job for a finding; `.github/workflows/audit.yml`
/// runs it weekly.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "test prove",
    next = "ticket close <ticket>",
    topic = "tickets",
    example = "test prove <ticket> --test crate::module::test_name --accepts 1",
    product = "frob",
    dry_run,
    exits(ok, refused, usage, internal)
)]
pub struct ProveVerb {
    ticket: String,
    test: String,
    audit: bool,
    provider: String,
    accepts: Vec<usize>,
    repeat: u32,
}

/// The flags of `test prove`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ProveArgs {
    #[arg(
        required_unless_present = "audit",
        value_name = "TICKET",
        help = "Full ULID, ~handle or alias of the ticket"
    )]
    ticket: Option<String>,
    #[arg(
        long,
        conflicts_with_all = ["ticket", "test", "accepts"],
        help = "Replay the newest [pm.evidence] audit_sample fails-before records on this clean checkout instead of proving one ticket (the scheduled audit); findings are reported by `frob ticket doctor`"
    )]
    audit: bool,
    #[arg(
        long,
        required_unless_present = "audit",
        value_name = "ID",
        help = "The regression test, by the exact id a run lists (`frob test run` prints them)"
    )]
    test: Option<String>,
    #[arg(
        long,
        value_name = "PROVIDER",
        default_value = "nextest",
        value_parser = gob_cli::clap::builder::PossibleValuesParser::new(["nextest", "pytest"]),
        help = "The test runner"
    )]
    provider: String,
    #[arg(
        long,
        value_name = "N",
        action = gob_cli::clap::ArgAction::Append,
        help = "1-based acceptance criterion the record is offered for (repeatable; default: every criterion the ticket has)"
    )]
    accepts: Vec<usize>,
    #[arg(
        long,
        value_name = "N",
        default_value_t = 1,
        value_parser = gob_cli::clap::value_parser!(u32).range(1..=20),
        help = "Run the test N times (at most 20): it must fail at least once on the before tree and pass every time at the tip"
    )]
    repeat: u32,
}

/// Output of `frob test prove`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ProveData {
    /// True when nothing ran and nothing was written.
    pub dry_run: bool,
    /// The test.
    pub test: String,
    /// The tier of the record written (`fails-before` or `added`); absent on a dry run.
    pub tier: Option<String>,
    /// What the before tree showed (`failed`, `build-failed`, `revert-conflict`, `test-missing`); absent on a dry run.
    pub before: Option<String>,
    /// Why the before tree could not be measured, when it could not.
    pub detail: String,
    /// The commit the test ran at.
    pub tip: String,
    /// Non-test hunks reversed.
    pub fix_hunks: usize,
    /// Test hunks kept.
    pub test_hunks: usize,
    /// The files the revert changes.
    pub files: Vec<String>,
    /// Runs on the before tree.
    pub before_runs: u32,
    /// Failures among them.
    pub before_failed: u32,
    /// The ledger event of the record; absent on a dry run.
    pub event: Option<String>,
    /// With `--audit`: one entry per replayed record; empty otherwise.
    pub audit: Vec<AuditEntry>,
}

/// One replayed record of `frob test prove --audit`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AuditEntry {
    /// The ticket handle.
    pub ticket: String,
    /// The regression test.
    pub test: String,
    /// `confirmed`, `unproven` (E-DOCTOR-REGRESSION-UNPROVEN), `inconclusive`, or `planned` on a dry run.
    pub verdict: String,
    /// What the before tree showed, when it ran.
    pub before: Option<String>,
    /// Why nothing could be claimed.
    pub detail: String,
}

impl Command for ProveVerb {
    type Data = ProveData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<ProveArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ProveArgs>(m)?;
        if a.repeat == 0 || a.repeat > MAX_REPEAT {
            return Err(CliError::Usage(format!("--repeat is 1 to {MAX_REPEAT}")));
        }
        Ok(Self {
            ticket: a.ticket.unwrap_or_default(),
            test: a.test.unwrap_or_default(),
            audit: a.audit,
            provider: a.provider,
            accepts: a.accepts,
            repeat: a.repeat,
        })
    }

    // frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
    fn run(&self, ctx: &Context) -> Outcome<ProveData> {
        if self.audit {
            return run_audit(ctx);
        }
        let ws = Workspace::open(&ctx.cwd, ctx.clock.clone()).map_err(EvidenceError::into_cli)?;
        frob_lease::heartbeat(&ctx.cwd, ctx.clock.clone());
        let id = ws
            .ledger
            .resolve(&self.ticket)
            .map_err(|e| EvidenceError::from(e).into_cli())?;
        let view = ws
            .ledger
            .show(id)
            .map_err(|e| EvidenceError::from(e).into_cli())?;
        let handle = view.summary.handle.clone();
        let criteria = view.ticket.front.acceptance.len();
        let accepts = if self.accepts.is_empty() {
            (1..=criteria).collect()
        } else {
            self.accepts.clone()
        };
        if let Some(bad) = accepts.iter().find(|n| **n == 0 || **n > criteria) {
            return Err(EvidenceError::BadAccepts(format!(
                "--accepts {bad} but {handle} has {criteria} acceptance criteria (1-based)"
            ))
            .into_cli());
        }
        let provider = if self.provider == "pytest" {
            Provider::Pytest
        } else {
            Provider::Nextest
        };
        let params = Params {
            test: self.test.clone(),
            provider,
            accepts,
            repeat: self.repeat,
            dry_run: ctx.dry_run,
        };
        let proved = prove::prove(&ws, id, &handle, &params).map_err(EvidenceError::into_cli)?;
        let data = ProveData {
            dry_run: ctx.dry_run,
            test: self.test.clone(),
            tier: proved.tier.map(|t| t.as_str().to_owned()),
            before: proved.outcome.map(|o| o.as_str().to_owned()),
            detail: proved.detail.clone(),
            tip: proved.tip.clone(),
            fix_hunks: proved.fix_hunks,
            test_hunks: proved.test_hunks,
            files: proved.files.clone(),
            before_runs: proved.before_runs.0,
            before_failed: proved.before_runs.1,
            event: proved.event.clone(),
            audit: Vec::new(),
        };
        let mut payload = Payload::new(data);
        if proved.tier == Some(RegressionTier::Added) {
            payload = payload.with_warning(format!(
                "the before tree could not be measured ({}: {}); recorded the static tier `added` (regression_fallback = \"added\")",
                proved.outcome.map_or("unknown", BeforeOutcome::as_str),
                proved.detail
            ));
        }
        let next = if ctx.dry_run {
            RemedyCommand::new("frob", "test prove")
                .arg(&handle)
                .flag("test", &self.test)
        } else {
            RemedyCommand::new("frob", "ticket close").arg(&handle)
        };
        Ok(payload.with_next(next))
    }
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
/// `frob test prove --audit`: replay the sample and report; a finding is reported, never a failure.
fn run_audit(ctx: &Context) -> Outcome<ProveData> {
    let ws = Workspace::open(&ctx.cwd, ctx.clock.clone()).map_err(EvidenceError::into_cli)?;
    let sample = audit::sample_size(&ws).map_err(EvidenceError::into_cli)?;
    let picked = audit::candidates(&ws.ledger, sample).map_err(EvidenceError::into_cli)?;
    let entries: Vec<AuditEntry> = picked
        .iter()
        .map(|c| {
            if ctx.dry_run {
                return entry(c, "planned", None, String::new());
            }
            let r = audit::replay_and_note(&ws, c);
            entry(c, r.verdict.as_str(), r.outcome, r.detail)
        })
        .collect();
    let unproven = entries.iter().filter(|e| e.verdict == "unproven").count();
    let mut payload = Payload::new(ProveData {
        dry_run: ctx.dry_run,
        test: String::new(),
        tier: None,
        before: None,
        detail: format!("{} replayed of audit_sample = {sample}", entries.len()),
        tip: String::new(),
        fix_hunks: 0,
        test_hunks: 0,
        files: Vec::new(),
        before_runs: 0,
        before_failed: 0,
        event: None,
        audit: entries,
    });
    if unproven > 0 {
        payload = payload.with_warning(format!(
            "{unproven} replayed test(s) passed with the fix reversed (E-DOCTOR-REGRESSION-UNPROVEN); `frob ticket doctor` lists them"
        ));
    }
    Ok(payload.with_next(RemedyCommand::new("frob", "ticket doctor")))
}

fn entry(
    c: &audit::Candidate,
    verdict: &str,
    before: Option<BeforeOutcome>,
    detail: String,
) -> AuditEntry {
    AuditEntry {
        ticket: c.handle.clone(),
        test: c.test.clone(),
        verdict: verdict.to_owned(),
        before: before.map(|b| b.as_str().to_owned()),
        detail,
    }
}
