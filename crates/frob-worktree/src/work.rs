//! `work`, `start` and `requeue`: lease, worktree, branch and transition in one call.
//!
//! Order for `work`: resolve and vet the ticket, take (or recognise, or steal)
//! the lease, create the worktree on `ticket/<handle>` from the base branch,
//! merge the base, then append the `in-progress` transition carrying the lease
//! summary. A failure after a fresh lease releases it again. A repeat by the
//! same holder (actor plus worktree path) changes nothing and reports
//! `already`; anyone else gets `E-LEASE-HELD` naming the holder. The repository
//! WIP count runs inside the lease-store lock (`acquire_admitting`), so the check
//! and the lease are one critical section.

// frob:ticket 01M40Q3S4T9QTYX0Z1MPAZP9JM

use gob_path::Shown;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use frob_lease::error::SAME_TICKET;
use frob_lease::{Holder, Lease, LeaseError, LeaseStore};
use frob_ledger::model::{Category, CommentSubtype, TicketType};
use frob_ledger::{Ledger, TicketId};
use gob_diagnostics::{Refusal, RefusalClass};
use gob_exec::Program;
use gob_git::{MergeOutcome, Repo};

use crate::anyway::Anyway;
use crate::claim::{E_CLAIM_LOST, Publication, W_CLAIM_UNPUBLISHED};
use crate::config::WorktreeConfig;
use crate::error::WorktreeError;

/// Options of `work`.
#[derive(Debug, Clone, Default)]
pub struct WorkOptions {
    /// Create the worktree here instead of under `[worktree] dir`.
    pub worktree: Option<PathBuf>,
    /// Take over a lease held by someone else, with this reason.
    pub steal: Option<String>,
    /// Start a ticket outside the active cycle anyway, assigning it as an over-commit with this reason.
    pub unplanned: Option<String>,
    /// Seconds to queue for a blocked scope (`work --wait`); 0 refuses at once (frob:ticket 01M41ZRNYEWRY4V2MXT3WMXBBJ).
    pub wait_secs: u64,
    /// Apply the sprint gate (`[pm] sprint_gate`): refuse a ticket outside the active cycle; off in a default `WorkOptions`.
    pub sprint_gate: bool,
    /// Work over someone else's claim instead of refusing `E-CLAIM-LOST` (frob:ticket 01M5CW05JQZKCQKV68ZEQ5WASD).
    pub anyway: Option<Anyway>,
    /// The `[pm] ready_requires` predicates a fresh start must meet (`None` skips the gate; the `work` and `start` verbs set it).
    pub ready_requires: Option<Vec<frob_pm::ReadyRequirement>>,
}

/// What `work` and `start` did.
#[derive(Debug, Clone)]
pub struct Started {
    /// The ticket.
    pub id: TicketId,
    /// Its handle with `~`.
    pub handle: String,
    /// The holder's worktree (the current checkout for `start`).
    pub path: PathBuf,
    /// The branch checked out there (`work` only).
    pub branch: Option<String>,
    /// The lease in force.
    pub lease: Lease,
    /// True when nothing changed: same holder, worktree present, ticket already in progress.
    pub already: bool,
    /// True when this call created the worktree.
    pub created_worktree: bool,
    /// How merging the base went: `up-to-date`, `fast-forward`, `merged` or `conflicts`.
    pub merge: Option<String>,
    /// Paths left conflicted by the base merge.
    pub conflicts: Vec<String>,
    /// The previous holder when the lease was stolen.
    pub stolen_from: Option<Holder>,
    /// Non-fatal notices for the caller.
    pub warnings: Vec<String>,
    /// Briefing lines (co-change partners of the scope); never a gate.
    pub briefing: Vec<String>,
}

/// What `requeue` did.
#[derive(Debug, Clone)]
pub struct Requeued {
    /// The ticket.
    pub id: TicketId,
    /// Its handle with `~`.
    pub handle: String,
    /// The lease that was released, if there was one.
    pub released: Option<Lease>,
    /// True when there was no lease to release and the ticket was not in progress.
    pub already: bool,
}

/// The per-call options of [`Workspace::begin`]: the two reasoned ways past a refusal (stealing a lease, starting unplanned work) and whether the sprint gate applies.
#[derive(Debug, Clone, Copy)]
struct Escapes<'a> {
    steal: Option<&'a str>,
    unplanned: Option<&'a str>,
    sprint_gate: bool,
    wait_secs: u64,
    anyway: Option<&'a Anyway>,
    ready: Option<&'a [frob_pm::ReadyRequirement]>,
}

/// Where the holder works: a fresh worktree for `work`, the current checkout for `start`.
enum Plan {
    Work { override_path: Option<PathBuf> },
    Start { cwd: PathBuf },
}

/// The pieces `work`, `start` and `requeue` combine: ledger, leases and worktree settings.
#[derive(Debug)]
pub struct Workspace<'a> {
    /// The open ledger (also gives the repository and the actor).
    pub ledger: &'a Ledger,
    /// The lease store of the same clone.
    pub leases: &'a LeaseStore,
    /// `[worktree]` settings.
    pub config: &'a WorktreeConfig,
}

