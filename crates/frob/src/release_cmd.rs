//! `release changelog`, `release status`, `release bump` and `release cut` (documentation.md 6, pm-and-releases.md 14).
//!
//! A thin layer over `frob-release`: ticket ULIDs resolve against the ledger, a typed
//! [`ReleaseError`] becomes an exit-3 refusal carrying its teaching message, and
//! an I/O failure is internal. `release status` gathers the milestone, the open tickets,
//! `PM034` and the changelog dry-run into [`frob_release::status::Input`] and reports; it never refuses
//! over what it finds.

use crate::pretty::PrettyExt;
use gob_path::Shown;
use std::collections::BTreeSet;

use frob_ledger::index::ListFilter;
use frob_ledger::model::Category;
use frob_ledger::{Ledger, TicketId};
use frob_pm::eval::membership::{CLAIM_PREFIX, claimants, pm034};
use frob_pm::event::{AdoptData, CutData, OverrideData, PmBody, PmEvent, TransitionData};
use frob_pm::model::Milestone;
use frob_pm::model::{ObjectKind, State};
use frob_pm::{NewObject, PmStore};
use frob_release::adopt::AdoptError;
use frob_release::bump::{BumpError, BumpOptions, BumpReport, LockState};
use frob_release::ci::{CiFacts, CiState, CiUnknown, check_tip};
use frob_release::criteria::{EpicState, bind_builtin, derive_epic_criteria};
use frob_release::cut::{CutError, CutLedger, CutPlan};
use frob_release::status::{
    ChangelogFacts, EvidenceRef, ExemptTicket, Input, MilestoneFacts, OpenTicket, ReleaseTierFacts,
    Report, assess_with,
};
use frob_release::{Mode, Options, ReleaseError};
use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use gob_diagnostics::RemedyCommand;
use gob_exec::{Limits, Program, Runner};
use schemars::JsonSchema;
use serde::Serialize;

use crate::config::FrobConfig;
use crate::milestone_cmd::{MilestoneView, milestones, pm_err};
use crate::ticket::{cli_err, open};
use crate::workspace::{Located, config_refusal};

/// What `release changelog` did, or with `--check` and `--dry-run` would do.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ChangelogData {
    /// The release version.
    pub version: String,
    /// `write`, `dry-run` or `check`.
    pub mode: String,
    /// The rendered section; absent when there were no fragments.
    pub section: Option<String>,
    /// Fragment file names compiled (or that would be).
    pub fragments: Vec<String>,
    /// True when CHANGELOG.md was written and the fragments removed.
    pub written: bool,
}

/// Compile changelog.d fragments into a new CHANGELOG.md section for a version.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "release changelog",
    next = "release cut <version> --dry-run",
    topic = "menu",
    example = "release changelog --version <version> --dry-run",
    product = "frob",
    idempotent = true,
    dry_run = true,
    exits(ok, refused, usage, internal)
)]
pub struct ReleaseChangelog {
    version: String,
    date: Option<String>,
    check: bool,
}

/// `ReleaseChangelog` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ChangelogArgs {
    #[arg(
        long,
        required = true,
        value_name = "X",
        help = "Release version, MAJOR.MINOR.PATCH (for example 0.532.0)"
    )]
    version: String,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Section date YYYY-MM-DD (default: today)"
    )]
    date: Option<String>,
    #[arg(
        long,
        help = "Validate fragments and that older sections are unedited; write nothing"
    )]
    check: bool,
}

impl Command for ReleaseChangelog {
    type Data = ChangelogData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<ChangelogArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ChangelogArgs>(m)?;
        Ok(Self {
            version: a.version,
            date: a.date,
            check: a.check,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<ChangelogData> {
        let (repo, root) = Located::discover(&ctx.cwd).into_repo()?;
        let cfg = FrobConfig::load(&root).map_err(|e| config_refusal(&e))?;
        let ledger = Ledger::open(repo, cfg.ledger(), ctx.clock.clone());
        let mode = if self.check {
            Mode::Check
        } else if ctx.dry_run {
            Mode::DryRun
        } else {
            Mode::Write
        };
        let date = self
            .date
            .clone()
            .unwrap_or_else(|| ctx.clock.today().to_string());
        let opts = Options {
            version: self.version.clone(),
            date,
            mode,
        };
        let resolver = LedgerResolver::new(&ledger);
        let out = resolver.settle(frob_release::run(&root, &opts, &resolver).map_err(refuse))?;
        tracing::info!(version = %self.version, ?mode, written = out.written, "release changelog");
        let already = out.section.is_none();
        Ok(Payload::new(ChangelogData {
            version: self.version.clone(),
            mode: format!("{mode:?}").to_lowercase(),
            section: out.section,
            fragments: out.fragments,
            written: out.written,
        })
        .with_already(already))
    }
}

/// The remedy of an invalid fragment: rewrite the named one, never rerun the failing check.
// frob:ticket 01M9BTV9KCE3RB3MKD4CCQEFD7
const FRAGMENT_REMEDY: &str = "frob ticket fragment <TICKET> --force";

/// Map a release error to its CLI error: refusal (exit 3) unless it is an I/O failure.
// frob:ticket 01M9BTV9KCE3RB3MKD4CCQEFD7
fn refuse(e: ReleaseError) -> CliError {
    let (code, remedy) = match &e {
        ReleaseError::Io { .. } => return CliError::internal(e),
        ReleaseError::Fragments(_) => ("E-CHANGELOG-FRAGMENT", FRAGMENT_REMEDY),
        ReleaseError::InvalidVersion(_) | ReleaseError::InvalidDate(_) => {
            ("E-CHANGELOG-ARGS", "frob release changelog --help")
        }
        ReleaseError::VersionExists(_) => (
            "E-CHANGELOG-VERSION-EXISTS",
            "frob release changelog --dry-run --version <next>",
        ),
        ReleaseError::Tampered(_) | ReleaseError::Unmarked(_) => {
            ("E-CHANGELOG-EDITED", "git checkout -- CHANGELOG.md")
        }
        // frob:ticket 01M413T4PVDKZ014X3WB5DF7DD
        ReleaseError::Config(_) => ("E-RELEASE-CONFIG", "frob config show --effective"),
    };
    tracing::info!(code, "release changelog refused");
    Refusal::new(code, RefusalClass::GuardNeedsAction, e.to_string())
        .with_remedy(remedy)
        .into()
}

// frob:ticket 01M41B4KPWQVBT234N2DY20758
/// One version's CHANGELOG section body, as release notes.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct NotesData {
    /// The release version.
    pub version: String,
    /// The section body: no heading, no integrity marker, blank edges trimmed.
    pub notes: String,
}

// frob:ticket 01M41B4KPWQVBT234N2DY20758
/// Print one version's CHANGELOG section body for `gh release create --notes-file` (`--text` prints it raw).
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "release notes",
    next = "next",
    topic = "menu",
    example = "release notes --version <version>",
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct ReleaseNotes {
    version: String,
}

/// `ReleaseNotes` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct NotesArgs {
    #[arg(
        long,
        required = true,
        value_name = "X",
        help = "Release version whose CHANGELOG section to print (for example 0.532.0)"
    )]
    version: String,
}

