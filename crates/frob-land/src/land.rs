//! The land transaction: preconditions, then the locked publish (tickets.md section 7, D25).
//!
//! Order: resolve and vet the lease, check the worktree is the holder's and
//! clean, run the close guards (evidence, criteria, changelog: ledger and
//! worktree reads only, so a refusal such as `E-DONE-CRITERIA-UNBOUND` comes in
//! seconds), merge the base into the ticket branch (refusing on conflicts), run
//! the ticket-scoped check, then under the land lock
//! fast-forward the base branch, write the `land` event, close the ticket,
//! release the lease and remove the worktree. A dry run stops after the
//! preconditions and prints the plan.
//!
//! The base branch is advanced by spawning git through `gob-exec`:
//! `git merge --ff-only <oid>` in the checkout that has the base checked out
//! (git then updates that index and worktree itself), or
//! `git update-ref <ref> <new> <old>` (compare-and-swap) when no checkout
//! has it. `gob-git` has no ref-update or worktree-removal API yet.

use gob_path::Shown;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use frob_check::CheckOptions;
use frob_evidence::{DoneGuard, EvidenceGuard, Workspace};
use frob_lease::{Lease, LeaseStore};
use frob_ledger::event::{CommentData, EventBody};
use frob_ledger::guards::{CloseContext, CloseGuard, default_close_guards};
use frob_ledger::model::Category;
use frob_ledger::model::CommentSubtype;
use frob_ledger::ops::TicketView;
use frob_ledger::{Ledger, RefMode, TicketId};
use frob_metrics::activity::{ActivityTotal, DEFAULT_IDLE_GAP_SECS, Journal, Signal, summary_line};
use gob_diagnostics::{Refusal, RefusalClass, RemedyCommand};
use gob_git::{MergeOutcome, Oid, Repo, StatusOptions, TreeRef};

use crate::base_ci;
use crate::cited_tickets;
use crate::error::{LandError, needs_action};
use crate::events::{LandEvent, append_land};
use crate::git::{explain_refusal, git};
use crate::hunk_presence;
use crate::lock::LandLock;
use crate::lockfile;
use crate::plan::{LandOptions, LandOutcome, PlanInputs, RetryPolicy, StageTiming, digest, steps};
use crate::ratchet::{self, Ratchet};
use crate::remedies;
use gob_time::Clock;
use std::sync::Arc;

/// Stable code of the refusal when the base moved during the land.
const CODE_STALE: &str = "E-LAND-STALE";

/// Land the ticket named by `opts` from the repository containing `root`.
///
/// # Errors
///
/// A [`LandError::Refused`] per failed precondition (`E-LAND-NOT-LEASED`,
/// `E-LAND-WRONG-WORKTREE`, `E-LAND-DIRTY`, `E-LAND-CONFLICT`,
/// `E-LAND-CHECK-RED`, the evidence guard's code, `E-LAND-LOCKED`,
/// `E-LAND-STALE`), plus ledger, lease, git and I/O failures.
pub fn land(
    root: &Path,
    opts: &LandOptions,
    clock: &Arc<dyn Clock>,
) -> Result<LandOutcome, LandError> {
    let Begun {
        repo,
        cwd_root,
        here,
        leases,
        view,
        id,
        handle,
        base,
    } = begin(root, opts, clock)?;
    tracing::info!(ticket = %id, handle = %handle, base = %base, dry_run = opts.dry_run, "land started");

    if view.summary.category == Category::Done {
        tracing::info!(ticket = %id, "ticket already done; land is a no-op");
        return Ok(already_done(&view, id, &handle, &base, opts));
    }
    // frob:ticket 01M4M27EDCXBRN2HZJXHAZK0F1
    let probe = repo.clone();
    let landed = prepare(repo, &cwd_root, here, &leases, &view, &base, opts).and_then(|ready| {
        if opts.dry_run {
            ready.planned(opts)
        } else {
            ready.publish(&leases, opts)
        }
    });
    match landed {
        Err(e) if !opts.dry_run => {
            settled_by_a_racing_land(&probe, clock, (id, &handle), &base, opts).ok_or(e)
        }
        other => other,
    }
}

/// The no-op outcome when a failed land lost a race: another lander closed `id` meanwhile, so the error is moot.
///
/// Losers queue on the land lock while the winner merges, closes and removes the shared
/// worktree and branch; whatever they then fail to read (the vanished worktree, the moved
/// ref) says nothing about the ticket, which is done. Re-reads the ledger from `repo`
/// and returns `None` when the ticket is not done, so a real failure still surfaces.
fn settled_by_a_racing_land(
    repo: &Repo,
    clock: &Arc<dyn Clock>,
    (id, handle): (TicketId, &str),
    base: &str,
    opts: &LandOptions,
) -> Option<LandOutcome> {
    let site = Workspace::open_repo(repo.clone(), clock.clone()).ok()?;
    let mut view = site.ledger.show(id).ok()?;
    if view.summary.category != Category::Done {
        // The winner may still be mid-land (the close staged in the shared worktree, so a loser's
        // cleanliness check failed): queue on the land lock until it finishes, then judge again.
        // frob:ticket 01MA5C1Y5MFENN7SRV9796GTPV
        // Queue only behind a holder that could be this ticket's winner (a land of this ticket, the
        // train driver, or an unreadable holder); a refusal never waits out an unrelated land.
        let wait = if LandLock::holder_may_settle(repo.common_dir(), handle) {
            Duration::from_secs(opts.wait_secs)
        } else {
            tracing::info!(ticket = %id, "land refused; the land lock is held by an unrelated land, not waiting on it");
            Duration::ZERO
        };
        let held = LandLock::acquire(repo.common_dir(), wait, "settling a failed land").ok()?;
        tracing::info!(ticket = %id, "land failed; re-reading the ledger once the land lock is free");
        view = site.ledger.show(id).ok()?;
        drop(held);
        if view.summary.category != Category::Done {
            return None;
        }
    }
    // frob:ticket 01M7ATYEXWQEBT3NPC65JBQCNJ
    // In branch ref mode the close rides on the ticket branch, so a done ticket proves nothing
    // until its code reached the base: a failed fast-forward must surface, not read as done.
    let branch = format!("ticket/{}", view.summary.handle.trim_start_matches('~'));
    if !code_reached_base(repo, base, &branch) {
        tracing::warn!(ticket = %id, branch = %branch, base = %base, "ticket reads done but its branch is not on the base; surfacing the land failure");
        return None;
    }
    tracing::info!(ticket = %id, "land failed but the ticket is done: a racing land won; reporting a no-op");
    Some(already_done(&view, id, &view.summary.handle, base, opts))
}

/// True when `branch` is gone (a winner removed it) or its tip is contained in `base`.
fn code_reached_base(repo: &Repo, base: &str, branch: &str) -> bool {
    let Ok(tip) = repo.rev_parse(&format!("refs/heads/{branch}")) else {
        return true;
    };
    repo.merge_base(&base_ref(base), &tip.to_string())
        .ok()
        .flatten()
        == Some(tip)
}

/// Everything the preconditions established, ready to plan or publish.
struct Ready {
    repo: Repo,
    wt: Repo,
    wt_path: PathBuf,
    primary: PathBuf,
    id: TicketId,
    handle: String,
    base: String,
    branch: String,
    base_merged: bool,
    /// The ticket's affected cone at the checked tree, when the check reported one.
    cone: Option<BTreeSet<String>>,
    /// The ticket's scope globs, for telling whether a file the base added joins the cone.
    scope: Vec<String>,
    ci_override: Option<String>,
    site: Workspace,
    evidence: EvidenceGuard,
    done: DoneGuard,
    out: LandOutcome,
    /// The land lock, taken before the base merge and the check so verification never races another land.
    lock: Option<LandLock>,
}

/// Retry budget for folding a ledger-only base move when no `--wait` was given (frob:ticket ~XV9V6NR).
const LEDGER_FOLD_BUDGET: Duration = Duration::from_secs(30);

// frob:ticket 01M4FG552GZ9FMB000B76AS8XH
/// True when every path that changed from `fork` to `base_oid` lies under the ledger directory `dir` (trunk-mode ticket commits).
fn ledger_only_ahead(
    wt: &Repo,
    fork: Option<Oid>,
    base_oid: Oid,
    dir: &str,
) -> Result<bool, LandError> {
    let Some(fork) = fork else {
        return Ok(false);
    };
    let prefix = format!("{}/", dir.trim_end_matches('/'));
    let changed = wt.diff_names(&TreeRef::Oid(fork), &TreeRef::Oid(base_oid))?;
    Ok(changed.iter().all(|c| c.path.starts_with(&prefix)))
}

/// Take the land lock for a real land (none for a dry run), warning when running a debug build.
fn take_land_lock(
    repo: &Repo,
    site: &Workspace,
    handle: &str,
    opts: &LandOptions,
) -> Result<Option<LandLock>, LandError> {
    if opts.dry_run {
        return Ok(None);
    }
    let actor = site.ledger.actor()?;
    // frob:ticket 01MA4TXTQB0WATVR8FBNFACGZQ
    // One land process per ticket: a duplicate refuses instead of queueing behind the first.
    let waiting = crate::lock::WaitingGuard::register(repo.common_dir(), handle)?;
    let mut lock = LandLock::acquire(
        repo.common_dir(),
        Duration::from_secs(opts.wait_secs),
        &format!("{actor} landing {handle}"),
    )?;
    lock.keep_waiting(waiting);
    if crate::lock::is_debug_build() {
        tracing::warn!("this frob is an unoptimized debug build; lands run several times slower");
    }
    Ok(Some(lock))
}

