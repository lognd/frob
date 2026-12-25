//! `ticket doctor`: ledger integrity.

use frob_evidence::record::digest_hex;
use frob_evidence::scrub::PathScrub;
use frob_ledger::TicketId;
use frob_ledger::doctor::Issue;
use frob_ledger::scrub::{ScrubReport, ScrubTools};
use frob_pm::doctor::PmIssue;
use frob_pm::{ObjectKind, PmStore};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome as CliOutcome, Payload};
use schemars::JsonSchema;
use serde::Serialize;

use super::branch_cmd::{ensure_ticket_branch, ticket_branch_missing};
use super::doctor_gate as gate;
use super::{cli_err, open, terminal_lease};
use crate::config::FrobConfig;
use crate::milestone_cmd::pm_err;
use crate::workspace::{Located, config_refusal};
use gob_cli::{Refusal, RefusalClass};
use gob_diagnostics::RemedyCommand;

/// Output of `ticket doctor`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DoctorData {
    /// Tickets examined.
    pub tickets: usize,
    /// Events examined.
    pub events: usize,
    /// True when no finding or issue remains.
    pub ok: bool,
    /// Problems that are not TICK rules.
    pub issues: Vec<Issue>,
    /// Work-truth findings (`WORK010`, `WORK011`, `WORK012` under `--plan`, `WORK013`, `E-DOCTOR-UNPARENTED`): ledger against the base's history; reported, they never make `ok` false and `--ratchet` counts them.
    pub work: Vec<Issue>,
    /// Tickets whose frontmatter `--fix` rewrote.
    pub fixed: Vec<TicketId>,
    /// Ledger files `--fix` rewrote to remove absolute home paths (`TICK004`).
    pub scrubbed: Vec<String>,
    /// Tickets that got a `scrub` audit event.
    pub scrubbed_tickets: Vec<TicketId>,
    /// Evidence digests recomputed over scrubbed text.
    pub scrub_digests: usize,
    /// Files whose home path the scrub could not clear.
    pub scrub_unresolved: Vec<String>,
    /// The commit that made the scrub, when there was anything to scrub.
    pub scrub_commit: Option<String>,
    /// Milestones examined.
    pub milestones: usize,
    /// Cycles examined.
    pub cycles: usize,
    /// Milestone and cycle events examined.
    pub pm_events: usize,
    /// Milestone and cycle problems (`E-PM-*` codes).
    pub pm_issues: Vec<PmIssueView>,
    /// Milestone or cycle ULIDs whose frontmatter `--fix` rewrote.
    pub pm_fixed: Vec<String>,
    /// Tickets whose lease (held for a terminal ticket) `--fix` removed.
    pub reaped_leases: Vec<TicketId>,
    /// The local ticket branch `--fix` created from origin or fresh (orphan mode, branch was missing).
    pub ticket_branch_created: Option<String>,
    /// With `--archive`: the v1 done-reports moved (with `--fix`) or that would move (without it) into `.archive/`.
    // frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive: Option<ArchiveView>,
    /// With `--evidence`: what the last `[pm.evidence] share_window` leased closes rest on (PM052, PM053).
    // frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<frob_evidence::shares::ShareReport>,
}

/// What `ticket doctor --archive` moved, or would move, out of the live ledger tree.
// frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ArchiveView {
    /// True when nothing was written (no `--fix`).
    pub dry_run: bool,
    /// Tickets whose v1 done-reports moved.
    pub tickets: Vec<TicketId>,
    /// Event files moved out of the live tree.
    pub events: usize,
    /// Raw bytes those event files held: what the live tree sheds.
    pub raw_bytes: usize,
    /// Compressed bytes of the archive files written.
    pub archive_bytes: usize,
    /// Tickets left alone, each with the reason.
    pub skipped: Vec<String>,
    /// The commit made, when there was anything to archive and `--fix` was given.
    pub commit: Option<String>,
}

/// A milestone or cycle problem as reported by `ticket doctor`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PmIssueView {
    /// Stable `E-PM-*` code.
    pub code: String,
    /// `milestone` or `cycle`.
    pub kind: String,
    /// The object directory name.
    pub subject: String,
    /// What is wrong.
    pub message: String,
}

impl From<PmIssue> for PmIssueView {
    fn from(i: PmIssue) -> Self {
        Self {
            code: i.code.to_owned(),
            kind: i.kind.to_string(),
            subject: i.subject,
            message: i.message,
        }
    }
}