impl Command for ReleaseNotes {
    type Data = NotesData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<NotesArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<NotesArgs>(m)?;
        Ok(Self { version: a.version })
    }

    fn run(&self, ctx: &Context) -> Outcome<NotesData> {
        let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
        let path = root.join("CHANGELOG.md");
        let refuse_notes = |why: String| -> CliError {
            tracing::info!(version = %self.version, "release notes refused");
            Refusal::new(
                "E-CHANGELOG-NO-SECTION",
                RefusalClass::GuardNeedsAction,
                why,
            )
            .with_command(RemedyCommand::new("frob", "release changelog").flag("version", "<X>"))
            .into()
        };
        let text = std::fs::read_to_string(&path)
            .map_err(|e| refuse_notes(format!("cannot read {}: {e}", Shown::of(&path))))?;
        let Some(notes) = frob_release::changelog::section_body(&text, &self.version) else {
            return Err(refuse_notes(format!(
                "CHANGELOG.md has no section for {}",
                self.version
            )));
        };
        tracing::info!(version = %self.version, bytes = notes.len(), "release notes");
        // Text mode prints these rows raw, so `--text > notes.md` is exactly the section.
        let rows = notes.lines().map(str::to_owned).collect();
        Ok(Payload::new(NotesData {
            version: self.version.clone(),
            notes,
        })
        .with_pretty(rows))
    }
}

// frob:ticket 01M4069WSTV5ZJMRPYR2YECX6Q
/// What `release status` reports: a readiness report, or why there is nothing to report on.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct StatusData {
    /// `report`, or `no-milestone` when no version could be chosen.
    pub outcome: String,
    /// The explanation and the next command, when `outcome` is `no-milestone`.
    pub message: Option<String>,
    /// The readiness report; absent when `outcome` is `no-milestone`.
    pub report: Option<Report>,
}

/// Report release readiness: criteria, open tickets, PM034, fragments, what is unresolved; never fails.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "release status",
    next = "release cut <version> --dry-run",
    topic = "menu",
    example = "release status <version>",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, refused, internal)
)]
pub struct ReleaseStatus {
    version: Option<String>,
}

/// `ReleaseStatus` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct StatusArgs {
    #[arg(
        value_name = "VERSION",
        help = "Release version (default: the lowest open milestone)"
    )]
    version: Option<String>,
}

impl Command for ReleaseStatus {
    type Data = StatusData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<StatusArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<StatusArgs>(m)?;
        Ok(Self { version: a.version })
    }

    fn run(&self, ctx: &Context) -> Outcome<StatusData> {
        let ledger = open(ctx)?;
        let all = milestones(PmStore::new(&ledger))?;
        let version = if let Some(v) = self.version.clone() {
            v
        } else if let Some(m) = lowest_open(&all) {
            m.version.clone()
        } else {
            tracing::info!("release status: no open milestone");
            return Ok(Payload::new(StatusData {
                outcome: "no-milestone".to_owned(),
                message: Some(no_milestone_message(&all)),
                report: None,
            }));
        };
        let milestone = all
            .iter()
            .find(|m| m.version == version || m.id.handle() == version);
        let version = milestone.map_or(version, |m| m.version.clone());
        let ctx_dir = Located::discover(&ctx.cwd).into_repo()?.1;
        let report = report_for(&ledger, &ctx_dir, milestone, version)?;
        let rows = report.at_a_glance.clone();
        Ok(Payload::new(StatusData {
            outcome: "report".to_owned(),
            message: None,
            report: Some(report),
        })
        .with_pretty(rows))
    }
}

