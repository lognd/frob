//! The `remote refresh` verb: probe the configured remote for freshness and report the cached answer (`distributed-tickets.md` section 5).
//!
//! After a healthy probe the verb fetches only the changed refs (base and ledger branch), unions
//! the ledger into the local ref by plumbing, publishes it with a server-side compare-and-swap and
//! fast-forwards the base when that is safe (`distributed-tickets.md` sections 3.2, 4.6, 5.1).
//! `remote status` reads the cache and never touches the network.

// frob:ticket 01M5CW046DKVK5QSJR8TMEN0F2
// frob:ticket 01M5CW049SPSRGGP5ENQD7BPB3
// frob:ticket 01M5CW04D5QJCJ5S72V8PE22M6

use crate::pretty::PrettyExt;
use std::time::Duration;

use crate::freshness::{FreshState, Notice, Signals, Thresholds, assess};
use frob_ledger::Ledger;
use frob_ledger::objects::integrate::Integration;
use gob_git::{MergeOutcome, RemoteRun, Repo};

use frob_ledger::RefMode;
use frob_ledger::refresh::{
    ProbeClass, ProbeMode, ProbeOutcome, ProbeReport, RefreshLock, RefreshState, probe,
};
use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome as CliOutcome, Payload};
use gob_diagnostics::{Refusal, RefusalClass, RemedyCommand};
use schemars::JsonSchema;
use serde::Serialize;

use crate::config::FrobConfig;
use crate::workspace::{Located, config_refusal};

/// `refresh` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct RefreshArgs {
    #[arg(long, help = "Probe even inside the ttl or a failure backoff window")]
    force: bool,
    #[arg(
        long,
        help = "Start a detached refresh and return at once (used by git hooks)"
    )]
    background: bool,
}

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// Probe the remote for freshness (bounded, never prompts); `remote status` prints the cached one-line freshness.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "remote refresh",
    next = "remote status",
    topic = "menu",
    example = "remote refresh",
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct Refresh {
    force: bool,
    background: bool,
}

/// What `frob remote refresh` reports.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RefreshReport {
    /// The one-line freshness, e.g. `frob:ok` or `frob:2h-stale`.
    pub status: String,
    /// `ok`, `offline`, `timeout`, `auth`, `rate`, `no-base` or `unknown`; `local-only` without a remote.
    pub class: String,
    /// `probed`, `cached`, `busy`, `local-only`, `status`, `background` or `skipped`.
    pub outcome: String,
    /// Whether any remote ref moved since the previous probe.
    pub changed: bool,
    /// The remote consulted.
    pub remote: String,
    /// The base branch required on it.
    pub base: String,
    /// Problem text, empty when ok.
    pub detail: String,
    /// What happened to the ledger ref: `none`, `unchanged`, `created`, `fast-forward`, `merged` or `conflict`.
    pub ledger: String,
    /// Whether the ledger branch was published to the remote.
    pub pushed: bool,
    /// What happened to the local base: `none`, `up-to-date`, `fast-forwarded`, `ahead`, `diverged` (exit 1), `unrelated` (no shared history, report only) or `skipped-<why>`.
    pub base_sync: String,
    /// Paths the ledger union could not resolve.
    pub conflicts: Vec<String>,
    /// Tickets recorded as landed by a hosting-side merge during this sync, as `<handle> at <commit>`.
    pub host_lands: Vec<String>,
    // frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
    /// Tickets a host merge landed whose criteria need stronger evidence before they close, as `<handle> at <commit>: <which criteria need what>`.
    pub host_lands_open: Vec<String>,
    /// Done tickets whose land commit origin's base lacks, as `<handle> at <commit>`; repair each with `frob land --relaunch`.
    pub local_lands: Vec<String>,
    /// `N local lands not on origin; M claims evicted; K conflicts` when any is non-zero.
    pub divergence: Option<String>,
    /// Seconds since the last probe; `None` when never probed or local-only.
    pub age_secs: Option<i64>,
    /// How the cached view relates to the remote: `fresh`, `stale`, `degraded`, `unknown` or `local-only`.
    pub freshness: FreshState,
    /// Ranked `W-SYNC-*` / `E-SYNC-*` notices, highest first; also in the envelope warnings.
    pub notices: Vec<Notice>,
    /// `W-CLAIM-EVICTED` notices for claims of this clone that were evicted; also in the envelope warnings.
    pub claim_returns: Vec<String>,
}