/// Re-fold every ticket, milestone and cycle and report frontmatter drift, dangling links and event-order problems.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ticket doctor",
    next = "ticket doctor --fix",
    topic = "tickets",
    example = "ticket doctor",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
#[allow(clippy::struct_excessive_bools)] // one bool per command-line flag
pub struct TicketDoctor {
    fix: bool,
    ratchet: bool,
    update_baseline: bool,
    only: Vec<String>,
    plan: Option<std::path::PathBuf>,
    archive: bool,
    evidence: bool,
}

/// The flags of `ticket doctor`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
#[allow(clippy::struct_excessive_bools)] // one bool per command-line flag
struct DoctorArgs {
    #[arg(
        long,
        help = "Rewrite frontmatter that differs from its events (TICK001, E-PM-DRIFT) and scrub absolute home paths (TICK004) and local private terms (TICK005) from the ledger in one commit"
    )]
    fix: bool,
    #[arg(
        long,
        help = "CI gate: fail only when an issue code has more issues than ticket-doctor-baseline.toml allows"
    )]
    ratchet: bool,
    #[arg(
        long,
        help = "Write ticket-doctor-baseline.toml with the current counts; refuses to raise an existing count"
    )]
    update_baseline: bool,
    #[arg(
        long,
        value_name = "CODE",
        value_delimiter = ',',
        help = "List only issues with this code (repeatable or comma-separated), e.g. `--only WORK011` for the tickets a base commit names but the ledger still holds open; counts and the ratchet still see every issue"
    )]
    only: Vec<String>,
    #[arg(
        long,
        value_name = "FILE",
        help = "Also report WORK012, an open ticket whose plan item reads built, from FILE = the output of `grimble status --view plan --json > FILE`; without it WORK012 is not computed"
    )]
    plan: Option<std::path::PathBuf>,
    #[arg(
        long,
        help = "Report the v1-imported done-report comments that can move into the compressed `.archive/` of the ledger; with --fix, move them in one commit (`ticket show --events` still reads them)"
    )]
    archive: bool,
    #[arg(
        long,
        help = "Report what the last [pm.evidence] share_window leased closes rest on: shares by weakest evidence class and type, waivers, backfilled closes apart, commits shared by several tickets and tests cited by more than five. PM052 and PM053 fire on the same counts at the release gate; `frob explain PM052` says how to read them"
    )]
    evidence: bool,
}