/// Merge the base into the ticket branch (or judge it merged on a dry run); returns the note and whether it is merged.
#[allow(clippy::too_many_arguments)]
fn merge_or_assume(
    wt: &Repo,
    wt_path: &Path,
    site: &Workspace,
    handle: &str,
    branch: &str,
    base: &str,
    base_oid: Oid,
    lock: Option<&LandLock>,
    opts: &LandOptions,
) -> Result<(Option<String>, bool), LandError> {
    let mut base_merge = None;
    let fork = wt.merge_base(&base_ref(base), &branch_ref(branch))?;
    let mut base_merged = fork == Some(base_oid);
    if !base_merged && !opts.dry_run {
        if let Some(l) = lock {
            l.progress("merge");
        }
        let pre = wt.head()?.oid;
        base_merge = Some(merge_base_in(wt, wt_path, base, handle)?);
        verify_merge_kept_hunks(wt, wt_path, base, handle, pre)?;
        base_merged = true;
    } else if base_merged {
        base_merge = Some("up-to-date".to_owned());
    } else if ledger_only_ahead(wt, fork, base_oid, &site.ledger.config().dir)? {
        // frob:ticket 01M4FG552GZ9FMB000B76AS8XH
        // Trunk-mode ticket verbs commit to the base all the time; those commits carry no code.
        tracing::info!(
            base,
            "dry run: the base is ahead only by ledger commits; treated as merged"
        );
        base_merge = Some("up-to-date (the base moved only by ledger commits)".to_owned());
        base_merged = true;
    }
    Ok((base_merge, base_merged))
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The criteria a deferred record promises to the train (empty unless the caller admits them): the guards treat them as bound.
fn promised_criteria(
    site: &Workspace,
    id: TicketId,
    opts: &LandOptions,
) -> Result<Vec<usize>, LandError> {
    if !opts.admit_deferred {
        return Ok(Vec::new());
    }
    Ok(frob_evidence::commit::defer::deferred_criteria(
        &site.ledger,
        id,
    )?)
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The ticket with `promised` criteria shown as bound, for the close guards only.
fn with_promised(
    ticket: &frob_ledger::model::Ticket,
    promised: &[usize],
) -> frob_ledger::model::Ticket {
    let mut shown = ticket.clone();
    for n in promised {
        if let Some(a) = n
            .checked_sub(1)
            .and_then(|i| shown.front.acceptance.get_mut(i))
        {
            a.bound = true;
        }
    }
    shown
}

/// Build the evidence and done guards for a ticket, applying the caller's bypass reasons.
///
/// Also returns the criteria deferred records promise (see [`promised_criteria`]).
fn build_guards(
    site: &Workspace,
    id: TicketId,
    wt_path: &Path,
    opts: &LandOptions,
) -> Result<(EvidenceGuard, DoneGuard, Vec<usize>), LandError> {
    let promised = promised_criteria(site, id, opts)?;
    let mut evidence = EvidenceGuard::for_ticket(&site.ledger, &site.store, id)?;
    let mut done = DoneGuard::for_ticket(&site.ledger, id, wt_path)?;
    if let Some(reason) = &opts.no_evidence_reason {
        evidence = evidence.allow_bypass(reason.clone());
        done = done.allow_bypass(reason.clone());
    }
    if let Some(reason) = &opts.no_changelog_reason {
        done = done.allow_no_changelog(reason.clone());
    }
    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    if let Some((kind, reason)) = &opts.no_regression {
        done = done.allow_no_regression(kind.clone(), reason.clone());
    }
    if !promised.is_empty() {
        evidence = evidence.admit_deferred(promised.len());
        done = done.admit_deferred(&promised);
    }
    Ok((evidence, done, promised))
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
/// The ticket-local preconditions, established with no lock, no merge and no check.
pub(crate) struct Preconditions {
    pub(crate) repo: Repo,
    pub(crate) wt: Repo,
    pub(crate) wt_path: PathBuf,
    pub(crate) primary: PathBuf,
    pub(crate) id: TicketId,
    pub(crate) handle: String,
    pub(crate) branch: String,
    pub(crate) site: Workspace,
    pub(crate) evidence: EvidenceGuard,
    pub(crate) done: DoneGuard,
    pub(crate) base_oid: Oid,
    pub(crate) ci_gate: base_ci::Gate,
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
// frob:ticket 01M9WGXKN1ND6ZSM40H0N40TFZ
/// Check the lease, worktree, cleanliness, close guards and base-CI gate; takes no lock and runs no merge or check.
pub(crate) fn preconditions(
    repo: Repo,
    cwd_root: &Path,
    here: Workspace,
    leases: &LeaseStore,
    view: &TicketView,
    base: &str,
    opts: &LandOptions,
) -> Result<Preconditions, LandError> {
    let clock = here.ledger.clock().clone();
    let id = view.ticket.front.id;
    let handle = view.summary.handle.clone();
    let lease = match held_lease(&repo, leases, &here.ledger, view, id, &handle, cwd_root) {
        Ok(lease) => lease,
        Err(LandError::Refused(r)) if r.code == remedies::CODE_NOT_LEASED => {
            return Err(unleased_with_guards(
                &repo, cwd_root, &here, view, &handle, opts, r,
            ));
        }
        Err(e) => return Err(e),
    };
    let wt_path = lease.holder.worktree.clone();
    let primary = primary_root(&repo)?;
    check_worktree(&repo, cwd_root, &wt_path, &handle)?;
    let wt = Repo::discover(&wt_path).map_err(|e| LandError::Config(e.to_string()))?;
    let branch = ticket_branch(&wt, base, &wt_path, &handle)?;
    ensure_clean(&wt, &wt_path)?;

    // frob:ticket 01M4FJ57NER0WMX4FPNY7E721R
    // The close guards read only the ledger and the worktree, so they run before any merge or check:
    // an unbound criterion refuses in seconds, not after a cold build.
    let site = if here.ledger.config().mode == RefMode::Branch {
        Workspace::open_repo(wt.clone(), clock.clone())?
    } else if primary == cwd_root {
        here
    } else {
        Workspace::open(&primary, clock.clone())?
    };
    let (evidence, done, promised) = build_guards(&site, id, &wt_path, opts)?;
    run_guards(view, &handle, (&evidence, &done, &promised), &wt_path, opts)?;

    let base_oid = wt.rev_parse(&base_ref(base)).map_err(|_| {
        needs_action(
            "E-LAND-NO-BASE",
            format!("base branch `{base}` does not exist"),
            "set [tickets] ref to an existing branch in frob.toml",
        )
    })?;
    // frob:ticket 01M7BR4JX3EZVXK1A6JD49NB6Q
    // A dangling `frob:ticket` citation is unwaivable and must block before any code is pushed.
    cited_tickets::gate(&wt, &wt_path, &base_ref(base), &site.ledger)?;
    let ci_gate = base_ci::gate(
        &wt,
        &wt_path,
        base,
        opts.ci_reader.as_deref(),
        opts.override_base_ci.as_deref(),
        (&site.ledger, &handle),
    )?;
    Ok(Preconditions {
        repo,
        wt,
        wt_path,
        primary,
        id,
        handle,
        branch,
        site,
        evidence,
        done,
        base_oid,
        ci_gate,
    })
}

/// Check every precondition (merging the base into the ticket branch unless dry-running).
// frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
fn prepare(
    repo: Repo,
    cwd_root: &Path,
    here: Workspace,
    leases: &LeaseStore,
    view: &TicketView,
    base: &str,
    opts: &LandOptions,
) -> Result<Ready, LandError> {
    let Preconditions {
        repo,
        wt,
        wt_path,
        primary,
        id,
        handle,
        branch,
        site,
        evidence,
        done,
        base_oid,
        ci_gate,
    } = preconditions(repo, cwd_root, here, leases, view, base, opts)?;
    // frob:ticket 01M4W4R7PNWSRECR99078ATXCB
    // The lock is taken before the merge and the check: a queued land does no heavy work (and so
    // never contends on cargo's build lock with the holder), and the base cannot move under the check.
    let mut stages = Vec::new();
    let lock = timed(&mut stages, "lock-wait", || {
        take_land_lock(&repo, &site, &handle, opts)
    })?;
    let (base_merge, base_merged) = timed(&mut stages, "merge", || {
        merge_or_assume(
            &wt,
            &wt_path,
            &site,
            &handle,
            &branch,
            base,
            base_oid,
            lock.as_ref(),
            opts,
        )
    })?;
    let mut warnings = ci_gate.warnings;
    warnings.extend(behind_origin_notice(&repo, base, !opts.dry_run));
    warnings.extend(lock.as_ref().and_then(|_| debug_build_notice()));
    let mut ratchet = Ratchet::default();
    if base_merged && opts.prechecked {
        // frob:ticket 01M4MH62H1AE14Z472QDSD1QBK
        tracing::info!(ticket = %id, "check skipped: the merge train verified the batch tree");
    } else if base_merged {
        if let Some(l) = &lock {
            l.progress("check");
        }
        ratchet = timed(&mut stages, "check", || {
            verify_check(&wt, &wt_path, &site.ledger, &handle, base, opts)
        })?;
        stages.extend(prefixed("check", std::mem::take(&mut ratchet.stages)));
        // frob:ticket 01MA5508ATAGFPBCYW8558FC21
        // A tool the check could not run (a timed-out `grimble graph show`) is a report line, not only a log.
        warnings.extend(frob_ledger::design::take_tool_notes());
        // frob:ticket 01M66G70CZQMQ6Y55Y5QJPFKV3
        if let Some(input) = ratchet.prune.take() {
            let base_oid = wt.rev_parse(&base_ref(base))?.to_string();
            if let Some(pruned) =
                crate::baseline_prune::prune_on_merge_tree(&wt, &wt_path, &base_oid, &input)?
            {
                warnings.push(format!(
                    "pruned {} dead baseline keys on the merge tree",
                    pruned.removed.len()
                ));
            }
        }
    } else {
        // A dry run leaves the base unmerged, so the ticket-scoped diff would
        // include the base's own changes; the real land merges first.
        warnings.push(format!(
            "check skipped: {base} is not merged into {branch} yet and a dry run does not merge it"
        ));
    }
    let mut done_view = view.ticket.clone();
    done_view.front.outcome = Some(opts.outcome);
    warnings.extend(done.warnings(&done_view));
    // frob:ticket 01M5CW05SGKV3HDVCTTMAQT9TT
    warnings.extend(stale_evidence_heads(&wt, &site.ledger, id));
    // frob:ticket 01M5CW05JQZKCQKV68ZEQ5WASD
    warnings.extend(frob_worktree::anyway::land_notices(&site.ledger, id));
    let out = LandOutcome {
        branch: Some(branch.clone()),
        worktree: Some(wt_path.clone()),
        base_merge,
        activity: Vec::new(),
        warnings,
        pre_existing: ratchet.pre_existing,
        resolved: ratchet.resolved,
        out_of_scope: ratchet.deferred,
        baseline: ratchet.baseline,
        stages,
        ..blank_outcome(id, &handle, base, opts)
    };
    Ok(Ready {
        repo,
        wt,
        wt_path,
        primary,
        id,
        handle,
        base: base.to_owned(),
        branch,
        base_merged,
        cone: ratchet.cone,
        scope: view.ticket.front.scope.clone(),
        ci_override: ci_gate.override_note,
        site,
        evidence,
        done,
        out,
        lock,
    })
}

impl Ready {
    /// The dry-run result: the ordered plan and its digest, nothing changed.
    fn planned(mut self, opts: &LandOptions) -> Result<LandOutcome, LandError> {
        let head = self.wt.rev_parse(&branch_ref(&self.branch))?.to_string();
        let base_oid = self.wt.rev_parse(&base_ref(&self.base))?.to_string();
        self.out.plan = steps(&PlanInputs {
            id: self.id,
            handle: &self.handle,
            base: &self.base,
            branch: &self.branch,
            worktree: &self.wt_path,
            base_merged: self.base_merged,
            outcome: opts.outcome,
            push: opts.push,
            keep_worktree: opts.keep_worktree,
        });
        self.out.digest = Some(digest(self.id, &head, &base_oid));
        tracing::info!(ticket = %self.id, "land dry run planned");
        Ok(self.out)
    }

    /// Take the lock, advance the base, record and close, release the lease and clean up.
    fn publish(
        mut self,
        leases: &LeaseStore,
        opts: &LandOptions,
    ) -> Result<LandOutcome, LandError> {
        let on_branch = self.site.ledger.config().mode == RefMode::Branch;
        let actor = self.site.ledger.actor()?;
        let started = Instant::now();
        let lock = self.lock.take().ok_or_else(|| {
            LandError::Config("publish without the land lock (a dry run cannot publish)".to_owned())
        })?;
        lock.progress("publish");
        let ctx = Publish {
            repo: &self.repo,
            wt: &self.wt,
            primary: &self.primary,
            base: &self.base,
            branch: &self.branch,
            handle: &self.handle,
        };
        let site = &self.site;
        let (id, base, branch) = (self.id, &self.base, &self.branch);
        let (evidence, done) = (&self.evidence, &self.done);
        let ci_override = self.ci_override.as_deref();
        let retrying = opts.wait_secs > 0;
        let budget = opts
            .retry
            .budget
            .unwrap_or_else(|| Duration::from_secs(opts.wait_secs));
        let fold_budget = budget.max(LEDGER_FOLD_BUDGET);
        let ledger_dir = site.ledger.config().dir.clone();
        let mut cone = self.cone.clone();
        self.out.activity = summarize_activity(
            &site.ledger,
            (id, ctx.repo.common_dir()),
            (&self.out.stages, on_branch),
        );
        let mut attempt = 0_u32;
        let oid = loop {
            attempt += 1;
            if let Some(hook) = &opts.retry.before_attempt {
                hook(attempt);
            }
            let advanced = ctx.advance(on_branch, || {
                ledger_step(
                    &site.ledger,
                    id,
                    (evidence, done, ci_override),
                    opts,
                    base,
                    branch,
                    false,
                )
            });
            match advanced {
                Err(LandError::Refused(r))
                    if r.code == CODE_STALE
                        && (retrying || ctx.moved_by_ledger_only(&ledger_dir)?) =>
                {
                    lock.progress("recheck");
                    let timer = Instant::now();
                    let rechecked = ctx.recover_stale(
                        &site.ledger,
                        opts,
                        (cone.as_ref(), &self.scope),
                        attempt,
                        started,
                        if retrying { budget } else { fold_budget },
                    )?;
                    record_recheck(&mut self.out, rechecked, timer.elapsed(), &mut cone);
                }
                other => break other?,
            }
            lock.progress("publish");
        };
        self.out.attempts = attempt;
        record(&mut self.out.stages, "publish", started.elapsed());
        self.out.commit = Some(oid.to_string());
        Ok(self.finish(leases, opts, oid, &actor))
    }

    // frob:ticket 01M93G3TA1XNFDY6PFZZKTAFAV
    /// Push, record and close, release the lease and clean up once the base advanced to `oid`.
    pub(crate) fn finish(
        mut self,
        leases: &LeaseStore,
        opts: &LandOptions,
        oid: Oid,
        actor: &str,
    ) -> LandOutcome {
        let mode = self.site.ledger.config().mode;
        // Design sec 3.4: trunk pushes after the ledger step so one push carries code and
        // close; orphan pushes the base, then the ledger branch; branch mode already
        // carries the close in the advance.
        let mut pending = false;
        match mode {
            RefMode::Branch => {
                if opts.push {
                    self.out.pushed = push_base(&self.repo, &self.base, &mut self.out.warnings);
                }
            }
            RefMode::Trunk => {
                let closed = self.close_after_advance(opts, opts.push);
                if opts.push {
                    self.out.pushed = push_base(&self.repo, &self.base, &mut self.out.warnings);
                }
                if !closed {
                    return self.out;
                }
            }
            RefMode::Orphan => {
                if opts.push {
                    self.out.pushed = push_base(&self.repo, &self.base, &mut self.out.warnings);
                }
                if !self.close_after_advance(opts, self.out.pushed) {
                    return self.out;
                }
                if opts.push {
                    let ledger_pushed = self.out.pushed
                        && push_ledger(
                            &self.repo,
                            self.site.ledger.config(),
                            &mut self.out.warnings,
                        );
                    pending = !ledger_pushed;
                    if self.out.pushed && pending {
                        self.out.warnings.push(format!(
                            "W-LAND-LEDGER-PENDING: {} is on origin but the close is not; the branch {} was kept",
                            self.base, self.branch
                        ));
                    }
                }
            }
        }
        self.out.closed = true;
        self.out.outcome = Some(opts.outcome);
        self.out
            .changelog_exempt
            .clone_from(&opts.no_changelog_reason);
        release(leases, self.id, actor, &mut self.out.warnings);
        if pending {
            tracing::warn!(ticket = %self.id, branch = %self.branch, "push incomplete; ticket branch kept");
            self.out.warnings.push(format!(
                "the worktree and branch {} were kept until the base and the ledger are both pushed",
                self.branch
            ));
        } else if let Some(siblings) = shared_with(leases, self.id, &self.wt_path) {
            // frob:ticket 01M1QDTYR2FFF5HYHVZP2W1WMP
            tracing::info!(ticket = %self.id, ?siblings, "series worktree kept for its sibling tickets");
            self.out
                .warnings
                .push(kept_for_siblings_note(&self.branch, &siblings));
        } else if !opts.keep_worktree && self.wt_path != self.primary {
            self.out.worktree_removed = remove_worktree(
                &self.repo,
                &self.primary,
                &self.wt_path,
                &self.branch,
                &self.base,
                &mut self.out.warnings,
            );
        }
        // frob:ticket 01M424QEMYGC9VZZYX9BZXZK29
        collect_garbage(
            &self.primary,
            (self.site.root == self.primary).then_some(&self.site.ledger),
            leases,
            self.site.ledger.clock().clone(),
            &mut self.out.warnings,
        );
        tracing::info!(ticket = %self.id, commit = %oid, pushed = self.out.pushed, "land complete");
        self.out
    }
}

impl Ready {
    /// Record the land and close the ticket after the base advanced (trunk mode); false when that failed.
    ///
    /// Point of no return: the base has already moved, so a failure is a warning,
    /// never an error. The ticket stays open with its lease and worktree so
    /// `frob ticket close` can finish it.
    fn close_after_advance(&mut self, opts: &LandOptions, pushed: bool) -> bool {
        let closed = ledger_step(
            &self.site.ledger,
            self.id,
            (&self.evidence, &self.done, self.ci_override.as_deref()),
            opts,
            &self.base,
            &self.branch,
            pushed,
        );
        let Err(e) = closed else {
            return true;
        };
        tracing::warn!(ticket = %self.id, error = %e, "ledger step failed after the base advanced");
        self.out.warnings.push(format!(
            "landed {} onto {} but recording the close failed: {e}; run `frob ticket close {}`",
            self.branch, self.base, self.handle
        ));
        false
    }
}

// frob:ticket 01M424QEMYGC9VZZYX9BZXZK29
/// Run the throttled garbage-collection pass from the primary checkout once the worktree is gone.
///
/// The land is already done, so nothing here can fail it: every problem, and every
/// worktree the pass kept because it holds unsaved work, becomes a warning. The ledger
/// is opened on the primary checkout, not the removed worktree, so no index is
/// recreated inside a directory that no longer exists. Also sweeps abandoned
/// ratchet base checkouts under the git common dir (`land-base-*`).
///
/// `open` is a workspace already open on `primary` (reused so the repository is not opened again);
/// `None` opens one.
fn collect_garbage(
    primary: &Path,
    open: Option<&Ledger>,
    leases: &LeaseStore,
    clock: Arc<dyn Clock>,
    warnings: &mut Vec<String>,
) {
    let opened = (|| {
        let wt = frob_worktree::WorktreeConfig::load(primary).map_err(|e| e.to_string())?;
        let gc = frob_worktree::GcConfig::load(primary).map_err(|e| e.to_string())?;
        let ledger = if open.is_some() {
            None
        } else {
            let repo = Repo::discover(primary).map_err(|e| e.to_string())?;
            let ledger_cfg = frob_worktree::ledger_config(primary)?;
            Some(Ledger::open(repo, ledger_cfg, clock))
        };
        Ok::<_, String>((ledger, wt, gc))
    })();
    let (opened_ledger, wt, gc) = match opened {
        Ok(o) => o,
        Err(e) => {
            tracing::warn!(error = %e, "gc after land skipped");
            warnings.push(format!("garbage collection skipped: {e}"));
            return;
        }
    };
    let Some(ledger) = open.or(opened_ledger.as_ref()) else {
        return;
    };
    let report =
        frob_worktree::gc::glue::run_for(ledger, leases, &wt, &gc, frob_worktree::gc::Mode::Auto);
    warnings.extend(frob_worktree::gc::glue::notices(&report));
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
/// What [`begin`] resolved: the repository, workspace, leases and the ticket to land.
pub(crate) struct Begun {
    pub(crate) repo: Repo,
    pub(crate) cwd_root: PathBuf,
    pub(crate) here: Workspace,
    pub(crate) leases: LeaseStore,
    pub(crate) view: TicketView,
    pub(crate) id: TicketId,
    pub(crate) handle: String,
    pub(crate) base: String,
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
// frob:ticket 01M9TY88AM57NQMH2P8MKPF1NF
/// Open the repository at `root` and resolve the ticket `opts` names (shared by `land` and the train).
pub(crate) fn begin(
    root: &Path,
    opts: &LandOptions,
    clock: &Arc<dyn Clock>,
) -> Result<Begun, LandError> {
    // frob:ticket 01M4CTE7T75F9XM8XN1R1VFD4X
    // The one open of the invoking checkout: the workspace and the lease store share this handle.
    let repo = Repo::discover(root).map_err(|e| LandError::Config(e.to_string()))?;
    let cwd_root = work_dir(&repo)?;
    let here = Workspace::open_repo(repo.clone(), clock.clone())?;
    let (leases, _) = frob_lease::open_store_from_repo(&repo, clock.clone())?;
    let id = resolve(&here.ledger, &leases, &cwd_root, opts.handle.as_deref())?;
    let view = here.ledger.show(id)?;
    let handle = view.summary.handle.clone();
    let base = frob_worktree::work::base_branch(&here.ledger);
    refuse_redirected_base(&repo, &base, &here.ledger.config().ref_name)?;
    Ok(Begun {
        repo,
        cwd_root,
        here,
        leases,
        view,
        id,
        handle,
        base,
    })
}

// frob:ticket 01M9TY88AM57NQMH2P8MKPF1NF
/// The `[tickets] ref` the committed `frob.toml` declares, when it declares one different from `invoking`.
pub(crate) fn redirected_ref(committed_toml: &str, invoking: &str) -> Option<String> {
    let doc: toml::Table = committed_toml.parse().ok()?;
    let declared = doc.get("tickets")?.get("ref")?.as_str()?;
    (declared != invoking).then(|| declared.to_owned())
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// The text of `base`'s committed `frob.toml`; `None` when it is absent, unreadable or not UTF-8.
fn committed_frob_toml(repo: &Repo, base: &str) -> Option<String> {
    repo.read_blob_at_capped(
        &format!("refs/heads/{base}"),
        "frob.toml",
        gob_fs::MAX_CONFIG_BYTES,
    )
    .ok()
    .flatten()
    .and_then(|b| String::from_utf8(b).ok())
}

// frob:ticket 01M9TY88AM57NQMH2P8MKPF1NF
/// Refuse a land whose invoking checkout names a base other than the one the base's own committed `frob.toml` names.
///
/// The invoking checkout is usually a ticket branch, so its `[tickets] ref` can differ from the base's;
/// land must not let a branch redirect its own land.
fn refuse_redirected_base(repo: &Repo, base: &str, invoking_ref: &str) -> Result<(), LandError> {
    let committed = committed_frob_toml(repo, base);
    match committed.and_then(|t| redirected_ref(&t, invoking_ref)) {
        Some(declared) => Err(needs_action(
            "E-LAND-BASE-REDIRECT",
            format!(
                "this checkout's `[tickets] ref` is `{invoking_ref}` but `{base}:frob.toml` declares `{declared}`; refusing to land onto a base the checkout chose for itself"
            ),
            format!(
                "align `[tickets] ref` in this checkout's frob.toml with `{base}`'s (`{declared}`)"
            ),
        )),
        None => Ok(()),
    }
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
/// The no-op outcome of landing a ticket that is already done.
pub(crate) fn already_done(
    view: &TicketView,
    id: TicketId,
    handle: &str,
    base: &str,
    opts: &LandOptions,
) -> LandOutcome {
    LandOutcome {
        already: true,
        outcome: view.ticket.front.outcome,
        ..blank_outcome(id, handle, base, opts)
    }
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
/// Release a landed train member's lease, remove its worktree unless `keep_worktree`, and run gc; failures are warnings.
///
/// Returns whether the worktree was removed.
pub(crate) fn finish_member(
    primary: &Path,
    member: &Preconditions,
    keep_worktree: bool,
    base: &str,
    clock: &Arc<dyn Clock>,
    warnings: &mut Vec<String>,
) -> Result<bool, LandError> {
    let (leases, _) = frob_lease::open_store_from_file(primary, clock.clone())?;
    release_member_lease(member, &leases, warnings)?;
    let removed = remove_member_worktree(member, keep_worktree, base, warnings);
    sweep_garbage(member, &leases, removed, clock, warnings);
    Ok(removed)
}

/// Release the member's lease on behalf of the ledger actor.
fn release_member_lease(
    member: &Preconditions,
    leases: &LeaseStore,
    warnings: &mut Vec<String>,
) -> Result<(), LandError> {
    let actor = member.site.ledger.actor()?;
    release(leases, member.id, &actor, warnings);
    Ok(())
}

/// Remove a landed member's worktree unless kept or primary; whether it was removed.
fn remove_member_worktree(
    member: &Preconditions,
    keep_worktree: bool,
    base: &str,
    warnings: &mut Vec<String>,
) -> bool {
    !keep_worktree
        && member.wt_path != member.primary
        && remove_worktree(
            &member.repo,
            &member.primary,
            &member.wt_path,
            &member.branch,
            base,
            warnings,
        )
}

/// Run lease and ledger garbage collection after a member landed.
fn sweep_garbage(
    member: &Preconditions,
    leases: &LeaseStore,
    worktree_removed: bool,
    clock: &Arc<dyn Clock>,
    warnings: &mut Vec<String>,
) {
    tracing::debug!(ticket = %member.id, worktree_removed, "sweeping garbage after a landed member");
    collect_garbage(
        &member.primary,
        (member.site.root == member.primary).then_some(&member.site.ledger),
        leases,
        clock.clone(),
        warnings,
    );
}

/// A blank outcome for `id`; callers fill in what they did.
// frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
pub(crate) fn blank_outcome(
    id: TicketId,
    handle: &str,
    base: &str,
    opts: &LandOptions,
) -> LandOutcome {
    LandOutcome {
        id,
        handle: handle.to_owned(),
        already: false,
        dry_run: opts.dry_run,
        base: base.to_owned(),
        branch: None,
        worktree: None,
        commit: None,
        base_merge: None,
        pushed: false,
        closed: false,
        outcome: None,
        worktree_removed: false,
        digest: None,
        plan: Vec::new(),
        attempts: 0,
        activity: Vec::new(),
        warnings: Vec::new(),
        pre_existing: Vec::new(),
        resolved: Vec::new(),
        out_of_scope: Vec::new(),
        baseline: None,
        changelog_exempt: None,
        stages: Vec::new(),
        profile: None,
    }
}

/// The work tree root of `repo`.
pub(crate) fn work_dir(repo: &Repo) -> Result<PathBuf, LandError> {
    repo.work_dir()
        .map(Path::to_path_buf)
        .ok_or_else(|| LandError::Config("not inside a git work tree".to_owned()))
}

/// The primary checkout: the first entry of the worktree list.
pub(crate) fn primary_root(repo: &Repo) -> Result<PathBuf, LandError> {
    Ok(repo
        .list_worktrees()?
        .into_iter()
        .next()
        .map(|w| w.path)
        .unwrap_or(work_dir(repo)?))
}

/// `path` resolved through symlinks when it exists, so equal places compare equal.
fn canon(path: &Path) -> PathBuf {
    gob_exec::canonical(path).unwrap_or_else(|_| path.to_path_buf())
}

/// The ticket to land: the given reference, else the one leased by `cwd_root`.
pub(crate) fn resolve(
    ledger: &Ledger,
    leases: &LeaseStore,
    cwd_root: &Path,
    handle: Option<&str>,
) -> Result<TicketId, LandError> {
    if let Some(h) = handle {
        return Ok(ledger.resolve(h)?);
    }
    let here = canon(cwd_root);
    let held: Vec<TicketId> = leases
        .live_snapshot()?
        .into_iter()
        .filter(|l| canon(&l.holder.worktree) == here)
        .map(|l| l.ticket)
        .collect();
    sole_holder(&held, cwd_root)
}

/// The one ticket leased by the cwd worktree; none or several (a series worktree) refuse.
// frob:ticket 01M5ED9XX1V96EW1F9J9ZK069N
fn sole_holder(held: &[TicketId], cwd_root: &Path) -> Result<TicketId, LandError> {
    match held {
        [only] => Ok(*only),
        // frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
        [] => Err(LandError::Refused(remedies::not_leased(
            format!(
                "no ticket is leased by {}; run `frob work <ticket>` to lease one, which makes its worktree to land from",
                Shown::of(cwd_root)
            ),
            "<ticket>",
        ))),
        many => {
            tracing::warn!(
                count = many.len(),
                "land: several tickets leased here, refusing to guess"
            );
            let ids: Vec<String> = many.iter().map(ToString::to_string).collect();
            Err(needs_action(
                "E-LAND-AMBIGUOUS",
                format!(
                    "{} tickets are leased by {} ({}); name the one to land",
                    many.len(),
                    Shown::of(cwd_root),
                    ids.join(", ")
                ),
                "frob land <ticket>",
            ))
        }
    }
}

/// The `E-LAND-NOT-LEASED` text for a ticket that is not in progress, naming the command to run.
///
/// `existing` is the worktree already checked out on `ticket/<handle>`: `frob work` reuses that
/// branch (it only creates the branch when it is missing), so the text says the work is kept.
// frob:ticket 01M9WH4FN2CAV30FX4381A0RVM
fn not_in_progress_message(handle: &str, category: Category, existing: Option<&Path>) -> String {
    match existing {
        Some(wt) => format!(
            "{handle} is {category}, not in progress, so it holds no lease; its branch ticket/{} is already checked out at {}. \
             Run `frob work {handle}` to lease it again: it reuses that existing branch and keeps its commits",
            handle.trim_start_matches('~'),
            Shown::of(wt)
        ),
        None => format!(
            "{handle} is {category}, not in progress, so it holds no lease; run `frob work {handle}` to start it"
        ),
    }
}

/// The live lease of an in-progress ticket held by this actor.
pub(crate) fn held_lease(
    repo: &Repo,
    leases: &LeaseStore,
    ledger: &Ledger,
    view: &TicketView,
    id: TicketId,
    handle: &str,
    cwd_root: &Path,
) -> Result<Lease, LandError> {
    // frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
    let not_leased = |why: String| LandError::Refused(remedies::not_leased(why, handle));
    if view.summary.category != Category::InProgress {
        return Err(not_leased(not_in_progress_message(
            handle,
            view.summary.category,
            ticket_worktree(repo, view).as_deref(),
        )));
    }
    let actor = ledger.actor()?;
    let lease = match leases.live_lease(id)? {
        Some(l) => l,
        None => reclaim_expired(repo, leases, view, id, &actor, cwd_root).map_err(|e| {
            not_leased(format!(
                "{handle} has no live lease and it cannot be renewed: {e}"
            ))
        })?,
    };
    if lease.holder.actor != actor {
        return Err(not_leased(format!(
            "{handle} is leased by {}, not {actor}",
            lease.holder
        )));
    }
    Ok(lease)
}

/// The linked worktree checked out on the ticket's own branch (`ticket/<handle>`), if one exists.
///
/// An expired lease file is pruned by any later lease verb, so the holder's
/// worktree is recovered from the branch rather than from the cwd (which is
/// the primary when landing from the root).
fn ticket_worktree(repo: &Repo, view: &TicketView) -> Option<PathBuf> {
    let branch = format!("ticket/{}", view.summary.handle.trim_start_matches('~'));
    let found = repo
        .list_worktrees()
        .ok()?
        .into_iter()
        .skip(1)
        .find(|w| w.branch.as_deref() == Some(branch.as_str()))
        .map(|w| w.path);
    tracing::debug!(%branch, found = ?found, "land: ticket branch worktree lookup");
    found
}

/// Renew a lease that expired during a long run, provided nothing else took the ticket or its scope since.
///
/// The old holder (this actor's recorded worktree, else the current one) re-takes
/// the scope under the lease lock; an overlapping or foreign live lease refuses.
fn reclaim_expired(
    repo: &Repo,
    leases: &LeaseStore,
    view: &TicketView,
    id: TicketId,
    actor: &str,
    cwd_root: &Path,
) -> Result<Lease, frob_lease::LeaseError> {
    let recorded = leases.recorded_lease(id)?;
    let holder = match recorded {
        Some(l) if l.holder.actor == actor => l.holder,
        Some(l) => return Err(frob_lease::LeaseError::NotHeld { ticket: l.ticket }),
        None => frob_lease::Holder {
            actor: actor.to_owned(),
            worktree: ticket_worktree(repo, view).unwrap_or_else(|| cwd_root.to_path_buf()),
        },
    };
    tracing::info!(ticket = %id, %holder, "land: lease expired, trying to renew");
    leases.reclaim(id, &holder, &view.ticket.front.scope)
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// Refuse landing a worktree other than the holder's: from another linked worktree, or a vanished one.
// frob:ticket 01M963JQ9J5Y0GPMA4VM08XR7X
fn check_worktree(
    repo: &Repo,
    cwd_root: &Path,
    wt_path: &Path,
    handle: &str,
) -> Result<(), LandError> {
    let wrong = |why: String| wrong_worktree(wt_path, handle, why);
    if !wt_path.join(".git").exists() {
        return Err(wrong(format!(
            "the leased worktree {} does not exist",
            Shown::of(wt_path)
        )));
    }
    if repo.is_linked_worktree() && canon(cwd_root) != canon(wt_path) {
        return Err(wrong(format!(
            "{handle} is leased to {}, not this worktree ({})",
            Shown::of(wt_path),
            Shown::of(cwd_root)
        )));
    }
    Ok(())
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// The `E-LAND-WRONG-WORKTREE` refusal: `why`, and the `cd` into the holder's worktree that fixes it.
fn wrong_worktree(wt_path: &Path, handle: &str, why: String) -> LandError {
    needs_action(
        "E-LAND-WRONG-WORKTREE",
        why,
        format!(
            "run `cd \"{}\"`, then `frob land {handle}`",
            gob_path::forward_slashes(wt_path)
        ),
    )
}

/// The branch checked out in the holder's worktree; it must not be the base.
fn ticket_branch(wt: &Repo, base: &str, wt_path: &Path, handle: &str) -> Result<String, LandError> {
    let wrong =
        |why: String| needs_action("E-LAND-WRONG-WORKTREE", why, format!("frob work {handle}"));
    match wt.current_branch()? {
        None => Err(wrong(format!("{} has a detached HEAD", Shown::of(wt_path)))),
        Some(b) if b == base => Err(wrong(format!(
            "{} is on the base branch {base}; there is nothing to land",
            Shown::of(wt_path)
        ))),
        Some(b) => Ok(b),
    }
}

/// Refuse a worktree with uncommitted changes, listing the paths (`.frob/` is frob's own state).
// frob:ticket 01M963JQ9J5Y0GPMA4VM08XR7X
// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
fn ensure_clean(wt: &Repo, wt_path: &Path) -> Result<(), LandError> {
    let mut dirty: Vec<gob_git::StatusEntry> = wt
        .status(&StatusOptions::default())?
        .into_iter()
        .filter(|e| !e.path.starts_with(".frob/"))
        .collect();
    dirty.dedup_by(|a, b| a.path == b.path);
    if dirty.is_empty() {
        return Ok(());
    }
    Err(LandError::Refused(remedies::dirty_refusal(wt_path, &dirty)))
}

// frob:ticket 01M3AXSDBMG2ZAEHTQ6JHA8CYK
// frob:ticket 01M5EBD69XGVCXJST8HDSMXVR6
// frob:ticket 01M7ATYETF63DD8V49QW6C7VZ0
/// Refuse (`E-LAND-HUNKS-DROPPED`) when a base merge from the tip `pre` resolved the ticket's own hunks away, resetting the branch to `pre`.
///
/// Every land-time merge of the base (the pre-land merge and the stale-base re-merge) calls this
/// after [`merge_base_in`], so a stacked successor cannot lose hunks to a base squash-land unnoticed.
/// On refusal the bad merge commit is undone: left in place, a retry would see the base already
/// merged and land the dropped hunks without re-running the check.
pub(crate) fn verify_merge_kept_hunks(
    wt: &Repo,
    wt_path: &Path,
    base: &str,
    handle: &str,
    pre: Option<Oid>,
) -> Result<(), LandError> {
    let checked = check_merge_kept_hunks(wt, wt_path, base, handle, pre);
    if let (Err(e), Some(pre)) = (&checked, pre)
        && e.refusal()
            .is_some_and(|r| r.code == "E-LAND-HUNKS-DROPPED")
    {
        reset_branch_to(wt, wt_path, pre)?;
    }
    checked
}

// frob:ticket 01M7ATYETF63DD8V49QW6C7VZ0
/// Run the hunk-presence check for a merge from `pre` to the current head; a no-op when nothing was merged.
fn check_merge_kept_hunks(
    wt: &Repo,
    wt_path: &Path,
    base: &str,
    handle: &str,
    pre: Option<Oid>,
) -> Result<(), LandError> {
    if let (Some(pre), Some(post)) = (pre, wt.head()?.oid)
        && pre != post
    {
        hunk_presence::verify_after_merge(
            wt,
            wt_path,
            &base_ref(base),
            &pre.to_string(),
            &post.to_string(),
            handle,
        )?;
    }
    Ok(())
}

// frob:ticket 01M7ATYETF63DD8V49QW6C7VZ0
// frob:ticket 01M93G1S1A9TV1NEE1DTTK0PYT
/// Hard-reset the ticket branch in its worktree to `pre`, undoing a refused base merge.
///
/// A reset that fails is an error: the bad merge would stay on the branch and a retry would land it.
fn reset_branch_to(wt: &Repo, wt_path: &Path, pre: Oid) -> Result<(), LandError> {
    let reset = git(wt, wt_path, &["reset", "--hard", &pre.to_string()])?;
    tracing::warn!(%pre, reset = reset.ok(), "hunk-presence refusal: ticket branch reset to its pre-merge head");
    if reset.ok() {
        return Ok(());
    }
    Err(LandError::Config(format!(
        "could not reset the ticket branch to {pre} after the base merge dropped its hunks: {}",
        reset.text
    )))
}

// frob:ticket 01MB853VFAF26V6THZEB5YN1JN
/// Merge `base` into the ticket branch inside its worktree; conflicts are listed (`E-LAND-CONFLICT`) and the merge aborted.
///
/// Configuration is read from the base's committed `frob.toml` before the merge
/// starts, never from the worktree mid-merge (frob:ticket 01M43FX5KWVP277RX5666MMPM1).
pub(crate) fn merge_base_in(
    wt: &Repo,
    wt_path: &Path,
    base: &str,
    handle: &str,
) -> Result<String, LandError> {
    let shared_files = lockfile::committed_regenerable(wt, base)?;
    match wt.merge_branch(wt_path, base)? {
        MergeOutcome::UpToDate => Ok("up-to-date".to_owned()),
        MergeOutcome::FastForward => {
            tracing::info!(base, "base fast-forwarded into the ticket branch");
            Ok("fast-forward".to_owned())
        }
        MergeOutcome::Merged => {
            tracing::info!(base, "base merged into the ticket branch");
            Ok("merged".to_owned())
        }
        // frob:ticket 01M418TM2GZ24YPQE7ECTKE1J4
        MergeOutcome::Conflicts(paths) if lockfile::all_regenerable(&shared_files, &paths)? => {
            tracing::info!(
                count = paths.len(),
                "base merge conflicts only in shared lockfiles"
            );
            lockfile::resolve(wt, wt_path, base, &shared_files, &paths)
        }
        MergeOutcome::Conflicts(paths) => abort_conflicted_merge(wt, wt_path, base, handle, &paths),
    }
}

// frob:ticket 01MB853VFAF26V6THZEB5YN1JN
/// Abort the conflicted base merge in the ticket worktree and refuse with `E-LAND-CONFLICT` listing `paths`.
fn abort_conflicted_merge(
    wt: &Repo,
    wt_path: &Path,
    base: &str,
    handle: &str,
    paths: &[String],
) -> Result<String, LandError> {
    let abort = git(wt, wt_path, &["merge", "--abort"])?;
    tracing::warn!(
        count = paths.len(),
        aborted = abort.ok(),
        "base merge conflicted"
    );
    Err(needs_action(
        "E-LAND-CONFLICT",
        format!("merging {base} conflicts in: {}", paths.join(", ")),
        format!(
            "git -C {} merge {base}, resolve, commit, then frob land {handle}",
            Shown::of(wt_path)
        ),
    ))
}

// frob:ticket 01M4GRV9YMN2VEPCTMMD5ZJPVH
/// True when a base move `changes` can alter the ticket's verdict: it touches a non-ledger path in `cone` or under the ticket's `scope` globs (any non-ledger path when there is no cone).
fn touches_cone(
    changes: &[gob_git::ChangedPath],
    cone: Option<&BTreeSet<String>>,
    scope: &[String],
    ledger: &frob_ledger::LedgerConfig,
) -> bool {
    // A file the base added under the ticket's scope globs joins the cone at the next check.
    let in_scope = frob_lease::overlap::glob_set(scope).ok();
    changes.iter().any(|c| {
        !ledger.is_ledger_path(&c.path)
            && cone.is_none_or(|files| {
                files.contains(&c.path) || in_scope.as_ref().is_none_or(|set| set.is_match(&c.path))
            })
    })
}

/// Environment switch that sends the scoped check's cargo stages to a goway helper.
const OFFLOAD_ENV: &str = "FROB_LAND_OFFLOAD";

/// True when `FROB_LAND_OFFLOAD=1`: the opt-in to offload the scoped check's cargo stages (local fallback stays).
fn tool_offload_requested() -> bool {
    let on = std::env::var(OFFLOAD_ENV).is_ok_and(|v| v == "1");
    tracing::debug!(on, "land tool offload");
    on
}

/// Run the checks in the worktree; refuse on a finding at the configured `fail_on` that is new relative to the base tip.
///
/// The ratchet (docs/design/shared/rules.md section 6) compares like with like: the unscoped
/// check at the head against the unscoped check at the base, so repository
/// level findings such as REL001 match across the two. The ticket-scoped run
/// adds the ticket-only findings (SCOPE001, done rules) that no unscoped run
/// has. Blocking findings already on the base are returned as pre-existing,
/// base findings that are gone as resolved.
// frob:ticket 01M9WG2FWK3W8PTCH8T6HA201F
// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
// frob:ticket 01MA0KCFEF38XHNK7M3XZ08D7A
// frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
fn verify_check(
    wt: &Repo,
    wt_path: &Path,
    ledger: &Ledger,
    handle: &str,
    base: &str,
    opts: &LandOptions,
) -> Result<Ratchet, LandError> {
    // The tool stages (minutes of cargo) run once, in the ticket-scoped run, where they narrow
    // themselves to the stages and cargo packages the scope touches; the unscoped head run only
    // supplies the repository-level findings the ratchet compares like with like, so it skips
    // them and is served mostly from the shared file cache
    // (frob:ticket 01M4D6NFCDSW5E4FD9X8J3BE8W, 01M4GRV9YMN2VEPCTMMD5ZJPVH).
    ratchet::isolate_build_dir(wt_path);
    let options = |ticket: Option<&str>| CheckOptions {
        ticket: ticket.map(str::to_owned),
        base: ticket.map(|_| base.to_owned()),
        ledger: Some(ledger.config().clone()),
        clock: Some(ledger.clock().clone()),
        skip_telemetry: true,
        skip_tools: ticket.is_none(),
        tool_offload: tool_offload_requested(),
        changelog_exempt: opts.no_changelog_reason.is_some(),
        tool_trust: opts.tool_trust.clone(),
        // frob:ticket 01MA0KCFEF38XHNK7M3XZ08D7A
        // The ticket run asks the siblings what the head run asks, so the head run reads the
        // whole-program sibling document from the cache instead of running it a second time.
        sibling_unscoped: true,
        ..CheckOptions::default()
    };
    // frob:ticket 01M4W7DAHAVC5HDWJJ5NPGXR8M
    let mut stages = Vec::new();
    let timer = Instant::now();
    let (mut scoped, _, cone) = frob_check::run_with_cone(wt_path, &options(Some(handle)))?;
    record(&mut stages, "scoped", timer.elapsed());
    stages.extend(
        scoped
            .timing
            .stages
            .iter()
            .filter(|s| s.name.starts_with("tool:"))
            .map(|s| StageTiming::new(s.name.clone(), Duration::from_millis(s.ms))),
    );
    let timer = Instant::now();
    let mut head = frob_check::run(wt_path, &options(None))?;
    record(&mut stages, "head", timer.elapsed());
    let prune = frob_check::baseline_prune::prune_input(&head);
    let timer = Instant::now();
    let base_tip = wt.rev_parse(&base_ref(base))?;
    let base_oid = base_tip.to_string();
    let mut base_set = ratchet::base_findings(wt, wt_path, &base_oid, ledger.config())?;
    // frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
    // frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
    // The base tip's baseline, plus each table the branch adopted, mutes head findings the way
    // `frob check --ticket` does; keys a branch adds to a base table are never read (BASE001).
    let land_baseline = crate::baseline_prune::land_baseline(wt, wt_path, &base_oid)?;
    let baseline_use = land_baseline.as_ref().map(|lb| {
        let b = &lb.table;
        let muted = crate::baseline_prune::mute_report(b, &mut head);
        crate::baseline_prune::mute_report(b, &mut scoped);
        crate::baseline_prune::mute_notes(b, &mut base_set);
        lb.usage(base, muted)
    });
    record(&mut stages, "base-findings", timer.elapsed());
    tracing::info!(?stages, "land check stage timings");
    let mut verdict = ratchet::verdict(&scoped, &head, &base_set);
    if let Some(cone) = &cone {
        // The scoped run examines only the cone, so a base finding elsewhere was not re-judged.
        verdict
            .resolved
            .retain(|n| n.path.as_deref().is_none_or(|p| cone.contains(p)));
    }
    // frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
    let deferred = defer_out_of_scope(
        wt,
        base_tip,
        cone.as_ref(),
        ledger.config(),
        &mut verdict.new,
    );
    tracing::info!(
        new = verdict.new.len(),
        pre_existing = verdict.pre_existing.len(),
        resolved = verdict.resolved.len(),
        non_blocking = verdict.non_blocking,
        "land check ratchet"
    );
    if verdict.new.is_empty() {
        return Ok(Ratchet {
            pre_existing: verdict.pre_existing,
            resolved: verdict.resolved,
            cone,
            stages,
            prune: Some(prune),
            baseline: baseline_use,
            deferred,
        });
    }
    tracing::warn!(blocking = verdict.new.len(), "land check red");
    if tool_failures_only(&verdict.new) && !is_timeout_only(&verdict.new) {
        // A tool stage failure may be flaky: rerun once and report a pass as retryable.
        tracing::info!("land check red on tool stages only; rerunning once to detect a flake");
        let mut rerun = frob_check::run_with_cone(wt_path, &options(Some(handle)))?.0;
        if let Some(lb) = &land_baseline {
            crate::baseline_prune::mute_report(&lb.table, &mut rerun);
        }
        let again = ratchet::verdict(&rerun, &head, &base_set);
        if again.new.is_empty() {
            tracing::warn!("tool stage failed then passed on rerun; reporting flaky");
            return Err(flaky_refusal(&verdict.new, handle));
        }
    }
    let has_baseline = wt_path.join(gob_rules::BASELINE_FILE).is_file();
    Err(refuse(
        &scoped,
        &verdict,
        (handle, base),
        (has_baseline, baseline_use.as_ref()),
    ))
}

/// Move the `new` findings located outside the ticket's diff cone out of `new` and return them;
/// every finding stays when the diff cannot be read or reaches past the cone (fail closed).
// frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
fn defer_out_of_scope(
    wt: &Repo,
    base: Oid,
    cone: Option<&BTreeSet<String>>,
    ledger: &frob_ledger::LedgerConfig,
    new: &mut Vec<ratchet::FindingNote>,
) -> Vec<ratchet::FindingNote> {
    let judged = cone
        .and_then(|_| ticket_diff(wt, base))
        .and_then(|changes| ratchet::judged_paths(&changes, cone, ledger));
    let (kept, deferred) =
        ratchet::split_out_of_scope(std::mem::take(new), judged.as_ref(), ledger);
    *new = kept;
    if !deferred.is_empty() {
        tracing::warn!(
            deferred = deferred.len(),
            "new findings outside the ticket's diff cone left to the merge train"
        );
    }
    deferred
}

/// The paths the checked worktree changes against the base tip `base`; `None` when git cannot say.
// frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
fn ticket_diff(wt: &Repo, base: Oid) -> Option<Vec<gob_git::ChangedPath>> {
    match wt.diff_names(&TreeRef::Oid(base), &TreeRef::WorkTree) {
        Ok(changes) => Some(changes),
        Err(e) => {
            tracing::warn!(error = %e, "ticket diff unreadable; every finding is judged");
            None
        }
    }
}

/// Rule id of a tool stage failure.
const TOOL_RULE: &str = "TOOL001";

/// True when every new blocking finding is a `TOOL001` tool stage failure.
fn tool_failures_only(new: &[ratchet::FindingNote]) -> bool {
    !new.is_empty() && new.iter().all(|n| n.rule == TOOL_RULE)
}

/// True when the red is only tool stages that timed out (a timeout is not deterministic).
fn is_timeout_only(new: &[ratchet::FindingNote]) -> bool {
    tool_failures_only(new) && new.iter().all(|n| n.message.contains("timed out after"))
}

/// The tool stage names a set of `TOOL001` findings quote between backticks.
fn stage_names(new: &[ratchet::FindingNote]) -> Vec<String> {
    let mut names: Vec<String> = new
        .iter()
        .filter_map(|n| n.message.split('`').nth(1).map(str::to_owned))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The retryable `E-LAND-CHECK-RED` refusal for tool stages that timed out.
fn timeout_refusal(new: &[ratchet::FindingNote], handle: &str) -> LandError {
    let names = stage_names(new).join(", ");
    LandError::Refused(
        Refusal::new(
            "E-LAND-CHECK-RED",
            RefusalClass::GuardRetryByWaiting,
            format!(
                "tool stage(s) {names} timed out; a timeout is not a deterministic failure (re-run, or raise timeout_secs for the stage in frob.toml)"
            ),
        )
        .with_command(RemedyCommand::new("frob", "land").arg(handle)),
    )
}

/// The retryable `E-LAND-CHECK-RED` refusal for a tool stage that failed then passed on rerun.
fn flaky_refusal(new: &[ratchet::FindingNote], handle: &str) -> LandError {
    let names = stage_names(new).join(", ");
    LandError::Refused(
        Refusal::new(
            "E-LAND-CHECK-RED",
            RefusalClass::GuardRetryByWaiting,
            format!("tool stage(s) {names} failed then passed on an immediate rerun (flaky)"),
        )
        .with_command(RemedyCommand::new("frob", "land").arg(handle)),
    )
}

/// Run `f`, recording its wall time in `stages` as `name`.
fn timed<T>(stages: &mut Vec<StageTiming>, name: &str, f: impl FnOnce() -> T) -> T {
    // frob:ticket 01M5XMN8N235JFVMJW9MCY59H4
    let (value, took) = frob_present::events::timed(&stage_id(name), f);
    stages.push(StageTiming::new(name, took));
    value
}

/// The dotted stage id (`land.check`) of a land stage called `name`.
fn stage_id(name: &str) -> String {
    format!("land.{}", name.replace(':', "."))
}

/// Record a stage that already ran for `took`: emit its end event and push its timing.
fn record(stages: &mut Vec<StageTiming>, name: &str, took: Duration) {
    frob_present::events::emit_end(&stage_id(name), took, frob_present::Outcome::Ok);
    stages.push(StageTiming::new(name, took));
}

/// The warning a debug build earns when it lands.
// frob:ticket 01M5CW05SGKV3HDVCTTMAQT9TT
/// Warnings for bound evidence whose measured commit is no longer an ancestor of the ticket branch tip.
fn stale_evidence_heads(wt: &Repo, ledger: &Ledger, id: TicketId) -> Vec<String> {
    let Ok(stored) = frob_evidence::events::list(ledger, id) else {
        return Vec::new();
    };
    let Ok(tip) = wt.rev_parse("HEAD") else {
        return Vec::new();
    };
    let records: Vec<_> = stored.into_iter().map(|s| s.record).collect();
    frob_evidence::guard::stale_head_warnings(wt, &records, &tip.to_string())
}

fn debug_build_notice() -> Option<String> {
    crate::lock::is_debug_build().then(|| {
        "this frob is an unoptimized debug build; use the optimized binary for lands".to_owned()
    })
}

/// `stages` with `prefix:` put before each name.
fn prefixed(prefix: &str, stages: Vec<StageTiming>) -> impl Iterator<Item = StageTiming> + '_ {
    stages.into_iter().map(move |s| StageTiming {
        name: format!("{prefix}:{}", s.name),
        ..s
    })
}

/// The stage name for a stale-base pass: a real `recheck` or a `retry-reuse` of the earlier verdict.
fn recheck_stage(rechecked: bool) -> &'static str {
    if rechecked { "recheck" } else { "retry-reuse" }
}

/// Fold a stale-base `rechecked` result into `out` with its timing; the cone follows a re-run check.
// frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
fn record_recheck(
    out: &mut LandOutcome,
    rechecked: Option<Ratchet>,
    took: Duration,
    cone: &mut Option<BTreeSet<String>>,
) {
    // frob:ticket 01M4W7DAHAVC5HDWJJ5NPGXR8M
    record(&mut out.stages, recheck_stage(rechecked.is_some()), took);
    let Some(r) = rechecked else { return };
    out.stages.extend(prefixed("recheck", r.stages));
    out.pre_existing = r.pre_existing;
    out.resolved = r.resolved;
    out.out_of_scope = r.deferred;
    out.baseline = r.baseline;
    *cone = r.cone;
}

/// What to add to a red refusal about baselines: the keys land applied (base tip and branch-adopted tables), and what it never honours.
// frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
fn baseline_hint(has_baseline: bool, used: Option<&ratchet::BaselineUse>, base: &str) -> String {
    let mut hint = String::new();
    if let Some(u) = used {
        write!(hint, "; baseline: {}", u.describe()).ok();
    }
    if has_baseline {
        write!(
            hint,
            "; note: land honours the baseline on {base} and each table this branch adopts with `frob baseline adopt`, but never keys this branch adds to a table {base} already has (BASE001); fix the findings or adopt a new table; `frob rule dismiss` does not unblock land"
        )
        .ok();
    }
    hint
}

// frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
/// One `RULE path: message` entry per new finding; every one is listed, since a cap hid which clone blocks still needed an accept.
fn list_new_findings(new: &[ratchet::FindingNote]) -> Vec<String> {
    new.iter()
        .map(|n| {
            format!(
                "{} {}: {}",
                n.rule,
                n.path.as_deref().unwrap_or("-"),
                n.message
            )
        })
        .collect()
}

// frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
/// The non-blocking, pre-existing and baseline notes appended to the refusal message.
fn refusal_tail(
    verdict: &ratchet::Verdict,
    (has_baseline, used): (bool, Option<&ratchet::BaselineUse>),
    base: &str,
) -> String {
    let (non_blocking, pre_existing) = (verdict.non_blocking, verdict.pre_existing.len());
    let mut tail = String::new();
    if non_blocking > 0 {
        write!(tail, "; and {non_blocking} non-blocking findings").ok();
    }
    if pre_existing > 0 {
        write!(
            tail,
            "; {pre_existing} pre-existing blocking finding(s) on {base} do not block"
        )
        .ok();
    }
    tail.push_str(&baseline_hint(has_baseline, used, base));
    tail
}

// frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
/// The `E-LAND-CHECK-RED` refusal naming only the new blocking findings of `verdict`.
fn refuse(
    report: &frob_check::CheckReport,
    verdict: &ratchet::Verdict,
    (handle, base): (&str, &str),
    (has_baseline, used): (bool, Option<&ratchet::BaselineUse>),
) -> LandError {
    let new = &verdict.new;
    let listed = list_new_findings(new);
    let tail = refusal_tail(verdict, (has_baseline, used), base);
    if is_timeout_only(new) {
        return timeout_refusal(new, handle);
    }
    LandError::Refused(
        Refusal::new(
            "E-LAND-CHECK-RED",
            RefusalClass::GuardNeedsAction,
            format!(
                "frob check --ticket {handle} has {} new blocking finding(s) at or above fail_on ({:?}): {}{tail}",
                new.len(),
                report.fail_on,
                listed.join("; ")
            ),
        )
        .with_command(RemedyCommand::new("frob", "check").flag("ticket", handle)),
    )
}

// frob:ticket 01M9WGXKN1ND6ZSM40H0N40TFZ
/// Fold `rest` into the first refusal: its code, class and remedy stay, the others are listed with their commands.
fn combine_refusals(first: Refusal, rest: &[Refusal]) -> Refusal {
    if rest.is_empty() {
        return first;
    }
    let mut message = format!(
        "{}; {} more problem(s) block this land:",
        first.message,
        rest.len()
    );
    for r in rest {
        write!(message, "\n  - {}: {}", r.code, r.message).ok();
        if let Some(fix) = &r.remedy {
            write!(message, " (fix: {fix})").ok();
        }
    }
    Refusal { message, ..first }
}

// frob:ticket 01M9WGXKN1ND6ZSM40H0N40TFZ
/// Without a lease there is no worktree, so only the ledger-only guards run: evidence and criteria binding.
///
/// Returns the lease refusal `lease`, combined with whichever of those also refuse.
fn unleased_with_guards(
    repo: &Repo,
    cwd_root: &Path,
    here: &Workspace,
    view: &TicketView,
    handle: &str,
    opts: &LandOptions,
    lease: Refusal,
) -> LandError {
    const LEDGER_ONLY: [&str; 3] = [
        frob_evidence::done::CODE_CRITERIA,
        frob_evidence::done::CODE_NO_CRITERIA,
        frob_evidence::class_low::CODE_CLASS_LOW,
    ];
    let root = primary_root(repo).unwrap_or_else(|_| cwd_root.to_path_buf());
    let Ok((evidence, done, _)) = build_guards(here, view.ticket.front.id, &root, opts) else {
        return LandError::Refused(lease);
    };
    let cx = CloseContext {
        ticket: &view.ticket,
        handle,
        outcome: Some(opts.outcome),
    };
    let mut rest = Vec::new();
    if let Err(f) = evidence.check(&cx) {
        rest.push(guard_refusal(f, &cx));
    }
    if let Err(f) = done.check(&cx)
        && LEDGER_ONLY.contains(&f.code.as_str())
    {
        rest.push(guard_refusal(f, &cx));
    }
    tracing::info!(
        extra = rest.len(),
        "land: no lease, reporting the ledger-only guards too"
    );
    LandError::Refused(combine_refusals(lease, &rest))
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// The refusal for a failed close guard on `cx`; a missing-evidence refusal carries its next command structured.
fn guard_refusal(f: frob_ledger::guards::GuardFailure, cx: &CloseContext<'_>) -> Refusal {
    let r = Refusal::new(f.code, RefusalClass::GuardNeedsAction, f.message);
    if r.code == frob_evidence::guard::CODE_MISSING {
        let next = frob_evidence::guard::missing_next_command(cx.handle, cx.ticket.front.category);
        return r.with_command(next);
    }
    match f.remedy {
        Some(c) => r.with_remedy(c),
        None => r,
    }
}

// frob:ticket 01M9WGXKN1ND6ZSM40H0N40TFZ
/// Every refusal from the close guards `ticket close` applies, in guard order.
fn guard_failures(
    cx: &CloseContext<'_>,
    evidence: &EvidenceGuard,
    done: &DoneGuard,
    wt_path: &Path,
) -> Vec<Refusal> {
    let defaults = default_close_guards();
    let design = frob_ledger::design::DesignBoundGuard::new(wt_path);
    let mut guards: Vec<&dyn CloseGuard> = defaults.iter().map(|g| &**g).collect();
    guards.push(evidence);
    guards.push(done);
    guards.push(&design);
    let mut failures = Vec::new();
    for g in guards {
        if let Err(f) = g.check(cx) {
            tracing::info!(guard = g.name(), code = %f.code, "land close guard refused");
            failures.push(guard_refusal(f, cx));
        }
    }
    failures
}

// frob:ticket 01M9WGXKN1ND6ZSM40H0N40TFZ
/// Evaluate the same close guards `ticket close` applies, before anything moves; every refusal is reported together.
fn run_guards(
    view: &TicketView,
    handle: &str,
    (evidence, done, promised): (&EvidenceGuard, &DoneGuard, &[usize]),
    wt_path: &Path,
    opts: &LandOptions,
) -> Result<(), LandError> {
    let shown = with_promised(&view.ticket, promised);
    let cx = CloseContext {
        ticket: &shown,
        handle,
        outcome: Some(opts.outcome),
    };
    let mut failures = guard_failures(&cx, evidence, done, wt_path).into_iter();
    match failures.next() {
        Some(first) => Err(LandError::Refused(combine_refusals(
            first,
            &failures.collect::<Vec<_>>(),
        ))),
        None => Ok(()),
    }
}

/// The pieces of the locked publish.
pub(crate) struct Publish<'a> {
    repo: &'a Repo,
    wt: &'a Repo,
    primary: &'a Path,
    base: &'a str,
    branch: &'a str,
    handle: &'a str,
}

impl Publish<'_> {
    /// True when the base moved past the branch fork only by ledger commits, so the land folds them without `--wait`.
    fn moved_by_ledger_only(&self, dir: &str) -> Result<bool, LandError> {
        let fork = self
            .wt
            .merge_base(&base_ref(self.base), &branch_ref(self.branch))?;
        let now = self.wt.rev_parse(&base_ref(self.base))?;
        let only = ledger_only_ahead(self.wt, fork, now, dir)?;
        tracing::info!(base = self.base, only, "stale base: ledger-only move check");
        Ok(only)
    }

    /// The retryable `E-LAND-STALE` refusal, naming the attempt count once retries ran out.
    fn stale(&self, gave_up_after: Option<u32>) -> LandError {
        let message = match gave_up_after {
            None => format!("{} moved while landing", self.base),
            Some(n) => format!(
                "{} moved while landing; gave up after {n} attempt(s) because the --wait budget is spent",
                self.base
            ),
        };
        LandError::Refused(
            Refusal::new(CODE_STALE, RefusalClass::GuardRetryByWaiting, message).with_command(
                RemedyCommand::new("frob", "land")
                    .arg(self.handle)
                    .flag("wait", "<secs>"),
            ),
        )
    }

    /// After a stale compare-and-swap (frob:ticket ~VMHTBE7): back off, re-merge the moved base and re-check only if code changed.
    ///
    /// Ledger-only moves, and moves that touch nothing in the ticket's affected
    /// cone, cannot change the check verdict, so the check is skipped unless a
    /// cone path differs between the base the branch contained and the new base
    /// (any non-ledger path when the check reported no cone). Nothing is written before
    /// the compare-and-swap succeeds, so a crash here resumes with `frob land`.
    pub(crate) fn recover_stale(
        &self,
        ledger: &Ledger,
        opts: &LandOptions,
        (cone, scope): (Option<&BTreeSet<String>>, &[String]),
        attempt: u32,
        started: Instant,
        budget: Duration,
    ) -> Result<Option<Ratchet>, LandError> {
        let elapsed = started.elapsed();
        if elapsed >= budget {
            tracing::warn!(attempt, ?elapsed, ?budget, "land retry budget spent");
            return Err(self.stale(Some(attempt)));
        }
        let pause = jitter(&opts.retry, attempt, self.handle).min(budget.saturating_sub(elapsed));
        tracing::info!(
            attempt,
            ?pause,
            base = self.base,
            "base moved while landing; retrying"
        );
        std::thread::sleep(pause);
        let had = self
            .wt
            .merge_base(&base_ref(self.base), &branch_ref(self.branch))?;
        let wt_path = self
            .wt
            .work_dir()
            .map(Path::to_path_buf)
            .ok_or_else(|| LandError::Config("not inside a git work tree".to_owned()))?;
        let pre = self.wt.head()?.oid;
        let how = merge_base_in(self.wt, &wt_path, self.base, self.handle)?;
        verify_merge_kept_hunks(self.wt, &wt_path, self.base, self.handle, pre)?;
        let now = self.wt.rev_parse(&base_ref(self.base))?;
        let code_changed = match had {
            Some(old) if old != now => {
                let changes = self.wt.diff_names(&TreeRef::Oid(old), &TreeRef::Oid(now))?;
                touches_cone(&changes, cone, scope, ledger.config())
            }
            Some(_) => false,
            None => true,
        };
        tracing::info!(attempt, merge = %how, code_changed, "stale base re-merged");
        if code_changed {
            // The base moved, so its fingerprints are recomputed for the new tip (the cache is keyed by oid).
            return verify_check(self.wt, &wt_path, ledger, self.handle, self.base, opts).map(Some);
        }
        Ok(None)
    }

    // frob:ticket 01MB853VFAF26V6THZEB5YN1JN
    /// Move the base to `hex`: a fast-forward in the checkout that has it, else a compare-and-swap of the ref from `old`.
    fn move_base(
        &self,
        checked_out: Option<&gob_git::WorktreeInfo>,
        hex: &str,
        old: Oid,
    ) -> Result<crate::git::GitRun, LandError> {
        if let Some(w) = checked_out {
            tracing::info!(base = self.base, at = %Shown::of(&w.path), "fast-forwarding the checked-out base");
            return git(self.repo, &w.path, &["merge", "--ff-only", hex]);
        }
        tracing::info!(
            base = self.base,
            "updating the base ref by compare-and-swap"
        );
        let full = base_ref(self.base);
        git(
            self.repo,
            self.primary,
            &[
                "update-ref",
                "-m",
                "frob land",
                &full,
                hex,
                &old.to_string(),
            ],
        )
    }

    // frob:ticket 01M9GMH1NEJ3Z422JSAZCZ7T0Q
    /// Fast-forward the base branch to the ticket branch tip; `before` runs first in `branch` ref mode.
    ///
    /// In branch ref mode the ledger commits ride on the ticket branch, so
    /// they are written before the tip is read; in trunk mode `before` is not
    /// called (the caller writes them after the base has moved).
    pub(crate) fn advance(
        &self,
        ledger_on_branch: bool,
        before: impl FnOnce() -> Result<(), LandError>,
    ) -> Result<Oid, LandError> {
        let base_oid = self.wt.rev_parse(&base_ref(self.base))?;
        let branch_full = branch_ref(self.branch);
        if self.wt.merge_base(&base_ref(self.base), &branch_full)? != Some(base_oid) {
            return Err(self.stale(None));
        }
        if ledger_on_branch {
            before()?;
        }
        let checked_out = self
            .repo
            .list_worktrees()?
            .into_iter()
            .find(|w| w.branch.as_deref() == Some(self.base));
        let head = self.wt.rev_parse(&branch_full)?;
        if head == base_oid {
            tracing::info!(base = self.base, "base already at the ticket tip");
            return Ok(head);
        }
        let hex = head.to_string();
        let run = self.move_base(checked_out.as_ref(), &hex, base_oid)?;
        if !run.ok() {
            return Err(LandError::Refused(
                Refusal::new(
                    "E-LAND-ADVANCE",
                    RefusalClass::GuardNeedsAction,
                    format!(
                        "could not advance {} to {}: {}",
                        self.base,
                        self.branch,
                        explain_refusal(&run.text)
                    ),
                )
                .with_remedy(format!(
                    "commit or stash local changes in the checkout of {}, then frob land {}",
                    self.base, self.handle
                )),
            ));
        }
        Ok(head)
    }
}

/// A full-jitter backoff for `attempt`: uniform in zero to the doubling ceiling (clock entropy, no rng dependency).
pub(crate) fn jitter(policy: &RetryPolicy, attempt: u32, salt: &str) -> Duration {
    let ceiling = gob_time::backoff_ceiling(policy.backoff_base, policy.backoff_max, attempt);
    gob_time::full_jitter(ceiling, attempt, salt)
}

/// The full ref name of the base branch: resolved by full name, never by a DWIM short name that a concurrent ref change can make ambiguous or stale.
pub(crate) fn base_ref(base: &str) -> String {
    format!("refs/heads/{base}")
}

/// The full ref name of a local branch: by full name, so a tag of the same name can never stand in for it.
pub(crate) fn branch_ref(branch: &str) -> String {
    format!("refs/heads/{branch}")
}

/// Append the `land` event for `branch`, whose commit falls back to the base tip when the branch ref is gone.
fn append_branch_land(
    ledger: &Ledger,
    id: TicketId,
    base: &str,
    branch: &str,
    pushed: bool,
) -> Result<(), LandError> {
    let commit = ledger
        .repo()
        .rev_parse(&format!("refs/heads/{branch}"))
        .or_else(|_| ledger.repo().rev_parse(&base_ref(base)))?
        .to_string();
    let base_ref = base_ref(base);
    append_land(
        ledger,
        id,
        &LandEvent {
            base_ref: &base_ref,
            commit: &commit,
            branch,
            pushed,
        },
    )?;
    Ok(())
}

/// Journal this land as an activity span, total the ticket's inferred activity, and note it on the ticket.
///
/// The land began as long ago as the sum of its top-level stages; the note goes to the ledger only
/// in branch mode, so nothing about activity ever reaches the code branch (frob:ticket 01M48Q2BWRT117K8E163MWHDN2).
/// Activity is observation: failures are logged and yield no totals, never a refused land.
fn summarize_activity(
    ledger: &Ledger,
    (id, common_dir): (TicketId, &Path),
    (stages, on_branch): (&[StageTiming], bool),
) -> Vec<ActivityTotal> {
    let journal = Journal::in_common_dir(common_dir);
    let key = id.to_string();
    let to = ledger.clock().now().unix();
    let spent_ms: u64 = stages
        .iter()
        .filter(|s| !s.name.contains(':'))
        .map(|s| s.ms)
        .sum();
    let from = to - i64::try_from(spent_ms / 1000).unwrap_or(0);
    journal.record_quietly(&key, &Signal::Land { from, to });
    let totals = match journal.summarize(&key, DEFAULT_IDLE_GAP_SECS) {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!(ticket = %id, error = %e, "could not total activity for the land summary");
            return Vec::new();
        }
    };
    let line = summary_line(&totals);
    tracing::info!(ticket = %id, on_branch, summary = %line, "land activity summary");
    if on_branch {
        let note = EventBody::Comment(CommentData {
            subtype: CommentSubtype::Note,
            body: format!("activity: {line}"),
        });
        if let Err(e) = ledger.append(id, note) {
            tracing::warn!(ticket = %id, error = %e, "could not record the activity note");
        }
    }
    totals
}

/// Record the base-CI override note, when one was given, as a decision comment.
fn record_ci_override(
    ledger: &Ledger,
    id: TicketId,
    ci_override: Option<&str>,
) -> Result<(), LandError> {
    if let Some(note) = ci_override {
        ledger.append(
            id,
            EventBody::Comment(CommentData {
                subtype: CommentSubtype::Decision,
                body: note.to_owned(),
            }),
        )?;
        tracing::warn!(ticket = %id, note, "base CI override recorded");
    }
    Ok(())
}

/// Record the `land` event, close the ticket through the guards and audit an evidence bypass.
fn ledger_step(
    ledger: &Ledger,
    id: TicketId,
    guards: (&EvidenceGuard, &DoneGuard, Option<&str>),
    opts: &LandOptions,
    base: &str,
    branch: &str,
    pushed: bool,
) -> Result<(), LandError> {
    append_branch_land(ledger, id, base, branch, pushed)?;
    let (evidence, done, ci_override) = guards;
    record_ci_override(ledger, id, ci_override)?;
    let exempt = done.record_exemption(ledger, id)?;
    tracing::info!(ticket = %id, exempt = exempt.is_some(), "land audited the changelog exemption before closing");
    let defaults = default_close_guards();
    let mut guards: Vec<&dyn CloseGuard> = defaults.iter().map(|g| &**g).collect();
    guards.push(evidence);
    guards.push(done);
    let applied = ledger.close(
        id,
        Some(opts.outcome),
        opts.reason
            .clone()
            .or_else(|| opts.no_evidence_reason.clone())
            .or_else(|| opts.no_changelog_reason.clone())
            .or_else(|| opts.no_regression.as_ref().map(|(_, r)| r.clone())),
        &guards,
    )?;
    if !applied.already {
        // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
        done.record_regression_waiver(ledger, id)?;
        let recorded = evidence.record_bypass(ledger, id)?;
        tracing::info!(ticket = %id, bypass = recorded.is_some(), "land closed the ticket");
    }
    Ok(())
}

/// The warning for a local `base` that lacks commits `origin/<base>` has, or `None` when it has them all, there is no origin, or no tracking ref.
///
/// With `fetch` the tracking ref is refreshed first; an unreachable origin is logged, never fatal, and the stored ref is judged.
// frob:ticket 01M9735GQWZN0SAEA5AZG5DX6G
fn behind_origin_notice(repo: &Repo, base: &str, fetch: bool) -> Option<String> {
    repo.remote_url("origin")?;
    if fetch && let Err(e) = repo.fetch_branch("origin", base) {
        tracing::warn!(base, error = %e, "could not fetch origin before landing");
    }
    let remote_ref = format!("refs/remotes/origin/{base}");
    let remote = repo.rev_parse(&remote_ref).ok()?;
    let shared = repo.merge_base(&base_ref(base), &remote_ref).ok()?;
    (shared != Some(remote)).then(|| {
        format!(
            "local {base} does not contain everything on origin/{base}; this land builds on a stale base and `git push origin {base}` will be rejected or conflict: run `git pull origin {base}`, then land again"
        )
    })
}

/// Push `base` to `origin`; a failure is a warning because the local land is done.
pub(crate) fn push_base(repo: &Repo, base: &str, warnings: &mut Vec<String>) -> bool {
    match repo.push("origin", base) {
        Ok(()) => {
            tracing::info!(base, "base pushed");
            true
        }
        Err(e) => {
            tracing::warn!(error = %e, "push failed after landing");
            warnings.push(format!(
                "landed locally but the push failed: {e}; run `git push origin {base}`"
            ));
            false
        }
    }
}

/// Push the orphan ledger branch to `origin` (no-op success in other modes); a failure is a warning.
///
/// A plain non-force push, so a diverged remote ledger is rejected rather than overwritten.
pub(crate) fn push_ledger(
    repo: &Repo,
    config: &frob_ledger::LedgerConfig,
    warnings: &mut Vec<String>,
) -> bool {
    if config.mode != RefMode::Orphan {
        return true;
    }
    let branch = &config.branch;
    match repo.push("origin", &format!("refs/heads/{branch}")) {
        Ok(()) => {
            tracing::info!(branch, "ledger branch pushed");
            true
        }
        Err(e) => {
            tracing::warn!(error = %e, branch, "ledger push failed after landing");
            warnings.push(format!(
                "W-LAND-LEDGER-PENDING: the ledger push failed: {e}; run `git push origin {branch}`"
            ));
            false
        }
    }
}

// frob:ticket 01M1QDTYR2FFF5HYHVZP2W1WMP
/// The other tickets in `holders` leased on `wt_path` (a series worktree), or `None` when `id` is its last holder.
fn sharing_tickets<'a>(
    holders: impl IntoIterator<Item = (TicketId, &'a Path)>,
    id: TicketId,
    wt_path: &Path,
) -> Option<Vec<TicketId>> {
    let here = canon(wt_path);
    let others: Vec<TicketId> = holders
        .into_iter()
        .filter(|(t, p)| *t != id && canon(p) == here)
        .map(|(t, _)| t)
        .collect();
    (!others.is_empty()).then_some(others)
}

// frob:ticket 01M1QDTYR2FFF5HYHVZP2W1WMP
// frob:ticket 01M93G3TA1XNFDY6PFZZKTAFAV
/// The sibling tickets still holding a live lease on `id`'s worktree; a snapshot failure counts as sharing with an unknown set.
fn shared_with(leases: &LeaseStore, id: TicketId, wt_path: &Path) -> Option<Vec<TicketId>> {
    let held = leases.live_snapshot().map(|live| {
        live.iter()
            .map(|l| (l.ticket, l.holder.worktree.clone()))
            .collect::<Vec<_>>()
    });
    sharing_or_unknown(held, id, wt_path)
}

// frob:ticket 01M93G3TA1XNFDY6PFZZKTAFAV
/// [`sharing_tickets`] over a lease snapshot; a failed snapshot is `Some(empty)`, so the worktree is kept rather than removed from under a sibling.
fn sharing_or_unknown<E: std::fmt::Display>(
    held: Result<Vec<(TicketId, PathBuf)>, E>,
    id: TicketId,
    wt_path: &Path,
) -> Option<Vec<TicketId>> {
    match held {
        Ok(held) => sharing_tickets(held.iter().map(|(t, p)| (*t, p.as_path())), id, wt_path),
        Err(e) => {
            tracing::warn!(error = %e, "lease snapshot failed; keeping the worktree in case a sibling ticket holds it");
            Some(Vec::new())
        }
    }
}

// frob:ticket 01M93G3TA1XNFDY6PFZZKTAFAV
/// The warning for a worktree kept for `siblings` (empty when the lease snapshot failed and sharing could not be ruled out).
fn kept_for_siblings_note(branch: &str, siblings: &[TicketId]) -> String {
    if siblings.is_empty() {
        return format!(
            "the worktree and branch {branch} were kept: the lease snapshot failed, so sibling tickets could not be ruled out"
        );
    }
    format!(
        "the worktree and branch {branch} were kept: {} sibling ticket(s) still hold leases on it; the last land removes it",
        siblings.len()
    )
}

/// Release the lease after landing; a failure is a warning.
fn release(leases: &LeaseStore, id: TicketId, actor: &str, warnings: &mut Vec<String>) {
    match leases.release(id, Some(actor)) {
        Ok(_) => tracing::info!(ticket = %id, "lease released by land"),
        Err(e) => {
            tracing::warn!(error = %e, "lease release failed after landing");
            warnings.push(format!("the lease was not released: {e}"));
        }
    }
}

// frob:ticket 01M41RK1G648EJJNRK4G5RJY40
/// True when `cwd` is `dir` or lies inside it (compared on canonical paths, falling back to the raw ones).
fn is_inside(cwd: &Path, dir: &Path) -> bool {
    let canon = |p: &Path| gob_exec::canonical(p).unwrap_or_else(|_| p.to_path_buf());
    canon(cwd).starts_with(canon(dir))
}

/// Move this process out of the worktree about to be removed: Windows refuses to delete a directory that is some process's cwd, and `land` runs from inside it.
fn leave_worktree(wt_path: &Path, primary: &Path) {
    let Ok(cwd) = std::env::current_dir() else {
        return;
    };
    if !is_inside(&cwd, wt_path) {
        return;
    }
    match std::env::set_current_dir(primary) {
        Ok(()) => tracing::info!(to = %Shown::of(primary), "left the worktree before removing it"),
        Err(e) => tracing::warn!(error = %e, "could not leave the worktree; removal may fail"),
    }
}

/// Suffix of a worktree directory renamed aside and waiting for its background deletion.
const REMOVING_SUFFIX: &str = frob_worktree::gc::removing::SUFFIX;

/// File written inside a worktree just before it is renamed aside: only directories carrying it are swept, so an unrelated `*.removing` sibling is never deleted.
const REMOVING_MARKER: &str = frob_worktree::gc::removing::MARKER;

/// Sweep earlier `.removing` leftovers, then rename `wt_path` aside in one step and delete it on a background thread.
///
/// Deleting a worktree with a large build directory took 4-9 s of the land
/// (frob:ticket 01M4D6NFCDSW5E4FD9X8J3BE8W); a rename is instant, and the caller prunes the
/// now-dangling registration. The process may exit before the deletion finishes: the next
/// land sweeps the `.removing` leftover synchronously (on Windows the deletion is synchronous, so none is left).
/// Returns false when the rename failed (the caller then removes the worktree through git).
// frob:ticket 01M9P4MTHTK4T17H72CDN33QGQ
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn detach_worktree(wt_path: &Path) -> bool {
    let (Some(parent), Some(name)) = (wt_path.parent(), wt_path.file_name()) else {
        return false;
    };
    // Earlier leftovers go first and synchronously, so they never outlive the land that finds them.
    sweep_removing(parent);
    let mut aside_name = name.to_os_string();
    aside_name.push(REMOVING_SUFFIX);
    let aside = parent.join(aside_name);
    if !mark_and_rename(wt_path, &aside) {
        return false;
    }
    tracing::info!(aside = %Shown::of(&aside), "worktree renamed aside; deleting in the background");
    delete_aside(aside);
    true
}

/// Mark `wt_path` for removal and rename it to `aside`; false (logged) when either step failed.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn mark_and_rename(wt_path: &Path, aside: &Path) -> bool {
    if let Err(e) = std::fs::write(wt_path.join(REMOVING_MARKER), b"frob land\n") {
        tracing::warn!(error = %e, "worktree not marked for removal; removing it through git");
        return false;
    }
    if let Err(e) = std::fs::rename(wt_path, aside) {
        tracing::warn!(error = %e, "worktree not renamed aside; removing it through git");
        return false;
    }
    true
}

/// Delete the renamed-aside worktree: here on Windows, on a background thread elsewhere.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn delete_aside(aside: PathBuf) {
    if cfg!(windows) {
        // A thread still deleting when the process exits leaves the `.removing` directory behind, and on
        // Windows the exit comes right after the land; the rename already freed the path, so delete here.
        remove_aside(&aside);
    } else {
        std::thread::spawn(move || remove_aside(&aside));
    }
}

/// Delete every `*.removing` directory directly under `parent` that carries this tool's marker; a failure is warned once, with the OS error.
// frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
fn sweep_removing(parent: &Path) {
    frob_worktree::gc::removing::sweep_marked(parent);
}

/// Delete one renamed-aside worktree directory; a failure is logged.
// frob:ticket 01M9GM7R26RVVRAHX5KET28JAF
fn remove_aside(dir: &Path) {
    match gob_fs::remove_dir_all_if_present(dir) {
        Ok(()) => tracing::info!(dir = %Shown::of(dir), "worktree leftover deletion done"),
        Err(err) => {
            tracing::warn!(dir = %Shown::of(dir), error = %err, "worktree leftover deletion failed");
        }
    }
}

// frob:ticket 01M90HBQ1J7Z5ZMXZR0Y0VT1JE
/// Remove the worktree and its (now merged) branch; failures are warnings because the land is done.
///
/// The branch is deleted only when the worktree is really gone and no remaining worktree has it checked out.
fn remove_worktree(
    repo: &Repo,
    primary: &Path,
    wt_path: &Path,
    branch: &str,
    base: &str,
    warnings: &mut Vec<String>,
) -> bool {
    leave_worktree(wt_path, primary);
    let branch_full = branch_ref(branch);
    let tip = repo.rev_parse(&branch_full).ok().filter(|b| {
        repo.merge_base(&base_ref(base), &branch_full)
            .ok()
            .flatten()
            == Some(*b)
    });
    let gone = drop_worktree(repo, primary, wt_path, warnings);
    let Some(tip) = tip else {
        warnings.push(format!(
            "{branch} is not contained in {base}; the branch was kept"
        ));
        return gone;
    };
    if !gone {
        warnings.push(format!(
            "the worktree could not be removed; the branch {branch} was kept"
        ));
        return false;
    }
    delete_merged_branch(repo, primary, branch, tip, warnings)
}

/// Remove the worktree directory (aside, or through git); false, with a warning, when it failed.
fn drop_worktree(repo: &Repo, primary: &Path, wt_path: &Path, warnings: &mut Vec<String>) -> bool {
    let path = Shown::with_home(wt_path, None).to_string();
    let (label, args) = if detach_worktree(wt_path) {
        ("worktree prune", vec!["worktree", "prune"])
    } else {
        (
            "worktree remove",
            vec!["worktree", "remove", "--force", &path],
        )
    };
    run_cleanup(repo, primary, label, &args, warnings)
}

/// Delete `branch` at the verified `tip`, unless a remaining worktree has it checked out; false when it was kept or failed.
fn delete_merged_branch(
    repo: &Repo,
    primary: &Path,
    branch: &str,
    tip: Oid,
    warnings: &mut Vec<String>,
) -> bool {
    // `update-ref -d` (unlike `branch -d`) does not look at other worktrees, so ask first. `repo` may have been
    // opened inside the worktree that was just removed and then cannot list; the primary checkout can.
    match repo
        .list_worktrees()
        .or_else(|_| Repo::discover(primary).and_then(|main| main.list_worktrees()))
    {
        // A registration whose directory is gone (renamed aside, not yet pruned) holds nothing.
        Ok(all)
            if all
                .iter()
                .any(|w| w.branch.as_deref() == Some(branch) && w.path.is_dir()) =>
        {
            warnings.push(format!(
                "{branch} is checked out in another worktree; the branch was kept"
            ));
            return false;
        }
        Ok(_) => {}
        Err(e) => {
            warnings.push(format!(
                "worktrees not listed ({e}); the branch {branch} was kept"
            ));
            return false;
        }
    }
    // Delete only at the verified tip: a commit pushed to the branch since is not discarded.
    let tip_text = tip.to_string();
    let full = branch_ref(branch);
    run_cleanup(
        repo,
        primary,
        "branch delete",
        &["update-ref", "-d", &full, &tip_text],
        warnings,
    )
}

/// Run one cleanup git command; a failure is a warning and false.
fn run_cleanup(
    repo: &Repo,
    primary: &Path,
    label: &str,
    args: &[&str],
    warnings: &mut Vec<String>,
) -> bool {
    match git(repo, primary, args) {
        Ok(r) if r.ok() => {
            tracing::info!(label, "land cleanup step done");
            true
        }
        Ok(r) => {
            warnings.push(format!("{label} failed: {}", r.text));
            false
        }
        Err(e) => {
            warnings.push(format!("{label} failed: {e}"));
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9TY88AM57NQMH2P8MKPF1NF
    // frob:tests crates/frob-land/src/land.rs::redirected_ref
    #[test]
    fn a_committed_ref_differing_from_the_invoking_one_is_a_redirect() {
        let toml = "[tickets]\nref = \"refs/heads/main\"\n";
        assert_eq!(
            redirected_ref(toml, "refs/heads/dev").as_deref(),
            Some("refs/heads/main")
        );
        assert!(redirected_ref(toml, "refs/heads/main").is_none());
        assert!(redirected_ref("", "refs/heads/dev").is_none());
    }

    fn run_git(repo: &Repo, dir: &Path, args: &[&str]) {
        let run = git(repo, dir, args).expect("spawn git");
        assert!(run.ok(), "git {args:?}: {}", run.text);
    }

    /// Overwrite `m.txt` under `d` with `body`.
    fn write_m(d: &Path, body: &str) {
        std::fs::write(d.join("m.txt"), body).expect("write");
    }

    /// A repo with `dev` at c1, `feat` one commit ahead, and a tag also named `feat` at c1; `feat` is checked out.
    fn shadowed_branch_fixture() -> (tempfile::TempDir, Repo) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(tmp.path()).expect("init");
        let d = tmp.path();
        run_git(&repo, d, &["config", "user.name", "T"]);
        run_git(&repo, d, &["config", "user.email", "t@example.com"]);
        run_git(&repo, d, &["checkout", "-q", "-b", "dev"]);
        write_m(
            d, "one
",
        );
        run_git(&repo, d, &["add", "m.txt"]);
        run_git(&repo, d, &["commit", "-q", "-m", "c1"]);
        run_git(&repo, d, &["tag", "feat"]);
        run_git(&repo, d, &["checkout", "-q", "-b", "feat"]);
        write_m(
            d, "two
",
        );
        run_git(&repo, d, &["commit", "-q", "-am", "c2"]);
        (tmp, repo)
    }

    // frob:ticket 01M9GM7R26RVVRAHX5KET28JAF
    // frob:tests crates/frob-land/src/land.rs::remove_aside
    #[test]
    fn remove_aside_deletes_a_directory_tree_and_tolerates_an_absent_one() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("wt.removing");
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub").join("f.txt"), b"x").unwrap();
        remove_aside(&dir);
        assert!(!dir.exists());
        remove_aside(&dir);
    }

    // frob:ticket 01M9735GQWZN0SAEA5AZG5DX6G
    // frob:tests crates/frob-land/src/land.rs::behind_origin_notice
    #[test]
    fn a_base_behind_origin_warns_and_one_that_has_it_all_does_not() {
        let (tmp, repo) = shadowed_branch_fixture();
        let d = tmp.path();
        assert!(
            behind_origin_notice(&repo, "dev", false).is_none(),
            "no origin"
        );
        run_git(&repo, d, &["remote", "add", "origin", "../nowhere.git"]);
        // Reopen: the first handle holds the config it read before the remote existed.
        let repo = Repo::discover(d).expect("reopen");
        run_git(
            &repo,
            d,
            &["update-ref", "refs/remotes/origin/dev", "refs/heads/feat"],
        );
        let warn = behind_origin_notice(&repo, "dev", false).expect("dev lacks c2");
        assert!(warn.contains("git pull origin dev"), "{warn}");
        run_git(
            &repo,
            d,
            &["update-ref", "refs/remotes/origin/dev", "refs/heads/dev"],
        );
        assert!(behind_origin_notice(&repo, "dev", false).is_none());
    }

    // frob:ticket 01M93G1S1A9TV1NEE1DTTK0PYT
    // frob:tests crates/frob-land/src/land.rs::reset_branch_to
    #[test]
    fn a_failed_reset_of_the_ticket_branch_is_an_error() {
        let (tmp, repo) = shadowed_branch_fixture();
        let missing = Oid::from_hex(&[b'a'; 40]).expect("hex");
        let err = reset_branch_to(&repo, tmp.path(), missing).expect_err("no such commit");
        assert!(err.to_string().contains("could not reset"), "{err}");
    }

    // frob:tests crates/frob-land/src/land.rs::branch_ref
    #[test]
    fn advance_publishes_the_branch_not_a_tag_of_the_same_name() {
        let (tmp, repo) = shadowed_branch_fixture();
        let publish = Publish {
            repo: &repo,
            wt: &repo,
            primary: tmp.path(),
            base: "dev",
            branch: "feat",
            handle: "~X",
        };
        let oid = publish.advance(false, || Ok(())).expect("advance");
        let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
        assert_eq!(oid, tip);
        assert_eq!(repo.rev_parse(&base_ref("dev")).expect("dev"), tip);
    }

    // frob:tests crates/frob-land/src/land.rs::delete_merged_branch
    #[test]
    fn a_branch_checked_out_in_a_worktree_is_not_deleted() {
        let (tmp, repo) = shadowed_branch_fixture();
        let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
        let mut warnings = Vec::new();
        assert!(!delete_merged_branch(
            &repo,
            tmp.path(),
            "feat",
            tip,
            &mut warnings
        ));
        assert_eq!(repo.rev_parse(&branch_ref("feat")).ok(), Some(tip));
    }

    // frob:tests crates/frob-land/src/land.rs::delete_merged_branch
    #[test]
    fn keeping_a_branch_a_worktree_holds_is_a_warning() {
        let (tmp, repo) = shadowed_branch_fixture();
        let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
        let mut warnings = Vec::new();
        delete_merged_branch(&repo, tmp.path(), "feat", tip, &mut warnings);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("checked out"), "{warnings:?}");
    }

    // frob:tests crates/frob-land/src/land.rs::delete_merged_branch
    #[test]
    fn a_branch_no_worktree_holds_is_deleted_at_its_tip() {
        let (tmp, repo) = shadowed_branch_fixture();
        run_git(&repo, tmp.path(), &["checkout", "-q", "dev"]);
        let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
        let mut warnings = Vec::new();
        assert!(delete_merged_branch(
            &repo,
            tmp.path(),
            "feat",
            tip,
            &mut warnings
        ));
        assert!(repo.rev_parse(&branch_ref("feat")).is_err());
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    // frob:tests crates/frob-land/src/land.rs::delete_merged_branch
    #[test]
    fn a_worktree_renamed_aside_no_longer_holds_its_branch() {
        let (tmp, repo) = shadowed_branch_fixture();
        run_git(&repo, tmp.path(), &["checkout", "-q", "dev"]);
        let wt = tmp.path().join("wt");
        let wt_arg = Shown::with_home(&wt, None).to_string();
        run_git(
            &repo,
            tmp.path(),
            &["worktree", "add", "-q", &wt_arg, "feat"],
        );
        std::fs::rename(&wt, tmp.path().join("wt.removing")).expect("rename aside");
        let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
        let mut warnings = Vec::new();
        assert!(delete_merged_branch(
            &repo,
            tmp.path(),
            "feat",
            tip,
            &mut warnings
        ));
        assert!(repo.rev_parse(&branch_ref("feat")).is_err());
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    // frob:tests crates/frob-land/src/land.rs::delete_merged_branch
    #[test]
    fn a_handle_opened_in_the_removed_worktree_still_deletes_the_branch() {
        let (tmp, repo) = shadowed_branch_fixture();
        run_git(&repo, tmp.path(), &["checkout", "-q", "dev"]);
        let wt = tmp.path().join("wt");
        let wt_arg = Shown::with_home(&wt, None).to_string();
        run_git(
            &repo,
            tmp.path(),
            &["worktree", "add", "-q", &wt_arg, "feat"],
        );
        let inside = Repo::discover(&wt).expect("discover in worktree");
        std::fs::rename(&wt, tmp.path().join("wt.removing")).expect("rename aside");
        run_git(&repo, tmp.path(), &["worktree", "prune"]);
        let tip = repo.rev_parse(&branch_ref("feat")).expect("feat tip");
        let mut warnings = Vec::new();
        assert!(delete_merged_branch(
            &inside,
            tmp.path(),
            "feat",
            tip,
            &mut warnings
        ));
        assert!(repo.rev_parse(&branch_ref("feat")).is_err());
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn branch_ref_names_the_heads_namespace() {
        assert_eq!(branch_ref("ticket/x"), "refs/heads/ticket/x");
    }

    /// A stacked successor whose base squash-landed, in a fresh repo: `dev` carries A1 squashed, HEAD is A2.
    fn stacked_fixture() -> (tempfile::TempDir, Repo) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(tmp.path()).expect("init");
        let d = tmp.path();
        run_git(&repo, d, &["config", "user.name", "T"]);
        run_git(&repo, d, &["config", "user.email", "t@example.com"]);
        run_git(&repo, d, &["checkout", "-q", "-b", "dev"]);
        write_m(d, "a\nb\nc\nd\ne\nf\n");
        run_git(&repo, d, &["add", "m.txt"]);
        run_git(&repo, d, &["commit", "-q", "-m", "base"]);
        run_git(&repo, d, &["checkout", "-q", "-b", "a1"]);
        write_m(d, "a\nB1\nc\nd\ne\nf\n");
        run_git(&repo, d, &["commit", "-q", "-am", "a1"]);
        run_git(&repo, d, &["checkout", "-q", "-b", "a2"]);
        write_m(d, "a\nB1\nc\nd\ne2\nf\n");
        run_git(&repo, d, &["commit", "-q", "-am", "a2 feature"]);
        run_git(&repo, d, &["checkout", "-q", "dev"]);
        run_git(&repo, d, &["merge", "-q", "--squash", "a1"]);
        run_git(&repo, d, &["commit", "-q", "-m", "a1 squashed"]);
        run_git(&repo, d, &["checkout", "-q", "a2"]);
        (tmp, repo)
    }

    // frob:ticket 01M5EBD69XGVCXJST8HDSMXVR6
    // frob:tests crates/frob-land/src/land.rs::verify_merge_kept_hunks
    #[test]
    fn the_stale_retry_merge_keeps_a_stacked_successors_hunks() {
        let (tmp, repo) = stacked_fixture();
        let d = tmp.path();
        let pre = repo.head().expect("head").oid;
        let how = merge_base_in(&repo, d, "dev", "~X").expect("merge");
        assert_eq!(how, "merged");
        verify_merge_kept_hunks(&repo, d, "dev", "~X", pre).expect("clean merge passes the check");
        let text = std::fs::read_to_string(d.join("m.txt")).expect("read");
        assert!(text.contains("e2"), "{text}");
    }

    /// Merge `dev` into the current branch but resolve m.txt to dev's copy, dropping the successor's hunks.
    fn lossy_merge(repo: &Repo, d: &Path) {
        run_git(repo, d, &["merge", "-q", "--no-edit", "-s", "ours", "dev"]);
        run_git(repo, d, &["checkout", "dev", "--", "m.txt"]);
        run_git(repo, d, &["commit", "-q", "--amend", "--no-edit"]);
    }

    // frob:ticket 01M7ATYETF63DD8V49QW6C7VZ0
    // frob:tests crates/frob-land/src/land.rs::verify_merge_kept_hunks
    #[test]
    fn a_refused_merge_is_undone_so_the_retry_is_refused_again() {
        let (tmp, repo) = stacked_fixture();
        let d = tmp.path();
        let pre = repo.head().expect("head").oid;
        let dev = repo.merge_base("dev", "dev").expect("dev");
        for attempt in 1..=2 {
            lossy_merge(&repo, d);
            let err = verify_merge_kept_hunks(&repo, d, "dev", "~X", pre).expect_err("drop");
            let code = err.refusal().map(|r| r.code.clone());
            assert_eq!(code.as_deref(), Some("E-LAND-HUNKS-DROPPED"), "{attempt}");
            assert_eq!(repo.head().expect("head").oid, pre, "reset to pre");
            assert_ne!(
                repo.merge_base("dev", "HEAD").expect("mb"),
                dev,
                "the base must not read as already merged on retry"
            );
        }
    }

    // frob:ticket 01M5CW03RV49WAJZQ1B76X0RQ0
    // frob:tests crates/frob-land/src/land.rs::push_ledger
    #[test]
    fn push_ledger_pushes_only_the_orphan_branch_and_warns_on_failure() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo_dir = tmp.path().join("repo");
        let origin = tmp.path().join("origin.git");
        std::fs::create_dir(&repo_dir).expect("mkdir");
        let repo = Repo::init(&repo_dir).expect("init");
        run_git(&repo, tmp.path(), &["init", "-q", "--bare", "origin.git"]);
        run_git(
            &repo,
            &repo_dir,
            &["symbolic-ref", "HEAD", "refs/heads/frob-tickets"],
        );
        run_git(&repo, &repo_dir, &["config", "user.name", "T"]);
        run_git(&repo, &repo_dir, &["config", "user.email", "t@example.com"]);
        run_git(
            &repo,
            &repo_dir,
            &["commit", "-q", "--allow-empty", "-m", "ledger"],
        );
        let orphan = frob_ledger::LedgerConfig {
            mode: RefMode::Orphan,
            ..frob_ledger::LedgerConfig::default()
        };
        let mut warnings = Vec::new();

        // Not orphan: nothing to push, so success without touching the remote.
        assert!(push_ledger(
            &repo,
            &frob_ledger::LedgerConfig::default(),
            &mut warnings
        ));
        // Orphan with no origin: a warning, not an error.
        assert!(!push_ledger(&repo, &orphan, &mut warnings));
        assert!(
            warnings[0].contains("W-LAND-LEDGER-PENDING"),
            "{warnings:?}"
        );

        run_git(
            &repo,
            &repo_dir,
            &["remote", "add", "origin", "../origin.git"],
        );
        assert!(push_ledger(&repo, &orphan, &mut warnings));
        let out = git(&repo, &origin, &["rev-parse", "frob-tickets"]).expect("spawn git");
        assert!(out.ok(), "origin has the ledger branch: {}", out.text);
    }

    // frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
    // frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
    // frob:tests crates/frob-land/src/land.rs::baseline_hint
    // frob:tests crates/frob-land/src/ratchet.rs::BaselineUse.describe
    #[test]
    fn a_red_refusal_names_the_baseline_land_applied_and_what_it_never_honours() {
        assert_eq!(baseline_hint(false, None, "main"), "");
        let hint = baseline_hint(true, None, "main");
        assert!(hint.contains("each table this branch adopts with `frob baseline adopt`"));
        assert!(hint.contains("never keys this branch adds to a table main already has (BASE001)"));
        assert!(hint.contains("`frob rule dismiss` does not unblock land"));
        let mut used = ratchet::BaselineUse {
            from: "main".to_owned(),
            keys: 20,
            muted: 3,
            adopted: Vec::new(),
            adopted_keys: 0,
        };
        let hint = baseline_hint(true, Some(&used), "main");
        assert!(hint.contains("applied the 20 key(s) of frob-baseline.toml on main, muting 3"));
        let only_base = baseline_hint(false, Some(&used), "main");
        assert!(only_base.contains("applied the 20 key(s)") && !only_base.contains("note:"));
        used.adopted = vec!["DOC001".to_owned()];
        used.adopted_keys = 2;
        let hint = baseline_hint(true, Some(&used), "main");
        assert!(
            hint.contains("and the 2 key(s) of the table(s) DOC001 adopted on this ticket branch"),
            "{hint}"
        );
    }

    fn note(rule: &str, message: &str) -> ratchet::FindingNote {
        ratchet::FindingNote {
            fingerprint: "f".to_owned(),
            rule: rule.to_owned(),
            path: None,
            message: message.to_owned(),
        }
    }

    // frob:ticket 01M4HKDJDC1ZMQRHY83TFM9EYJ
    // frob:tests crates/frob-land/src/land.rs::timeout_refusal
    #[test]
    fn a_tool_stage_timeout_refusal_is_retryable_and_says_to_rerun() {
        let new = vec![note(
            "TOOL001",
            "tool stage `cov` (cargo) timed out after 900s",
        )];
        assert!(is_timeout_only(&new));
        let LandError::Refused(r) = timeout_refusal(&new, "T-1") else {
            panic!("expected a refusal");
        };
        assert!(r.class.retryable());
        let remedy = r.remedy.expect("remedy");
        assert_eq!(remedy, "frob land T-1");
        assert!(r.next_command.is_some());
        assert!(r.message.contains("re-run") && r.message.contains("timeout_secs"));
    }

    // frob:ticket 01M4HKDJDC1ZMQRHY83TFM9EYJ
    // frob:tests crates/frob-land/src/land.rs::flaky_refusal
    #[test]
    fn a_flaky_tool_stage_refusal_is_retryable_and_names_the_stage() {
        let new = vec![note("TOOL001", "tool stage `cov` (cargo) exited 1: boom")];
        assert!(tool_failures_only(&new) && !is_timeout_only(&new));
        let LandError::Refused(r) = flaky_refusal(&new, "T-1") else {
            panic!("expected a refusal");
        };
        assert!(r.class.retryable());
        assert!(r.message.contains("cov") && r.message.contains("flaky"));
        assert!(!tool_failures_only(&[note("DUP001", "x")]));
    }

    // frob:ticket 01M4GRV9YMN2VEPCTMMD5ZJPVH
    // frob:tests crates/frob-land/src/land.rs::touches_cone
    #[test]
    fn a_base_move_forces_a_recheck_only_when_it_touches_the_cone() {
        let ledger = frob_ledger::LedgerConfig::default();
        let change = |path: &str| gob_git::ChangedPath {
            path: path.to_owned(),
            kind: gob_git::ChangeKind::Modified,
        };
        let cone: BTreeSet<String> = ["src/a.rs".to_owned()].into_iter().collect();
        let ledger_path = format!("{}/T-1.toml", ledger.dir);
        let scope = ["lib/**".to_owned()];
        let touches = |paths: &[&str], cone: Option<&BTreeSet<String>>| {
            let changes: Vec<_> = paths.iter().map(|p| change(p)).collect();
            touches_cone(&changes, cone, &scope, &ledger)
        };
        assert!(!touches(&[&ledger_path], Some(&cone)));
        assert!(!touches(&["src/other.rs"], Some(&cone)));
        assert!(touches(&["src/a.rs"], Some(&cone)));
        assert!(
            touches(&["lib/new.rs"], Some(&cone)),
            "added under the scope globs"
        );
        assert!(touches(&["src/other.rs"], None));
        assert!(!touches(&[], None));
    }

    // frob:ticket 01M4D6NFCDSW5E4FD9X8J3BE8W
    // frob:tests crates/frob-land/src/land.rs::detach_worktree
    #[test]
    fn a_detached_worktree_vanishes_at_once_and_its_leftover_is_swept() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let wt = tmp.path().join("wt");
        std::fs::create_dir_all(wt.join("src")).expect("mkdir");
        let stale = tmp.path().join(format!("old{REMOVING_SUFFIX}"));
        std::fs::create_dir_all(&stale).expect("stale");
        std::fs::write(stale.join(REMOVING_MARKER), "").expect("marker");
        assert!(detach_worktree(&wt));
        assert!(!wt.exists(), "the worktree path is free immediately");
        assert!(
            !stale.exists(),
            "old leftovers are gone before detach returns"
        );
        sweep_removing(tmp.path());
        assert!(!tmp.path().join(format!("wt{REMOVING_SUFFIX}")).exists());
    }

    // frob:ticket 01M9P4MTHTK4T17H72CDN33QGQ
    // frob:tests crates/frob-land/src/land.rs::detach_worktree
    #[cfg(windows)]
    #[test]
    fn on_windows_detaching_leaves_no_removing_directory_behind() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let wt = tmp.path().join("wt");
        std::fs::create_dir_all(wt.join("src")).expect("mkdir");
        assert!(detach_worktree(&wt));
        assert!(!tmp.path().join(format!("wt{REMOVING_SUFFIX}")).exists());
    }

    // frob:ticket 01M4D6NFCDSW5E4FD9X8J3BE8W
    // frob:tests crates/frob-land/src/land.rs::sweep_removing
    #[test]
    fn the_sweep_spares_a_removing_directory_without_the_marker() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let foreign = tmp.path().join(format!("mine{REMOVING_SUFFIX}"));
        std::fs::create_dir_all(&foreign).expect("foreign");
        std::fs::write(foreign.join("keep.txt"), "x").expect("file");
        let ours = tmp.path().join(format!("ours{REMOVING_SUFFIX}"));
        std::fs::create_dir_all(&ours).expect("ours");
        std::fs::write(ours.join(REMOVING_MARKER), "").expect("marker");
        sweep_removing(tmp.path());
        assert!(
            foreign.join("keep.txt").exists(),
            "the foreign directory survives"
        );
        assert!(!ours.exists(), "the marked directory is deleted");
    }

    // frob:ticket 01M4HNYRZA7ASMMR6388BJN9BQ
    // frob:ticket 01M9GZPNJ2BSX37PBMYKD42ZNN
    // frob:tests crates/frob-land/src/land.rs::Publish.advance
    #[test]
    fn advance_moves_an_unchecked_out_base_by_cas_despite_the_primary_index_lock() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dir = tmp.path().join("repo");
        std::fs::create_dir(&dir).expect("mkdir");
        let repo = Repo::init(&dir).expect("init");
        run_git(&repo, &dir, &["symbolic-ref", "HEAD", "refs/heads/main"]);
        run_git(&repo, &dir, &["config", "user.name", "T"]);
        run_git(&repo, &dir, &["config", "user.email", "t@example.com"]);
        run_git(
            &repo,
            &dir,
            &["commit", "-q", "--allow-empty", "-m", "root"],
        );
        run_git(&repo, &dir, &["branch", "staging"]);
        run_git(&repo, &dir, &["branch", "ticket"]);
        let wt_dir = tmp.path().join("wt");
        run_git(
            &repo,
            &dir,
            &[
                "worktree",
                "add",
                "-q",
                Shown::with_home(&wt_dir, None).as_str(),
                "ticket",
            ],
        );
        run_git(&repo, &wt_dir, &["config", "user.name", "T"]);
        run_git(
            &repo,
            &wt_dir,
            &["commit", "-q", "--allow-empty", "-m", "work"],
        );
        let wt = Repo::discover(&wt_dir).expect("discover");
        let tip = wt.rev_parse("ticket").expect("tip");
        // Another writer holds the primary's index lock for the whole advance.
        let lock = dir.join(".git").join("index.lock");
        std::fs::write(&lock, "").expect("lock");

        let publish = Publish {
            repo: &repo,
            wt: &wt,
            primary: &dir,
            base: "staging",
            branch: "ticket",
            handle: "T",
        };
        let got = publish.advance(false, || Ok(())).expect("advance");
        assert_eq!(got, tip);
        assert_eq!(repo.rev_parse(&base_ref("staging")).expect("base"), tip);
        assert!(lock.exists(), "the index lock was never touched");
    }

    // frob:ticket 01M7ATYEXWQEBT3NPC65JBQCNJ
    // frob:tests crates/frob-land/src/land.rs::code_reached_base
    #[test]
    fn a_done_ticket_whose_branch_is_not_on_the_base_is_not_settled() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dir = tmp.path().join("repo");
        std::fs::create_dir(&dir).expect("mkdir");
        let repo = Repo::init(&dir).expect("init");
        run_git(&repo, &dir, &["symbolic-ref", "HEAD", "refs/heads/main"]);
        run_git(&repo, &dir, &["config", "user.name", "T"]);
        run_git(&repo, &dir, &["config", "user.email", "t@example.com"]);
        run_git(
            &repo,
            &dir,
            &["commit", "-q", "--allow-empty", "-m", "root"],
        );
        run_git(&repo, &dir, &["checkout", "-q", "-b", "ticket/x"]);
        run_git(
            &repo,
            &dir,
            &["commit", "-q", "--allow-empty", "-m", "work"],
        );
        run_git(&repo, &dir, &["checkout", "-q", "main"]);
        assert!(!code_reached_base(&repo, "main", "ticket/x"), "failed FF");
        run_git(&repo, &dir, &["merge", "-q", "--ff-only", "ticket/x"]);
        assert!(code_reached_base(&repo, "main", "ticket/x"));
        run_git(&repo, &dir, &["branch", "-q", "-D", "ticket/x"]);
        assert!(code_reached_base(&repo, "main", "ticket/x"), "gone branch");
    }

    // frob:ticket 01M41RK1G648EJJNRK4G5RJY40
    // frob:tests crates/frob-land/src/land.rs::is_inside
    #[test]
    fn is_inside_is_true_for_the_dir_and_its_descendants_only() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let wt = tmp.path().join("wt");
        let sub = wt.join("src");
        std::fs::create_dir_all(&sub).expect("mkdir");
        let sibling = tmp.path().join("wt-other");
        std::fs::create_dir_all(&sibling).expect("mkdir");
        assert!(is_inside(&wt, &wt));
        assert!(is_inside(&sub, &wt));
        assert!(
            !is_inside(&sibling, &wt),
            "a name prefix is not containment"
        );
        assert!(!is_inside(tmp.path(), &wt));
    }

    // frob:ticket 01M1QDTYR2FFF5HYHVZP2W1WMP
    // frob:tests crates/frob-land/src/land.rs::sharing_tickets
    #[test]
    fn a_series_worktree_is_kept_until_its_last_holder_lands() {
        let (a, b, c) = (TicketId::mint(), TicketId::mint(), TicketId::mint());
        let series = Path::new("/wt/series");
        let other = Path::new("/wt/other");
        let holders = [(a, series), (b, series), (c, other)];
        assert_eq!(sharing_tickets(holders, a, series), Some(vec![b]));
        assert_eq!(sharing_tickets([(a, series), (c, other)], a, series), None);
        assert_eq!(sharing_tickets([(a, series)], a, series), None);
    }

    // frob:ticket 01M93G3TA1XNFDY6PFZZKTAFAV
    // frob:tests crates/frob-land/src/land.rs::sharing_or_unknown
    #[test]
    fn a_failed_lease_snapshot_keeps_the_worktree() {
        let held: Result<Vec<(TicketId, PathBuf)>, String> = Err("boom".to_owned());
        let kept = sharing_or_unknown(held, TicketId::mint(), Path::new("/wt/series"));
        assert_eq!(kept, Some(Vec::new()));
    }

    // frob:ticket 01M93G3TA1XNFDY6PFZZKTAFAV
    // frob:tests crates/frob-land/src/land.rs::kept_for_siblings_note
    #[test]
    fn the_kept_note_says_when_sharing_could_not_be_ruled_out() {
        assert!(kept_for_siblings_note("b", &[]).contains("lease snapshot failed"));
    }

    // frob:ticket 01M5ED9XX1V96EW1F9J9ZK069N
    // frob:tests crates/frob-land/src/land.rs::sole_holder
    #[test]
    fn land_with_no_handle_refuses_when_several_tickets_share_the_worktree() {
        let (a, b) = (TicketId::mint(), TicketId::mint());
        let here = Path::new("/wt/series");
        assert_eq!(sole_holder(&[a], here).unwrap(), a);
        let code = |r: Result<TicketId, LandError>| match r {
            Err(LandError::Refused(r)) => r.code.clone(),
            other => panic!("expected a refusal, got {other:?}"),
        };
        assert_eq!(code(sole_holder(&[a, b], here)), "E-LAND-AMBIGUOUS");
        assert_eq!(code(sole_holder(&[], here)), "E-LAND-NOT-LEASED");
    }

    // frob:ticket 01M9WH4FN2CAV30FX4381A0RVM
    // frob:tests crates/frob-land/src/land.rs::not_in_progress_message
    #[test]
    fn a_todo_ticket_with_a_branch_is_told_to_run_work_which_reuses_it() {
        let text =
            not_in_progress_message("~ABC123", Category::Todo, Some(Path::new("/wt/ABC123")));
        assert!(text.contains("`frob work ~ABC123`"), "{text}");
        assert!(text.contains("ticket/ABC123"), "{text}");
        assert!(text.contains("reuses that existing branch"), "{text}");
    }
}
