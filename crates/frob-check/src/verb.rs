//! The `check` verb: flags in, [`crate::run`] out, exit code from `fail_on`.

use gob_cli::clap::ArgMatches;
use gob_cli::{
    Cli, CliError, Command, CommandMeta, Context, Described, ExitCode, FindingsFailure, Outcome,
    Payload, Refusal, RefusalClass,
};
use gob_diagnostics::{FindingRecord, MemorySources, RemedyCommand};
use std::collections::{BTreeMap, BTreeSet};

use gob_rules::{Finding, Registry, Severity};
use gob_text::SourceText;
use schemars::JsonSchema;
use serde::Serialize;

use gob_check::{CheckError, CheckReport, Counts, FailOn, FixOutcome, StageTime, Stats};

use crate::baselined::{BaselinedSection, split};
use crate::options::{CheckOptions, TeachSelect};
use crate::run_with_diff;

/// Adds the `check` verb to a product root.
pub fn register(cli: Cli) -> Cli {
    cli.register::<Check>()
}

/// The rule page of `--explain`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Explained {
    /// Rule id.
    pub id: String,
    /// Kebab-case slug.
    pub slug: String,
    /// Default severity.
    pub severity: String,
    /// One-line summary.
    pub summary: String,
    /// The full explanation text.
    pub explanation: String,
}

/// The timing breakdown of `--timing` and `-v`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct TimingView {
    /// Stages in execution order; tool stages come last and are not budgeted.
    pub stages: Vec<StageTime>,
    /// Milliseconds in budgeted (built-in) stages.
    pub budget_ms: u64,
    /// Milliseconds in tool stages, outside the budget.
    pub tools_ms: u64,
}

/// Output of `check`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CheckData {
    /// Findings by severity.
    pub counts: Counts,
    /// Findings an exception suppressed.
    pub suppressed: usize,
    /// One line per finding: `file:line:col: severity RULE message`.
    pub lines: Vec<String>,
    /// `--ticket` text view only: one count line per rule for the findings outside the ticket diff.
    pub elsewhere: Vec<String>,
    /// The findings as structured records (filled in JSON mode only).
    pub findings: Vec<FindingRecord>,
    /// Counters of the run.
    pub stats: Option<Stats>,
    /// Stage timing, present with `--timing` or `-v`.
    pub timing: Option<TimingView>,
    /// Per-stage share of the total with the slowest flagged, present with `--profile`.
    pub profile: Option<frob_present::ProfileView>,
    /// Per-language fidelity accounting (files examined, `NotApplicable` per family, Unresolved).
    pub fidelity: Option<gob_check::FidelityReport>,
    /// Where each configured sibling binary was found (D87); text view only under `-v`.
    pub siblings: Vec<gob_check::SiblingRow>,
    /// `-v` text view: one line per sibling.
    pub sibling_lines: Vec<String>,
    /// What `--fix` did, present with `--fix`.
    pub fix: Option<FixOutcome>,
    /// The ticket the run was scoped to.
    pub ticket: Option<String>,
    /// The failing threshold in force.
    pub fail_on: Option<String>,
    /// Unresolved findings carrying a required reason.
    pub required_unresolved: usize,
    /// Rules that could not be evaluated (each one a required Unresolved `evaluation-failed` finding).
    pub not_evaluated: usize,
    /// The Unresolved gate in force (`required`, `never` or `all`).
    pub fail_on_unresolved: Option<String>,
    /// Non-fatal notes.
    pub notes: Vec<String>,
    /// Tracker proposals awaiting a decision: advisory, never part of the exit status.
    pub pending_proposals: usize,
    /// The rule page, present with `--explain`.
    pub explain: Option<Explained>,
    /// Full rule pages of the findings selected by `--teach [RULE]`, one per rule that fired.
    pub taught: Vec<Explained>,
    // frob:ticket 01M4D95B4W3XEMKKFG4B2ZBRER
    /// Per-rule accept, waive and open counts with the not-useful rate (filled in JSON mode only).
    pub precision: Vec<gob_rules::PrecisionRow>,
    // frob:ticket 01M66G70F82EC8EERE0077QKVV
    /// Findings `frob-baseline.toml` muted, with the keys it still lists per rule.
    pub baselined: BaselinedSection,
}

impl CheckData {
    fn empty() -> Self {
        Self {
            counts: Counts::default(),
            suppressed: 0,
            lines: Vec::new(),
            elsewhere: Vec::new(),
            findings: Vec::new(),
            stats: None,
            timing: None,
            profile: None,
            fidelity: None,
            siblings: Vec::new(),
            sibling_lines: Vec::new(),
            fix: None,
            ticket: None,
            fail_on: None,
            required_unresolved: 0,
            not_evaluated: 0,
            fail_on_unresolved: None,
            notes: Vec::new(),
            pending_proposals: 0,
            explain: None,
            taught: Vec::new(),
            precision: Vec::new(),
            baselined: BaselinedSection::default(),
        }
    }
}