impl Workspace<'_> {
    /// Lease the ticket, create its worktree and branch, merge the base and move it to `in-progress`.
    ///
    /// # Errors
    ///
    /// `E-TICKET-NOT-WORKABLE` for epics, done tickets and tickets already in
    /// progress for someone else; `E-LEASE-HELD` when another holder has the
    /// ticket or an overlapping scope; `E-WORKTREE-EXISTS`; ledger and git failures.
    pub fn work(&self, ticket: &str, opts: &WorkOptions) -> Result<Started, WorktreeError> {
        self.begin(
            ticket,
            &Plan::Work {
                override_path: opts.worktree.clone(),
            },
            Escapes {
                steal: opts.steal.as_deref(),
                unplanned: opts.unplanned.as_deref(),
                sprint_gate: opts.sprint_gate,
                wait_secs: opts.wait_secs,
                anyway: opts.anyway.as_ref(),
                ready: opts.ready_requires.as_deref(),
            },
        )
    }

    /// `work` without the worktree: the lease is held for the checkout at `cwd`.
    ///
    /// # Errors
    ///
    /// The same refusals as [`Workspace::work`], minus the worktree ones.
    pub fn start(
        &self,
        ticket: &str,
        cwd: &Path,
        steal: Option<&str>,
    ) -> Result<Started, WorktreeError> {
        self.start_with(
            ticket,
            cwd,
            &WorkOptions {
                steal: steal.map(str::to_owned),
                ..WorkOptions::default()
            },
        )
    }

    /// [`Workspace::start`] with the `steal`, `unplanned` and `sprint_gate` options of `opts` (`worktree` is unused).
    ///
    /// # Errors
    ///
    /// As [`Workspace::start`], plus the cycle gates.
    pub fn start_with(
        &self,
        ticket: &str,
        cwd: &Path,
        opts: &WorkOptions,
    ) -> Result<Started, WorktreeError> {
        let mut started = self.begin(
            ticket,
            &Plan::Start { cwd: clean(cwd) },
            Escapes {
                steal: opts.steal.as_deref(),
                unplanned: opts.unplanned.as_deref(),
                sprint_gate: opts.sprint_gate,
                wait_secs: opts.wait_secs,
                anyway: opts.anyway.as_ref(),
                ready: opts.ready_requires.as_deref(),
            },
        )?;
        self.record_base(&mut started);
        Ok(started)
    }

    /// Pin the current commit as the lease's diff base (frob:ticket 01M4CTV0F8HWA7DPXYYDBE4TDJ); failures are logged, not fatal.
    fn record_base(&self, started: &mut Started) {
        let head = match self.ledger.repo().rev_parse("HEAD") {
            Ok(oid) => oid.to_string(),
            Err(err) => {
                tracing::warn!(%err, "no HEAD commit; the lease keeps no diff base");
                return;
            }
        };
        match self
            .leases
            .set_base(started.id, &started.lease.holder, &head)
        {
            Ok(lease) => started.lease = lease,
            Err(err) => tracing::warn!(%err, "could not record the lease diff base"),
        }
    }

    /// Release the lease on `ticket` and move it back to `todo`.
    ///
    /// # Errors
    ///
    /// A usage error without a reason, `E-LEASE-HELD` when another actor holds a
    /// live lease, `E-TICKET-NOT-WORKABLE` for a done ticket, ledger failures.
    pub fn requeue(&self, ticket: &str, reason: &str) -> Result<Requeued, WorktreeError> {
        if reason.trim().is_empty() {
            return Err(WorktreeError::Usage(
                "requeue needs a non-empty --reason".to_owned(),
            ));
        }
        let id = self.ledger.resolve(ticket)?;
        let view = self.ledger.show(id)?;
        let handle = view.summary.handle.clone();
        if view.summary.category == Category::Done {
            return Err(WorktreeError::not_workable(
                format!("{handle} is done and cannot be requeued"),
                Some(format!("frob ticket reopen {handle} --reason <why>")),
            ));
        }
        let actor = self.ledger.actor()?;
        let released = self
            .leases
            .release(id, Some(&actor))
            .map_err(|e| held_refusal(e, id, &handle))?;
        let mut already = released.is_none();
        if view.summary.category == Category::InProgress {
            let applied =
                self.ledger
                    .transition(id, Category::Todo, None, Some(reason.to_owned()))?;
            already &= applied.already;
        }
        tracing::info!(ticket = %id, released = released.is_some(), reason, "ticket requeued");
        Ok(Requeued {
            id,
            handle,
            released,
            already,
        })
    }

    // frob:ticket 01MB9EGEA7RMYP5A0836RJFM02
    fn begin(
        &self,
        ticket: &str,
        plan: &Plan,
        Escapes {
            steal,
            unplanned,
            sprint_gate,
            wait_secs,
            anyway,
            ready,
        }: Escapes<'_>,
    ) -> Result<Started, WorktreeError> {
        let id = self.ledger.resolve(ticket)?;
        let view = self.ledger.show(id)?;
        let handle = view.summary.handle.clone();
        let scope = match anyway {
            Some(a) if !a.scope.is_empty() => a.scope.clone(),
            _ => view.ticket.front.scope.clone(),
        };
        let actor = self.ledger.actor()?;
        let existing = self.leases.live_lease(id)?;
        let resumed =
            self.resumed_worktree(plan, view.summary.category, &handle, existing.is_some());
        let (path, branch) =
            self.locate(plan, &handle, existing.as_ref(), &actor, resumed.as_deref());
        let holder = Holder {
            actor,
            worktree: path.clone(),
        };
        let leased = existing.is_some() || resumed.is_some();
        vet(view.summary.ty, view.summary.category, &handle, leased)?;
        // An in-progress ticket with a live lease already holds its slot (re-entry, steal).
        let needs_slot = !(view.summary.category == Category::InProgress && existing.is_some());
        if needs_slot {
            // frob:ticket 01MA2P3MG9DJQ2G7W84P5191G9
            if let Some(required) = ready {
                crate::ready_gate::check(&handle, &view.ticket.front, required)?;
            }
            self.cycle_gates((id, view.summary.class, &handle), sprint_gate, unplanned)?;
        }
        let taking = crate::wip::Taking {
            id,
            handle: &handle,
            class: view.summary.class,
        };
        let (lease, fresh, stolen_from) =
            self.take_waiting(taking, needs_slot, (&holder, &scope), steal, wait_secs)?;
        let (claim, built) =
            match self.claim_and_build(plan, (id, &handle), &lease, branch.as_deref(), anyway) {
                Ok(done) => done,
                Err(e) => {
                    if fresh {
                        self.rollback(id, &holder);
                    }
                    return Err(e);
                }
            };
        let summary = format!(
            "lease: {} in {}; scope: {}; ttl {}s",
            holder.actor,
            self.ledger_path(&path),
            lease.scope.join(", "),
            lease.ttl_secs
        );
        let applied = match self
            .ledger
            .transition(id, Category::InProgress, None, Some(summary))
        {
            Ok(a) => a,
            Err(e) => {
                if fresh {
                    self.rollback(id, &holder);
                }
                return Err(e.into());
            }
        };
        if let Some(prev) = &stolen_from {
            self.note_steal(id, prev, &holder, steal.unwrap_or_default())?;
        }
        let mut warnings = Vec::new();
        warnings.extend(claim);
        warnings.extend(self.scope_notes(id, &handle, &lease.scope, &view.ticket.front.labels));
        if !built.conflicts.is_empty() {
            warnings.push(format!(
                "merging the base left {} conflicted path(s); resolve them in {}",
                built.conflicts.len(),
                Shown::of(&path)
            ));
        }
        let already = !fresh && stolen_from.is_none() && !built.created && applied.already;
        tracing::info!(ticket = %id, path = %Shown::of(&path), already, created = built.created, "ticket started");
        Ok(Started {
            briefing: crate::cochange_brief::briefing(&path, &lease.scope),
            id,
            handle,
            path,
            branch,
            lease,
            already,
            created_worktree: built.created,
            merge: built.merge,
            conflicts: built.conflicts,
            stolen_from,
            warnings,
        })
    }

    // frob:ticket 01MB9EGEA7RMYP5A0836RJFM02
    /// The notices about a lease scope: empty, or entries that match no tracked file.
    fn scope_notes(
        &self,
        id: TicketId,
        handle: &str,
        scope: &[String],
        labels: &[String],
    ) -> Vec<String> {
        let mut notes = Vec::new();
        if scope.is_empty() {
            notes.push(format!(
                "{handle} has an empty scope; SCOPE001 will flag every changed file"
            ));
        }
        notes.extend(frob_lease::unmatched::scope_warnings(
            self.ledger.repo(),
            id,
            scope,
            labels,
        ));
        notes
    }

    /// Record on the ticket that `holder` stole its lease from `prev`.
    fn note_steal(
        &self,
        id: TicketId,
        prev: &Holder,
        holder: &Holder,
        why: &str,
    ) -> Result<(), WorktreeError> {
        let note = format!(
            "lease stolen from {} in {} by {} in {}: {why}",
            prev.actor,
            self.ledger_path(&prev.worktree),
            holder.actor,
            self.ledger_path(&holder.worktree),
        );
        self.ledger.comment(id, CommentSubtype::Note, &note)?;
        Ok(())
    }

    /// Publish the claim, then build the worktree; the caller rolls the lease back on error.
    fn claim_and_build(
        &self,
        plan: &Plan,
        (id, handle): (TicketId, &str),
        lease: &Lease,
        branch: Option<&str>,
        anyway: Option<&Anyway>,
    ) -> Result<(Option<String>, Built), WorktreeError> {
        let claim = self.claim(plan, (id, handle), lease, branch, anyway)?;
        let built = self.build(plan, id, handle, lease, branch)?;
        Ok((claim, built))
    }

    /// The cycle gates for a ticket taking a fresh slot: no overdue cycle, and inside the active one (or started `unplanned`).
    fn cycle_gates(
        &self,
        taking: (TicketId, frob_ledger::model::Class, &str),
        sprint_gate: bool,
        unplanned: Option<&str>,
    ) -> Result<(), WorktreeError> {
        let (_, class, handle) = taking;
        crate::cycle_gate::check_overdue(self.ledger, class, handle)?;
        crate::cycle_gate::check_sprint(self.ledger, sprint_gate, taking, unplanned)
    }

    /// The current checkout when it is this ticket's own linked worktree and the ticket is in progress with no live lease.
    ///
    /// That is a resumed run whose lease expired: `work` re-leases it here (the
    /// inferred heartbeat of D105). Acquiring still refuses when another holder
    /// leased an overlapping scope since, so a steal is never renewed across.
    fn resumed_worktree(
        &self,
        plan: &Plan,
        category: Category,
        handle: &str,
        leased: bool,
    ) -> Option<PathBuf> {
        if leased || category != Category::InProgress || !matches!(plan, Plan::Work { .. }) {
            return None;
        }
        let repo = self.ledger.repo();
        let here = repo.work_dir()?;
        let branch = format!("ticket/{}", handle.trim_start_matches('~'));
        let own =
            repo.is_linked_worktree() && repo.current_branch().ok()?.as_deref() == Some(&branch);
        tracing::debug!(handle, here = %Shown::of(here), own, "work: resumed worktree check");
        own.then(|| clean(here))
    }

    /// [`Workspace::take`], queueing as a fair waiter for up to `wait_secs` while an overlapping lease or earlier waiter blocks (frob:ticket 01M41ZRNYEWRY4V2MXT3WMXBBJ).
    fn take_waiting(
        &self,
        taking: crate::wip::Taking<'_>,
        needs_slot: bool,
        (holder, scope): (&Holder, &[String]),
        steal: Option<&str>,
        wait_secs: u64,
    ) -> Result<(Lease, bool, Option<Holder>), WorktreeError> {
        let id = taking.id;
        let deadline = std::time::Instant::now() + wait_duration(wait_secs);
        let cap = Duration::from_secs(self.leases.config().waiter_ttl_secs.max(3) / 3)
            .min(Duration::from_secs(2));
        let mut pause = Duration::from_millis(50);
        let mut queued = false;
        let result = loop {
            let taken = self.take(taking, needs_slot, holder, scope, steal);
            let blocked = match &taken {
                Err(WorktreeError::Refused(r)) => {
                    r.code == "E-LEASE-QUEUED"
                        || (r.code == "E-LEASE-HELD" && !r.message.contains(SAME_TICKET))
                }
                _ => false,
            };
            if !blocked || wait_secs == 0 || std::time::Instant::now() >= deadline {
                break taken;
            }
            if let Err(e) = self.leases.enqueue(id, holder, scope) {
                break Err(e.into());
            }
            if !queued {
                tracing::info!(ticket = %id, wait_secs, "queued for lease");
                queued = true;
            }
            std::thread::sleep(
                pause.min(deadline.saturating_duration_since(std::time::Instant::now())),
            );
            pause = (pause * 2).min(cap);
        };
        if queued && let Err(e) = self.leases.dequeue(id) {
            tracing::warn!(ticket = %id, error = %e, "leaving the wait queue failed");
        }
        result
    }

    /// Acquire the lease (or steal it): the lease, whether it is new, and the previous holder when stolen.
    ///
    /// The WIP count runs inside the lease-store lock (when `needs_slot`), so it
    /// and the lease write cannot interleave with another `work`.
    fn take(
        &self,
        taking: crate::wip::Taking<'_>,
        needs_slot: bool,
        holder: &Holder,
        scope: &[String],
        steal: Option<&str>,
    ) -> Result<(Lease, bool, Option<Holder>), WorktreeError> {
        let (id, handle) = (taking.id, taking.handle);
        let limits = crate::wip::Limits {
            repo: self.leases.repo_limit(),
            expedite_max: self.leases.expedite_max(),
        };
        let admit = |live: &[Lease]| {
            if needs_slot {
                crate::wip::check(self.ledger, live, limits, taking)
            } else {
                Ok(())
            }
        };
        match self.leases.acquire_admitting(id, holder, scope, admit) {
            Ok(a) => Ok((a.lease, !a.already, None)),
            Err(WorktreeError::Lease(LeaseError::Held { ticket, .. }))
                if steal.is_some() && ticket == id =>
            {
                let reason = steal.unwrap_or_default();
                let s = self.leases.steal(id, holder, reason)?;
                Ok((s.lease, false, Some(s.previous)))
            }
            Err(WorktreeError::Lease(e)) => Err(held_refusal(e, id, handle)),
            Err(e) => Err(e),
        }
    }

    /// Publish the claim (create-only push of the ticket branch at the base tip) before a fresh worktree is made.
    ///
    /// Nothing is pushed for `start`, for an existing worktree, or without a remote.
    ///
    /// With `anyway`, losing the race is not a refusal: the claim stays
    /// theirs, the work proceeds and a note records the reason.
    // frob:ticket 01M5CW04QCRZ860BZMT46BECG2
    // frob:ticket 01M5CW05JQZKCQKV68ZEQ5WASD
    fn claim(
        &self,
        plan: &Plan,
        (id, handle): (TicketId, &str),
        lease: &Lease,
        branch: Option<&str>,
        anyway: Option<&Anyway>,
    ) -> Result<Option<String>, WorktreeError> {
        let (Plan::Work { .. }, Some(branch)) = (plan, branch) else {
            return Ok(None);
        };
        if lease.holder.worktree.join(".git").exists() {
            return Ok(None);
        }
        let base = base_branch(self.ledger);
        let published =
            crate::claim::publish(self.ledger.repo(), branch, &base, &self.ledger.actor()?)?;
        if let (Publication::Lost { tip }, Some(anyway)) = (&published, anyway) {
            crate::anyway::record(self.ledger, id, anyway, branch, tip)?;
            return Ok(Some(format!(
                "worked over the claim on {branch} at {tip}: {}",
                anyway.reason
            )));
        }
        let note = self.record_claim(&published, (id, branch, &base), lease.agent.as_deref())?;
        if let Publication::Moved { tip } = &published {
            let mut msg = format!("resumed your claim on {branch} from another clone at {tip}");
            if let Some(n) = note {
                msg.push_str("; ");
                msg.push_str(&n);
            }
            return Ok(Some(msg));
        }
        if let Publication::Lost { tip } = &published {
            let report = crate::claim_park::handle_loss(
                self.ledger,
                &crate::claim_park::LostClaim {
                    id,
                    handle: handle.trim_start_matches('~'),
                    branch,
                    base: &base,
                    tip,
                },
            )?;
            return Err(WorktreeError::Refused(
                Refusal::new(
                    E_CLAIM_LOST,
                    RefusalClass::GuardNeedsAction,
                    format!("{handle} is already claimed: {report} ({branch} exists on the remote)"),
                )
                .with_remedy(format!(
                    "pick another ticket; if the claim is yours from another clone, fetch {branch} and resume there, or rerun with `--anyway --reason <why>`"
                )),
            ));
        }
        Ok(match published {
            Publication::Unpublished(why) => Some(format!(
                "{W_CLAIM_UNPUBLISHED}: {handle} is claimed here only; others may take it until a sync publishes {branch} ({why})"
            )),
            _ => note,
        })
    }

    /// Append the `take`/`move`/`renew` lease event for a published claim and push the ledger; a warning when the push did not land.
    ///
    /// Nothing is recorded for an unpublished or lost claim (a sync writes the missing event once the branch is out).
    // frob:ticket 01M5DBVSNP24G2WVGGSHP5YGDE
    fn record_claim(
        &self,
        published: &Publication,
        (id, branch, base): (TicketId, &str, &str),
        agent: Option<&str>,
    ) -> Result<Option<String>, WorktreeError> {
        let Some(op) = crate::claim_record::op_for(published) else {
            return Ok(None);
        };
        let repo = self.ledger.repo();
        let observed = match published {
            Publication::Moved { tip } => tip.clone(),
            Publication::Resumed => repo
                .rev_parse(&format!("refs/heads/{branch}"))
                .or_else(|_| repo.rev_parse(base))?
                .to_string(),
            _ => repo.rev_parse(base)?.to_string(),
        };
        crate::claim_record::record(
            self.ledger,
            op,
            &crate::claim_record::Claimed {
                id,
                branch,
                observed: &observed,
                agent,
            },
        )
    }

    /// Create (or recognise) the worktree and merge the base into it.
    fn build(
        &self,
        plan: &Plan,
        id: TicketId,
        handle: &str,
        lease: &Lease,
        branch: Option<&str>,
    ) -> Result<Built, WorktreeError> {
        let (Plan::Work { .. }, Some(branch)) = (plan, branch) else {
            return Ok(Built::default());
        };
        let path = &lease.holder.worktree;
        let base = base_branch(self.ledger);
        let repo = self.ledger.repo();
        let exists = path.join(".git").exists();
        if !exists {
            let occupied = dir_occupied(path)
                .map_err(|e| WorktreeError::Config(format!("reading {}: {e}", Shown::of(path))))?;
            if occupied {
                return Err(WorktreeError::PathExists(path.clone()));
            }
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    WorktreeError::Config(format!("creating {}: {e}", Shown::of(parent)))
                })?;
            }
            require_committed_config(repo, &self.primary_root(), &base)?;
            repo.worktree_add(path, branch, &base)?;
            // frob:ticket 01M4MNBNM0WGTXGH93PEV48F78
            let aged = normalize_mtimes(repo, path);
            // frob:ticket 01M4S28S5N358QCYR9A4XM1NC0
            isolate_build_dir(path);
            // frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
            let primary = self.primary_root();
            ignore_inside_repo(
                &primary,
                &worktree_parent(&primary, self.config),
                path,
                repo.common_dir(),
            );
            // frob:ticket 01M4DPJJW8D3KXZVTEN5D4WN5G
            seed_caches(&self.primary_root());
            // frob:ticket 01M5MMEYZXZW5MNXSTMZ9F7SRN
            let venv = crate::python_env::ensure_worktree_venv(
                repo.runner(),
                &Program::Tool {
                    name: "uv".to_owned(),
                },
                &primary,
                path,
            );
            tracing::debug!(?venv, "worktree python environment");
            // frob:ticket 01M4NX4T2TPAM4RXM43173HKCF
            let hook = crate::post_commit::install_post_commit_hook(repo.common_dir());
            tracing::debug!(?hook, "speculative-check post-commit hook");
            tracing::info!(ticket = %id, handle, path = %Shown::of(path), branch, base = %base, aged, "worktree created");
        }
        let (merge, conflicts) = if exists {
            (None, Vec::new())
        } else {
            match repo.merge_branch(path, &base)? {
                MergeOutcome::UpToDate => (Some("up-to-date".to_owned()), Vec::new()),
                MergeOutcome::FastForward => (Some("fast-forward".to_owned()), Vec::new()),
                MergeOutcome::Merged => (Some("merged".to_owned()), Vec::new()),
                MergeOutcome::Conflicts(c) => (Some("conflicts".to_owned()), c),
            }
        };
        Ok(Built {
            created: !exists,
            merge,
            conflicts,
        })
    }

    fn rollback(&self, id: TicketId, holder: &Holder) {
        match self.leases.release(id, Some(&holder.actor)) {
            Ok(_) => tracing::warn!(ticket = %id, "lease rolled back after a failed start"),
            Err(e) => tracing::error!(ticket = %id, error = %e, "lease rollback failed"),
        }
    }

    /// The holder's worktree path and branch for `plan`.
    ///
    /// Without an explicit path a live lease of the same actor sitting in the
    /// same parent directory is reused, so a handle that grew longer since the
    /// worktree was made does not orphan it.
    fn locate(
        &self,
        plan: &Plan,
        handle: &str,
        existing: Option<&Lease>,
        actor: &str,
        resumed: Option<&Path>,
    ) -> (PathBuf, Option<String>) {
        match plan {
            Plan::Start { cwd } => (cwd.clone(), None),
            Plan::Work { override_path } => {
                let name = handle.trim_start_matches('~');
                let path = match override_path {
                    Some(p) if p.is_absolute() => clean(p),
                    Some(p) => clean(&self.cwd().join(p)),
                    None if let Some(here) = resumed => clean(here),
                    None => {
                        let computed = self.default_path(name);
                        existing
                            .filter(|l| {
                                l.holder.actor == actor
                                    && l.holder.worktree.parent() == computed.parent()
                            })
                            .map_or(computed, |l| l.holder.worktree.clone())
                    }
                };
                let dir_name = path
                    .file_name()
                    .map_or_else(|| name.to_owned(), crate::pathtext::name_text);
                (path, Some(format!("ticket/{dir_name}")))
            }
        }
    }

    fn cwd(&self) -> PathBuf {
        self.ledger
            .repo()
            .work_dir()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
    }

    // frob:ticket 01M41PM9TCJ8MJQREJ733PZ67A
    /// `path` as a ledger event may record it: relative to the repository's parent directory, never absolute.
    ///
    /// A path outside that directory keeps only its last two components, so no
    /// home directory or user name reaches a pushed ledger.
    pub fn ledger_path(&self, path: &Path) -> String {
        let primary = self.primary_root();
        let base = primary.parent().unwrap_or(&primary);
        ledger_relative(path, base)
    }

    fn primary_root(&self) -> PathBuf {
        primary_root(self.ledger)
    }

    fn default_path(&self, name: &str) -> PathBuf {
        worktree_parent(&self.primary_root(), self.config).join(name)
    }
}