// frob:ticket 01M4069WSTV5ZJMRPYR2YECX6Q
/// The readiness report of `version` (its `milestone`, when one exists); shared by `release status` and `release cut`.
fn report_for(
    ledger: &Ledger,
    root: &std::path::Path,
    milestone: Option<&Milestone>,
    version: String,
) -> Result<Report, CliError> {
    let cfg = FrobConfig::load(root).map_err(|e| config_refusal(&e))?;
    let ci = ci_facts(
        root,
        &frob_worktree::work::base_branch(ledger),
        cfg.release.require_ci,
    );
    let input = Input {
        milestone: milestone.map(|m| facts(m, ledger, &ci)).transpose()?,
        open_tickets: open_tickets(ledger, milestone, &version)?,
        exempt_tickets: exempt_tickets(ledger, milestone, &version)?,
        changelog: changelog_facts(root, ledger, &version),
        ci,
        release_tier: release_tier_facts(root),
        forecast: Some(release_forecast(
            ledger,
            milestone,
            &version,
            cfg.pm.pm.min_history,
        )?),
        overrides: crate::approve_cmd::live_override_lines(root),
        version,
    };
    Ok(assess_with(&input, cfg.release.registry_setup))
}

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4
/// How long `crunk check --gate release` may run before the release tier is reported unresolved.
const RELEASE_TIER_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(300);

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4
/// The sibling products' release gate: `crunk check --gate release` when `crunk.toml` exists; never fails, a gate that cannot run is unresolved.
fn release_tier_facts(root: &std::path::Path) -> ReleaseTierFacts {
    if !root.join("crunk.toml").is_file() {
        return ReleaseTierFacts::NotApplicable;
    }
    let spec = gob_exec::Spec {
        program: Program::Sibling {
            name: "crunk".to_owned(),
        },
        args: ["check", "--gate", "release", "--json"]
            .map(str::to_owned)
            .to_vec(),
        cwd: Some(root.to_path_buf()),
        env: Vec::new(),
        timeout: RELEASE_TIER_TIMEOUT,
        capture: true,
    };
    let unresolved = |why: String| {
        tracing::warn!(%why, "release tier: crunk release gate unresolved");
        ReleaseTierFacts::Unresolved(why)
    };
    let out = match Runner::new(Limits { jobs: 1 }).run(&spec) {
        Ok(out) => out,
        Err(err) => {
            return unresolved(format!(
                "`crunk check --gate release` did not run: {err}; install crunk next to frob"
            ));
        }
    };
    if !matches!(out.status, gob_exec::Outcome::Exited(0 | 1)) {
        return unresolved(format!(
            "`crunk check --gate release` ended abnormally ({:?})",
            out.status
        ));
    }
    read_release_tier(out.stdout.trim())
}

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4
/// Read the `crunk check --json` envelope into release-tier facts: HUMAN error findings block, no list is unresolved.
fn read_release_tier(stdout: &str) -> ReleaseTierFacts {
    let Ok(env) = serde_json::from_str::<serde_json::Value>(stdout) else {
        tracing::warn!("release tier: crunk printed no JSON envelope");
        return ReleaseTierFacts::Unresolved(
            "`crunk check --gate release` printed no JSON envelope".to_owned(),
        );
    };
    let Some(findings) = env["data"]["findings"].as_array() else {
        tracing::warn!("release tier: crunk document has no findings list");
        return ReleaseTierFacts::Unresolved("the crunk document has no findings list".to_owned());
    };
    let raised: Vec<(String, String)> = findings
        .iter()
        .filter(|f| {
            f["severity"] == "error" && f["rule"].as_str().is_some_and(|r| r.starts_with("HUMAN"))
        })
        .map(|f| {
            (
                f["rule"].as_str().unwrap_or_default().to_owned(),
                f["message"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    tracing::info!(
        raised = raised.len(),
        "release tier: crunk release gate read"
    );
    if raised.is_empty() {
        ReleaseTierFacts::Clean
    } else {
        ReleaseTierFacts::Findings(raised)
    }
}

// frob:ticket 01M4069WYA9D1EGVEBC4PT3KZB
/// CI on the tip of the `base` branch (the commit a cut would release), read through `gh`; never fails, unknown is a state.
fn ci_facts(root: &std::path::Path, base: &str, require: bool) -> CiFacts {
    let repo = gob_git::Repo::discover(root);
    let sha = repo
        .as_ref()
        .ok()
        .and_then(|r| r.rev_parse(&format!("refs/heads/{base}")).ok())
        .map(|o| o.to_string());
    let state = if let (Ok(r), Some(sha)) = (&repo, &sha) {
        check_tip(
            &Runner::new(Limits::default()),
            &Program::Tool {
                name: "gh".to_owned(),
            },
            root,
            r.remote_url("origin").as_deref(),
            sha,
        )
    } else {
        tracing::warn!(base, "base branch tip did not resolve; CI not checked");
        CiState::Unknown(CiUnknown {
            reason: format!("the base branch `{base}` does not resolve to a commit"),
            remedy: format!("create or fetch `{base}` (`[tickets] ref` names it)"),
        })
    };
    CiFacts {
        sha,
        state,
        require,
    }
}

// frob:ticket 01M4069WSTV5ZJMRPYR2YECX6Q
/// The open milestone with the lowest version, comparing numeric fields so 0.9.0 sorts before 0.10.0.
fn lowest_open(all: &[Milestone]) -> Option<&Milestone> {
    all.iter()
        .filter(|m| m.state == frob_pm::State::Open)
        .min_by_key(|m| version_key(&m.version))
}

/// Sort key of a version: numeric core, with a pre-release sorting before its release.
fn version_key(v: &str) -> (Vec<u64>, bool, String) {
    let (core, pre) = v.split_once('-').map_or((v, ""), |(c, p)| (c, p));
    let nums = core
        .split('.')
        .map(|n| n.parse::<u64>().unwrap_or(0))
        .collect();
    (nums, pre.is_empty(), pre.to_owned())
}

/// The message when no version can be chosen: what exists and the command that creates a milestone.
fn no_milestone_message(all: &[Milestone]) -> String {
    if all.is_empty() {
        "no milestone exists yet; create one with `frob milestone new <VERSION> --goal <text> --criterion <text>`, or name a version to see what is labelled `release:<VERSION>`: `frob release status <VERSION>`".to_owned()
    } else {
        let list: Vec<String> = all
            .iter()
            .map(|m| format!("{} ({})", m.version, m.state))
            .collect();
        format!(
            "no open milestone ({}); name one with `frob release status <VERSION>` or create the next with `frob milestone new <VERSION> --goal <text>`",
            list.join(", ")
        )
    }
}

// frob:ticket 01M4069WSTV5ZJMRPYR2YECX6Q
/// Milestone facts for the report: criteria with evidence (built-in `epic-closed`/`ci-green` providers bound), member epics, and its PM034 findings.
fn facts(m: &Milestone, ledger: &Ledger, ci: &CiFacts) -> Result<MilestoneFacts, CliError> {
    let view = MilestoneView::of(m, ledger);
    let tickets = claimants(ledger).map_err(pm_err)?;
    let pm034 = pm034(std::slice::from_ref(m), &tickets)
        .findings
        .into_iter()
        .map(|f| f.message)
        .collect();
    let mut criteria: Vec<frob_release::status::CriterionStatus> = view
        .criteria
        .into_iter()
        .map(|c| frob_release::status::CriterionStatus {
            position: c.position,
            text: c.text,
            state: c.state,
            evidence: c
                .bound_by
                .into_iter()
                .map(|b| EvidenceRef {
                    provider: b.provider,
                    reference: b.reference,
                    label: b.label,
                })
                .collect(),
        })
        .collect();
    let epic_handles: Vec<String> = view.epics.iter().filter_map(|e| e.handle.clone()).collect();
    let derived = derive_epic_criteria(&epic_handles, &criteria);
    let first = criteria.len() + 1;
    criteria.extend(derived.into_iter().enumerate().map(|(i, text)| {
        frob_release::status::CriterionStatus {
            position: first + i,
            text,
            state: "unbound".to_owned(),
            evidence: Vec::new(),
        }
    }));
    let states = epic_states(ledger, m)?;
    bind_criteria(&mut criteria, &states, ci);
    Ok(MilestoneFacts {
        handle: view.handle,
        goal: view.goal,
        state: view.state,
        epics: view
            .epics
            .iter()
            .map(|e| {
                format!(
                    "{} {}",
                    e.handle.clone().unwrap_or_else(|| e.id.clone()),
                    e.title.clone().unwrap_or_default()
                )
            })
            .collect(),
        criteria,
        pm034,
    })
}

// frob:ticket 01M7BP3DVBGTPRC7R3THSP1Y5P
/// Bind the built-in criteria shapes in place; criteria that cannot bind stay unbound and the reason is logged.
fn bind_criteria(
    criteria: &mut [frob_release::status::CriterionStatus],
    epics: &[EpicState],
    ci: &CiFacts,
) {
    for (position, why) in bind_builtin(criteria, epics, ci) {
        tracing::info!(position, %why, "built-in criterion left unbound");
    }
}

// frob:ticket 01M7BP3DVBGTPRC7R3THSP1Y5P
/// The ticket state of every member epic of `m`: its descendants and which are not done.
fn epic_states(ledger: &Ledger, m: &Milestone) -> Result<Vec<EpicState>, CliError> {
    let mut out = Vec::new();
    for id in &m.epics {
        let view = ledger.show(*id).map_err(cli_err)?;
        let below = descendants(ledger, vec![*id])?;
        out.push(epic_state(
            view.summary.handle,
            below.iter().map(|s| (s.handle.as_str(), s.category)),
        ));
    }
    Ok(out)
}

// frob:ticket 01M7BP3DVBGTPRC7R3THSP1Y5P
/// The state of one epic from its descendants' `(handle, category)` pairs.
fn epic_state<'a>(handle: String, below: impl Iterator<Item = (&'a str, Category)>) -> EpicState {
    let mut total = 0;
    let mut open = Vec::new();
    for (h, category) in below {
        total += 1;
        if category != Category::Done {
            open.push(h.to_owned());
        }
    }
    EpicState {
        handle,
        open,
        total,
    }
}

// frob:ticket 01M4069WSTV5ZJMRPYR2YECX6Q
/// Every ticket below the member epics (the epics themselves excluded) or labelled `release:VERSION`, any category.
fn release_tickets(
    ledger: &Ledger,
    milestone: Option<&Milestone>,
    version: &str,
) -> Result<Vec<frob_ledger::index::Summary>, CliError> {
    let mut gathered = epic_descendants(ledger, milestone)?;
    gathered.extend(labelled_tickets(ledger, version)?);
    let mut seen: BTreeSet<TicketId> = BTreeSet::new();
    gathered.retain(|s| seen.insert(s.id));
    tracing::debug!(
        version,
        tickets = gathered.len(),
        "release tickets gathered"
    );
    Ok(gathered)
}

// frob:ticket 01M4069WSTV5ZJMRPYR2YECX6Q
/// Every ticket below the member epics of `milestone`, breadth-first, epics excluded.
fn epic_descendants(
    ledger: &Ledger,
    milestone: Option<&Milestone>,
) -> Result<Vec<frob_ledger::index::Summary>, CliError> {
    descendants(
        ledger,
        milestone.map(|m| m.epics.clone()).unwrap_or_default(),
    )
}

// frob:ticket 01M7BP3DVBGTPRC7R3THSP1Y5P
/// Every ticket below `roots`, breadth-first, roots excluded.
fn descendants(
    ledger: &Ledger,
    mut queue: Vec<TicketId>,
) -> Result<Vec<frob_ledger::index::Summary>, CliError> {
    let mut found = Vec::new();
    let mut visited: BTreeSet<TicketId> = queue.iter().copied().collect();
    while let Some(parent) = queue.pop() {
        let children = ledger
            .list(&ListFilter {
                parent: Some(parent),
                ..ListFilter::default()
            })
            .map_err(cli_err)?;
        for c in children {
            if visited.insert(c.id) {
                queue.push(c.id);
            }
            found.push(c);
        }
    }
    Ok(found)
}

// frob:ticket 01M4069WSTV5ZJMRPYR2YECX6Q
/// Every ticket labelled `release:VERSION`, any category.
fn labelled_tickets(
    ledger: &Ledger,
    version: &str,
) -> Result<Vec<frob_ledger::index::Summary>, CliError> {
    ledger
        .list(&ListFilter {
            label: Some(format!("{CLAIM_PREFIX}{version}")),
            ..ListFilter::default()
        })
        .map_err(cli_err)
}

// frob:ticket 01M4069WSTV5ZJMRPYR2YECX6Q
/// Not-done tickets of the release.
fn open_tickets(
    ledger: &Ledger,
    milestone: Option<&Milestone>,
    version: &str,
) -> Result<Vec<OpenTicket>, CliError> {
    let found: Vec<OpenTicket> = release_tickets(ledger, milestone, version)?
        .into_iter()
        .filter(|s| s.category != Category::Done)
        .map(|s| OpenTicket {
            handle: s.handle,
            title: s.title,
            category: s.category.to_string(),
        })
        .collect();
    tracing::debug!(version, open = found.len(), "open tickets gathered");
    Ok(found)
}

// frob:ticket 01M48Q2AQXY69YKK3D2DC05ZWR
/// The forecast line for the open tickets of `version`, from the same function `ticket show` prints.
fn release_forecast(
    ledger: &Ledger,
    milestone: Option<&Milestone>,
    version: &str,
    min_history: u32,
) -> Result<String, CliError> {
    let ids: Vec<TicketId> = release_tickets(ledger, milestone, version)?
        .into_iter()
        .filter(|s| s.category != Category::Done)
        .map(|s| s.id)
        .collect();
    crate::forecast_view::forecast_line_for(ledger, &ids, min_history)
}

// frob:ticket 01M412CMSRCHNXHEEENY8ZYBDW
// frob:ticket 01M963JVN870TV2M6QB85QJX1K
/// Tickets of the release that carry a `changelog-exempt` event, so a reviewer sees what shipped without a note.
fn exempt_tickets(
    ledger: &Ledger,
    milestone: Option<&Milestone>,
    version: &str,
) -> Result<Vec<ExemptTicket>, CliError> {
    let mut out = Vec::new();
    let tickets = release_tickets(ledger, milestone, version)?;
    let ids = tickets.iter().map(|s| s.id).collect();
    let events = ledger.events_many(&ids).map_err(cli_err)?;
    for s in tickets {
        if let Some(x) = frob_ledger::event::changelog_exemption(&events[&s.id]) {
            out.push(ExemptTicket {
                handle: s.handle,
                title: s.title,
                actor: x.actor,
                reason: x.reason,
            });
        }
    }
    tracing::debug!(
        version,
        exempt = out.len(),
        "changelog-exempt tickets gathered"
    );
    Ok(out)
}

// frob:ticket 01M4069WSTV5ZJMRPYR2YECX6Q
/// The changelog dry-run for `version`, reduced to what the report shows; reuses [`frob_release::run`].
fn changelog_facts(root: &std::path::Path, ledger: &Ledger, version: &str) -> ChangelogFacts {
    let opts = Options {
        version: version.to_owned(),
        date: ledger.clock().today().to_string(),
        mode: Mode::DryRun,
    };
    let resolver = LedgerResolver::new(ledger);
    let ran = frob_release::run(root, &opts, &resolver);
    if let Some(failure) = resolver.failure() {
        return ChangelogFacts::Refused(failure);
    }
    match ran {
        Ok(out) => ChangelogFacts::Valid {
            fragments: out.fragments,
            section: out.section,
        },
        Err(ReleaseError::Fragments(errs)) => ChangelogFacts::InvalidFragments(
            errs.iter()
                .map(|e| (e.file().to_owned(), e.to_string()))
                .collect(),
        ),
        Err(e) => ChangelogFacts::Refused(e.to_string()),
    }
}

// frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
/// Resolves fragment ULIDs to ticket handles for the release changelog.
///
/// "No such ticket" is `None` (the fragment is then reported as naming an unknown ticket); any other ledger failure is remembered and surfaced by [`Self::settle`] or [`Self::failure`], never folded into "unknown ticket" or into success.
struct LedgerResolver<'a> {
    ledger: &'a Ledger,
    failed: std::cell::RefCell<Option<frob_ledger::LedgerError>>,
}

impl<'a> LedgerResolver<'a> {
    fn new(ledger: &'a Ledger) -> Self {
        Self {
            ledger,
            failed: std::cell::RefCell::new(None),
        }
    }

    /// The first ledger failure (other than a missing ticket) the resolver met, as text.
    fn failure(&self) -> Option<String> {
        self.failed.borrow().as_ref().map(ToString::to_string)
    }

    /// `result`, unless the ledger failed while resolving: that failure wins.
    fn settle<T>(&self, result: Result<T, CliError>) -> Result<T, CliError> {
        match self.failed.borrow_mut().take() {
            Some(e) => Err(cli_err(e)),
            None => result,
        }
    }
}

impl frob_release::TicketResolver for LedgerResolver<'_> {
    fn handle(&self, ulid: &str) -> Option<String> {
        let id: TicketId = ulid.parse().ok()?;
        match self.ledger.show(id) {
            Ok(v) => Some(v.summary.handle),
            Err(frob_ledger::LedgerError::NotFound { .. }) => None,
            Err(e) => {
                tracing::warn!(ulid, error = %e, "ticket unreadable while resolving a fragment");
                self.failed.borrow_mut().get_or_insert(e);
                None
            }
        }
    }
}

