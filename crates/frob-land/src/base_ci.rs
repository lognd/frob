//! The base-CI gate: land refuses onto a base whose latest CI run is red (audit H1, ~GHMWDGG).
//!
//! The commit inspected is the tip of `refs/remotes/origin/<base>` (what GitHub has run CI for;
//! the local tip when there is no remote-tracking ref). CI is read through a [`CiReader`], by
//! default the GitHub CLI via `frob_release::ci::check_tip`, so tests inject a canned reader and
//! never touch the network.
//!
//! Which checks count is configured by `[land]` read from the committed base `frob.toml`:
//! `ci_required` (name patterns; empty means every check) minus `ci_ignore` (default
//! `*publish*` and `*release*`, so a failing publish or release job does not block a land
//! while a failing build or test job does). A pattern is a case-insensitive glob where `*`
//! matches any run of characters. An unreadable CI state (no `gh`, no network, no origin, no
//! checks) is never treated as green: by default it is reported as Unresolved in the warnings
//! and the land proceeds; `block_on_unknown_ci = true` refuses instead.
//!
//! A red base refuses only on a blocked branch: the repository's default branch, detected by
//! [`Repo::default_branch`] (`origin/HEAD`, then `init.defaultBranch`, then `main` or `master`),
//! unless `block_branches` names other patterns. On any other base the red run is a warning naming
//! it and the land proceeds, without filing the blocking fix ticket or consulting the open
//! `blocks-lands` tickets. When no default branch can be detected every base blocks (fail closed).

// frob:ticket 01M4CTDWJRKBC64EBQPGHMWDGG
use std::collections::HashMap;
use std::fmt::Debug;
use std::path::Path;
use std::sync::{Arc, Mutex};

use frob_ledger::Ledger;
use frob_ledger::index::ListFilter;
use frob_ledger::model::{Category, TicketType};
use frob_ledger::ops::NewTicket;
use frob_release::ci::{CiState, check_tip, list_runs};
use frob_release::culprit::{BLOCKS_LANDS_LABEL, Commit, Culprit, RunRecord, find_culprit};
use gob_config::ConfigTable;
use gob_exec::Program;
use gob_git::Repo;

use crate::error::{LandError, needs_action};
use crate::git::git;

/// Stable code of the refusal when a required base CI check failed.
pub const CODE_BASE_RED: &str = "E-LAND-BASE-RED";

/// Stable code of the refusal when base CI is unreadable and `block_on_unknown_ci` is set.
pub const CODE_BASE_UNKNOWN: &str = "E-LAND-BASE-CI-UNKNOWN";

/// Stable code of the refusal when base CI jobs never started (infrastructure) and `block_on_unknown_ci` is set.
pub const CODE_BASE_INFRA: &str = "E-LAND-BASE-CI-INFRA";

/// The `[land]` table: which base CI checks gate a land and what an unreadable state does.
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "land")]
pub struct LandConfig {
    /// Refuse a land whose base tip has a failing required CI check; false turns the whole gate off.
    #[config(default = true, enforcement)]
    pub require_base_green: bool,
    /// Check-name patterns (`*` wildcard, case-insensitive) that count toward the gate; empty means every check.
    #[config(default = Vec::<String>::new(), enforcement)]
    pub ci_required: Vec<String>,
    /// Check-name patterns that never block a land (publish and release jobs by default, which test no code).
    #[config(default = vec!["*publish*".to_owned(), "*release*".to_owned()], enforcement)]
    pub ci_ignore: Vec<String>,
    /// When base CI cannot be read: false reports it as Unresolved and lands anyway, true refuses.
    #[config(default = false, enforcement)]
    pub block_on_unknown_ci: bool,
    // frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
    /// Base-branch patterns (`*` wildcard, case-insensitive) on which a red base CI refuses a land; empty means the detected default branch. Any other base only warns.
    #[config(default = Vec::<String>::new(), enforcement)]
    pub block_branches: Vec<String>,
    // frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
    /// Land ready tickets as batches on the merge train; false makes `land --train` land one ticket at a time.
    #[config(default = true, enforcement)]
    pub train: bool,
    /// The most tickets one train batch may hold.
    #[config(default = 8_u32, enforcement)]
    pub train_max: u32,
}

/// Reads the CI state of one commit; injectable so tests never use the network.
pub trait CiReader: Send + Sync + Debug {
    /// The CI verdict of `sha` for the repository `repo` (`cwd` is a checkout of it).
    fn read(&self, repo: &Repo, cwd: &Path, sha: &str) -> CiState;

    /// The latest workflow runs of `branch`, newest first, for culprit finding; `None` when they cannot be read.
    fn runs(&self, _repo: &Repo, _cwd: &Path, _branch: &str) -> Option<Vec<RunRecord>> {
        None
    }
}