/// One-line summary of `frob check` (the generic verb's metadata).
pub const CHECK_SUMMARY: &str =
    "Run the rules over the repository and report findings; exit 1 at or above `fail_on`.";

// frob:ticket 01M47QSHBWSGEYXJ56PR6FQBS9
/// The flags and run behind `frob check`; the binary runs it through the generic `gob-product` verb.
#[derive(Debug, Clone)]
#[allow(clippy::struct_excessive_bools)] // one bool per CLI flag
pub struct Check {
    ticket: Option<String>,
    only: Vec<String>,
    fix: bool,
    fail_on: Option<FailOn>,
    explain: Option<String>,
    teach: Option<TeachSelect>,
    timing: bool,
    profile: bool,
    base: Option<String>,
    widen: bool,
    tools: ToolFlags,
    allow_concurrent: bool,
    trust_from: Option<String>,
}

/// The tool-stage switches of a run (`--quick`, `--skip-tools`), grouped to keep `Check` lean.
#[derive(Debug, Clone, Copy)]
struct ToolFlags {
    quick: bool,
    skip: bool,
}

fn fail_on_name(f: FailOn) -> &'static str {
    match f {
        FailOn::None => "none",
        FailOn::Error => "error",
    }
}

/// `file:line:col` resolver over the files the findings point into.
///
/// Spans are offsets into the walked (git-normalized) text, so the resolver reads that same text:
/// the raw working copy of a CRLF checkout is longer per line and would shift every line and column.
fn sources_of<'a>(
    root: &std::path::Path,
    report: &CheckReport,
    findings: impl Iterator<Item = &'a Finding>,
) -> MemorySources {
    let mut sources = MemorySources::new();
    let mut seen = std::collections::HashSet::new();
    for f in findings {
        let Some(span) = f.span else { continue };
        if !seen.insert(span.file) {
            continue;
        }
        let Some(path) = report.files.path(span.file) else {
            continue;
        };
        if let Ok(bytes) = gob_walk::read_normalized(root, path)
            && let Ok(text) = String::from_utf8(bytes)
            && let Ok(src) = SourceText::new(text)
        {
            sources.insert(span.file, path, src);
        }
    }
    sources
}

fn line_of(record: &FindingRecord) -> String {
    let line = base_line(record);
    match &record.required {
        Some(reason) => format!("{line} [required: {reason}]"),
        None => line,
    }
}

fn base_line(record: &FindingRecord) -> String {
    match (&record.file, record.line, record.column) {
        (Some(file), Some(line), Some(col)) => format!(
            "{file}:{line}:{col}: {} {} {}",
            record.severity, record.rule, record.message
        ),
        (Some(file), _, _) => format!(
            "{file}: {} {} {}",
            record.severity, record.rule, record.message
        ),
        _ => format!("{} {} {}", record.severity, record.rule, record.message),
    }
}

fn refusal(code: &str, class: RefusalClass, err: &CheckError, remedy: &str) -> CliError {
    Refusal::new(code, class, err.to_string())
        .with_remedy(remedy)
        .into()
}

/// Full runs (no --only filter) are locked per worktree; scoped --only runs are not.
fn take_lock(
    check: &Check,
    root: &std::path::Path,
    ctx: &Context,
) -> Result<Option<crate::concurrent::CheckLock>, CliError> {
    if !check.only.is_empty() {
        return Ok(None);
    }
    let argv: Vec<String> = std::env::args().collect();
    crate::concurrent::acquire(
        root,
        std::process::id(),
        &argv,
        check.allow_concurrent,
        crate::concurrent::Role::from_env(),
        ctx.clock.as_ref(),
    )
    .map(Some)
    .map_err(lock_refusal)
}

/// Refuse (exit 3, distinct from a gate failure) when the worktree's full-check lock is held.
fn lock_refusal(err: crate::concurrent::LockError) -> CliError {
    match err {
        crate::concurrent::LockError::Held(_) => Refusal::new(
            "E-CHECK-CONCURRENT",
            RefusalClass::GuardNeedsAction,
            err.to_string(),
        )
        .with_command(RemedyCommand::new("frob", "check").switch("allow-concurrent"))
        .into(),
        crate::concurrent::LockError::Io { .. } => CliError::internal(err),
    }
}