// frob:ticket 01M4069X2KPQ6RNV26SWSY4VA5
/// One file a bump changed (or would change) with its unified diff.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BumpFile {
    /// Path relative to the repository root.
    pub path: String,
    /// Unified diff of the edit.
    pub diff: String,
}

// frob:ticket 01M4069X2KPQ6RNV26SWSY4VA5
/// What `release bump` did, or with `--dry-run` would do.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BumpData {
    /// The lockstep version set.
    pub version: String,
    /// The workspace version before, when it declared one.
    pub previous: Option<String>,
    /// True when nothing needed to change.
    pub already: bool,
    /// True when nothing was written because of `--dry-run`.
    pub dry_run: bool,
    /// Files changed (or that would be), excluding Cargo.lock.
    pub files: Vec<BumpFile>,
    /// `refreshed`, `unchanged`, `would-refresh`, `not-needed` or `absent`.
    pub lock: String,
    /// REL002 messages after the write; absent for a dry run, empty when clean.
    pub rel002: Option<Vec<String>>,
}

impl From<BumpReport> for BumpData {
    fn from(r: BumpReport) -> Self {
        Self {
            version: r.version,
            previous: r.previous,
            already: r.already,
            dry_run: r.dry_run,
            files: r
                .files
                .into_iter()
                .map(|f| BumpFile {
                    path: f.path,
                    diff: f.diff,
                })
                .collect(),
            lock: match r.lock {
                LockState::Refreshed => "refreshed",
                LockState::Unchanged => "unchanged",
                LockState::WouldRefresh => "would-refresh",
                LockState::NotNeeded => "not-needed",
                LockState::Absent => "absent",
            }
            .to_owned(),
            rel002: r.rel002,
        }
    }
}