/// The production reader: the GitHub CLI against origin.
#[derive(Debug, Clone, Copy, Default)]
pub struct GhCli;

impl CiReader for GhCli {
    fn read(&self, repo: &Repo, cwd: &Path, sha: &str) -> CiState {
        check_tip(
            repo.runner(),
            &Program::Tool {
                name: "gh".to_owned(),
            },
            cwd,
            repo.remote_url("origin").as_deref(),
            sha,
        )
    }

    fn runs(&self, repo: &Repo, cwd: &Path, branch: &str) -> Option<Vec<RunRecord>> {
        match list_runs(
            repo.runner(),
            &Self::gh(),
            cwd,
            repo.remote_url("origin").as_deref(),
            branch,
        ) {
            Ok(runs) => Some(runs),
            Err(u) => {
                tracing::warn!(reason = %u.reason, "workflow runs unreadable; no culprit finding");
                None
            }
        }
    }
}

impl GhCli {
    fn gh() -> Program {
        Program::Tool {
            name: "gh".to_owned(),
        }
    }
}

/// A [`CiReader`] that asks its inner reader once per commit until [`reset`](Self::reset).
///
/// The train driver loads every queued member in a round against the same base tip; this makes that
/// one `gh` read per round instead of one per member (the enqueue read stays as the early refusal).
#[derive(Debug)]
pub struct CachedCi {
    inner: Option<Arc<dyn CiReader>>,
    seen: Mutex<HashMap<String, CiState>>,
}

impl CachedCi {
    /// A cache over `inner` (the GitHub CLI when `None`).
    #[must_use]
    pub fn new(inner: Option<Arc<dyn CiReader>>) -> Self {
        Self {
            inner,
            seen: Mutex::new(HashMap::new()),
        }
    }

    /// Forget every cached state (call at the start of a round).
    pub fn reset(&self) {
        self.seen
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
    }

    fn reader(&self) -> &dyn CiReader {
        self.inner.as_deref().unwrap_or(&GhCli)
    }
}

impl CiReader for CachedCi {
    fn read(&self, repo: &Repo, cwd: &Path, sha: &str) -> CiState {
        if let Some(state) = self
            .seen
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(sha)
        {
            tracing::debug!(sha, "base CI state reused within the round");
            return state.clone();
        }
        let state = self.reader().read(repo, cwd, sha);
        tracing::info!(sha, "base CI read for the round");
        self.seen
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(sha.to_owned(), state.clone());
        state
    }

    fn runs(&self, repo: &Repo, cwd: &Path, branch: &str) -> Option<Vec<RunRecord>> {
        self.reader().runs(repo, cwd, branch)
    }
}

/// What the gate decided when it did not refuse.
#[derive(Debug, Default)]
pub(crate) struct Gate {
    /// Notices for the land result.
    pub warnings: Vec<String>,
    /// The audit note to record on the ticket when the gate was overridden.
    pub override_note: Option<String>,
    /// True when a counted check was red and the land went ahead anyway (override); the fix ticket is still owed.
    pub red_overridden: bool,
}

impl LandConfig {
    /// True when a check called `name` counts toward the gate.
    // frob:ticket 01M97P02CD0NJPZ753SK5S56JA
    fn counts(&self, name: &str) -> bool {
        let wanted = self.ci_required.is_empty()
            || self
                .ci_required
                .iter()
                .any(|p| gob_text::wildcard_match_ci(p, name));
        wanted
            && !self
                .ci_ignore
                .iter()
                .any(|p| gob_text::wildcard_match_ci(p, name))
    }
}

/// Which bases a red CI refuses on: the `[land] block_branches` patterns, else the detected default branch.
// frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
#[derive(Debug, Clone)]
pub(crate) enum Blocking {
    /// The configured `block_branches` patterns.
    Configured(Vec<String>),
    /// The repository's detected default branch.
    Default(String),
    /// No default branch could be detected: every base blocks (fail closed).
    Undetected,
}

impl Blocking {
    /// The blocking set for `cfg` in `wt`.
    pub(crate) fn of(cfg: &LandConfig, wt: &Repo) -> Self {
        if !cfg.block_branches.is_empty() {
            return Self::Configured(cfg.block_branches.clone());
        }
        if let Some(b) = wt.default_branch() {
            Self::Default(b)
        } else {
            tracing::warn!(
                "no default branch detected; a red base CI blocks every base (fail closed)"
            );
            Self::Undetected
        }
    }

    /// True when a red base CI on `base` refuses a land.
    fn blocks(&self, base: &str) -> bool {
        match self {
            Self::Configured(ps) => ps.iter().any(|p| gob_text::wildcard_match_ci(p, base)),
            Self::Default(b) => b == base,
            Self::Undetected => true,
        }
    }