/// Map a pipeline failure onto the exit table (docs/design/shared/cli-contract.md section 2).
fn cli_error(err: CheckError) -> CliError {
    match err {
        CheckError::UnknownFamily(_)
        | CheckError::Only(_)
        | CheckError::FixNeedsScope
        | CheckError::Ticket(_) => CliError::Usage(err.to_string()),
        CheckError::Config(_) => refusal(
            "E-CONFIG",
            RefusalClass::GuardNeedsAction,
            &err,
            "fix frob.toml as described, then rerun",
        ),
        CheckError::NoLedger(_) => refusal(
            "E-CHECK-NO-LEDGER",
            RefusalClass::GuardNeedsAction,
            &err,
            "run inside the repository that holds the ticket ledger",
        ),
        // frob:ticket 01M4GK4M8KKRE7X7JCP6YJ5K96
        CheckError::Lock(gob_lock::LockError::LegacyV1 { .. }) => refusal(
            "E-CHECK-LOCK",
            RefusalClass::GuardNeedsAction,
            &err,
            "delete the v1 frob.lock, then run `frob ack --all`",
        ),
        CheckError::Lock(_) => refusal(
            "E-CHECK-LOCK",
            RefusalClass::GuardNeedsAction,
            &err,
            "repair frob.lock or regenerate it with `frob ack --all`",
        ),
        CheckError::FixStale(_) => refusal(
            "E-FIX-STALE",
            RefusalClass::GuardNeedsAction,
            &err,
            "rerun `frob check`, then `frob check --fix`",
        ),
        // frob:ticket 01M5C2Q5V7NRJTW8Y3DX625YAT
        CheckError::TrustFrom(_) => refusal(
            "E-CHECK-TRUST-FROM",
            RefusalClass::GuardNeedsAction,
            &err,
            "pass a resolvable REF that holds the pack lock, or drop --trust-from",
        ),
        CheckError::Walk(_) | CheckError::FixIo(_) | CheckError::ReadOnlyViolated(_) => {
            CliError::internal(err)
        }
    }
}

impl Described for Check {
    const META: CommandMeta = CommandMeta {
        verb: "check",
        product: "frob",
        idempotent: false,
        dry_run: false,
        exits: &[
            ExitCode::Ok,
            ExitCode::Negative,
            ExitCode::Usage,
            ExitCode::Refused,
            ExitCode::Internal,
        ],
        summary: CHECK_SUMMARY,
        module: module_path!(),
        deprecated: None,
        markdown: false,
        read_only: true,
    };
}

/// The flags of `check`, declared once.
#[allow(clippy::struct_excessive_bools)] // one bool per CLI flag
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct CheckArgs {
    #[arg(
        long,
        value_name = "HANDLE",
        help = "Scope per-file rules to the ticket's lease files plus [check] ticket_hops of dependents"
    )]
    ticket: Option<String>,
    #[arg(
        long,
        value_name = "FAMILY",
        value_delimiter = ',',
        action = gob_cli::clap::ArgAction::Append,
        help = "Keep only these rule families or ids (comma separated)"
    )]
    only: Vec<String>,
    #[arg(long, help = "Apply Deterministic fixes, then re-run once")]
    fix: bool,
    #[arg(
        long,
        value_name = "SEVERITY",
        value_parser = ["error", "warn", "advisory", "none"],
        help = "Exit 1 at or above this severity (default: [check] fail_on)"
    )]
    fail_on: Option<String>,
    #[arg(long, value_name = "RULEID", help = "Print the rule page and exit 0")]
    explain: Option<String>,
    #[arg(
        long,
        alias = "explain-all",
        value_name = "RULE",
        num_args = 0..=1,
        default_missing_value = "",
        help = "Print the full explain text for every finding of this run, or only for RULE"
    )]
    teach: Option<String>,
    #[arg(long, help = "Print the per-stage timing breakdown")]
    timing: bool,
    #[arg(long, help = "Report per-stage timings with the slowest stage flagged")]
    profile: bool,
    #[arg(
        long,
        value_name = "REF",
        help = "Ref the --ticket diff is taken against (default: [check] base)"
    )]
    base: Option<String>,
    #[arg(
        long,
        requires = "ticket",
        help = "With --ticket: run only the ticket-tier tool stages (skip train and ci tiers)"
    )]
    quick: bool,
    #[arg(
        long,
        requires = "ticket",
        help = "With --ticket: first grow the ticket scope (and its lease) to diff files no other live lease holds"
    )]
    widen: bool,
    #[arg(
        long,
        help = "Skip the [[check.tool]] stages (CI runs each as its own step)"
    )]
    skip_tools: bool,
    #[arg(
        long,
        help = "Run even if another full check holds this worktree's lock (recorded in .frob/check-overrides.log)"
    )]
    allow_concurrent: bool,
    #[arg(
        long,
        value_name = "REF",
        help = "Trust only the pack lock at REF (CI: the protected base); a pack absent from it is Unresolved untrusted-in-change"
    )]
    trust_from: Option<String>,
}