// frob:ticket 01M4069X2KPQ6RNV26SWSY4VA5
/// Set one lockstep version on every crate, intra-workspace pin and the wheel; idempotent.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "release bump",
    next = "release changelog --version <version>",
    topic = "menu",
    example = "release bump <version> --dry-run",
    product = "frob",
    idempotent = true,
    dry_run = true,
    exits(ok, refused, internal)
)]
pub struct ReleaseBump {
    version: String,
    allow_downgrade: bool,
}

/// `ReleaseBump` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct BumpArgs {
    #[arg(
        value_name = "VERSION",
        help = "The lockstep version, semver (for example 0.532.0)"
    )]
    version: String,
    #[arg(
        long = "allow-downgrade",
        help = "Permit a version lower than the current workspace version"
    )]
    allow_downgrade: bool,
}

impl Command for ReleaseBump {
    type Data = BumpData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<BumpArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<BumpArgs>(m)?;
        Ok(Self {
            version: a.version,
            allow_downgrade: a.allow_downgrade,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<BumpData> {
        let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
        let opts = BumpOptions {
            version: self.version.clone(),
            dry_run: ctx.dry_run,
            allow_downgrade: self.allow_downgrade,
        };
        let report = frob_release::bump::run(&root, &opts).map_err(refuse_bump)?;
        tracing::info!(version = %self.version, already = report.already, dry_run = ctx.dry_run, "release bump");
        let already = report.already;
        Ok(Payload::new(BumpData::from(report)).with_already(already))
    }
}

// frob:ticket 01M4069X2KPQ6RNV26SWSY4VA5
/// Map a bump error to its CLI error: a refusal (exit 3) unless it is an I/O failure.
fn refuse_bump(e: BumpError) -> CliError {
    let (code, remedy) = match &e {
        BumpError::Io { .. } => return CliError::internal(e),
        BumpError::InvalidVersion(_) => ("E-BUMP-VERSION", "frob release bump --help"),
        BumpError::Downgrade { .. } => (
            "E-BUMP-DOWNGRADE",
            "frob release bump <VERSION> --allow-downgrade",
        ),
        BumpError::NotWorkspace(_) => ("E-BUMP-NO-WORKSPACE", "cd <repository root>"),
        BumpError::Unresolved(_) | BumpError::Shape { .. } => {
            ("E-BUMP-MANIFEST", "fix the named manifest, then rerun")
        }
        BumpError::Cargo { .. } => (
            "E-BUMP-LOCK",
            "cargo fetch, then frob release bump <VERSION>",
        ),
    };
    tracing::info!(code, "release bump refused");
    Refusal::new(code, RefusalClass::GuardNeedsAction, e.to_string())
        .with_remedy(remedy)
        .into()
}

// frob:ticket 01M4069X6S9RJWRXX3YBZ9EG10
/// One tag a cut created.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CutTag {
    /// Tag name, for example `frob-v0.532.0`.
    pub name: String,
    /// Object id of the annotated tag.
    pub object: String,
}

// frob:ticket 01M4069X6S9RJWRXX3YBZ9EG10
// frob:ticket 01MA0G56WM5JS3V947S6G518F1
/// What `release cut` did.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CutReport {
    /// The version cut.
    pub version: String,
    /// The milestone handle that was released.
    pub milestone: String,
    /// The one release commit on the base branch (empty for a dry run).
    pub commit: String,
    /// The tags at that commit; a product on the `[release] preview` list is tagged as a preview (empty for a dry run, see `planned_tags`).
    pub tags: Vec<CutTag>,
    /// True for `--dry-run`: nothing was written, the other fields are the plan.
    pub dry_run: bool,
    /// The tag names a cut would create (dry run only).
    pub planned_tags: Vec<String>,
    /// The changelog section a cut would write (dry run only; absent with no fragments).
    pub changelog: Option<String>,
    /// Why readiness would refuse the cut without `--override` (dry run only).
    pub not_ready: Option<String>,
    /// True when an interrupted cut was finished instead of started.
    pub resumed: bool,
    /// True when the base branch and tags were pushed to origin.
    pub pushed: bool,
    /// Paths the release commit changed (empty when resumed).
    pub files: Vec<String>,
    /// The recorded override reason, when readiness was overridden.
    pub override_reason: Option<String>,
}