/// Re-integrate attempts after a lost compare-and-swap, local or remote.
const SYNC_ATTEMPTS: usize = 3;

impl Command for Refresh {
    type Data = RefreshReport;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<RefreshArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<RefreshArgs>(m)?;
        Ok(Self {
            force: a.force,
            background: a.background,
        })
    }

    // frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6
    fn run(&self, ctx: &Context) -> CliOutcome<RefreshReport> {
        self.refresh(ctx)
            .map(|p| p.with_next(crate::next_steps::after_refresh()))
    }
}

impl Refresh {
    // frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
    /// The refresh itself (a detached start under `--background`), before its next step is named.
    fn refresh(&self, ctx: &Context) -> CliOutcome<RefreshReport> {
        let (repo, root) = Located::discover(&ctx.cwd).into_repo()?;
        let cfg = FrobConfig::load(&root).map_err(|e| config_refusal(&e))?;
        let now = ctx.clock.now().unix();
        let base = cfg.tickets.r#ref.clone();
        if self.background {
            return Ok(background(&repo, &root, &cfg, now, &ctx.env));
        }
        let ledger = cfg.ledger();
        let ledger_branch = (ledger.mode == RefMode::Orphan).then_some(ledger.branch.as_str());
        sweep_leftovers(&repo, &cfg, ctx);
        let mode = if self.force {
            ProbeMode::Force
        } else {
            ProbeMode::Explicit
        };
        let mut done = probe(&repo, &cfg.sync, &base, ledger_branch, now, mode).map_err(|e| {
            CliError::from(Refusal::new(
                "E-SYNC-PROBE",
                RefusalClass::DomainNegative,
                e.to_string(),
            ))
        })?;
        tracing::info!(outcome = ?done.outcome, class = ?done.state.class, "refresh");
        let mut out = finish(&done, now, cfg.sync.ttl_secs)?;
        if done.state.class == ProbeClass::Ok
            && !matches!(done.outcome, ProbeOutcome::Busy | ProbeOutcome::LocalOnly)
        {
            let ledger = Ledger::open(repo.clone(), ledger.clone(), ctx.clock.clone());
            let plan = SyncPlan {
                remote: &cfg.sync.remote,
                base: short(&base),
                ledger_branch: ledger_branch.map(short),
                fetch_timeout: Duration::from_millis(u64::from(cfg.sync.fetch_timeout_ms)),
                push_wip: cfg.sync.push_wip,
            };
            let synced = sync(&ledger, &plan, &mut out.data);
            let signals = Signals {
                diverged: out.data.base_sync == "diverged",
                ledger_conflict: synced.is_err() && !out.data.conflicts.is_empty(),
                base_blocked: out.data.base_sync == "skipped-local-changes",
            };
            // frob:ticket 01M713HQC2TF14B5F316HMYVT3
            persist_signals(&repo, &mut done.state, signals);
            synced?;
            if signals.diverged {
                return Err(diverged_refusal(&base, &cfg.sync.remote));
            }
        }
        let signals = Signals {
            diverged: done.state.diverged,
            ledger_conflict: done.state.ledger_conflict,
            base_blocked: done.state.base_blocked,
        };
        let has_remote = done.outcome != ProbeOutcome::LocalOnly;
        Ok(with_freshness(
            out,
            &done.state,
            has_remote,
            signals,
            now,
            &cfg.sync,
        ))
    }
}

/// Record the sync `signals` in the probe cache so claiming verbs see them; a failed write is logged only.
// frob:ticket 01M713HQC2TF14B5F316HMYVT3
fn persist_signals(repo: &Repo, state: &mut RefreshState, signals: Signals) {
    state.diverged = signals.diverged;
    state.ledger_conflict = signals.ledger_conflict;
    state.base_blocked = signals.base_blocked;
    if let Err(e) = state.save(repo.common_dir()) {
        tracing::warn!(error = %e, "could not persist sync signals");
    }
    tracing::debug!(?signals, "sync signals persisted");
}