impl Check {
    /// With `--ticket REF --widen`, grow the ticket scope to the diff files no other lease holds before checking.
    fn widen_first(&self, root: &std::path::Path, ctx: &Context) -> Result<(), CliError> {
        let (true, Some(reference)) = (self.widen, &self.ticket) else {
            return Ok(());
        };
        crate::widen::widen_and_log(root, reference, self.base.as_deref(), ctx.clock.clone())
            .map(drop)
            .map_err(|e| CliError::Usage(format!("--widen: {e}")))
    }
}

impl Check {
    /// With `--fix` on a full unscoped run, drop dead baseline keys; the note says what went.
    fn prune_baseline(
        &self,
        root: &std::path::Path,
        report: &CheckReport,
    ) -> Result<Option<String>, CliError> {
        if !self.fix || !self.only.is_empty() || report.scope.is_some() {
            return Ok(None);
        }
        let input = crate::baseline_prune::prune_input(report);
        let pruned = crate::baseline_prune::prune_file(root, &input).map_err(CliError::internal)?;
        Ok(pruned.map(|p| {
            format!(
                "pruned {} dead key(s) and {} table(s) from {}",
                p.removed.len(),
                p.tables_deleted.len(),
                gob_rules::BASELINE_FILE
            )
        }))
    }
}