// frob:ticket 01M4069X6S9RJWRXX3YBZ9EG10
/// Cut a release: bump, compile CHANGELOG, one commit on the base branch, tags, ledger record.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "release cut",
    next = "release notes --version <version>",
    topic = "menu",
    example = "release cut <version> --dry-run",
    product = "frob",
    idempotent = false,
    dry_run = true,
    exits(ok, refused, usage, internal)
)]
pub struct ReleaseCut {
    version: String,
    override_ready: bool,
    reason: Option<String>,
    push: bool,
}

/// `ReleaseCut` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct CutArgs {
    #[arg(
        value_name = "VERSION",
        help = "The release version, semver (for example 0.532.0); its milestone must exist"
    )]
    version: String,
    #[arg(
        long = "override",
        help = "Cut although release status is not READY; needs --reason, recorded on the milestone"
    )]
    override_ready: bool,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Why readiness is overridden (with --override)"
    )]
    reason: Option<String>,
    #[arg(
        long,
        help = "Push the base branch and the tags to origin (starts the release job); default is local only"
    )]
    push: bool,
}

impl Command for ReleaseCut {
    type Data = CutReport;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<CutArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<CutArgs>(m)?;
        Ok(Self {
            version: a.version,
            override_ready: a.override_ready,
            reason: a.reason,
            push: a.push,
        })
    }

    // frob:ticket 01M9BTVBX73A7Z7NTJES78VQ40
    fn run(&self, ctx: &Context) -> Outcome<CutReport> {
        if self.override_ready != self.reason.is_some() {
            return Err(Refusal::new(
                "E-CUT-REASON",
                RefusalClass::UsageError,
                "--override and --reason go together: an override must say why",
            )
            .with_remedy(format!(
                "frob release cut {} --override --reason <text>",
                self.version
            ))
            .into());
        }
        let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
        let ledger = open(ctx)?;
        let base = frob_worktree::work::base_branch(&ledger);
        let all = milestones(PmStore::new(&ledger))?;
        let Some(milestone) = all.into_iter().find(|m| m.version == self.version) else {
            return Err(refuse_cut(
                &CutError::NoMilestone(self.version.clone()),
                &self.version,
                &base,
            ));
        };
        let handle = milestone.id.handle();
        let plan = CutPlan {
            root: &root,
            version: self.version.clone(),
            date: ctx.clock.today().to_string(),
            base: base.clone(),
            push: self.push,
            stop_after: None,
        };
        let resolver = LedgerResolver::new(&ledger);
        let mut gate = MilestoneCut {
            ledger: &ledger,
            root: &root,
            milestone,
            override_reason: self.reason.clone(),
        };
        if ctx.dry_run {
            let planned = frob_release::cut::preview(&plan, &resolver, &gate)
                .map_err(|e| refuse_cut(&e, &self.version, &base));
            return Ok(Payload::new(planned_cut(resolver.settle(planned)?, handle)));
        }
        let out = resolver.settle(
            frob_release::cut::cut(&plan, &resolver, &mut gate)
                .map_err(|e| refuse_cut(&e, &self.version, &base)),
        )?;
        Ok(Payload::new(CutReport {
            version: out.version,
            milestone: handle,
            commit: out.commit.to_string(),
            tags: out
                .tags
                .into_iter()
                .map(|t| CutTag {
                    name: t.name,
                    object: t.object,
                })
                .collect(),
            dry_run: false,
            planned_tags: Vec::new(),
            changelog: None,
            not_ready: None,
            resumed: out.resumed,
            pushed: out.pushed,
            files: out.files,
            override_reason: self.reason.clone(),
        }))
    }
}

// frob:ticket 01M9BTVBX73A7Z7NTJES78VQ40
/// The report of `release cut --dry-run`: the plan, with no commit and no tag objects.
fn planned_cut(p: frob_release::cut::CutPreview, milestone: String) -> CutReport {
    CutReport {
        version: p.version,
        milestone,
        commit: String::new(),
        tags: Vec::new(),
        dry_run: true,
        planned_tags: p.tags,
        changelog: p.section,
        not_ready: p.not_ready,
        resumed: p.resumed,
        pushed: false,
        files: p.files,
        override_reason: None,
    }
}

// frob:ticket 01M4069X6S9RJWRXX3YBZ9EG10
/// The milestone's event log as the cut's ledger: readiness gate, override and cut events, release transition.
struct MilestoneCut<'a> {
    ledger: &'a Ledger,
    root: &'a std::path::Path,
    milestone: Milestone,
    override_reason: Option<String>,
}

impl MilestoneCut<'_> {
    /// The milestone's events at the ledger tip.
    fn events(&self) -> Result<Vec<PmEvent>, CutError> {
        let store = PmStore::new(self.ledger);
        let tip = self
            .ledger
            .tip_hex()
            .map_err(|e| CutError::Ledger(e.to_string()))?
            .ok_or_else(|| CutError::Ledger("the ledger has no commits".to_owned()))?;
        store
            .read_events_at(&tip, ObjectKind::Milestone, self.milestone.id)
            .map_err(|e| CutError::Ledger(e.to_string()))
    }

    /// True when a `cut` event for this version exists.
    fn has_cut_event(&self) -> Result<bool, CutError> {
        Ok(self
            .events()?
            .iter()
            .any(|e| matches!(&e.body, PmBody::Cut(d) if d.version == self.milestone.version)))
    }

    /// The milestone's current state.
    fn state(&self) -> Result<State, CutError> {
        match PmStore::new(self.ledger)
            .get(ObjectKind::Milestone, self.milestone.id)
            .map_err(|e| CutError::Ledger(e.to_string()))?
            .map(|f| f.object)
        {
            Some(frob_pm::Object::Milestone(m)) => Ok(m.state),
            _ => Err(CutError::Ledger("the milestone vanished".to_owned())),
        }
    }
}