/// `--background`: start a detached refresh and report it at once; never waits on the network.
fn background(
    repo: &Repo,
    root: &std::path::Path,
    cfg: &FrobConfig,
    now: i64,
    env: &gob_cli::Env,
) -> Payload<RefreshReport> {
    let state = RefreshState::load(repo.common_dir());
    let has_remote = repo.remote_url(&cfg.sync.remote).is_some();
    let started = has_remote
        && !frob_ledger::sync_policy::sync_disabled(|k| env.get(k))
        && std::env::current_exe().is_ok_and(|exe| {
            match frob_ledger::sync_policy::spawn_refresh(&exe, root) {
                Ok(pid) => {
                    tracing::info!(pid, "refresh --background started");
                    true
                }
                Err(e) => {
                    tracing::warn!(error = %e, "cannot start the background refresh");
                    false
                }
            }
        });
    let outcome = if started { "background" } else { "skipped" };
    let status = if has_remote {
        state.status_line(now, cfg.sync.ttl_secs)
    } else {
        "frob:local-only".to_owned()
    };
    render(report(&state, status, outcome, false))
}

/// Which remote and branches one sync touches.
struct SyncPlan<'a> {
    remote: &'a str,
    base: &'a str,
    ledger_branch: Option<&'a str>,
    /// Longest a fetch or push may run before it is killed (`[sync] fetch_timeout_ms`).
    fetch_timeout: Duration,
    /// Whether claimed ticket branches are pushed as WIP (`[sync] push_wip`).
    push_wip: bool,
}

/// `main` for both `main` and `refs/heads/main`.
fn short(name: &str) -> &str {
    name.strip_prefix("refs/heads/").unwrap_or(name)
}

/// The tracking ref a fetch of `branch` fills.
fn tracking(remote: &str, branch: &str) -> String {
    format!("refs/remotes/{remote}/{branch}")
}

/// The refspec that fetches only `branch` into its tracking ref.
fn refspec(remote: &str, branch: &str) -> String {
    format!("+refs/heads/{branch}:{}", tracking(remote, branch))
}

/// A retryable refusal.
fn retry(code: &str, msg: String) -> CliError {
    Refusal::new(code, RefusalClass::GuardRetryByWaiting, msg).into()
}

/// A git failure (spawn, ref, object) as an internal-looking domain refusal.
fn git_err(e: &impl std::fmt::Display) -> CliError {
    Refusal::new("E-SYNC-GIT", RefusalClass::DomainNegative, e.to_string()).into()
}

/// Map a failed fetch or push to the retryable refusal that names why.
fn run_refusal(what: &str, run: &RemoteRun, timeout: Duration) -> Option<CliError> {
    match run {
        RemoteRun::Done => None,
        RemoteRun::TimedOut => Some(retry(
            "W-SYNC-TIMEOUT",
            format!("{what} timed out after {}s", timeout.as_secs()),
        )),
        RemoteRun::Rejected(t) => Some(retry(
            "W-SYNC-RACE",
            format!(
                "{what} lost a race with another writer; run refresh again: {}",
                t.trim()
            ),
        )),
        RemoteRun::Failed { text, .. } => {
            let lower = text.to_lowercase();
            let code = if [
                "authentication",
                "permission denied",
                "could not read username",
            ]
            .iter()
            .any(|m| lower.contains(m))
            {
                "W-SYNC-AUTH"
            } else {
                "W-SYNC-OFFLINE"
            };
            Some(retry(code, format!("{what} failed: {}", text.trim())))
        }
    }
}

/// Fetch one branch; `Ok(false)` when the remote has no such branch.
fn fetch_branch(repo: &Repo, plan: &SyncPlan<'_>, branch: &str) -> Result<bool, CliError> {
    let run = repo
        .fetch_refs(
            plan.remote,
            &[refspec(plan.remote, branch)],
            plan.fetch_timeout,
        )
        .map_err(|e| git_err(&e))?;
    if let RemoteRun::Failed { text, .. } = &run
        && text.contains("couldn't find remote ref")
    {
        tracing::info!(branch, "remote has no such branch yet");
        return Ok(false);
    }
    match run_refusal(&format!("fetch of {branch}"), &run, plan.fetch_timeout) {
        Some(e) => Err(e),
        None => Ok(true),
    }
}

/// Fetch, integrate, publish and fast-forward, filling `rep`; a conflict is the only refusal that needs action.
// frob:ticket 01M5CW049SPSRGGP5ENQD7BPB3
fn sync(ledger: &Ledger, plan: &SyncPlan<'_>, rep: &mut RefreshReport) -> Result<(), CliError> {
    let Some(_lock) =
        RefreshLock::try_acquire(ledger.repo().common_dir()).map_err(|e| git_err(&e))?
    else {
        tracing::info!("another refresh holds the lock; sync skipped");
        return Ok(());
    };
    sync_locked(ledger, plan, rep)
}