// frob:ticket 01M424QEMYGC9VZZYX9BZXZK29
/// The primary checkout of the repository behind `ledger`: the first worktree git lists, else the current directory.
pub fn primary_root(ledger: &Ledger) -> PathBuf {
    let repo = ledger.repo();
    repo.list_worktrees()
        .ok()
        .and_then(|w| w.into_iter().next().map(|i| i.path))
        .or_else(|| repo.work_dir().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

// frob:ticket 01M424QEMYGC9VZZYX9BZXZK29
/// The directory `[worktree] dir` names for the primary checkout `primary`, cleaned of `.` and `..`.
pub fn worktree_parent(primary: &Path, config: &WorktreeConfig) -> PathBuf {
    let repo_name = primary
        .file_name()
        .map_or_else(|| "repo".to_owned(), crate::pathtext::name_text);
    let dir = PathBuf::from(config.dir.replace("{repo}", &repo_name));
    let parent = if dir.is_absolute() {
        dir
    } else {
        primary.join(dir)
    };
    clean(&parent)
}

/// What creating the worktree did.
#[derive(Debug, Default)]
struct Built {
    created: bool,
    merge: Option<String>,
    conflicts: Vec<String>,
}

/// The short name of the base branch: `[tickets] ref` without `refs/heads/`.
pub fn base_branch(ledger: &Ledger) -> String {
    let r = &ledger.config().ref_name;
    r.strip_prefix("refs/heads/").unwrap_or(r).to_owned()
}

/// Refuse tickets that cannot be worked; `leased` lets an in-progress ticket through to the lease check, which names the holder.
fn vet(
    ty: TicketType,
    category: Category,
    handle: &str,
    leased: bool,
) -> Result<(), WorktreeError> {
    if ty == TicketType::Epic {
        return Err(WorktreeError::not_workable(
            format!("{handle} is an epic; work one of its children"),
            Some(format!("frob ticket show {handle}")),
        ));
    }
    match category {
        Category::Todo | Category::Triage => Ok(()),
        Category::InProgress if leased => Ok(()),
        Category::InProgress => Err(WorktreeError::not_workable(
            format!("{handle} is in progress with no live lease"),
            Some(format!("frob ticket requeue {handle} --reason <why>")),
        )),
        Category::Done => Err(WorktreeError::not_workable(
            format!("{handle} is done"),
            Some(format!("frob ticket reopen {handle} --reason <why>")),
        )),
    }
}

/// Turn a held lease into the refusal for `work`, with the right remedy; pass other errors through.
fn held_refusal(e: LeaseError, id: TicketId, handle: &str) -> WorktreeError {
    if let LeaseError::Queued { waiter, .. } = &e {
        let remedy = format!(
            "ticket {waiter} is queued first for this scope; rerun with `frob work {handle} --wait <secs>` to queue behind it"
        );
        return match e.to_refusal() {
            Some(r) => WorktreeError::Refused(r.with_remedy(remedy)),
            None => e.into(),
        };
    }
    let LeaseError::Held { ticket, .. } = &e else {
        return e.into();
    };
    let remedy = if *ticket == id {
        format!("frob work {handle} --steal --reason <why>")
    } else {
        format!("wait for lease holder of {ticket} to finish, then rerun: frob work {handle}")
    };
    match e.to_refusal() {
        Some(r) => WorktreeError::Refused(r.with_remedy(remedy)),
        None => WorktreeError::Refused(Refusal::new(
            "E-LEASE-HELD",
            RefusalClass::GuardRetryByWaiting,
            e.to_string(),
        )),
    }
}

/// Refuse a worktree when the primary checkout has a `frob.toml` that `base` does not contain, since the new worktree would start without it.
///
/// `frob init` leaves `frob.toml`, `.gitattributes` and `.gitignore` uncommitted; every frob verb in a worktree cut
/// from such a base then fails `E-NO-CONFIG`.
// frob:ticket 01M9GMN8EM4GEHMTJW1SY81SV0
fn require_committed_config(repo: &Repo, primary: &Path, base: &str) -> Result<(), WorktreeError> {
    if !primary.join("frob.toml").is_file() {
        return Ok(());
    }
    if repo.read_blob_at(base, "frob.toml")?.is_some() {
        return Ok(());
    }
    Err(WorktreeError::Refused(
        Refusal::new(
            "E-WORK-CONFIG-UNCOMMITTED",
            RefusalClass::GuardNeedsAction,
            format!(
                "frob.toml exists in the main checkout but is not committed on {base}, so a ticket worktree cut from {base} would have no frob.toml (every frob verb there would fail E-NO-CONFIG); `frob init` leaves it, .gitattributes and .gitignore uncommitted"
            ),
        )
        .with_remedy(format!(
            "commit the init files on {base} (git add frob.toml .gitattributes .gitignore, then git commit), then rerun frob work"
        )),
    ))
}

/// Lexically resolve `.` and `..` so equal paths compare equal.
pub fn clean(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// `path` relative to `base` with `/` separators; outside `base`, its last two components.
// frob:ticket 01M41PM9TCJ8MJQREJ733PZ67A
fn ledger_relative(path: &Path, base: &Path) -> String {
    let join = |p: &Path| {
        p.components()
            .filter_map(|c| match c {
                Component::Normal(n) => Some(crate::pathtext::name_text(n)),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("/")
    };
    if let Ok(rel) = path.strip_prefix(base) {
        return join(rel);
    }
    let names: Vec<String> = join(path).split('/').map(str::to_owned).collect();
    let keep = names.len().saturating_sub(2);
    names[keep..].join("/")
}

/// Longest `--wait` honoured; a larger value would overflow `Instant`.
const MAX_WAIT_SECS: u64 = 365 * 86_400;

/// How long a wait of `wait_secs` lasts, capped at a year.
fn wait_duration(wait_secs: u64) -> Duration {
    Duration::from_secs(wait_secs.min(MAX_WAIT_SECS))
}

/// The wall-clock time `commit_secs` after the Unix epoch, `None` when it is out of range.
fn commit_time(commit_secs: u64) -> Option<std::time::SystemTime> {
    std::time::UNIX_EPOCH.checked_add(Duration::from_secs(commit_secs))
}

/// Set the mtime of every tracked file of the checkout at `root` that is newer than its HEAD commit back to the commit time; returns how many files were aged.
///
/// Cargo freshness compares source mtimes with the build's dep-info, so a checkout made after the last
/// build of the same commit would otherwise recompile every workspace crate. Call it right after the
/// checkout is created, before anything edits it: files changed later keep a newer mtime and rebuild.
/// Best effort: any failure leaves mtimes as they are and returns the count so far (frob:ticket 01M4MNBNM0WGTXGH93PEV48F78).
pub fn normalize_mtimes(repo: &Repo, root: &Path) -> usize {
    let Some(commit_secs) = git_out(repo, root, &["log", "-1", "--format=%ct", "HEAD"])
        .and_then(|t| t.trim().parse::<u64>().ok())
    else {
        tracing::debug!(root = %Shown::of(root), "no commit time; mtimes left alone");
        return 0;
    };
    let Some(listing) = git_out(repo, root, &["ls-files", "-z"]) else {
        return 0;
    };
    let Some(when) = commit_time(commit_secs) else {
        tracing::debug!(commit_secs, "commit time out of range; mtimes left alone");
        return 0;
    };
    let mut aged = 0;
    for rel in listing.split('\0').filter(|r| !r.is_empty()) {
        let file = root.join(rel);
        let Ok(meta) = std::fs::symlink_metadata(&file) else {
            continue;
        };
        if !meta.is_file() || meta.modified().is_ok_and(|m| m <= when) {
            continue;
        }
        // Windows needs write access to set times (a read-only handle is refused); Unix does not, so a
        // read-only file falls back to the plain open.
        if std::fs::OpenOptions::new()
            .write(true)
            .open(&file)
            .or_else(|_| std::fs::File::open(&file))
            .and_then(|f| f.set_modified(when))
            .is_ok()
        {
            aged += 1;
        }
    }
    aged
}

/// Stdout of `git <args>` in `cwd` through the repository's runner, or `None` when it fails.
// frob:ticket 01M9NBRZHGB4SMA1XS42T3QTGX
fn git_out(repo: &Repo, cwd: &Path, args: &[&str]) -> Option<String> {
    let opts = gob_git::GitOpts::with_timeout(std::time::Duration::from_secs(60));
    let out = repo.git(cwd, args, &opts).ok()?;
    out.ok().then_some(out.stdout)
}

/// State directories whose shared cache a new worktree is seeded for.
const SEEDED_STATE_DIRS: [&str; 2] = [".frob", ".grimble"];

/// Seed each product's repository-shared cache from the primary checkout's own cache when the shared one does not exist yet.
///
/// Best effort: failures are logged by `gob_cache::seed_shared` and the checks run cold.
// frob:ticket 01M4DPJJW8D3KXZVTEN5D4WN5G
pub fn seed_caches(primary: &Path) {
    for state_dir in SEEDED_STATE_DIRS {
        let outcome = gob_cache::seed_shared(primary, state_dir);
        tracing::debug!(state_dir, ?outcome, "worktree cache seeding");
    }
}

/// Legacy directory (under `<common>/frob/`) every worktree used to share as its cargo target; only gc still knows it.
pub const SHARED_TARGET_DIR: &str = "land-target";

/// Give `checkout` its own build directory: a link to the legacy shared `land-target` is removed.
///
/// A target shared across checkouts leaks: workspace members hash identically in every worktree
/// and `normalize_mtimes` makes their artifacts look equally fresh, so one worktree's
/// `target/debug/<bin>` (and its stale rlibs, TOOL001 E0004) were served to another's build,
/// including `cargo dev gen all --check` running a foreign gob-dev. Registry dependencies stay
/// cheap through sccache. A real `target` directory is left alone; cargo creates a missing one.
// frob:ticket 01M4D6NFCDSW5E4FD9X8J3BE8W
// frob:ticket 01M4S28S5N358QCYR9A4XM1NC0
// frob:ticket 01M4H8NECMX7XBS1J6FDWRJEZV
// frob:ticket 01M6812E1C7E0EFX0G26DH06AQ
// frob:ticket 01MB99PBY3RCXY6YXMTWCB48ZT
pub fn isolate_build_dir(checkout: &Path) {
    let link = checkout.join("target");
    let state = target_state(&link);
    act_on_target(state, &link);
}

/// What the checkout's `target` path is.
#[derive(Clone, Copy)]
enum TargetState {
    /// A symlink, shared with other checkouts.
    Shared,
    /// A real directory or file of its own.
    Own,
    /// Nothing there yet.
    Fresh,
}

/// Classify the `target` path by its link metadata; read-only.
// frob:ticket 01MB99PBY3RCXY6YXMTWCB48ZT
fn target_state(link: &Path) -> TargetState {
    match std::fs::symlink_metadata(link) {
        Ok(meta) if meta.file_type().is_symlink() => TargetState::Shared,
        Ok(_) => TargetState::Own,
        Err(_) => TargetState::Fresh,
    }
}

/// Unlink a shared target; leave an own or missing one alone.
// frob:ticket 01MB99PBY3RCXY6YXMTWCB48ZT
fn act_on_target(state: TargetState, link: &Path) {
    match state {
        TargetState::Shared => unlink_shared_target(link),
        TargetState::Own => {
            tracing::debug!(link = %Shown::of(link), "checkout already has its own build directory");
        }
        TargetState::Fresh => {
            tracing::debug!(link = %Shown::of(link), "checkout builds in a fresh target");
        }
    }
}

/// Remove the shared-target symlink at `link`, logging the outcome.
fn unlink_shared_target(link: &Path) {
    match std::fs::remove_file(link) {
        Ok(()) => {
            tracing::info!(link = %Shown::of(link), "shared build directory link removed; checkout builds in its own target");
        }
        Err(e) => {
            tracing::warn!(error = %e, link = %Shown::of(link), "shared build link not removed");
        }
    }
}

/// Directory (under `<common>/frob/`) of the warm cargo target the persistent land checkout owns alone.
pub const LAND_CHECKOUT_TARGET_DIR: &str = "land-checkout-target";

/// Point the persistent land checkout's `target/` at its own warm directory, never the ticket-shared one.
///
/// Ticket worktrees write `land-target` concurrently; sharing it let another ticket's stale
/// artifacts break the land check (TOOL001 E0004 from a foreign `Lang::C`) and forced a manual
/// `cargo clean` before each land. A link left by the old layout (to `land-target`) is repointed.
// frob:ticket 01M6812E1C7E0EFX0G26DH06AQ
pub fn own_land_build_dir(common: &Path, checkout: &Path) {
    link_build_dir(common, checkout, LAND_CHECKOUT_TARGET_DIR);
}

/// True when symlink `link` points anywhere but `<name>` or dangles.
fn link_needs_repair(link: &Path, name: &str) -> bool {
    let stale = std::fs::read_link(link)
        .map_or(true, |t| t.file_name() != Some(std::ffi::OsStr::new(name)));
    stale || std::fs::metadata(link).is_err()
}

/// Remove a stale build-directory link; false (after logging) when it could not be removed.
fn drop_stale_link(link: &Path) -> bool {
    match std::fs::remove_file(link) {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!(error = %e, "dangling link not removed; cargo stages run cold");
            false
        }
    }
}

/// Link `checkout/target` to `<common>/frob/<name>`; a link to anywhere else is replaced.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn link_build_dir(common: &Path, checkout: &Path, name: &str) {
    let link = checkout.join("target");
    if !link_slot_is_free(&link, name) {
        return;
    }
    let Some(shared) = shared_build_dir(common, name) else {
        return;
    };
    exclude_target(common);
    #[cfg(unix)]
    match std::os::unix::fs::symlink(&shared, &link) {
        Ok(()) => {
            tracing::info!(shared = %Shown::of(&shared), checkout = %Shown::of(checkout), "checkout shares the land build directory");
        }
        Err(e) => {
            tracing::warn!(error = %e, "build directory not shared; cargo stages run cold");
        }
    }
    #[cfg(not(unix))]
    tracing::debug!(shared = %Shown::of(&shared), checkout = %Shown::of(checkout), "build directory sharing is unix-only");
}

/// Whether nothing blocks a new link at `link`: it is absent, or a dangling link was just dropped.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn link_slot_is_free(link: &Path, name: &str) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(link) else {
        return true;
    };
    if meta.file_type().is_symlink() && link_needs_repair(link, name) {
        tracing::warn!(link = %Shown::of(link), "dangling build directory link; repairing");
        return drop_stale_link(link);
    }
    tracing::debug!(link = %Shown::of(link), "checkout already has a build directory");
    false
}

/// Create `<common>/frob/<name>` and return its canonical path; `None` (logged) when that fails.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn shared_build_dir(common: &Path, name: &str) -> Option<PathBuf> {
    let shared = common.join("frob").join(name);
    if let Err(e) = std::fs::create_dir_all(&shared) {
        tracing::warn!(error = %e, dir = %Shown::of(&shared), "shared build directory not created; cargo stages run cold");
        return None;
    }
    // Canonical and absolute: `common` may be spelled through a worktree's git dir
    // (`.git/worktrees/<T>/../..`), which dangles once that worktree is removed.
    match gob_exec::canonical(&shared) {
        Ok(p) => Some(p),
        Err(e) => {
            tracing::warn!(error = %e, dir = %Shown::of(&shared), "shared build directory not canonicalized; cargo stages run cold");
            None
        }
    }
}