impl Command for Check {
    type Data = CheckData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<CheckArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<CheckArgs>(m)?;
        // frob:ticket 01M91R61RWMQBBGTQ1ZAM4NM77
        let fail_on = a
            .fail_on
            .as_deref()
            .map(FailOn::parse_config)
            .transpose()
            .map_err(|e| CliError::Usage(format!("--fail-on: {e}")))?;
        Ok(Self {
            ticket: a.ticket,
            only: a.only,
            fix: a.fix,
            fail_on,
            explain: a.explain,
            teach: a.teach.as_deref().map(TeachSelect::from_flag),
            timing: a.timing,
            profile: a.profile,
            base: a.base,
            widen: a.widen,
            tools: ToolFlags {
                quick: a.quick,
                skip: a.skip_tools,
            },
            allow_concurrent: a.allow_concurrent,
            trust_from: a.trust_from,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<CheckData> {
        if let Some(id) = &self.explain {
            return explain(id);
        }
        if self.ticket.is_some() {
            // check --ticket proves agent activity: keep the worktree lease inside its TTL.
            frob_lease::heartbeat(&ctx.cwd, ctx.clock.clone());
        }
        let root = gob_git::Repo::discover_shared(&ctx.cwd)
            .ok()
            .and_then(|r| r.work_dir().map(std::path::Path::to_path_buf))
            .unwrap_or_else(|| ctx.cwd.clone());
        let _lock = take_lock(self, &root, ctx)?;
        self.widen_first(&root, ctx)?;
        let opts = CheckOptions {
            ticket: self.ticket.clone(),
            only: self.only.clone(),
            fix: self.fix,
            fail_on: self.fail_on,
            base: self.base.clone(),
            quick: self.tools.quick,
            skip_tools: self.tools.skip,
            trust_from: self.trust_from.clone(),
            clock: Some(ctx.clock.clone()),
            ..CheckOptions::default()
        };
        let (mut report, diff) = run_with_diff(&root, &opts).map_err(cli_error)?;
        // frob:ticket 01M66G70F82EC8EERE0077QKVV
        // frob:ticket 01M7KME8CB19VZP2A6F8SR8GZ9
        let pruned_note = self.prune_baseline(&root, &report)?;
        let muted = split(&root, std::mem::take(&mut report.findings));
        report.findings = muted.live;
        let lead = (!ctx.json && ctx.verbosity == 0)
            .then_some(diff.as_ref())
            .flatten();
        let mut data = data_of(
            &root,
            &report,
            ctx.json,
            self.timing || ctx.verbosity > 0,
            lead,
        );
        data.baselined =
            baselined_section(&root, &report, &muted.baselined, muted.remaining, ctx.json);
        data.notes.extend(muted.note);
        data.notes.extend(pruned_note);
        // frob:ticket 01M5XMN8N235JFVMJW9MCY59H4
        let profile = stage_profile(&report.timing);
        if self.profile {
            data.profile = Some(profile.view(frob_present::SLOW_SHARE));
        }
        // frob:ticket 01M3ZX81N4AFEA0W55R756T5RD
        if let Some(select) = &self.teach {
            data.taught = taught_pages(report.findings.iter().map(|f| f.rule.as_str()), select);
        }
        // frob:ticket 01M3ZXGAWKZPVY6HF9NJ8GAFQV
        data.pending_proposals =
            crate::proposals_summary::pending_count_at(&root, ctx.clock.clone()).unwrap_or(0);
        data.notes.extend(crate::proposals_summary::summary_line(
            data.pending_proposals,
        ));
        // frob:ticket 01M3ZX81ZPA8J5RXBEZ14SZNSZ
        if !self.fix {
            data.notes
                .extend(crate::summary::fix_summary_for(&report.findings));
        }
        if report.exit_code() == ExitCode::Negative {
            let c = data.counts;
            let summary = format!(
                "{} error(s) at or above `{}`; {} unresolved ({} required, gate `{}`)",
                c.error,
                fail_on_name(report.fail_on),
                c.unresolved,
                data.required_unresolved,
                report.fail_on_unresolved.name(),
            );
            let detail = data
                .lines
                .iter()
                .chain(&data.elsewhere)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n");
            let findings = data.findings.clone();
            let data = serde_json::to_value(&data).map_err(CliError::internal)?;
            return Err(CliError::Findings(Box::new(FindingsFailure {
                summary,
                detail,
                detail_on_stdout: false,
                data,
                findings,
                warnings: report.warnings,
            })));
        }
        let mut payload = Payload::new(data);
        payload.warnings = report.warnings;
        Ok(payload)
    }
}

// frob:ticket 01M413V8CDKKBSBV8JDV92VDGB
/// Rules whose findings always print in full under `--ticket`: they judge the diff itself.
const DIFF_RULES: [&str; 2] = ["SCOPE001", "TICK002"];

/// True when `finding` must print in full although its path is outside the ticket diff.
///
/// Anything that can fail the gate stays visible: required unresolved
/// findings, and everything at or above `fail_on` (errors, unless the gate is off).
fn blocking(report: &CheckReport, finding: &Finding) -> bool {
    finding.required.is_some()
        || report
            .fail_on
            .threshold()
            .is_some_and(|t| finding.severity >= t && finding.severity != Severity::Unresolved)
}

// frob:ticket 01M9R5HAQ73KNRBMSQHTRKC7M7
/// Split the report lines into the full lines and one count line per `(rule, severity)` for the rest.
///
/// A finding is full when its file is in `diff`, its rule judges the diff, or it is [`blocking`].
fn lead_lines(
    report: &CheckReport,
    records: &[FindingRecord],
    diff: &BTreeSet<String>,
) -> (Vec<String>, Vec<String>) {
    let mut full = Vec::new();
    let mut fold = crate::no_detector::NoDetector::default();
    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (finding, record) in report.findings.iter().zip(records) {
        let in_diff = record
            .file
            .as_ref()
            .map(gob_path::RelPath::as_str)
            .is_some_and(|f| diff.contains(f));
        if in_diff || DIFF_RULES.contains(&record.rule.as_str()) || blocking(report, finding) {
            if !fold.take(record) {
                full.push(line_of(record));
            }
        } else {
            *counts
                .entry((record.rule.clone(), record.severity.clone()))
                .or_default() += 1;
        }
    }
    full.extend(fold.lines());
    let total: usize = counts.values().sum();
    tracing::debug!(
        full = full.len(),
        elsewhere = total,
        "ticket diff partition"
    );
    let mut summary = Vec::new();
    if total > 0 {
        summary.push(format!(
            "{total} more finding(s) outside this ticket's diff (rerun with -v to list them, or --json):"
        ));
        summary.extend(
            counts
                .into_iter()
                .map(|((rule, sev), n)| format!("  {rule} {sev} x{n}")),
        );
    }
    (full, summary)
}

/// `grimble: beside-frob /path (version)`, one sibling for the `-v` text view.
fn sibling_line(row: &gob_check::SiblingRow) -> String {
    format!(
        "sibling {}: {}{}{}",
        row.product,
        row.location,
        row.path
            .as_deref()
            .map_or_else(String::new, |p| format!(" {p}")),
        row.version
            .as_deref()
            .map_or_else(String::new, |v| format!(" ({v})")),
    )
}

/// Emit one `frob::stage` end event per finished check stage and return them as a profile report.
fn stage_profile(timing: &gob_check::Timing) -> frob_present::ProfileReport {
    let mut profile = frob_present::ProfileReport::default();
    for s in &timing.stages {
        let id = format!("check.{}", s.name.replace(':', "."));
        let took = std::time::Duration::from_millis(s.ms);
        frob_present::events::emit_end(&id, took, frob_present::Outcome::Ok);
        profile.push(
            frob_present::StageId::new(id),
            took,
            frob_present::Outcome::Ok,
        );
    }
    profile
}

/// The `baselined` section: the muted findings (JSON mode) and the per-rule remaining key totals.
fn baselined_section(
    root: &std::path::Path,
    report: &CheckReport,
    baselined: &[Finding],
    remaining: BTreeMap<String, usize>,
    json: bool,
) -> BaselinedSection {
    let sources = sources_of(root, report, baselined.iter());
    let findings = if json {
        baselined
            .iter()
            .map(|f| {
                let mut record = FindingRecord::from_finding(f, &sources, Registry::global());
                record.fingerprint = report.fingerprint_of(f);
                record
            })
            .collect()
    } else {
        Vec::new()
    };
    BaselinedSection {
        count: baselined.len(),
        remaining,
        findings,
    }
}

// frob:ticket 01M9R5HAQ73KNRBMSQHTRKC7M7
/// One text line per record, except that every "has no LANG detector" row folds into one line per language.
fn text_lines(records: &[FindingRecord]) -> Vec<String> {
    let mut fold = crate::no_detector::NoDetector::default();
    let mut lines: Vec<String> = records
        .iter()
        .filter(|r| !fold.take(r))
        .map(line_of)
        .collect();
    lines.extend(fold.lines());
    lines
}

// frob:ticket 01M9R5HAQ73KNRBMSQHTRKC7M7
/// Build the verb data of `report`; `lead` is the ticket diff when the text view should lead with it.
fn data_of(
    root: &std::path::Path,
    report: &CheckReport,
    json: bool,
    with_timing: bool,
    lead: Option<&BTreeSet<String>>,
) -> CheckData {
    let sources = sources_of(root, report, report.findings.iter());
    let registry = Registry::global();
    let records: Vec<FindingRecord> = report
        .findings
        .iter()
        .map(|f: &Finding| {
            let mut record = FindingRecord::from_finding(f, &sources, registry);
            record.fingerprint = report.fingerprint_of(f);
            record
        })
        .collect();
    let (lines, elsewhere) = match lead {
        Some(diff) => lead_lines(report, &records, diff),
        None => (text_lines(&records), Vec::new()),
    };
    CheckData {
        counts: Counts::of(&report.findings),
        suppressed: report.suppressed.len(),
        lines,
        elsewhere,
        findings: if json { records } else { Vec::new() },
        stats: Some(report.stats),
        profile: None,
        timing: with_timing.then(|| crate::verb::TimingView {
            stages: report.timing.stages.clone(),
            budget_ms: report.timing.budget_ms(),
            tools_ms: report.timing.tools_ms(),
        }),
        fidelity: Some(report.fidelity.clone()),
        siblings: if json || with_timing {
            report.siblings.clone()
        } else {
            Vec::new()
        },
        sibling_lines: if json || !with_timing {
            Vec::new()
        } else {
            report.siblings.iter().map(sibling_line).collect()
        },
        fix: report.fix.clone(),
        ticket: report.scope.clone(),
        fail_on: Some(fail_on_name(report.fail_on).to_owned()),
        required_unresolved: report.required_unresolved(),
        not_evaluated: report
            .findings
            .iter()
            .filter(|f| {
                matches!(
                    f.required,
                    Some(gob_rules::RequiredReason::EvaluationFailed { .. })
                )
            })
            .count(),
        fail_on_unresolved: Some(report.fail_on_unresolved.name().to_owned()),
        notes: Vec::new(),
        pending_proposals: 0,
        explain: None,
        taught: Vec::new(),
        precision: if json {
            report.precision().rows()
        } else {
            Vec::new()
        },
        baselined: BaselinedSection::default(),
    }
}

/// The full pages of the distinct `rules` that `select` keeps, in first-seen order (`--teach`).
fn taught_pages<'a>(rules: impl Iterator<Item = &'a str>, select: &TeachSelect) -> Vec<Explained> {
    let mut seen = BTreeSet::new();
    let mut pages = Vec::new();
    for id in rules {
        if !seen.insert(id) {
            continue;
        }
        let Some(meta) = Registry::global().by_id(id) else {
            continue;
        };
        if select.selects(meta.id, meta.slug) {
            tracing::debug!(rule = id, "teach: full explain text");
            pages.push(page_of(meta));
        }
    }
    pages
}

/// The [`Explained`] page of one registered rule.
fn page_of(meta: &gob_rules::RuleMeta) -> Explained {
    Explained {
        id: meta.id.to_owned(),
        slug: meta.slug.to_owned(),
        severity: format!("{:?}", meta.severity).to_ascii_lowercase(),
        summary: meta.summary.to_owned(),
        explanation: meta.explanation.to_owned(),
    }
}

/// The [`Explained`] page of one rule the product declares (a rule crate's `RuleDef`).
// frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
fn page_of_def(def: &gob_rules::RuleDef) -> Explained {
    Explained {
        id: def.id.to_owned(),
        slug: def.slug.to_owned(),
        severity: format!("{:?}", def.severity).to_ascii_lowercase(),
        summary: def.summary().to_owned(),
        explanation: def.doc.to_owned(),
    }
}

/// The rule of this product's declared rule crates with `id` (any case) or slug.
// frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
fn declared_rule(id: &str) -> Option<&'static gob_rules::RuleDef> {
    let wanted = id.trim().to_ascii_uppercase();
    crate::product_rules::RULE_INDEXES
        .iter()
        .flat_map(|index| index.metas.iter().copied())
        .find(|def| def.id == wanted || def.slug == id.trim())
}