/// The locked body of `sync`: fetch the base, sync the ledger branch, finish, and refuse on conflicts.
fn sync_locked(
    ledger: &Ledger,
    plan: &SyncPlan<'_>,
    rep: &mut RefreshReport,
) -> Result<(), CliError> {
    fetch_branch(ledger.repo(), plan, plan.base)?;
    let mut conflicts = Vec::new();
    if let Some(branch) = plan.ledger_branch {
        sync_ledger(ledger, plan, branch, rep, &mut conflicts)?;
    }
    finish_sync(ledger, plan, conflicts.len(), rep);
    observe_claims(ledger, plan, rep);
    if conflicts.is_empty() {
        return Ok(());
    }
    rep.conflicts = conflicts.iter().map(|(p, _)| p.clone()).collect();
    Err(conflict_refusal(&conflicts))
}

/// Feed claim activity observation from this sync; failures are logged, never refusals.
// frob:ticket 01M5DDB4ZTR3ZWPJNCMJHN764G
fn observe_claims(ledger: &Ledger, plan: &SyncPlan<'_>, rep: &mut RefreshReport) {
    let Some(root) = ledger.repo().work_dir() else {
        return;
    };
    let cfg = match FrobConfig::load(root) {
        Ok(c) => c,
        Err(e) => {
            tracing::warn!(remote = plan.remote, error = %e, "claim observation skipped: config");
            return;
        }
    };
    let clock = ledger.clock();
    let now = clock.now().unix();
    let store = match frob_lease::LeaseStore::open(ledger.repo(), cfg.lease.clone(), clock.clone())
    {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!(error = %e, "claim observation skipped: lease store");
            return;
        }
    };
    match frob_worktree::claim::republish_unpublished(ledger, &store) {
        Ok(n) if n > 0 => tracing::info!(published = n, "unpublished claims pushed during sync"),
        Ok(_) => {}
        Err(e) => tracing::warn!(error = %e, "claim republish failed"),
    }
    if let Err(e) = frob_worktree::claim_observe::observe_live_claims(ledger, &store, now) {
        tracing::warn!(error = %e, "claim observation failed");
    }
    // frob:ticket 01M5DFKY6K8AH7K75XGTQMVAVA
    match frob_worktree::claim_reclaim::holder_return_notices(ledger, &store) {
        Ok(n) => rep.claim_returns = n,
        Err(e) => tracing::warn!(error = %e, "holder return scan failed"),
    }
    complete_crashes(ledger, &cfg, &store);
    if plan.push_wip {
        push_claim_wip(ledger, &store);
    } else {
        tracing::debug!("[sync] push_wip is off; claim branches not pushed");
    }
}

/// Delete the `.removing` worktree leftovers of earlier lands; a failure is warned once with its OS error, never a refusal.
// frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
fn sweep_leftovers(repo: &Repo, cfg: &FrobConfig, ctx: &Context) {
    let ledger = Ledger::open(repo.clone(), cfg.ledger(), ctx.clock.clone());
    frob_worktree::gc::glue::sweep_leftovers(&ledger, &cfg.worktree);
}

/// Finish evictions that crashed between the claim delete and the ledger record; failures are logged, never refusals.
// frob:ticket 01M9PYCZRVS1VCQ543FPW1TY6K
fn complete_crashes(ledger: &Ledger, cfg: &FrobConfig, store: &frob_lease::LeaseStore) {
    let ws = frob_worktree::Workspace {
        ledger,
        leases: store,
        config: &cfg.worktree,
    };
    match ws.complete_crashed_evictions() {
        Ok(done) if !done.is_empty() => {
            tracing::info!(
                completed = done.len(),
                "crashed evictions completed during sync"
            );
        }
        Ok(_) => {}
        Err(e) => tracing::warn!(error = %e, "crashed eviction scan failed"),
    }
}

/// Push the claimed ticket branches as WIP; a failure is a logged warning, never a refusal.
// frob:ticket 01M7179W20SP4SF3GP0G32HAM7
fn push_claim_wip(ledger: &Ledger, store: &frob_lease::LeaseStore) {
    match frob_worktree::claim_wip::push_wip(ledger, store) {
        Ok(done) => {
            let pushed = done
                .iter()
                .filter(|(_, o)| *o == frob_worktree::claim_wip::WipOutcome::Pushed)
                .count();
            tracing::info!(claims = done.len(), pushed, "claim WIP push done");
        }
        Err(e) => tracing::warn!(error = %e, "claim WIP push failed"),
    }
}