/// Whether `path` is a directory holding at least one entry; false when it does not exist.
///
/// # Errors
/// The read error when the directory exists but cannot be listed, so the caller never treats it as empty.
// frob:ticket 01M9120GCZAERH8BEK1FJ7HGB4
fn dir_occupied(path: &Path) -> std::io::Result<bool> {
    match std::fs::read_dir(path) {
        Ok(mut entries) => Ok(entries.next().is_some()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Make git ignore a `/target` entry of any kind: the `target/` pattern of a `.gitignore` matches
/// directories only, so the shared-build symlink would show as an untracked file (and as a SCOPE001 target).
fn exclude_target(common: &Path) {
    exclude_line(common, "/target");
}

/// The text of `path`, empty when it does not exist; `None` (logged) when it exists but cannot be read, so the caller never overwrites what it could not see.
fn read_existing_text(path: &Path) -> Option<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(String::new()),
        Err(e) => {
            tracing::warn!(path = %Shown::of(path), error = %e, "git exclude unreadable; left untouched");
            None
        }
    }
}

/// Append `line` to `<common>/info/exclude` unless an identical line is already there; true when it was added.
///
/// An exclude file that cannot be read (for instance one holding non-UTF-8 patterns) is left exactly as it is.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn exclude_line(common: &Path, line: &str) -> bool {
    let path = common.join("info").join("exclude");
    let Some(text) = read_existing_text(&path) else {
        return false;
    };
    let Some(next) = with_exclude_line(text, line) else {
        return false;
    };
    write_exclude(common, &path, &next, line)
}