/// The sentence naming where the rules of the sibling products are explained.
// frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
pub fn sibling_explain_hint() -> &'static str {
    "grimble rules are explained by `grimble explain RULE`, crunk rules by `crunk explain RULE`"
}

/// `--explain`: the page of one rule, from the product's rule crates or the registry.
// frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
fn explain(id: &str) -> Outcome<CheckData> {
    let wanted = id.trim().to_ascii_uppercase();
    let page = if let Some(def) = declared_rule(id) {
        page_of_def(def)
    } else {
        let meta = Registry::global()
            .by_id(&wanted)
            .or_else(|| Registry::global().by_slug(id.trim()))
            .ok_or_else(|| {
                CliError::Usage(format!(
                    "no rule `{id}`; see docs/reference/rules ({})",
                    sibling_explain_hint()
                ))
            })?;
        page_of(meta)
    };
    let mut data = CheckData::empty();
    data.explain = Some(page);
    Ok(Payload::new(data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_diagnostics::EnvelopeError;

    // frob:tests crates/frob-check/src/verb.rs::Check
    #[test]
    fn skip_tools_flag_reaches_the_check_run() {
        let parse = |argv: &[&str]| {
            let cmd = <Check as Command>::configure(gob_cli::clap::Command::new("check"));
            let m = cmd.get_matches_from(argv);
            Check::from_matches(&m).expect("parses")
        };
        assert!(parse(&["check", "--skip-tools"]).tools.skip);
        assert!(!parse(&["check"]).tools.skip);
    }

    /// Parse `check` with `argv`, the way the binary does.
    fn parse_check(argv: &[&str]) -> Result<Check, CliError> {
        let cmd = <Check as Command>::configure(gob_cli::clap::Command::new("check"));
        Check::from_matches(&cmd.get_matches_from(argv))
    }

    // frob:ticket 01M91R61RWMQBBGTQ1ZAM4NM77
    // frob:tests crates/frob-check/src/verb.rs::Check
    #[test]
    fn a_retired_fail_on_spelling_is_a_usage_error_not_the_configured_gate() {
        let err = parse_check(&["check", "--fail-on", "warn"]).expect_err("retired spelling");
        assert!(matches!(err, CliError::Usage(ref m) if m.contains("no longer supported")));
    }

    // frob:ticket 01M91R61RWMQBBGTQ1ZAM4NM77
    // frob:tests crates/frob-check/src/verb.rs::Check
    #[test]
    fn a_supported_fail_on_spelling_reaches_the_run() {
        let check = parse_check(&["check", "--fail-on", "none"]).expect("parses");
        assert_eq!(check.fail_on, Some(FailOn::None));
    }

    // frob:tests crates/frob-check/src/verb.rs::stage_profile
    #[test]
    fn check_profile_names_stages_and_flags_the_slowest() {
        let mut t = gob_check::Timing::default();
        t.push("graph", std::time::Duration::from_millis(100), true);
        t.push("tool:clippy", std::time::Duration::from_millis(900), false);
        let view = stage_profile(&t).view(frob_present::SLOW_SHARE);
        assert_eq!(view.stages[0].stage, "check.graph");
        assert_eq!(view.stages[1].stage, "check.tool.clippy");
        assert!(view.stages[1].slow);
    }

    // frob:tests crates/frob-check/src/verb.rs::cli_error
    #[test]
    fn a_stale_fix_is_a_guard_refusal_with_its_own_code_and_a_remedy() {
        let err = cli_error(CheckError::FixStale("a.txt".to_owned()));
        assert_eq!(err.exit_code(), ExitCode::Refused);
        let CliError::Refusal(refusal) = err else {
            panic!("expected a refusal, got {err}");
        };
        let envelope = EnvelopeError::from(&refusal);
        assert_eq!(envelope.code, "E-FIX-STALE");
        assert!(!envelope.retryable);
        assert!(envelope.message.contains("a.txt"), "{}", envelope.message);
        assert_eq!(
            envelope.remedy.as_deref(),
            Some("rerun `frob check`, then `frob check --fix`")
        );
    }

    // frob:ticket 01M4D95B4W3XEMKKFG4B2ZBRER
    // frob:tests crates/frob-check/src/verb.rs::data_of
    #[test]
    fn json_lists_each_rule_with_its_accepted_count_and_text_does_not() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("src")).expect("mkdir");
        std::fs::write(
            dir.path().join("src/lib.rs"),
            "/* frob:accept DOC001 because=\"the item is generated by the build step\" */\npub fn undocumented() {}\n",
        )
        .expect("write");
        let opts = CheckOptions {
            skip_telemetry: true,
            skip_tools: true,
            ..CheckOptions::default()
        };
        let report = crate::run(dir.path(), &opts).expect("run");
        let json = data_of(dir.path(), &report, true, false, None);
        let row = json
            .precision
            .iter()
            .find(|r| r.rule == "DOC001")
            .expect("DOC001 row");
        assert_eq!(row.tally.accepted, 1);
        assert_eq!(
            row.not_useful_percent, None,
            "one decided finding is below the minimum"
        );
        assert!(
            data_of(dir.path(), &report, false, false, None)
                .precision
                .is_empty()
        );
    }

    // frob:ticket 01M9NZQ1T4G2BD8YWD3XHR0P4X
    // frob:tests crates/frob-check/src/verb.rs::explain
    #[test]
    fn explain_accepts_a_rule_a_product_crate_declares_and_refuses_a_sibling_rule_with_a_pointer() {
        let page = explain("cov001").expect("COV001 is a frob rule").data;
        assert_eq!(page.explain.expect("page").id, "COV001");
        let Err(CliError::Usage(message)) = explain("DUP004") else {
            panic!("DUP004 is a grimble rule");
        };
        assert!(message.contains("grimble explain RULE"), "{message}");
    }

    // frob:ticket 01M4GKBXQS0VY1PWG3B6QH12NZ
    // frob:tests crates/frob-check/src/verb.rs::data_of
    #[test]
    fn timing_flag_fills_the_stage_and_rule_table_and_its_absence_leaves_it_out() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("src")).expect("mkdir");
        std::fs::write(dir.path().join("src/lib.rs"), "pub fn f() {}\n").expect("write");
        let opts = CheckOptions {
            skip_telemetry: true,
            skip_tools: true,
            ..CheckOptions::default()
        };
        let report = crate::run(dir.path(), &opts).expect("run");
        let timed = data_of(dir.path(), &report, true, true, None);
        let view = timed.timing.clone().expect("timing present with the flag");
        let names: Vec<&str> = view.stages.iter().map(|s| s.name.as_str()).collect();
        assert!(names.contains(&"walk"), "stage rows: {names:?}");
        assert!(
            names.iter().any(|n| n.starts_with("repo:")),
            "per-rule rows: {names:?}"
        );
        assert_eq!(view.tools_ms, 0, "skipped tools cost nothing");
        let budgeted: u64 = view
            .stages
            .iter()
            .filter(|s| s.budgeted)
            .map(|s| s.ms)
            .sum();
        assert_eq!(view.budget_ms, budgeted);
        let again = crate::run(dir.path(), &opts).expect("rerun");
        let second = data_of(dir.path(), &again, true, true, None)
            .timing
            .expect("timing");
        let order = |v: &TimingView| v.stages.iter().map(|s| s.name.clone()).collect::<Vec<_>>();
        assert_eq!(order(&view), order(&second), "stage order is deterministic");
        let plain = data_of(dir.path(), &report, true, false, None);
        assert!(plain.timing.is_none(), "no flag, no timing");
        let json = serde_json::to_value(&timed).expect("json");
        assert!(json["timing"]["stages"].is_array());
    }

    // frob:tests crates/frob-check/src/verb.rs::taught_pages
    #[test]
    fn teach_with_a_rule_prints_only_that_rule_in_full() {
        let fired = ["DOC001", "DOC002", "DOC001"];
        let one = taught_pages(fired.iter().copied(), &TeachSelect::from_flag("DOC001"));
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].id, "DOC001");
        assert!(!one[0].explanation.is_empty());
        let all = taught_pages(fired.iter().copied(), &TeachSelect::All);
        assert_eq!(all.len(), 2);
    }
}