impl CutLedger for MilestoneCut<'_> {
    // frob:ticket 01M9BTVBX73A7Z7NTJES78VQ40
    fn clear(&mut self) -> Result<(), CutError> {
        let Some(why) = self.not_ready()? else {
            return Ok(());
        };
        let Some(reason) = self.override_reason.clone() else {
            return Err(CutError::NotReady(why));
        };
        tracing::warn!(version = %self.milestone.version, %reason, "release readiness overridden");
        PmStore::new(self.ledger)
            .append(
                ObjectKind::Milestone,
                self.milestone.id,
                PmBody::Override(OverrideData {
                    version: self.milestone.version.clone(),
                    reason,
                }),
            )
            .map_err(|e| CutError::Ledger(e.to_string()))?;
        Ok(())
    }

    fn recorded(&self) -> Result<bool, CutError> {
        Ok(self.has_cut_event()? && self.state()? == State::Released)
    }

    // frob:ticket 01M9BTVBX73A7Z7NTJES78VQ40
    fn not_ready(&self) -> Result<Option<String>, CutError> {
        let report = report_for(
            self.ledger,
            self.root,
            Some(&self.milestone),
            self.milestone.version.clone(),
        )
        .map_err(|e| CutError::Ledger(e.to_string()))?;
        if report.ready {
            return Ok(None);
        }
        let blockers: Vec<String> = report
            .blockers
            .iter()
            .map(|b| format!("{}: {}", b.subject, b.detail))
            .collect();
        Ok(Some(format!("{}; {}", report.verdict, blockers.join("; "))))
    }

    fn record(&mut self, data: &CutData) -> Result<(), CutError> {
        let store = PmStore::new(self.ledger);
        let ledger_err = |e: frob_pm::PmError| CutError::Ledger(e.to_string());
        if !self.has_cut_event()? {
            store
                .append(
                    ObjectKind::Milestone,
                    self.milestone.id,
                    PmBody::Cut(data.clone()),
                )
                .map_err(ledger_err)?;
        }
        if self.state()? != State::Released {
            store
                .transition(
                    ObjectKind::Milestone,
                    self.milestone.id,
                    State::Released,
                    Some(format!("release cut {}", data.version)),
                )
                .map_err(ledger_err)?;
        }
        tracing::info!(version = %data.version, commit = %data.commit, "cut recorded on the milestone");
        Ok(())
    }
}

// frob:ticket 01M4069X6S9RJWRXX3YBZ9EG10
/// Map a cut error to its CLI error: a refusal (exit 3) with the remedy, else internal.
fn refuse_cut(e: &CutError, version: &str, base: &str) -> CliError {
    if !e.is_refusal() {
        tracing::error!(%e, "release cut failed");
        return CliError::internal(e.to_string());
    }
    let msg = e.to_string();
    let code = msg.split(':').next().unwrap_or("E-CUT").to_owned();
    tracing::info!(%code, "release cut refused");
    Refusal::new(code, RefusalClass::GuardNeedsAction, msg)
        .with_remedy(e.remedy(version, base))
        .into()
}

// frob:ticket 01M4235FC39ZQYF207H8ANQEZE
/// What `release adopt` recorded, or found already recorded.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AdoptReport {
    /// The version adopted.
    pub version: String,
    /// The milestone that holds the cut.
    pub milestone: String,
    /// True when no milestone existed and one was created, already released, to hold the cut.
    pub milestone_created: bool,
    /// The commit of the first tag.
    pub commit: String,
    /// The tags recorded, with the tag object of each.
    pub tags: Vec<CutTag>,
    /// The recorded reason, when one was given.
    pub reason: Option<String>,
}

// frob:ticket 01M4235FC39ZQYF207H8ANQEZE
/// Record tags made by hand as the version's release cut; git and the remote are never touched.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "release adopt",
    next = "release status",
    topic = "menu",
    example = "release adopt <version> --reason \"<why>\"",
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct ReleaseAdopt {
    version: String,
    reason: Option<String>,
}

/// `ReleaseAdopt` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct AdoptArgs {
    #[arg(
        value_name = "VERSION",
        help = "The release version whose existing tags are recorded as its cut (for example 0.1.0)"
    )]
    version: String,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Why the tags are adopted instead of cut (recorded)"
    )]
    reason: Option<String>,
}