/// Fast-forward the base, record host lands and report divergence into `rep` after the ledger sync.
fn finish_sync(ledger: &Ledger, plan: &SyncPlan<'_>, conflicts: usize, rep: &mut RefreshReport) {
    rep.base_sync = fast_forward_base(ledger.repo(), plan);
    record_host_lands(ledger, plan, rep);
    report_divergence(ledger, plan, conflicts, rep);
    tracing::info!(ledger = %rep.ledger, pushed = rep.pushed, base = %rep.base_sync, "refresh sync done");
}

/// Record host-side squash or rebase merges (which leave only a trailer) as lands in `rep`.
// frob:ticket 01M5CW0609NX9MJ45G2R4CQE0R
fn record_host_lands(ledger: &Ledger, plan: &SyncPlan<'_>, rep: &mut RefreshReport) {
    match frob_land::hostland::scan_host_lands(ledger, plan.base, &tracking(plan.remote, plan.base))
    {
        Ok(found) => {
            tracing::info!(
                closed = found.closed.len(),
                open = found.left_open.len(),
                "host lands recorded"
            );
            rep.host_lands = found
                .closed
                .iter()
                .map(|l| format!("{} at {}", l.handle, l.commit))
                .collect();
            rep.host_lands_open = found
                .left_open
                .iter()
                .map(|l| format!("{} at {}: {}", l.handle, l.commit, l.why))
                .collect();
        }
        Err(e) => tracing::warn!(error = %e, "host land detection failed"),
    }
}

/// The refusal for a local base that has diverged from the remote's (`distributed-tickets.md` section 5, exit 1).
fn diverged_refusal(base: &str, remote: &str) -> CliError {
    tracing::warn!(base, remote, "refresh refuses: base diverged");
    Refusal::new(
        "E-SYNC-DIVERGED",
        RefusalClass::DomainNegative,
        format!(
            "local {} has diverged from {remote}/{}",
            short(base),
            short(base)
        ),
    )
    .with_remedy("frob land --relaunch <ticket> merges the remote base into the kept land branch")
    .into()
}

/// The refusal reporting ledger paths that could not be united automatically.
fn conflict_refusal(conflicts: &[(String, String)]) -> CliError {
    let list = conflicts
        .iter()
        .map(|(p, why)| format!("{p}: {why}"))
        .collect::<Vec<_>>()
        .join("; ");
    Refusal::new(
        "E-SYNC-CONFLICT",
        RefusalClass::DomainNegative,
        format!("the ledger cannot be united automatically ({list})"),
    )
    .with_remedy(
        "resolve the listed ledger paths on the remote or locally, then run frob remote refresh",
    )
    .into()
}

/// Fill the row 52 divergence summary of `rep` from the ledger and the fetched base; a failed scan is a warning in the log only.
// frob:ticket 01M5DRXH9KKWX3W0A99VESJVC8
fn report_divergence(
    ledger: &Ledger,
    plan: &SyncPlan<'_>,
    conflicts: usize,
    rep: &mut RefreshReport,
) {
    match frob_land::divergence::diverged_lands(ledger, &tracking(plan.remote, plan.base)) {
        Ok(mut d) => {
            d.conflicts = conflicts;
            rep.local_lands = d
                .lands
                .iter()
                .map(|l| format!("{} at {}", l.handle, l.commit))
                .collect();
            rep.divergence = frob_land::divergence::summary(&d, plan.remote);
        }
        Err(e) => tracing::warn!(error = %e, "local land scan failed"),
    }
}

