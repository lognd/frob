//! `ticket backfill`: record the `commit` evidence of open tickets a commit on the base already names, and close those whose every criterion floor it meets (evidence-classes.md section 5.6, slice EC10).
// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR

use frob_land::backfill::{self, Planned, Verdict};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome as CliOutcome, Payload};
use gob_diagnostics::RemedyCommand;
use schemars::JsonSchema;
use serde::Serialize;

use super::doctor_gate::base_and_ref;
use crate::pretty::PrettyExt;

/// Tickets one `--apply` run may write (and the default `--limit`).
const DEFAULT_LIMIT: usize = 25;

/// Most tickets any one run may write, whatever `--limit` says.
const MAX_LIMIT: usize = 100;

/// One ticket in the report.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BackfillRow {
    /// Its handle.
    pub handle: String,
    /// The commit on the base that names it.
    pub commit: String,
    /// What was done or what it still needs.
    pub detail: String,
}

/// Output of `ticket backfill`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BackfillData {
    /// True when the batch was written (`--apply`); false for the dry run.
    pub applied: bool,
    /// Open tickets a commit on the base names.
    pub candidates: usize,
    /// Tickets this run wrote or would write.
    pub batch: usize,
    /// Tickets the batch could not reach (run again).
    pub remaining: usize,
    /// Closed (applied) or expected to close (dry run).
    pub closed: Vec<BackfillRow>,
    /// Recorded and still open (applied), with the guard's reason.
    pub left_open: Vec<BackfillRow>,
    /// Tickets with criteria a `commit` record cannot meet, and what each needs.
    pub needs: Vec<BackfillRow>,
    /// Tickets whose close was already refused at their commit; name them to try again.
    pub refused: Vec<BackfillRow>,
    /// Tickets that need a measured record before the close guard lets them through, with the command that records it.
    pub needs_record: Vec<BackfillRow>,
    /// Candidate tests from the newest run summary for tickets that need measured evidence, as commands to run; nothing is applied.
    pub suggestions: Vec<BackfillRow>,
    /// The groups above, each with its count and the command to run.
    pub groups: Vec<BackfillGroup>,
}

/// One group of the report: how many tickets and what they need.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BackfillGroup {
    /// The group: `closable`, `needs-criterion-evidence`, `needs-measured-record` or `refused <code>`.
    pub group: String,
    /// Tickets in it.
    pub count: usize,
    /// What each needs, as a command.
    pub run: String,
}

/// Record `commit` evidence for open tickets whose work is on the base and close those the floors allow; a dry run unless `--apply`; never waives a criterion.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ticket backfill",
    next = "ticket doctor",
    topic = "evidence",
    example = "ticket backfill",
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct Backfill {
    tickets: Vec<String>,
    apply: bool,
    limit: usize,
}

/// The flags of `ticket backfill`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct BackfillArgs {
    #[arg(
        value_name = "TICKET",
        help = "Only these tickets (handles or ids); with none, every open ticket a commit on the base names"
    )]
    tickets: Vec<String>,
    #[arg(
        long,
        help = "Write the commit records and close what the evidence floors allow; without it nothing is written and the report lists what would happen"
    )]
    apply: bool,
    #[arg(
        long,
        default_value_t = DEFAULT_LIMIT,
        help = "Most tickets one run writes (at most 100); run again for the rest. Never closes with --no-evidence or raises a ticket-doctor baseline"
    )]
    limit: usize,
}