    /// The blocked branches, as a warning names them.
    fn describe(&self) -> String {
        match self {
            Self::Configured(ps) => format!(
                "only bases matching `[land] block_branches` ({}) refuse",
                ps.join(", ")
            ),
            Self::Default(b) => {
                format!("only the default branch `{b}` refuses (`[land] block_branches` overrides)")
            }
            Self::Undetected => "every base refuses".to_owned(),
        }
    }
}

/// The remedy of a red-base refusal on `base`: why the gate exists, then the next commands, the override last.
///
/// `fix` is the fix-forward ticket when one is known (the culprit's fix ticket or an open blocker).
// frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
fn red_hint(base: &str, fix: Option<&str>) -> String {
    let why = format!(
        "`{base}` is red, so landing more work on it would hide which change broke it; fix forward first, or land on a separate branch."
    );
    let next = match fix {
        Some(handle) => format!(
            "Next: run `frob ticket show {handle}` to see the culprit and its fix-forward ticket; land the fix for {handle} (it may land while the base is red), or keep working on a separate branch with `frob work <ticket>` and run `frob land` again once {handle} is closed and CI is green."
        ),
        None => "Next: keep working on a separate branch with `frob work <ticket>` (file one with `frob ticket new`) and run `frob land` again once the fix-forward ticket is green; a job that tests no code belongs in `[land] ci_ignore`.".to_owned(),
    };
    format!("{why} {next} Last resort: rerun with `--override-base-ci --reason <text>`.")
}

// frob:ticket 01M9TY88AM57NQMH2P8MKPF1NF
/// Report jobs that never started as Unresolved, or refuse with [`CODE_BASE_INFRA`] when `blocks`.
fn note_unstarted(
    gate: &mut Gate,
    short: &str,
    unstarted: &[frob_release::ci::CiFailure],
    blocks: bool,
) -> Result<(), LandError> {
    if unstarted.is_empty() {
        return Ok(());
    }
    let msg = format!(
        "base CI at {short} has jobs that never started (runner shutdown or cancelled before start): {}",
        join(unstarted.iter().map(|f| &f.name))
    );
    if blocks {
        return Err(needs_action(
            CODE_BASE_INFRA,
            msg,
            "rerun the base CI jobs, set `[land] block_on_unknown_ci = false`, or rerun with `--override-base-ci --reason <text>`",
        ));
    }
    gate.warnings.push(format!("Unresolved: {msg}"));
    Ok(())
}