/// Integrate the fetched ledger branch and publish the result, retrying on lost races.
fn sync_ledger(
    ledger: &Ledger,
    plan: &SyncPlan<'_>,
    branch: &str,
    rep: &mut RefreshReport,
    conflicts: &mut Vec<(String, String)>,
) -> Result<(), CliError> {
    let repo = ledger.repo();
    let ours_ref = format!("refs/heads/{branch}");
    let theirs_ref = tracking(plan.remote, branch);
    let mut has_remote = fetch_branch(repo, plan, branch)?;
    "unchanged".clone_into(&mut rep.ledger);
    for attempt in 1..=SYNC_ATTEMPTS {
        if has_remote {
            match ledger.integrate_with(
                &ours_ref,
                &theirs_ref,
                Some(&frob_pm::merge::refold_at_commits),
            ) {
                Ok(Integration::Unchanged) => {}
                Ok(Integration::Created(_)) => "created".clone_into(&mut rep.ledger),
                Ok(Integration::FastForward(_)) => "fast-forward".clone_into(&mut rep.ledger),
                Ok(Integration::Merged { .. }) => {
                    "merged".clone_into(&mut rep.ledger);
                    regenerate_pages(ledger);
                }
                Ok(Integration::Conflicts(c)) => {
                    "conflict".clone_into(&mut rep.ledger);
                    conflicts.extend(c.into_iter().map(|c| (c.path, c.reason)));
                    return Ok(());
                }
                Err(e) => return Err(git_err(&e)),
            }
        }
        let Ok(local) = repo.rev_parse(&ours_ref) else {
            return Ok(());
        };
        let remote_tip = repo.rev_parse(&theirs_ref).ok().filter(|_| has_remote);
        if remote_tip == Some(local) {
            return Ok(());
        }
        let expected = remote_tip.map(|o| o.to_string());
        let run = repo
            .push_cas(
                plan.remote,
                &ours_ref,
                &ours_ref,
                expected.as_deref(),
                plan.fetch_timeout,
            )
            .map_err(|e| git_err(&e))?;
        if let RemoteRun::Rejected(_) = run
            && attempt < SYNC_ATTEMPTS
        {
            tracing::warn!(
                attempt,
                "ledger push lost the race; fetching and integrating again"
            );
            has_remote = fetch_branch(repo, plan, branch)?;
            continue;
        }
        if let Some(e) = run_refusal("push of the ledger", &run, plan.fetch_timeout) {
            return Err(e);
        }
        rep.pushed = true;
        return Ok(());
    }
    Ok(())
}

/// Regenerate the derived pages after a union merge so the pushed tip carries fresh pages.
// frob:ticket 01M5D6XE4EXTZ0N4GFR7WV749G
fn regenerate_pages(ledger: &Ledger) {
    match ledger.reindex_commit(None) {
        Ok(Some(oid)) => tracing::info!(commit = %oid, "derived pages regenerated after merge"),
        Ok(None) => tracing::debug!("derived pages already current after merge"),
        Err(e) => tracing::warn!(error = %e, "derived page regeneration failed"),
    }
}

/// Fast-forward the local base to its fetched tracking ref when nothing could be lost.
fn fast_forward_base(repo: &Repo, plan: &SyncPlan<'_>) -> String {
    use frob_land::LandLock;
    let local_ref = format!("refs/heads/{}", plan.base);
    let theirs_ref = tracking(plan.remote, plan.base);
    let (Ok(local), Ok(theirs)) = (repo.rev_parse(&local_ref), repo.rev_parse(&theirs_ref)) else {
        return "none".to_owned();
    };
    if local == theirs {
        return "up-to-date".to_owned();
    }
    let mb = match repo.merge_base(&local.to_string(), &theirs.to_string()) {
        Ok(Some(mb)) => mb,
        Ok(None) => {
            tracing::info!(
                base = plan.base,
                "local and remote base share no history; report only"
            );
            return "unrelated".to_owned();
        }
        Err(e) => {
            tracing::warn!(base = plan.base, error = %e, "merge base lookup failed");
            return "none".to_owned();
        }
    };
    if mb == theirs {
        return "ahead".to_owned();
    }
    if mb != local {
        tracing::warn!(base = plan.base, "local base has diverged from the remote");
        return "diverged".to_owned();
    }
    let _land = match LandLock::acquire(repo.common_dir(), Duration::ZERO, "refresh") {
        Ok(l) => l,
        Err(e) => {
            tracing::info!(error = %e, "a land holds the lock; base not moved");
            return "skipped-landing".to_owned();
        }
    };
    let checked_out = repo.list_worktrees().ok().and_then(|w| {
        w.into_iter()
            .find(|w| w.branch.as_deref() == Some(plan.base))
    });
    let moved = match checked_out {
        Some(w) => match repo.merge_branch(&w.path, &theirs_ref) {
            Ok(MergeOutcome::FastForward | MergeOutcome::UpToDate) => Ok(()),
            Ok(other) => Err(format!("unexpected merge result {other:?}")),
            Err(e) => Err(e.to_string()),
        },
        None => repo
            .update_ref_cas(
                &local_ref,
                Some(local),
                theirs,
                "frob remote refresh: fast-forward base",
            )
            .map_err(|e| e.to_string()),
    };
    match moved {
        Ok(()) => {
            tracing::info!(base = plan.base, to = %theirs, "base fast-forwarded");
            "fast-forwarded".to_owned()
        }
        Err(why) => {
            tracing::warn!(base = plan.base, %why, "base not fast-forwarded");
            "skipped-local-changes".to_owned()
        }
    }
}