impl Command for Backfill {
    type Data = BackfillData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<BackfillArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<BackfillArgs>(m)?;
        if a.limit == 0 || a.limit > MAX_LIMIT {
            return Err(CliError::Usage(format!(
                "--limit must be 1 to {MAX_LIMIT}, got {}",
                a.limit
            )));
        }
        Ok(Self {
            tickets: a.tickets,
            apply: a.apply,
            limit: a.limit,
        })
    }

    fn run(&self, ctx: &Context) -> CliOutcome<BackfillData> {
        let ws = frob_evidence::Workspace::open(&ctx.cwd, ctx.clock.clone())
            .map_err(CliError::internal)?;
        let Some((base, base_ref)) = base_and_ref(&ws.ledger) else {
            return Err(CliError::Usage(
                "no base branch history here; run `frob remote refresh`, then `frob ticket backfill`"
                    .to_owned(),
            ));
        };
        let found = backfill::candidates(&ws.ledger, &base_ref, &self.tickets)
            .map_err(CliError::internal)?;
        let candidates = found.len();
        let explicit = !self.tickets.is_empty();
        let planned =
            backfill::plan(&ws.ledger, &ws, found, explicit).map_err(CliError::internal)?;
        let hints = backfill::hints(&ws, &planned).map_err(CliError::internal)?;
        let mut data = report(self, &ws.ledger, &base, &base_ref, planned, candidates)?;
        data.suggestions = hints.iter().map(hint_row).collect();
        tracing::info!(
            applied = data.applied,
            candidates,
            batch = data.batch,
            "ticket backfill"
        );
        let rows = text_rows(&data);
        Ok(Payload::new(data)
            .with_pretty(rows)
            .with_next(next_step(self.apply)))
    }
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// What to run after this run: the write when it was a dry run, else the doctor.
fn next_step(applied: bool) -> RemedyCommand {
    if applied {
        RemedyCommand::new("frob", "ticket doctor")
    } else {
        RemedyCommand::new("frob", "ticket backfill").switch("apply")
    }
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// The report row of one ticket's hint: the commands that bind its candidate tests, or why none can be offered.
fn hint_row((c, hint): &(backfill::Candidate, backfill::Hint)) -> BackfillRow {
    let detail = match hint {
        backfill::Hint::Tests { commands, omitted } => {
            let more = if *omitted > 0 {
                format!(" ({omitted} more matched; the cap trimmed them)")
            } else {
                String::new()
            };
            format!("run {}{more}", commands.join("; "))
        }
        backfill::Hint::NoTests => {
            "the newest run summary lists no passing test its commits added or changed; write one yourself: frob ticket evidence add <ticket> --provider <test runner> --ref <filter> --accepts <n>".to_owned()
        }
        backfill::Hint::Refused { code, message, remedy } => {
            format!("no candidate tests, {code}: {message} (fix: {remedy})")
        }
    };
    BackfillRow {
        handle: c.handle.clone(),
        commit: c.commit.clone(),
        detail,
    }
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// One row of the report for a planned ticket.
fn row(p: &Planned, detail: String) -> BackfillRow {
    BackfillRow {
        handle: p.candidate.handle.clone(),
        commit: p.candidate.commit.clone(),
        detail,
    }
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// The `needs` text of a ticket: each criterion with the class its floor asks and the command that gets it.
fn needs_text(p: &Planned, needs: &[frob_land::backfill::Need]) -> String {
    let list: Vec<String> = needs
        .iter()
        .map(|n| {
            format!(
                "criterion {} needs {} (frob ticket evidence add {} --provider <test runner> --accepts {} ...): {}",
                n.n, n.class, p.candidate.handle, n.n, n.text
            )
        })
        .collect();
    list.join("; ")
}

// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
/// The `needs-record` text of a ticket: the close guard's own message and command.
fn record_text(p: &Planned, n: &backfill::RecordNeed) -> String {
    let run = n.remedy.clone().unwrap_or_else(|| {
        format!(
            "frob ticket evidence add {} --provider command --ref <test-command> --accepts-all",
            p.candidate.handle
        )
    });
    format!("{}: {} (run: {run})", n.code, n.message)
}

// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
/// The report's groups with counts and the command each needs; empty groups are left out.
fn groups(planned: &[Planned]) -> Vec<BackfillGroup> {
    let mut by: std::collections::BTreeMap<String, (usize, String)> =
        std::collections::BTreeMap::new();
    for p in planned {
        let (group, run) = match &p.verdict {
            Verdict::Closable => (
                "closable".to_owned(),
                "frob ticket backfill --apply".to_owned(),
            ),
            Verdict::Needs(_) => (
                "needs-criterion-evidence".to_owned(),
                "frob ticket evidence add <ticket> --provider <test runner> --accepts <n> ...".to_owned(),
            ),
            Verdict::NeedsRecord(_) => (
                "needs-measured-record".to_owned(),
                "frob work <ticket> then frob test run --base <ref>, or frob ticket evidence add <ticket> --provider command --ref <test-command> --accepts-all".to_owned(),
            ),
            Verdict::Refused(code) => (
                format!("refused {code}"),
                format!("frob explain {code}, then frob ticket backfill <ticket> --apply"),
            ),
        };
        by.entry(group).or_insert((0, run)).0 += 1;
    }
    by.into_iter()
        .map(|(group, (count, run))| BackfillGroup { group, count, run })
        .collect()
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
/// Sort the plan into the report, and under `--apply` write the first `limit` actionable tickets.
fn report(
    cmd: &Backfill,
    ledger: &frob_ledger::Ledger,
    base: &str,
    base_ref: &str,
    planned: Vec<Planned>,
    candidates: usize,
) -> Result<BackfillData, CliError> {
    let mut data = BackfillData {
        applied: cmd.apply,
        candidates,
        batch: 0,
        remaining: 0,
        closed: Vec::new(),
        left_open: Vec::new(),
        needs: Vec::new(),
        refused: Vec::new(),
        needs_record: Vec::new(),
        suggestions: Vec::new(),
        groups: Vec::new(),
    };
    for p in &planned {
        match &p.verdict {
            Verdict::Needs(n) => data.needs.push(row(p, needs_text(p, n))),
            Verdict::NeedsRecord(n) => data.needs_record.push(row(p, record_text(p, n))),
            Verdict::Refused(code) => data.refused.push(row(
                p,
                format!("{code}: a close was refused at this commit; see its comment, or `frob ticket backfill {} --apply` to try again", p.candidate.handle),
            )),
            Verdict::Closable => {}
        }
    }
    data.groups = groups(&planned);
    let actionable: Vec<Planned> = planned.into_iter().filter(backfill::actionable).collect();
    data.remaining = actionable.len().saturating_sub(cmd.limit);
    let batch: Vec<Planned> = actionable.into_iter().take(cmd.limit).collect();
    data.batch = batch.len();
    if cmd.apply {
        let done = backfill::apply(ledger, base, base_ref, &batch).map_err(CliError::internal)?;
        data.closed = done
            .closed
            .iter()
            .map(|c| BackfillRow {
                handle: c.handle.clone(),
                commit: c.commit.clone(),
                detail: "closed".to_owned(),
            })
            .collect();
        data.left_open = done
            .left_open
            .iter()
            .map(|o| BackfillRow {
                handle: o.handle.clone(),
                commit: o.commit.clone(),
                detail: o.why.clone(),
            })
            .collect();
    } else {
        data.closed = batch
            .iter()
            .filter(|p| p.verdict == Verdict::Closable)
            .map(|p| row(p, "would close".to_owned()))
            .collect();
    }
    Ok(data)
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
/// The text view: counts, then each ticket that is left and why.
fn text_rows(d: &BackfillData) -> Vec<String> {
    let verb = if d.applied { "closed" } else { "would close" };
    let mut out = vec![format!(
        "{} open ticket(s) have work on the base; {} {verb}, {} need stronger evidence, {} need a measured record, {} refused earlier, {} left open this run, {} not reached",
        d.candidates,
        d.closed.len(),
        d.needs.len(),
        d.needs_record.len(),
        d.refused.len(),
        d.left_open.len(),
        d.remaining
    )];
    for (label, rows) in [
        ("closed", &d.closed),
        ("open", &d.left_open),
        ("needs", &d.needs),
        ("needs-record", &d.needs_record),
        ("refused", &d.refused),
        ("candidate-tests", &d.suggestions),
    ] {
        out.extend(
            rows.iter()
                .map(|r| format!("{label}: {} at {}: {}", r.handle, r.commit, r.detail)),
        );
    }
    out.extend(
        d.groups
            .iter()
            .map(|g| format!("group {}: {} ticket(s); run {}", g.group, g.count, g.run)),
    );
    if !d.applied && d.batch > 0 {
        out.push(
            "nothing written; run `frob ticket backfill --apply` to write this batch".to_owned(),
        );
    }
    if d.remaining > 0 {
        out.push("more remain: run again".to_owned());
    }
    out
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// The `frob next` line: how many open tickets a commit on the base names, and the command that closes them; `None` when none, or the base or ledger cannot be read.
#[must_use]
pub(crate) fn backlog_line(root: &std::path::Path) -> Option<String> {
    let clock: std::sync::Arc<dyn gob_time::Clock> = std::sync::Arc::new(gob_time::SystemClock);
    let ws = frob_evidence::Workspace::open(root, clock).ok()?;
    let (_, base_ref) = base_and_ref(&ws.ledger)?;
    let n = backfill::candidates(&ws.ledger, &base_ref, &[]).ok()?.len();
    (n > 0).then(|| {
        format!("{n} open ticket(s) have work on the base: run `frob ticket backfill` (add --apply to write)")
    })
}