/// Judge the `counted` failing checks of a red base: a warning off the blocked branches, an audited override, or [`CODE_BASE_RED`].
// frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
fn judge_red(
    gate: &mut Gate,
    counted: &[frob_release::ci::CiFailure],
    (sha, base, blocking): (&str, &str, &Blocking),
    override_reason: Option<&str>,
) -> Result<(), LandError> {
    let short = &sha[..sha.len().min(12)];
    let named = counted
        .iter()
        .map(|f| {
            format!(
                "{} ({}){}",
                f.name,
                f.conclusion,
                f.url
                    .as_deref()
                    .map(|u| format!(" {u}"))
                    .unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    if !blocking.blocks(base) {
        tracing::warn!(sha = short, base, %named, "base CI red; not a blocked branch, land proceeds");
        gate.warnings.push(format!(
            "base CI at {short} on `{base}` is red (not refused: {}): {named}",
            blocking.describe()
        ));
    } else if let Some(reason) = override_reason {
        tracing::warn!(sha = short, %named, reason, "base CI red; land overridden");
        gate.warnings.push(format!(
            "base CI at {short} is red but the land was overridden: {named}"
        ));
        gate.red_overridden = true;
        let failing = counted
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        gate.override_note = Some(format!(
            "land overrode a red base CI (base sha {sha}; failing checks: {failing}; {named}): {reason}"
        ));
    } else {
        tracing::warn!(sha = short, %named, "base CI red; land refused");
        return Err(needs_action(
            CODE_BASE_RED,
            format!("the latest CI run on the base `{base}` at {short} is red: {named}"),
            red_hint(base, None),
        ));
    }
    Ok(())
}

/// Judge `state` of `sha` on `base` under `cfg`; `override_reason` lets a red or unreadable base through, audited.
///
/// A red base outside `block_branches` is a warning naming the run, never a refusal.
// frob:ticket 01M9TY88AM57NQMH2P8MKPF1NF
// frob:ticket 01MA4SS9KKTJJRGANH0HB7QZ0G
// frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
pub(crate) fn judge(
    cfg: &LandConfig,
    state: CiState,
    (sha, base, blocking): (&str, &str, &Blocking),
    override_reason: Option<&str>,
) -> Result<Gate, LandError> {
    let mut gate = Gate::default();
    let short = &sha[..sha.len().min(12)];
    match state {
        CiState::Green { checks } => {
            tracing::info!(sha = short, checks, "base CI green");
        }
        CiState::Pending { running } => {
            let relevant: Vec<&String> = running.iter().filter(|n| cfg.counts(n)).collect();
            if !relevant.is_empty() {
                gate.warnings.push(format!(
                    "base CI at {short} has not finished: {}",
                    join(relevant)
                ));
            }
        }
        CiState::Red { failures } => {
            // A cancelled run (superseded by a newer push) is neither a pass nor a failure.
            let (cancelled, failures): (Vec<_>, Vec<_>) = failures
                .into_iter()
                .partition(|f| f.conclusion.eq_ignore_ascii_case("cancelled"));
            if !cancelled.is_empty() {
                tracing::info!(sha = short, "base CI has cancelled checks; not red");
                gate.warnings.push(format!(
                    "base CI at {short} has cancelled checks (not counted as red): {}",
                    join(cancelled.iter().map(|f| &f.name))
                ));
            }
            let (counted, ignored): (Vec<_>, Vec<_>) =
                failures.into_iter().partition(|f| cfg.counts(&f.name));
            // A job no runner acquired is infrastructure, not a verdict on the code.
            let (unstarted, counted): (Vec<_>, Vec<_>) = counted
                .into_iter()
                .partition(|f| f.conclusion == frob_release::ci::UNSTARTED);
            let blocks = cfg.block_on_unknown_ci && override_reason.is_none() && counted.is_empty();
            note_unstarted(&mut gate, short, &unstarted, blocks)?;
            if !ignored.is_empty() {
                gate.warnings.push(format!(
                    "base CI at {short} has failing checks that do not gate a land: {}",
                    join(ignored.iter().map(|f| &f.name))
                ));
            }
            if !counted.is_empty() {
                judge_red(&mut gate, &counted, (sha, base, blocking), override_reason)?;
            }
        }
        CiState::Unknown(u) => {
            let msg = format!(
                "base CI at {short} could not be read: {} ({})",
                u.reason, u.remedy
            );
            if cfg.block_on_unknown_ci && override_reason.is_none() {
                return Err(needs_action(
                    CODE_BASE_UNKNOWN,
                    msg,
                    "make CI readable (`gh auth login`, network, origin), set `[land] block_on_unknown_ci = false`, or rerun with `--override-base-ci --reason <text>`",
                ));
            }
            tracing::warn!(sha = short, reason = %u.reason, "base CI unreadable; Unresolved");
            gate.warnings.push(format!("Unresolved: {msg}"));
            if cfg.block_on_unknown_ci {
                gate.override_note = override_reason
                    .map(|r| format!("land overrode an unreadable base CI (base sha {sha}; failing checks: unknown, CI could not be read): {r}"));
            }
        }
    }
    Ok(gate)
}

/// Names joined for a message.
fn join<'a>(names: impl IntoIterator<Item = &'a String>) -> String {
    names
        .into_iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The first-parent history of `base`, newest first, as culprit finding wants it.
fn history(wt: &Repo, cwd: &Path, base: &str) -> Vec<Commit> {
    let range = format!("refs/heads/{base}");
    let run = git(
        wt,
        cwd,
        &[
            "log",
            "--first-parent",
            "-n",
            "200",
            "--format=%H%x09%s",
            &range,
        ],
    );
    let Ok(run) = run else {
        return Vec::new();
    };
    run.stdout
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(sha, subject)| Commit {
            sha: sha.to_owned(),
            subject: subject.to_owned(),
        })
        .collect()
}

/// A blocking fix ticket as the refusal names it: its handle and the finding its title states.
// frob:ticket 01M9PBFK63RWW952WRJWFEX3RV
fn blocker_line(handle: &str, title: &str) -> String {
    let title = title.trim();
    if title.is_empty() {
        handle.to_owned()
    } else {
        format!("{handle} ({title})")
    }
}

/// The handle at the front of a [`blocker_line`].
fn ledger_handle(line: &str) -> &str {
    line.split_once(' ').map_or(line, |(h, _)| h)
}

/// Open tickets that block lands (carry [`BLOCKS_LANDS_LABEL`]) other than the one landing, each with its title.
// frob:ticket 01M9PBFK63RWW952WRJWFEX3RV
fn open_blockers(ledger: &Ledger, landing: &str) -> Vec<String> {
    let filter = ListFilter {
        label: Some(BLOCKS_LANDS_LABEL.to_owned()),
        ..ListFilter::default()
    };
    match ledger.list(&filter) {
        Ok(all) => all
            .into_iter()
            .filter(|t| t.category != Category::Done && t.handle != landing)
            .map(|t| blocker_line(&t.handle, &t.title))
            .collect(),
        Err(e) => {
            tracing::warn!(error = %e, "blocking tickets unreadable; not gating on them");
            Vec::new()
        }
    }
}

// frob:ticket 01M4GWS3GBJTFXFEGSNFB7J4FQ
// frob:ticket 01M7AV6DA56YMV88HFEMM9Z56N
// frob:ticket 01MB79KA3WANBYJYTD2G6TADQ0
/// File the blocking fix ticket for a red base (idempotent on the first-red sha) and name its culprit range.
///
/// Returns the ticket handle and the land commits since the last green run; any failure to read runs,
/// find the range or file the ticket yields `None`. Independent of whether the land is overridden.
fn file_fix_ticket(
    reader: &dyn CiReader,
    (wt, cwd, base): (&Repo, &Path, &str),
    ledger: &Ledger,
) -> Option<(String, String)> {
    let runs = reader.runs(wt, cwd, base)?;
    let culprit = match find_culprit(&runs, &history(wt, cwd, base)) {
        Ok(c) => c,
        Err(e) => {
            tracing::info!(error = %e, "no culprit range named");
            return None;
        }
    };
    let lands = lands_summary(&culprit);
    let handle = file_culprit_ticket(ledger, &culprit)?;
    Some((handle, lands))
}

// frob:ticket 01MB79KA3WANBYJYTD2G6TADQ0
/// The culprit's land commits as `sha subject` entries joined by `; `.
fn lands_summary(culprit: &Culprit) -> String {
    culprit
        .lands
        .iter()
        .map(|c| format!("{} {}", &c.sha[..c.sha.len().min(9)], c.subject))
        .collect::<Vec<_>>()
        .join("; ")
}

// frob:ticket 01MB79KA3WANBYJYTD2G6TADQ0
/// File the fix ticket for `culprit` and return its handle; `None` when it could not be filed.
fn file_culprit_ticket(ledger: &Ledger, culprit: &Culprit) -> Option<String> {
    let mut req = NewTicket::new(culprit.fix.title.clone(), TicketType::Bug);
    req.body.clone_from(&culprit.fix.body);
    req.labels.clone_from(&culprit.fix.labels);
    req.idempotency_key = Some(culprit.fix.idempotency_key.clone());
    req.priority = frob_ledger::model::Priority::High;
    match ledger.new_ticket(req) {
        Ok(applied) => {
            tracing::info!(handle = %applied.handle, already = applied.already, "fix ticket for the red base");
            Some(applied.handle.clone())
        }
        Err(e) => {
            tracing::warn!(error = %e, "fix ticket not filed");
            None
        }
    }
}

// frob:ticket 01M4GWS3GBJTFXFEGSNFB7J4FQ
// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// Add the culprit range to a red-base refusal after filing the blocking fix ticket.
///
/// Any failure to read runs, find the range or file the ticket leaves the refusal as it was.
fn with_culprit(
    err: LandError,
    reader: &dyn CiReader,
    ctx: (&Repo, &Path, &str),
    ledger: &Ledger,
) -> LandError {
    let Some(refusal) = err.refusal() else {
        return err;
    };
    let Some((handle, lands)) = file_fix_ticket(reader, ctx, ledger) else {
        return err;
    };
    culprit_refusal(ctx.2, &refusal.message, &handle, &lands)
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// The red-base refusal naming the culprit land commits and the blocking fix ticket.
fn culprit_refusal(base: &str, refusal: &str, handle: &str, lands: &str) -> LandError {
    let message = format!(
        "{refusal}; land commits since the last green run: {}; fix ticket {handle} blocks lands until it closes",
        if lands.is_empty() { "none" } else { lands }
    );
    needs_action(CODE_BASE_RED, message, red_hint(base, Some(handle)))
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
/// Read the `[land]` table from the committed `frob.toml` of `base`; defaults when the file is absent.
///
/// # Errors
///
/// `E-CONFIG` when the file is not UTF-8 or the table is invalid; git read failures.
pub(crate) fn read_config(wt: &Repo, base: &str) -> Result<LandConfig, LandError> {
    let base_ref = format!("refs/heads/{base}");
    let text = match wt.read_blob_at_capped(&base_ref, "frob.toml", gob_fs::MAX_CONFIG_BYTES)? {
        Some(bytes) => String::from_utf8(bytes)
            .map_err(|e| LandError::Config(format!("{base}:frob.toml is not UTF-8: {e}")))?,
        None => String::new(),
    };
    let cfg = gob_config::load_str::<LandConfig>(&text, Path::new("frob.toml"))
        .map_err(|e| LandError::Config(format!("{base}:frob.toml: {e}")))?
        .value;
    Ok(cfg)
}

/// Run the gate for `base`: read the config from the committed base, the CI of its pushed tip, and judge.
///
/// `landing` is the handle of the ticket being landed: an open `blocks-lands` ticket other than it
/// blocks the land (the fix ticket itself may land).
pub(crate) fn gate(
    wt: &Repo,
    cwd: &Path,
    base: &str,
    reader: Option<&dyn CiReader>,
    override_reason: Option<&str>,
    (ledger, landing): (&Ledger, &str),
) -> Result<Gate, LandError> {
    let cfg = read_config(wt, base)?;
    if !cfg.require_base_green {
        tracing::info!("base CI gate off ([land] require_base_green = false)");
        return Ok(Gate::default());
    }
    let blocking = admit_blockers(&cfg, wt, base, (ledger, landing), override_reason)?;
    judge_tip(
        &cfg,
        &blocking,
        (wt, cwd, base),
        reader,
        override_reason,
        ledger,
    )
}

/// The blocking setting of `base`, or the refusal when an open `blocks-lands` ticket other than
/// `landing` blocks lands there and no override reason was given.
fn admit_blockers(
    cfg: &LandConfig,
    wt: &Repo,
    base: &str,
    (ledger, landing): (&Ledger, &str),
    override_reason: Option<&str>,
) -> Result<Blocking, LandError> {
    let blocking = Blocking::of(cfg, wt);
    let blockers = if blocking.blocks(base) {
        open_blockers(ledger, landing)
    } else {
        Vec::new()
    };
    if !blockers.is_empty() && override_reason.is_none() {
        let named = blockers.join(", ");
        tracing::warn!(%named, "lands blocked by an open fix ticket");
        let first = ledger_handle(&blockers[0]);
        return Err(needs_action(
            CODE_BASE_RED,
            format!("lands on `{base}` are blocked until the fix ticket closes: {named}"),
            red_hint(base, Some(first)),
        ));
    }
    Ok(blocking)
}

/// Read the CI of the pushed tip of `base` (`ctx` is the worktree, its directory and the base)
/// and judge it; a red base names the culprit range, and an overridden red base still files
/// the fix ticket.
fn judge_tip(
    cfg: &LandConfig,
    blocking: &Blocking,
    ctx: (&Repo, &Path, &str),
    reader: Option<&dyn CiReader>,
    override_reason: Option<&str>,
    ledger: &Ledger,
) -> Result<Gate, LandError> {
    let (wt, cwd, base) = ctx;
    let sha = wt
        .rev_parse(&format!("refs/remotes/origin/{base}"))
        .or_else(|_| wt.rev_parse(&format!("refs/heads/{base}")))?
        .to_string();
    let default_reader = GhCli;
    let reader: &dyn CiReader = reader.unwrap_or(&default_reader);
    let state = reader.read(wt, cwd, &sha);
    match judge(cfg, state, (&sha, base, blocking), override_reason) {
        Err(e) if e.refusal().is_some_and(|r| r.code == CODE_BASE_RED) => {
            Err(with_culprit(e, reader, ctx, ledger))
        }
        Ok(mut gate) if gate.red_overridden => {
            // An override lets this land through but must not hide the red base: still file the fix ticket.
            if let Some((handle, _)) = file_fix_ticket(reader, ctx, ledger) {
                tracing::warn!(%handle, "overridden land still filed the fix ticket");
                gate.warnings
                    .push(format!("fix ticket {handle} filed for the red base"));
            } else {
                tracing::info!("overridden land: no fix ticket filed");
            }
            Ok(gate)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use frob_release::ci::{CiFailure, CiUnknown};

    fn cfg() -> LandConfig {
        gob_config::load_str::<LandConfig>("", Path::new("frob.toml"))
            .expect("defaults")
            .value
    }

    fn blocks_main() -> Blocking {
        Blocking::Default("main".to_owned())
    }

    fn fail(name: &str) -> CiFailure {
        CiFailure {
            name: name.to_owned(),
            conclusion: "failure".to_owned(),
            url: Some(format!("https://example.test/run/{name}")),
        }
    }

    // frob:ticket 01M97P02CD0NJPZ753SK5S56JA
    // frob:tests crates/frob-land/src/base_ci.rs::LandConfig.counts
    #[test]
    fn wildcards_match_case_insensitively() {
        assert!(gob_text::wildcard_match_ci("*publish*", "dev-Publish"));
        assert!(gob_text::wildcard_match_ci(
            "rust (*)",
            "rust (windows-latest)"
        ));
        assert!(gob_text::wildcard_match_ci("exact", "EXACT"));
        assert!(!gob_text::wildcard_match_ci("exact", "exact2"));
        assert!(!gob_text::wildcard_match_ci(
            "*publish*",
            "rust (windows-latest)"
        ));
        assert!(gob_text::wildcard_match_ci("a*b*c", "aXbYc"));
        assert!(!gob_text::wildcard_match_ci("a*b*c", "aXcYb"));
    }

    // frob:ticket 01M9PBFK63RWW952WRJWFEX3RV
    // frob:tests crates/frob-land/src/base_ci.rs::blocker_line
    #[test]
    fn a_blocker_is_named_with_the_finding_its_title_states() {
        assert_eq!(
            blocker_line("~ABC1234", "CI red: rust (windows-latest)"),
            "~ABC1234 (CI red: rust (windows-latest))"
        );
        assert_eq!(blocker_line("~ABC1234", "  "), "~ABC1234");
    }

    // frob:ticket 01M9TY88AM57NQMH2P8MKPF1NF
    // frob:tests crates/frob-land/src/base_ci.rs::judge
    #[test]
    fn an_unstarted_job_is_infrastructure_not_base_red() {
        let mut c = fail("rust (linux)");
        c.conclusion = frob_release::ci::UNSTARTED.to_owned();
        let red = CiState::Red { failures: vec![c] };
        let gate = judge(
            &cfg(),
            red.clone(),
            ("abcdef0123456789", "main", &blocks_main()),
            None,
        )
        .expect("not refused");
        assert!(gate.warnings.iter().any(|w| w.contains("Unresolved")));
        let mut strict = cfg();
        strict.block_on_unknown_ci = true;
        let e = judge(
            &strict,
            red,
            ("abcdef0123456789", "main", &blocks_main()),
            None,
        )
        .expect_err("refused");
        assert_eq!(e.refusal().expect("refusal").code, CODE_BASE_INFRA);
    }

    // frob:tests crates/frob-land/src/base_ci.rs::judge
    #[test]
    fn a_cancelled_run_is_not_red() {
        let mut c = fail("rust (linux)");
        c.conclusion = "cancelled".to_owned();
        let red = CiState::Red { failures: vec![c] };
        let gate = judge(
            &cfg(),
            red,
            ("abcdef0123456789", "main", &blocks_main()),
            None,
        )
        .expect("not refused");
        assert!(gate.warnings.iter().any(|w| w.contains("cancelled")));
    }

    // frob:tests crates/frob-land/src/base_ci.rs::judge
    #[test]
    fn a_failing_code_job_refuses_naming_the_run_url() {
        let red = CiState::Red {
            failures: vec![fail("rust (windows-latest)")],
        };
        let e = judge(
            &cfg(),
            red,
            ("abcdef0123456789", "main", &blocks_main()),
            None,
        )
        .expect_err("refused");
        let r = e.refusal().expect("refusal");
        assert_eq!(r.code, CODE_BASE_RED);
        assert!(
            r.message
                .contains("https://example.test/run/rust (windows-latest)")
        );
    }

    // frob:tests crates/frob-land/src/base_ci.rs::judge
    #[test]
    fn a_publish_only_failure_does_not_block() {
        let red = CiState::Red {
            failures: vec![fail("dev-publish")],
        };
        let g = judge(
            &cfg(),
            red,
            ("abcdef0123456789", "main", &blocks_main()),
            None,
        )
        .expect("not blocked");
        assert!(
            g.warnings.iter().any(|w| w.contains("dev-publish")),
            "{:?}",
            g.warnings
        );
    }

    // frob:tests crates/frob-land/src/base_ci.rs::judge
    #[test]
    fn a_required_list_narrows_the_gate_to_the_named_jobs() {
        let mut c = cfg();
        c.ci_required = vec!["rust *".to_owned()];
        let lint = CiState::Red {
            failures: vec![fail("docs")],
        };
        assert!(judge(&c, lint, ("abcdef0123456789", "main", &blocks_main()), None).is_ok());
        let rust = CiState::Red {
            failures: vec![fail("rust (linux)")],
        };
        assert!(judge(&c, rust, ("abcdef0123456789", "main", &blocks_main()), None).is_err());
    }

    // frob:tests crates/frob-land/src/base_ci.rs::judge
    #[test]
    fn unknown_is_unresolved_by_default_and_refuses_when_configured() {
        let unknown = || {
            CiState::Unknown(CiUnknown {
                reason: "gh missing".to_owned(),
                remedy: "install gh".to_owned(),
            })
        };
        let g = judge(
            &cfg(),
            unknown(),
            ("abcdef0123456789", "main", &blocks_main()),
            None,
        )
        .expect("proceeds");
        assert!(g.warnings[0].starts_with("Unresolved:"), "{:?}", g.warnings);
        let mut strict = cfg();
        strict.block_on_unknown_ci = true;
        let e = judge(
            &strict,
            unknown(),
            ("abcdef0123456789", "main", &blocks_main()),
            None,
        )
        .expect_err("blocked");
        assert_eq!(e.refusal().expect("refusal").code, CODE_BASE_UNKNOWN);
    }

    // frob:tests crates/frob-land/src/base_ci.rs::judge
    #[test]
    fn an_override_lets_a_red_base_through_with_an_audit_note() {
        let red = CiState::Red {
            failures: vec![fail("rust (windows-latest)")],
        };
        let g = judge(
            &cfg(),
            red,
            ("abcdef0123456789", "main", &blocks_main()),
            Some("hotfix"),
        )
        .expect("overridden");
        let note = g.override_note.expect("note");
        assert!(note.contains("hotfix"));
        assert!(note.contains("base sha abcdef0123456789;"), "{note}");
        assert!(
            note.contains("failing checks: rust (windows-latest);"),
            "{note}"
        );
    }

    // frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
    // frob:tests crates/frob-land/src/base_ci.rs::judge
    #[test]
    fn a_red_base_off_the_default_branch_warns_naming_the_run_and_the_default() {
        let red = CiState::Red {
            failures: vec![fail("rust (linux)")],
        };
        let g = judge(
            &cfg(),
            red,
            ("abcdef0123456789", "work", &blocks_main()),
            None,
        )
        .expect("a warning, not a refusal");
        let w = g.warnings.join("\n");
        assert!(w.contains("https://example.test/run/rust (linux)"), "{w}");
        assert!(w.contains("default branch `main`"), "{w}");
        assert!(!g.red_overridden && g.override_note.is_none());
    }

    // frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
    // frob:tests crates/frob-land/src/base_ci.rs::Blocking.blocks
    #[test]
    fn configured_block_branches_are_globs_and_undetected_fails_closed() {
        let b = Blocking::Configured(vec!["release/*".to_owned(), "trunk".to_owned()]);
        assert!(b.blocks("release/1.2"));
        assert!(b.blocks("trunk"));
        assert!(!b.blocks("work"));
        assert!(!blocks_main().blocks("master"));
        assert!(Blocking::Undetected.blocks("anything"));
    }

    // frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
    // frob:tests crates/frob-land/src/base_ci.rs::red_hint
    #[test]
    fn the_red_base_hint_says_why_then_the_next_commands_with_the_override_last() {
        let red = CiState::Red {
            failures: vec![fail("rust (linux)")],
        };
        let e = judge(
            &cfg(),
            red,
            ("abcdef0123456789", "main", &blocks_main()),
            None,
        )
        .expect_err("refused on the default branch");
        let hint = e.refusal().and_then(|r| r.remedy.clone()).expect("hint");
        assert!(
            hint.contains(
                "`main` is red, so landing more work on it would hide which change broke it"
            ),
            "{hint}"
        );
        assert!(hint.contains("`frob work <ticket>`"), "{hint}");
        assert!(
            hint.ends_with("rerun with `--override-base-ci --reason <text>`."),
            "{hint}"
        );
        let culprit = red_hint("main", Some("~ABC1234"));
        assert!(culprit.contains("`frob ticket show ~ABC1234`"), "{culprit}");
        assert!(
            culprit.ends_with("`--override-base-ci --reason <text>`."),
            "{culprit}"
        );
    }
}

#[cfg(test)]
mod cached_ci_tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[derive(Debug, Default)]
    struct Counting(AtomicU32);

    impl CiReader for Counting {
        fn read(&self, _repo: &Repo, _cwd: &Path, _sha: &str) -> CiState {
            self.0.fetch_add(1, Ordering::SeqCst);
            CiState::Green { checks: 1 }
        }
    }

    // frob:tests crates/frob-land/src/base_ci.rs::CachedCi
    #[test]
    fn one_read_per_sha_until_reset() {
        let dir = tempfile::tempdir().unwrap();
        let repo = Repo::init(dir.path()).expect("init");
        let inner = Arc::new(Counting::default());
        let cache = CachedCi::new(Some(inner.clone()));
        for _ in 0..3 {
            cache.read(&repo, dir.path(), "abc");
        }
        assert_eq!(inner.0.load(Ordering::SeqCst), 1);
        cache.read(&repo, dir.path(), "def");
        assert_eq!(inner.0.load(Ordering::SeqCst), 2);
        cache.reset();
        cache.read(&repo, dir.path(), "abc");
        assert_eq!(inner.0.load(Ordering::SeqCst), 3);
    }
}