/// Build the report from a state and a rendered status line.
fn report(state: &RefreshState, status: String, outcome: &str, changed: bool) -> RefreshReport {
    RefreshReport {
        status,
        class: format!("{:?}", state.class).to_lowercase(),
        outcome: outcome.to_owned(),
        changed,
        remote: state.remote.clone(),
        base: state.base.clone(),
        detail: state.detail.clone(),
        ledger: "none".to_owned(),
        pushed: false,
        base_sync: "none".to_owned(),
        conflicts: Vec::new(),
        host_lands: Vec::new(),
        host_lands_open: Vec::new(),
        local_lands: Vec::new(),
        divergence: None,
        age_secs: None,
        freshness: FreshState::Unknown,
        notices: Vec::new(),
        claim_returns: Vec::new(),
    }
}

/// The warnings the sync itself produced: host lands, evicted-claim notices and diverged lands.
fn sync_warnings(data: &RefreshReport) -> Vec<String> {
    let mut lines: Vec<String> = data
        .host_lands
        .iter()
        .map(|l| format!("I-SYNC-HOST-LAND: {l} was merged on the host and is now done."))
        .collect();
    lines.extend(data.host_lands_open.iter().map(|l| {
        format!("W-SYNC-HOST-LAND-OPEN: {l}; the ticket stays open until the evidence is recorded (frob ticket evidence add ...), then close it with frob ticket close.")
    }));
    lines.extend(data.claim_returns.iter().cloned());
    if let Some(line) = &data.divergence {
        lines.push(format!(
            "I-SYNC-DIVERGED: {line}; repair each land with `frob land --relaunch <ticket>`."
        ));
    }
    lines
}

/// `out` with the freshness messages and then the sync-state lines appended to its warnings.
fn with_warnings(
    mut out: Payload<RefreshReport>,
    freshness: Vec<String>,
) -> Payload<RefreshReport> {
    out.warnings.extend(freshness);
    let sync_lines = sync_warnings(&out.data);
    out.warnings.extend(sync_lines);
    out
}

/// Fill the freshness fields of `out` from the cache at `now` and put the ranked notices in its warnings.
fn with_freshness(
    out: Payload<RefreshReport>,
    state: &RefreshState,
    has_remote: bool,
    signals: Signals,
    now: i64,
    sync: &frob_ledger::config::SyncTable,
) -> Payload<RefreshReport> {
    let fresh = assess(state, has_remote, signals, now, Thresholds::from_sync(sync));
    let mut out = with_warnings(out, fresh.messages());
    out.data.age_secs = fresh.age_secs;
    out.data.freshness = fresh.state;
    out.data.notices = fresh.notices;
    out
}

/// The payload whose rendered text is the one status line.
fn render(r: RefreshReport) -> Payload<RefreshReport> {
    let text = r.status.clone();
    Payload::new(r).with_pretty(vec![text])
}

/// Map a probe result to the exit contract: 0 ok, 3 retryable, 1 needs action.
fn finish(done: &ProbeReport, now: i64, ttl: u32) -> CliOutcome<RefreshReport> {
    let (name, changed) = match &done.outcome {
        ProbeOutcome::Probed { changed } => ("probed", *changed),
        ProbeOutcome::Cached => ("cached", false),
        ProbeOutcome::Busy => ("busy", false),
        ProbeOutcome::LocalOnly => ("local-only", false),
    };
    let status = if done.outcome == ProbeOutcome::LocalOnly {
        "frob:local-only".to_owned()
    } else {
        done.state.status_line(now, ttl)
    };
    let mut rep = report(&done.state, status, name, changed);
    if done.outcome == ProbeOutcome::LocalOnly {
        "local-only".clone_into(&mut rep.class);
    }
    let Some(code) = done.state.class.code() else {
        return Ok(render(rep));
    };
    if done.outcome == ProbeOutcome::Busy {
        return Ok(render(rep));
    }
    let class = if done.state.class == ProbeClass::NoBase {
        RefusalClass::DomainNegative
    } else {
        RefusalClass::GuardRetryByWaiting
    };
    let message = format!("{}: {}", rep.status, rep.detail);
    let refusal = Refusal::new(code, class, message);
    let refusal = match done.state.class {
        ProbeClass::Auth => refusal.with_command(RemedyCommand::new("git", "fetch").arg("origin")),
        ProbeClass::NoBase => {
            refusal.with_remedy("set [tickets] ref to a branch the remote has, or push it")
        }
        _ => refusal,
    };
    Err(refusal.into())
}

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// Print the cached one-line freshness; no network, no state change.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "remote status",
    next = "next",
    topic = "menu",
    example = "remote status",
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct RefreshStatus;