/// `text` with `line` appended, or `None` when an identical line is already there.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn with_exclude_line(text: String, line: &str) -> Option<String> {
    if text.lines().any(|l| l.trim() == line) {
        return None;
    }
    let mut next = text;
    if !next.is_empty() && !next.ends_with('\n') {
        next.push('\n');
    }
    next.push_str(line);
    next.push('\n');
    Some(next)
}

/// Write `next` to the exclude file `path` under `common`; true when it was written (a failure is logged).
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn write_exclude(common: &Path, path: &Path, next: &str, line: &str) -> bool {
    let result = std::fs::create_dir_all(common.join("info"))
        .and_then(|()| gob_fs::write_atomic(path, next.as_bytes()));
    match result {
        Ok(()) => {
            tracing::info!(path = %Shown::of(path), line, "added a git exclude");
            true
        }
        Err(e) => {
            tracing::warn!(path = %Shown::of(path), line, error = %e, "could not add a git exclude");
            false
        }
    }
}

// frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
/// The anchored `.gitignore` line that hides `target` inside the checkout `primary`, or `None` when it lies outside it (or is the checkout itself).
pub fn ignore_line(primary: &Path, target: &Path) -> Option<String> {
    let rel = target.strip_prefix(primary).ok()?;
    let mut text = String::new();
    for c in rel.components() {
        if !text.is_empty() {
            text.push('/');
        }
        text.push_str(&crate::pathtext::name_text(c.as_os_str()));
    }
    if text.is_empty() {
        return None;
    }
    let mut line = String::from("/");
    for ch in text.chars() {
        if matches!(ch, '*' | '?' | '[' | '\\' | ' ' | '#' | '!') {
            line.push('\\');
        }
        line.push(ch);
    }
    line.push('/');
    Some(line)
}

// frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
/// Make git ignore the worktree directory when `[worktree] dir` puts it inside the checkout; true when a line was added.
///
/// The ignored entry is the configured parent when `path` lives under it, else `path` itself; a
/// location outside `primary` (the default `../{repo}-wt`, or a `dir` that escapes) is left alone,
/// and a line already in `.gitignore` or `info/exclude` is never repeated.
pub fn ignore_inside_repo(primary: &Path, parent: &Path, path: &Path, common: &Path) -> bool {
    let target = if path.starts_with(parent) {
        parent
    } else {
        path
    };
    let Some(line) = ignore_line(primary, target) else {
        tracing::debug!(path = %Shown::of(path), "worktree lies outside the checkout; nothing to ignore");
        return false;
    };
    let tracked = gob_fs::read_repo_file_capped(primary, ".gitignore", gob_fs::MAX_CONFIG_BYTES)
        .ok()
        .flatten()
        .unwrap_or_default();
    let bare = line.trim_end_matches('/');
    if tracked
        .lines()
        .any(|l| matches!(l.trim(), t if t == line || t == bare))
    {
        tracing::debug!(line, ".gitignore already ignores the worktree directory");
        return false;
    }
    exclude_line(common, &line)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9120GCZAERH8BEK1FJ7HGB4
    // frob:tests dir_occupied
    #[test]
    fn a_directory_is_occupied_only_when_it_has_entries() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("wt");
        assert!(!dir_occupied(&sub).unwrap());
        std::fs::create_dir(&sub).unwrap();
        assert!(!dir_occupied(&sub).unwrap());
        std::fs::write(sub.join("f"), "x").unwrap();
        assert!(dir_occupied(&sub).unwrap());
        assert!(dir_occupied(&sub.join("f")).is_err());
    }

    // frob:tests wait_duration
    #[test]
    fn a_huge_wait_is_capped_instead_of_overflowing() {
        assert_eq!(wait_duration(0), Duration::ZERO);
        assert_eq!(wait_duration(5), Duration::from_secs(5));
        assert_eq!(wait_duration(u64::MAX), Duration::from_secs(MAX_WAIT_SECS));
    }

    // frob:tests commit_time
    #[test]
    fn an_out_of_range_commit_time_is_none() {
        assert_eq!(
            commit_time(7),
            Some(std::time::UNIX_EPOCH + Duration::from_secs(7))
        );
        assert_eq!(commit_time(u64::MAX), None);
    }
}