impl Command for ReleaseAdopt {
    type Data = AdoptReport;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<AdoptArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<AdoptArgs>(m)?;
        Ok(Self {
            version: a.version,
            reason: a.reason,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<AdoptReport> {
        let (_, root) = Located::discover(&ctx.cwd).into_repo()?;
        let ledger = open(ctx)?;
        let data = frob_release::adopt::resolve(&root, &self.version)
            .map_err(|e| refuse_adopt(&e, &self.version))?;
        let store = PmStore::new(&ledger);
        let found = milestones(store)?
            .into_iter()
            .find(|m| m.version == self.version);
        let report = |milestone: String, created: bool| AdoptReport {
            version: data.version.clone(),
            milestone,
            milestone_created: created,
            commit: data.commit.clone(),
            tags: data
                .tags
                .iter()
                .map(|t| CutTag {
                    name: t.name.clone(),
                    object: t.object.clone(),
                })
                .collect(),
            reason: self.reason.clone(),
        };
        let (milestone, created) = match found {
            Some(m) => (m, false),
            None if ctx.dry_run => {
                tracing::info!(version = %self.version, "release adopt dry run: would create a released milestone");
                return Ok(Payload::new(report("(would be created)".to_owned(), true)));
            }
            None => {
                let applied = store
                    .create(NewObject::Milestone {
                        version: self.version.clone(),
                        goal: format!("Adopted release {}", self.version),
                        target: None,
                        criteria: Vec::new(),
                    })
                    .map_err(pm_err)?;
                tracing::info!(version = %self.version, "milestone created to hold an adopted cut");
                let frob_pm::Object::Milestone(m) = applied.object else {
                    return Err(CliError::internal(
                        "a created milestone folded to another kind",
                    ));
                };
                (m, true)
            }
        };
        let handle = milestone.id.handle();
        let holder = MilestoneCut {
            ledger: &ledger,
            root: &root,
            milestone,
            override_reason: None,
        };
        let cut_err = |e: CutError| CliError::internal(e.to_string());
        if holder.recorded().map_err(cut_err)? {
            tracing::info!(version = %self.version, "release adopt: already recorded");
            return Ok(Payload::new(report(handle, created)).with_already(true));
        }
        if ctx.dry_run {
            return Ok(Payload::new(report(handle, created)));
        }
        let mut bodies = Vec::new();
        if !holder.has_cut_event().map_err(cut_err)? {
            bodies.push(PmBody::Cut(data.clone()));
            bodies.push(PmBody::Adopt(AdoptData {
                version: data.version.clone(),
                reason: self.reason.clone(),
            }));
        }
        let from = holder.state().map_err(cut_err)?;
        if from != State::Released {
            bodies.push(PmBody::Transition(TransitionData {
                from,
                to: State::Released,
                reason: Some(format!("release adopt {}", data.version)),
                ended: None,
            }));
        }
        store
            .append_many(ObjectKind::Milestone, holder.milestone.id, bodies)
            .map_err(pm_err)?;
        tracing::info!(version = %data.version, commit = %data.commit, tags = data.tags.len(), "release adopted");
        Ok(Payload::new(report(handle, created)))
    }
}

// frob:ticket 01M4235FC39ZQYF207H8ANQEZE
/// Map an adopt error to its CLI error: a refusal (exit 3) with the remedy, else internal.
fn refuse_adopt(e: &AdoptError, version: &str) -> CliError {
    if !e.is_refusal() {
        tracing::error!(%e, "release adopt failed");
        return CliError::internal(e.to_string());
    }
    let msg = e.to_string();
    let code = msg.split(':').next().unwrap_or("E-ADOPT").to_owned();
    tracing::info!(%code, "release adopt refused");
    Refusal::new(code, RefusalClass::GuardNeedsAction, msg)
        .with_remedy(e.remedy(version))
        .into()
}

/// Register the `release` verbs on the root.
pub(crate) fn register(cli: gob_cli::Cli) -> gob_cli::Cli {
    cli.register::<ReleaseChangelog>()
        .register::<ReleaseNotes>()
        .register::<ReleaseStatus>()
        .register::<ReleaseBump>()
        .register::<ReleaseCut>()
        .register::<ReleaseAdopt>()
}

#[cfg(test)]
mod release_tier_tests {
    use super::{ReleaseTierFacts, read_release_tier};

    // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
    // frob:tests crates/frob/src/release_cmd.rs::read_release_tier
    #[test]
    fn a_stale_human_review_in_the_envelope_blocks_and_other_shapes_do_not() {
        let human = r#"{"data":{"findings":[
            {"rule":"HUMAN001","severity":"error","message":"screen home: token color.bg changed"},
            {"rule":"CONTRAST001","severity":"error","message":"low"},
            {"rule":"HUMAN002","severity":"advisory","message":"x"}]}}"#;
        assert_eq!(
            read_release_tier(human),
            ReleaseTierFacts::Findings(vec![(
                "HUMAN001".to_owned(),
                "screen home: token color.bg changed".to_owned()
            )])
        );
        assert_eq!(
            read_release_tier(r#"{"data":{"findings":[]}}"#),
            ReleaseTierFacts::Clean
        );
        assert!(matches!(
            read_release_tier("not json"),
            ReleaseTierFacts::Unresolved(_)
        ));
        assert!(matches!(
            read_release_tier(r#"{"data":{}}"#),
            ReleaseTierFacts::Unresolved(_)
        ));
    }
}

#[cfg(test)]
mod registry_setup_tests {
    use super::FrobConfig;

    // frob:ticket 01M4CXSM408E7A05DWKENDB7V4
    // frob:tests crates/frob/src/release_cmd.rs::report_for
    #[test]
    fn registry_setup_flag_controls_the_registry_setup_unresolved_item() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        FrobConfig::load(&root).expect("repo frob.toml loads");
        let listed = frob_release::status::unresolved_items(true);
        assert!(listed.iter().any(|u| u.item == "registry setup"));
        let cleared = frob_release::status::unresolved_items(false);
        assert!(!cleared.iter().any(|u| u.item == "registry setup"));
    }
}

#[cfg(test)]
mod criteria_wiring_tests {
    use super::{Category, CiFacts, CiState, CiUnknown, bind_criteria, epic_state};

    // frob:ticket 01M7BP3DVBGTPRC7R3THSP1Y5P
    // frob:tests crates/frob/src/release_cmd.rs::epic_state
    #[test]
    fn epic_state_counts_children_and_lists_the_open_ones() {
        let s = epic_state(
            "~E1".to_owned(),
            [("~A", Category::Done), ("~B", Category::InProgress)].into_iter(),
        );
        assert_eq!(
            (s.total, s.open.as_slice()),
            (2, ["~B".to_owned()].as_slice())
        );
    }

    // frob:tests crates/frob/src/release_cmd.rs::epic_state
    #[test]
    fn epic_state_of_a_childless_epic_has_no_total() {
        let empty = epic_state("~E2".to_owned(), std::iter::empty());
        assert_eq!(empty.total, 0);
    }

    // frob:tests crates/frob/src/release_cmd.rs::bind_criteria
    #[test]
    fn bind_criteria_binds_a_closed_epic_and_leaves_an_open_one() {
        let crit = |n, t: String| frob_release::status::CriterionStatus {
            position: n,
            text: t,
            state: "unbound".to_owned(),
            evidence: Vec::new(),
        };
        let mut cs = vec![
            crit(1, frob_release::criteria::epic_criterion_text("~E1")),
            crit(2, frob_release::criteria::epic_criterion_text("~E2")),
        ];
        let epics = [
            epic_state("~E1".to_owned(), [("~A", Category::Done)].into_iter()),
            epic_state("~E2".to_owned(), [("~B", Category::InProgress)].into_iter()),
        ];
        let ci = CiFacts {
            sha: None,
            state: CiState::Unknown(CiUnknown {
                reason: "r".to_owned(),
                remedy: "m".to_owned(),
            }),
            require: false,
        };
        bind_criteria(&mut cs, &epics, &ci);
        assert_eq!(cs[0].state, "bound");
        assert_eq!(cs[1].state, "unbound");
    }
}

#[cfg(test)]
mod fragment_remedy_tests {
    use super::{FRAGMENT_REMEDY, refuse};
    use frob_release::ReleaseError;
    use gob_cli::CliError;

    // frob:ticket 01M9BTV9KCE3RB3MKD4CCQEFD7
    // frob:tests crates/frob/src/release_cmd.rs::refuse
    #[test]
    fn an_invalid_fragment_remedy_does_not_repeat_the_failing_command() {
        let CliError::Refusal(r) = refuse(ReleaseError::Fragments(Vec::new())) else {
            panic!("a refusal");
        };
        assert_eq!(r.remedy.as_deref(), Some(FRAGMENT_REMEDY));
        assert!(!FRAGMENT_REMEDY.contains("release changelog"));
    }
}
