//! `frob status`: the repository's standing in one read (docs/design/shared/verb-cohesion.md, V4).
//!
//! Reads only local state: the branch, the cached remote freshness, the land lock and the
//! live full checks. It never touches the network and never writes.

// frob:ticket 01MA2PVKNN3GZG47E0KHZ5XPY0

use gob_cli::clap::builder::PossibleValuesParser;
use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use schemars::JsonSchema;
use serde::Serialize;

use frob_land::LandLock;
use frob_ledger::refresh::RefreshState;

use crate::config::FrobConfig;
use crate::pretty::PrettyExt;
use crate::workspace::{Located, config_refusal};

/// What `frob status` found.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RepoStatus {
    /// The checked-out branch, when HEAD is on one.
    pub branch: Option<String>,
    /// The ledger/base ref the repository tracks tickets on.
    pub base: String,
    /// The cached one-line freshness, e.g. `frob:ok` (no network).
    pub freshness: String,
    /// True when a process holds the land lock.
    pub land_lock_held: bool,
    /// The land lock's one-line summary.
    pub land_lock: String,
    /// How many worktrees have a live full `frob check`.
    pub live_checks: usize,
}

/// What `frob status` reports: the standing by default, the metrics under `--view stats`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum StatusData {
    /// The repository's standing (the default view).
    Repo(RepoStatus),
    /// Velocity, capacity, points remaining, throughput, cycle and lead times and cost per point (`--view stats`).
    Stats(frob_metrics::StatsReport),
}

/// Show the repository's standing: branch, freshness, land lock and live checks; `--view stats` shows velocity, capacity, points remaining, throughput, cycle and lead times and cost per point instead (a figure with too little history is Unresolved with its sample count).
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "status",
    next = "next",
    topic = "first",
    example = "status --view stats --section velocity",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct Status {
    /// `Some(sections)` under `--view stats` (empty means every section).
    stats: Option<Vec<frob_metrics::Section>>,
}

/// `status` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct StatusArgs {
    #[arg(
        long,
        value_name = "VIEW",
        value_parser = PossibleValuesParser::new(["stats"]),
        help = "Report another view instead of the standing: `stats` (velocity, capacity, points remaining, throughput, cycle and lead times, cost per point)"
    )]
    view: Option<String>,
    #[arg(
        long,
        value_name = "NAME",
        value_delimiter = ',',
        help = "With --view stats, the sections to show: velocity, remaining, throughput, times, cost (default all)"
    )]
    section: Vec<String>,
}

impl Command for Status {
    type Data = StatusData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<StatusArgs>(cmd)
    }

    // frob:ticket 01MAEM142R1R0GDESHBPWFE16X
    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<StatusArgs>(m)?;
        if a.view.is_none() && !a.section.is_empty() {
            return Err(CliError::Usage(
                "--section applies only with --view stats (`frob status --view stats --section velocity`)"
                    .to_owned(),
            ));
        }
        let stats = a
            .view
            .is_some()
            .then(|| crate::stats_cmd::parse_sections(&a.section))
            .transpose()?;
        Ok(Self { stats })
    }

    // frob:ticket 01MA2PVKNN3GZG47E0KHZ5XPY0
    // frob:ticket 01MAEM142R1R0GDESHBPWFE16X
    fn run(&self, ctx: &Context) -> Outcome<StatusData> {
        if let Some(sections) = &self.stats {
            let (report, rows, next) = crate::stats_cmd::stats_view(ctx, sections.clone())?;
            return Ok(Payload::new(StatusData::Stats(report))
                .with_pretty(rows)
                .with_next(next));
        }
        let (repo, root) = Located::discover(&ctx.cwd).into_repo()?;
        let cfg = FrobConfig::load(&root).map_err(|e| config_refusal(&e))?;
        let now = ctx.clock.now().unix();
        let state = RefreshState::load(repo.common_dir());
        let freshness = if repo.remote_url(&cfg.sync.remote).is_none() {
            "frob:local-only".to_owned()
        } else {
            state.status_line(now, cfg.sync.ttl_secs)
        };
        let lock = LandLock::status(repo.common_dir(), &*ctx.clock)
            .map_err(|e| CliError::internal(e.to_string()))?;
        let live_checks = repo
            .list_worktrees()
            .map_err(CliError::internal)?
            .into_iter()
            .filter(|w| frob_check::live_holder(&w.path).is_some())
            .count();
        let data = RepoStatus {
            branch: repo.current_branch().map_err(CliError::internal)?,
            base: cfg.tickets.r#ref.clone(),
            freshness,
            land_lock_held: lock.held,
            land_lock: lock.summary,
            live_checks,
        };
        tracing::info!(
            live = data.live_checks,
            held = data.land_lock_held,
            "status read"
        );
        let rows = vec![
            format!("branch: {}", data.branch.as_deref().unwrap_or("(detached)")),
            format!("base: {}", data.base),
            format!("freshness: {}", data.freshness),
            format!("land lock: {}", data.land_lock),
            format!("live checks: {}", data.live_checks),
        ];
        // frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6
        Ok(Payload::new(StatusData::Repo(data))
            .with_pretty(rows)
            .with_next(crate::next_steps::after_status()))
    }
}