impl Command for TicketDoctor {
    type Data = DoctorData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<DoctorArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<DoctorArgs>(m)?;
        Ok(Self {
            fix: a.fix,
            ratchet: a.ratchet,
            update_baseline: a.update_baseline,
            only: a.only,
            plan: a.plan,
            archive: a.archive,
            evidence: a.evidence,
        })
    }

    // frob:ticket 01MA2Z2C642RTNQS6CR82EHS7F
    #[allow(clippy::too_many_lines)] // one linear scan, fix and report flow
    fn run(&self, ctx: &Context) -> CliOutcome<DoctorData> {
        let ticket_branch_created = Self::ensure_branch(ctx, self.fix)?;
        let ledger = open(ctx)?;
        let (attesters, reviewers) = attesters(ctx)?;
        // The doctor's own event read feeds the attestation re-verification: no second read of every event.
        let mut report = ledger
            .doctor_visiting(self.fix, &mut |id, events| {
                let mut issues = frob_evidence::attestation::attestation_issues(
                    id, events, &attesters, &reviewers,
                );
                // frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
                issues.extend(frob_evidence::commit::audit::unproven_issues(id, events));
                issues
            })
            .map_err(cli_err)?;
        report.issues.extend(unmerged_done_issues(&ledger)?);
        // frob:ticket 01MA2Z2C642RTNQS6CR82EHS7F
        let mut work = gate::work_truth_issues(&ledger)?;
        // frob:ticket 01MAFYZ5XWEB8NX5R6QM80FFM1
        work.extend(gate::unparented_issues(&ledger)?);
        // frob:ticket 01MAH5QFR9VXQYX4D7KJJ9WAQ3
        if let Some(plan) = &self.plan {
            work.extend(gate::plan_issues(&ledger, plan)?);
        }
        // frob:ticket 01M42MGN8882Y65TVXH0V1WTNR
        let stale = terminal_lease::stale_leases(ctx, &ledger)?;
        let reaped_leases = if self.fix {
            terminal_lease::reap(ctx, &stale)?
        } else {
            report
                .issues
                .extend(stale.iter().map(|(ticket, holder)| Issue {
                    code: "E-DOCTOR-TERMINAL-LEASE".to_owned(),
                    ticket: *ticket,
                    message: format!(
                        "ticket {ticket} is done but {holder} still holds its lease; `frob ticket doctor --fix` removes it"
                    ),
                }));
            Vec::new()
        };
        let scrub = if self.fix {
            scrub_ledger(&ledger)?
        } else {
            ScrubReport::default()
        };
        // frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
        let archive = if self.archive {
            let r = ledger.archive_import_reports(!self.fix).map_err(cli_err)?;
            Some(ArchiveView {
                dry_run: r.dry_run,
                tickets: r.tickets,
                events: r.events,
                raw_bytes: r.raw_bytes,
                archive_bytes: r.archive_bytes,
                skipped: r
                    .skipped
                    .iter()
                    .map(|(t, why)| format!("{t}: {why}"))
                    .collect(),
                commit: r.commit,
            })
        } else {
            None
        };
        let evidence = if self.evidence {
            Some(evidence_report(ctx, &ledger)?)
        } else {
            None
        };
        let pm = PmStore::new(&ledger).doctor(self.fix).map_err(pm_err)?;
        let count_of = |kind: ObjectKind| {
            let tip = ledger.tip_hex().map_err(cli_err)?;
            Ok::<usize, CliError>(match tip {
                Some(t) => PmStore::new(&ledger)
                    .ids_at(&t, kind)
                    .map_err(pm_err)?
                    .len(),
                None => 0,
            })
        };
        let milestones = count_of(ObjectKind::Milestone)?;
        let cycles = count_of(ObjectKind::Cycle)?;
        tracing::info!(
            milestones,
            cycles,
            pm_issues = pm.issues.len(),
            pm_fixed = pm.fixed.len(),
            "ticket doctor ran the pm checks"
        );
        let mut findings = report.findings;
        findings.extend(ledger.home_path_findings().map_err(cli_err)?);
        // frob:ticket 01M42EZ8J63P84XFKTR2GXRW72
        findings.extend(ledger.private_term_findings().map_err(cli_err)?);
        let counted: Vec<Issue> = report.issues.iter().chain(&work).cloned().collect();
        let gated = self.gate(ctx, &counted, &pm.issues, &findings)?;
        if gated {
            findings.clear();
        }
        let ok = gated || (report.issues.is_empty() && findings.is_empty() && pm.is_clean());
        let only = |issues: Vec<Issue>| keep_codes(issues, &self.only);
        let data = DoctorData {
            tickets: report.tickets,
            events: report.events,
            ok,
            issues: only(report.issues),
            work: only(work),
            fixed: report.fixed,
            scrubbed: scrub.files,
            scrubbed_tickets: scrub.tickets,
            scrub_digests: scrub.digests,
            scrub_unresolved: scrub.unresolved,
            scrub_commit: scrub.commit,
            milestones,
            cycles,
            pm_events: pm.events,
            pm_issues: pm.issues.into_iter().map(PmIssueView::from).collect(),
            pm_fixed: pm.fixed.iter().map(ToString::to_string).collect(),
            reaped_leases,
            ticket_branch_created,
            archive,
            evidence,
        };
        Ok(Payload::new(data).with_findings(findings))
    }
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// The shares of the last `[pm.evidence] share_window` leased closes, with the window read from the base ref like the other repository-wide `[pm]` tables.
fn evidence_report(
    ctx: &Context,
    ledger: &frob_ledger::Ledger,
) -> Result<frob_evidence::shares::ShareReport, CliError> {
    let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
    let base = frob_worktree::work::base_branch(ledger);
    let cfg = frob_pm::PmConfig::load_repo_wide(&root, &base)
        .map_err(|e| config_refusal(&e))?
        .evidence;
    let mut report = frob_evidence::shares::report(ledger, cfg.share_window).map_err(|e| -> CliError {
        Refusal::new("E-DOCTOR-EVIDENCE", RefusalClass::GuardNeedsAction, e.to_string())
            .with_remedy("run `frob ticket doctor` to repair the ledger, then rerun `frob ticket doctor --evidence`")
            .into()
    })?;
    report.newest_summary_age_secs = summary_age(ctx);
    Ok(report)
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// Seconds since the newest stored run summary, `None` when the store cannot be opened or holds none.
fn summary_age(ctx: &Context) -> Option<i64> {
    match frob_evidence::Workspace::open(&ctx.cwd, ctx.clock.clone()) {
        Ok(ws) => frob_evidence::summary::newest_age_secs(&ws.store, ctx.clock.now().unix()),
        Err(err) => {
            tracing::debug!(%err, "no evidence workspace; summary age left out");
            None
        }
    }
}

// frob:ticket 01MA2Z2C642RTNQS6CR82EHS7F
/// `issues` limited to the codes in `only` (all of them when `only` is empty); only the listing narrows, never the counts.
fn keep_codes(issues: Vec<Issue>, only: &[String]) -> Vec<Issue> {
    if only.is_empty() {
        return issues;
    }
    issues
        .into_iter()
        .filter(|i| only.iter().any(|c| c.eq_ignore_ascii_case(&i.code)))
        .collect()
}

impl TicketDoctor {
    /// Apply `--update-baseline` and `--ratchet`; true when the ratchet held, so the known issues no longer fail the run.
    // frob:ticket 01MA2P3JPFHZCPJAKQJZRKTPH7
    fn gate(
        &self,
        ctx: &Context,
        issues: &[Issue],
        pm: &[PmIssue],
        findings: &[gob_rules::Finding],
    ) -> Result<bool, CliError> {
        if !self.ratchet && !self.update_baseline {
            return Ok(false);
        }
        let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
        let rules: Vec<String> = findings.iter().map(|f| f.rule.to_string()).collect();
        let codes = issues
            .iter()
            .map(|i| i.code.as_str())
            .chain(pm.iter().map(|i| i.code))
            .chain(rules.iter().map(String::as_str));
        let now = gate::counts(codes);
        if self.update_baseline {
            gate::write_baseline(&root, &now)?;
        }
        if self.ratchet {
            let base = gate::read_baseline(&root)?.unwrap_or_default();
            let up = gate::grown(&now, &base);
            if !up.is_empty() {
                return Err(gate::ratchet_refusal(&up));
            }
        }
        Ok(true)
    }

    /// In orphan mode with no local ticket branch: create it under `--fix` (from origin when it has one), else refuse with the fix as the remedy.
    // frob:ticket 01M5CW03W58HQWBGDANP418XYE
    fn ensure_branch(ctx: &Context, fix: bool) -> Result<Option<String>, CliError> {
        let (repo, root) = Located::discover(&ctx.cwd).into_repo()?;
        let cfg = FrobConfig::load(&root).map_err(|e| config_refusal(&e))?;
        if !ticket_branch_missing(&repo, &cfg) {
            return Ok(None);
        }
        if !fix {
            tracing::warn!(branch = %cfg.tickets.branch, "ticket branch missing locally");
            return Err(Refusal::new(
                "E-DOCTOR-TICKET-BRANCH-MISSING",
                RefusalClass::GuardNeedsAction,
                format!(
                    "ref_mode is orphan but the local branch `{}` does not exist",
                    cfg.tickets.branch
                ),
            )
            .with_command(RemedyCommand::new("frob", "ticket doctor").switch("fix"))
            .into());
        }
        ensure_ticket_branch(&repo, &cfg, false)
    }
}

// frob:ticket 01M9KJCV0VE5JP3JQZBY2JJYMA
// frob:ticket 01M9Q8PGBE2MF4EBQW6K8X5T5N
/// The `[evidence] attesters` and `reviewer_agents` that every ticket's attestation events are re-verified against (`E-DOCTOR-ATTESTATION`).
fn attesters(ctx: &Context) -> Result<(Vec<String>, Vec<String>), CliError> {
    let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
    let cfg = FrobConfig::load(&root).map_err(|e| config_refusal(&e))?;
    Ok((cfg.evidence.attesters, cfg.evidence.reviewer_agents))
}

// frob:ticket 01M41RHBJ03PGD6JY0J6JTAH9Q
/// Scrub absolute home paths out of the ledger with the repair scrub of this checkout (one forward commit, none when clean).
fn scrub_ledger(ledger: &frob_ledger::Ledger) -> Result<ScrubReport, CliError> {
    let report = repair_scrub(ledger)?;
    tracing::info!(
        files = report.files.len(),
        tickets = report.tickets.len(),
        digests = report.digests,
        unresolved = report.unresolved.len(),
        "ticket doctor --fix scrubbed the ledger"
    );
    Ok(report)
}

/// Run the ledger scrub with the repair path scrub rooted at the checkout's work dir.
fn repair_scrub(ledger: &frob_ledger::Ledger) -> Result<ScrubReport, CliError> {
    let root = ledger
        .repo()
        .work_dir()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    scrub_with(ledger, &PathScrub::for_repair(ledger.repo(), &root))
}

/// Run the ledger scrub using `scrub` to rewrite text and the standard digest.
fn scrub_with(ledger: &frob_ledger::Ledger, scrub: &PathScrub) -> Result<ScrubReport, CliError> {
    let tools = ScrubTools {
        rewrite: &|t: &str| scrub.apply(t),
        digest: &|b: &[u8]| digest_hex(b),
    };
    ledger.scrub(&tools).map_err(cli_err)
}

// frob:ticket 01M42M1KBKRWKN4D3A1CKZS2R3
// frob:ticket 01M963JVN870TV2M6QB85QJX1K
// frob:ticket 01M9Q8PGBE2MF4EBQW6K8X5T5N
/// One `E-DOCTOR-UNMERGED` issue per done or fixed ticket whose branch still holds commits the base lacks and that carries no `land-exempt` audit event.
fn unmerged_done_issues(ledger: &frob_ledger::Ledger) -> Result<Vec<Issue>, CliError> {
    let base = frob_worktree::work::base_branch(ledger);
    let filter = frob_ledger::index::ListFilter {
        category: Some(frob_ledger::model::Category::Done),
        ..Default::default()
    };
    // One listing of the local ticket branches; a done ticket without one has nothing unmerged,
    // so it costs no ref lookup of its own.
    let branch_prefix = frob_evidence::done::ticket_branch("");
    let branches = ledger
        .repo()
        .refs_under(&format!("refs/heads/{branch_prefix}"))
        .map_err(CliError::internal)?;
    let mut pending = Vec::new();
    for s in ledger.list(&filter).map_err(cli_err)? {
        if !branches.contains(s.handle.trim_start_matches('~')) {
            continue;
        }
        if !frob_evidence::done::guards_apply(s.outcome) {
            continue;
        }
        let (unmerged, more) =
            frob_evidence::done::unmerged_commits(ledger.repo(), &base, &s.handle)
                .map_err(CliError::internal)?;
        if !unmerged.is_empty() {
            pending.push((s, unmerged, more));
        }
    }
    unmerged_issues_unless_exempt(ledger, &base, pending)
}

// frob:ticket 01M96QZRZFV86E4CAGGVB1TGKD
/// Per pending ticket (in order): whether its events carry a `land-exempt` audit record.
fn land_exempt_flags(
    ledger: &frob_ledger::Ledger,
    pending: &[(frob_ledger::index::Summary, Vec<String>, bool)],
) -> Result<Vec<bool>, CliError> {
    let ids = pending.iter().map(|(s, _, _)| s.id).collect();
    let events = ledger.events_many(&ids).map_err(cli_err)?;
    Ok(pending
        .iter()
        .map(|(s, _, _)| frob_ledger::event::land_exemption(&events[&s.id]).is_some())
        .collect())
}

// frob:ticket 01M96QZRZFV86E4CAGGVB1TGKD
/// One `E-DOCTOR-UNMERGED` issue per pending done ticket that carries no `land-exempt` audit event.
fn unmerged_issues_unless_exempt(
    ledger: &frob_ledger::Ledger,
    base: &str,
    pending: Vec<(frob_ledger::index::Summary, Vec<String>, bool)>,
) -> Result<Vec<Issue>, CliError> {
    let mut issues = Vec::new();
    let exempt = land_exempt_flags(ledger, &pending)?;
    for ((s, unmerged, more), exempt) in pending.into_iter().zip(exempt) {
        if exempt {
            tracing::debug!(handle = %s.handle, "done ticket has unmerged commits but a land-exempt record");
            continue;
        }
        tracing::warn!(handle = %s.handle, count = unmerged.len(), "done ticket with an unmerged branch");
        issues.push(Issue {
            code: "E-DOCTOR-UNMERGED".to_owned(),
            ticket: s.id,
            message: format!(
                "{} is done but {} holds commits not merged into {base}: {}{}; land them or record why with a new ticket",
                s.handle,
                frob_evidence::done::ticket_branch(&s.handle),
                unmerged.join("; "),
                if more { "; and more" } else { "" }
            ),
        });
    }
    Ok(issues)
}