/// `remote status` takes no flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct RefreshStatusArgs {}

impl Command for RefreshStatus {
    type Data = RefreshReport;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<RefreshStatusArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        gob_cli::parse::<RefreshStatusArgs>(m)?;
        Ok(Self)
    }

    // frob:ticket 01MA2PVKNN3GZG47E0KHZ5XPY0
    fn run(&self, ctx: &Context) -> CliOutcome<RefreshReport> {
        let (repo, root) = Located::discover(&ctx.cwd).into_repo()?;
        let cfg = FrobConfig::load(&root).map_err(|e| config_refusal(&e))?;
        let now = ctx.clock.now().unix();
        let state = RefreshState::load(repo.common_dir());
        tracing::debug!(class = ?state.class, "refresh status from cache");
        let has_remote = repo.remote_url(&cfg.sync.remote).is_some();
        let status = if has_remote {
            state.status_line(now, cfg.sync.ttl_secs)
        } else {
            "frob:local-only".to_owned()
        };
        let out = render(report(&state, status, "status", false));
        Ok(with_freshness(
            out,
            &state,
            has_remote,
            Signals::default(),
            now,
            &cfg.sync,
        ))
    }
}

/// Register the `refresh` verbs.
pub(crate) fn register(cli: gob_cli::Cli) -> gob_cli::Cli {
    cli.register::<Refresh>().register::<RefreshStatus>()
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M5CW046DKVK5QSJR8TMEN0F2
    fn done(class: ProbeClass, outcome: ProbeOutcome) -> ProbeReport {
        ProbeReport {
            outcome,
            state: RefreshState {
                class,
                probed_at: 100,
                ..RefreshState::default()
            },
        }
    }

    fn exit_of(r: &CliOutcome<RefreshReport>) -> Option<(String, RefusalClass)> {
        match r {
            Err(CliError::Refusal(x)) => Some((x.code.clone(), x.class)),
            _ => None,
        }
    }

    #[test]
    fn ok_and_busy_and_local_only_exit_zero() {
        assert!(
            finish(
                &done(ProbeClass::Ok, ProbeOutcome::Probed { changed: true }),
                100,
                300
            )
            .is_ok()
        );
        assert!(finish(&done(ProbeClass::Offline, ProbeOutcome::Busy), 100, 300).is_ok());
        let lo = finish(
            &done(ProbeClass::Unknown, ProbeOutcome::LocalOnly),
            100,
            300,
        )
        .expect("ok");
        assert_eq!(lo.data.status, "frob:local-only");
        assert_eq!(lo.data.class, "local-only");
    }

    #[test]
    fn retryable_classes_exit_three_and_no_base_exits_one() {
        for (c, code) in [
            (ProbeClass::Offline, "W-SYNC-OFFLINE"),
            (ProbeClass::Timeout, "W-SYNC-TIMEOUT"),
            (ProbeClass::Auth, "W-SYNC-AUTH"),
            (ProbeClass::Rate, "W-SYNC-RATE"),
        ] {
            let r = finish(&done(c, ProbeOutcome::Probed { changed: false }), 100, 300);
            assert_eq!(
                exit_of(&r),
                Some((code.to_owned(), RefusalClass::GuardRetryByWaiting))
            );
        }
        let r = finish(
            &done(ProbeClass::NoBase, ProbeOutcome::Probed { changed: false }),
            100,
            300,
        );
        assert_eq!(
            exit_of(&r),
            Some(("E-SYNC-NO-BASE".to_owned(), RefusalClass::DomainNegative))
        );
    }
}
