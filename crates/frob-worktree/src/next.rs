//! `frob work --next`: pick the best doable ticket and claim it in one step, retrying on a lost race (`distributed-tickets.md` section 3.3, scenarios 23 and 31).
//!
//! Each attempt is an ordinary [`Workspace::work`], whose create-only claim
//! push is the atomic step. A candidate somebody else took first (lost claim,
//! held or queued lease, no longer workable, outside the sprint) is skipped for
//! this call and the next candidate in `doable` order is tried; anything else
//! (an overdue cycle, a WIP limit, git failures) ends the call because every
//! candidate would fail the same way.

// frob:ticket 01M5CW05BZQR83F5SJTQEH8MRN

use std::collections::HashSet;

use frob_ledger::TicketId;
use frob_ledger::claim_agent::{ActivityTimes, observation_for};
use frob_ledger::claim_hold::{
    ClaimRecord, Pause, blocker_since, detect_pauses, effective_observation,
};
use frob_ledger::claim_window::{ClaimWindows, HolderKind, IdleStatus};
use frob_ledger::event::{Event, EventBody, LeaseOp};
use frob_ledger::guards::NoLeases;
use frob_ledger::model::{Category, LinkKind};
use gob_diagnostics::{Refusal, RefusalClass, RemedyCommand};

use crate::activity::{
    ClaimObservation, DEFAULT_BOT_IDENTITIES, ObservedClaims, commit_facts, observed_path,
};
use crate::claim::{E_CLAIM_LOST, remote_claim, sync_settings};
use crate::cycle_gate::NOT_IN_CYCLE_CODE;
use crate::error::WorktreeError;
use crate::evict::{
    EvictContext, EvictOutcome, EvictRequest, ParkRecord, check_evictable, evict, evictions_today,
    since_reclaim,
};
use crate::work::{Started, WorkOptions, Workspace};

/// Refusal code when `work --next` found no ticket it could claim.
pub const E_NO_DOABLE: &str = "E-NO-DOABLE-TICKET";

/// Most candidates one `work --next` tries before giving up.
pub const MAX_ATTEMPTS: usize = 8;

/// Refusal codes that mean "this candidate is taken or unsuitable, try the next".
const SKIPPABLE: [&str; 5] = [
    E_CLAIM_LOST,
    "E-LEASE-HELD",
    "E-LEASE-QUEUED",
    "E-TICKET-NOT-WORKABLE",
    NOT_IN_CYCLE_CODE,
];

/// True when a refusal with `code` only rules out one candidate, so `work --next` moves on.
#[must_use]
pub fn is_skippable(code: &str) -> bool {
    SKIPPABLE.contains(&code)
}

/// Fetch the claim branch tip into its remote-tracking ref; false when the fetch did not complete.
// frob:ticket 01M5DZJ96SRX543SR1N51DGJH0
pub(crate) fn fetch_claim_tip(
    repo: &gob_git::Repo,
    remote: &str,
    branch: &str,
    timeout: std::time::Duration,
) -> Result<bool, WorktreeError> {
    let refspec = format!("+refs/heads/{branch}:refs/remotes/{remote}/{branch}");
    Ok(matches!(
        repo.fetch_refs(remote, &[refspec], timeout)?,
        gob_git::RemoteRun::Done
    ))
}

/// One claim's inputs to [`assess_claim`].
pub(crate) struct Assessed<'a> {
    /// Observation-file key (the full ticket id).
    pub key: &'a str,
    /// The claim branch tip just fetched.
    pub tip: &'a str,
    /// The live lease on the ticket.
    pub lease: &'a frob_lease::Lease,
    /// The ticket's class, which picks the idle window.
    pub class: frob_ledger::model::Class,
    /// The ticket's own `claim_idle_days` override, when set.
    pub ticket_days: Option<u32>,
    /// Current unix time.
    pub now: i64,
    /// The eviction policy.
    pub policy: &'a EvictPolicy,
    /// The ticket's hold and reclaim record.
    pub record: &'a ClaimRecord,
    /// The ticket's ledger events, whose holder-written soft activity counts.
    pub events: &'a [Event],
    /// The pauses (blocked, queued) that forgive idle time, from [`Workspace::claim_pauses`].
    pub pauses: &'a [Pause],
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// The default bot identities whose commits never count as activity.
fn default_bots() -> Vec<String> {
    DEFAULT_BOT_IDENTITIES
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// Fold the claim's new tip commits and holder-written events into `observed`.
fn record_observations(
    repo: &gob_git::Repo,
    observed: &mut ObservedClaims,
    a: &Assessed<'_>,
) -> Result<(), WorktreeError> {
    let bots = default_bots();
    let since = observed.claims.get(a.key).and_then(|c| c.tip.clone());
    let commits = commit_facts(repo, a.tip, since.as_deref()).map_err(WorktreeError::Config)?;
    observed.observe_tip(a.key, a.tip, &commits, &bots, a.now);
    for event in a.events {
        observed.observe_event(a.key, event, &a.lease.holder.actor, a.now);
    }
    Ok(())
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// The claim's activity times: its start, the first hard sighting and the latest soft sign.
fn activity_times(seen: Option<&ClaimObservation>, a: &Assessed<'_>) -> ActivityTimes {
    let soft = [
        seen.and_then(|c| c.soft.as_ref()).map(|s| s.first_seen),
        a.lease.touched_at.map(gob_time::Stamp::unix),
    ]
    .into_iter()
    .flatten()
    .max();
    ActivityTimes {
        claim_start: a.lease.acquired_at.unix(),
        hard: seen.and_then(|c| c.hard.as_ref()).map(|s| s.first_seen),
        soft,
    }
}

/// The idle status of the claim in `a` from what `observed` already holds; reads no git and no network.
// frob:ticket 01M5DCZ3PVHP2ZNP9SVYFFQSVP
// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
pub(crate) fn claim_status(observed: &ObservedClaims, a: &Assessed<'_>) -> IdleStatus {
    let times = activity_times(observed.claims.get(a.key), a);
    let windows = &a.policy.windows;
    let raw = observation_for(
        windows,
        &times,
        a.lease.holder_kind(),
        a.class,
        a.ticket_days,
    );
    let obs = effective_observation(&raw, a.record.hold.as_ref(), a.pauses, a.now, windows);
    windows.status(&obs, a.now, a.policy.utc_offset_secs)
}

/// Record this clone's observation of a claim tip and build the [`EvictContext`] judging its idleness.
// frob:ticket 01M5DZJ96SRX543SR1N51DGJH0
pub(crate) fn assess_claim(
    repo: &gob_git::Repo,
    observed: &mut ObservedClaims,
    a: &Assessed<'_>,
) -> Result<EvictContext, WorktreeError> {
    record_observations(repo, observed, a)?;
    let windows = &a.policy.windows;
    let status = claim_status(observed, a);
    Ok(EvictContext {
        online: true,
        window_secs: status.window_secs.and_then(|w| u64::try_from(w).ok()),
        idle_secs: u64::try_from(status.idle_secs).unwrap_or(0),
        held_or_paused: a.record.held_at(a.now)
            || a.pauses.iter().any(|p| !p.is_capped(a.now, windows)),
        evictions_today: evictions_today(&observed.evictions, a.now, a.policy.utc_offset_secs),
        evict_rate: windows.evict_rate(),
        since_reclaim_secs: since_reclaim(a.record.reclaimed_at, a.now),
        in_ci: a.policy.in_ci,
    })
}

/// True when `holder` (claiming since `acquired`) is the holder re-creating a claim that was evicted from it and not yet recorded as reclaimed.
fn is_unrecorded_reclaim(
    events: &[Event],
    record: &ClaimRecord,
    holder: &str,
    acquired: i64,
) -> bool {
    let last_evict = events
        .iter()
        .filter_map(|e| match &e.body {
            EventBody::Lease(l) if l.op == LeaseOp::Evict => {
                Some((e.at.unix(), l.holder.as_deref()))
            }
            _ => None,
        })
        .max_by_key(|(at, _)| *at);
    last_evict.is_some_and(|(at, evicted)| {
        evicted == Some(holder) && acquired >= at && record.reclaimed_at.is_none_or(|r| r < at)
    })
}

/// The pauses from a ticket's links: each open `blocked-by` target (since the link was added, else `acquired`) and the land train.
// frob:ticket 01M5E0F8MC9XT2PCCB9XG6E8X3
fn pauses_from_links(
    links: &[&frob_ledger::ops::LinkView],
    acquired: i64,
    queued_since: Option<i64>,
    events: &[Event],
) -> Vec<Pause> {
    let blockers: Vec<(String, i64)> = links
        .iter()
        .filter(|l| l.kind == LinkKind::BlockedBy && l.handle.is_some())
        .filter(|l| l.category != Some(Category::Done))
        .map(|l| {
            let since = blocker_since(events, l.id).unwrap_or(acquired);
            (l.handle.clone().unwrap_or_default(), since)
        })
        .collect();
    detect_pauses(&blockers, queued_since)
}

impl Workspace<'_> {
    /// The pauses `lease`'s claim on `view`'s ticket is under: open `blocked-by` links and the land train.
    // frob:ticket 01M5E0F8MC9XT2PCCB9XG6E8X3
    pub(crate) fn claim_pauses(
        view: &frob_ledger::ops::TicketView,
        lease: &frob_lease::Lease,
        events: &[Event],
    ) -> Vec<Pause> {
        let links: Vec<&frob_ledger::ops::LinkView> =
            view.outgoing.iter().chain(&view.incoming).collect();
        let queued = lease.queued.then(|| lease.renewed_at.unix());
        let pauses = pauses_from_links(&links, lease.acquired_at.unix(), queued, events);
        tracing::debug!(ticket = %lease.ticket, pauses = pauses.len(), "claim pauses assessed");
        pauses
    }

    /// The claim record of `id`, first recording a reclaim when the evicted holder has re-pushed its claim.
    // frob:ticket 01M5E1MXHT9FNMKTH8EAYDK1H2
    pub(crate) fn note_reclaim(
        &self,
        id: TicketId,
        lease: &frob_lease::Lease,
        now: i64,
    ) -> Result<ClaimRecord, WorktreeError> {
        let key = id.to_string();
        let mut record = self.claim_record(&key)?;
        if is_unrecorded_reclaim(
            &self.ledger.events(id)?,
            &record,
            &lease.holder.actor,
            lease.acquired_at.unix(),
        ) {
            self.record_reclaim(&key, &lease.holder.actor)?;
            record.reclaimed_at = Some(now);
        }
        Ok(record)
    }

    /// Claim the first doable ticket that `work` accepts, trying at most `max_attempts` candidates.
    ///
    /// The `doable` order is the shared comparator (class, priority, age).
    /// Waiting for a blocked scope is disabled per candidate: a blocked one is
    /// skipped instead.
    ///
    /// # Errors
    ///
    /// [`E_NO_DOABLE`] when no candidate could be claimed; the first
    /// non-skippable refusal or failure from `work` otherwise.
    pub fn work_next(
        &self,
        opts: &WorkOptions,
        max_attempts: usize,
    ) -> Result<Started, WorktreeError> {
        let per_candidate = WorkOptions {
            wait_secs: 0,
            ..opts.clone()
        };
        let mut skipped: HashSet<TicketId> = HashSet::new();
        let mut lost = Vec::new();
        for attempt in 1..=max_attempts {
            let candidate = self
                .ledger
                .doable(&NoLeases)?
                .into_iter()
                .find(|s| !skipped.contains(&s.id));
            let Some(candidate) = candidate else { break };
            tracing::info!(attempt, ticket = %candidate.id, "work --next: trying candidate");
            match self.work(&candidate.handle, &per_candidate) {
                Ok(started) => return Ok(started),
                Err(WorktreeError::Refused(r)) if is_skippable(&r.code) => {
                    tracing::warn!(attempt, ticket = %candidate.id, code = %r.code, "work --next: candidate unavailable; trying the next");
                    skipped.insert(candidate.id);
                    lost.push(format!("{} ({})", candidate.handle, r.code));
                }
                Err(e) => return Err(e),
            }
        }
        tracing::warn!(tried = lost.len(), "work --next: nothing claimable");
        let message = if lost.is_empty() {
            "no doable ticket is available to claim".to_owned()
        } else {
            format!("every doable ticket tried was taken: {}", lost.join(", "))
        };
        Err(WorktreeError::Refused(
            Refusal::new(E_NO_DOABLE, RefusalClass::GuardRetryByWaiting, message)
                .with_command(RemedyCommand::new("frob", "ticket list").switch("doable")),
        ))
    }
}

/// What `work --next` needs to evict an idle agent claim (`[claims] evict_agent = "auto"`).
// frob:ticket 01M5DJW52ZBQRYN9ZSTGSJJYF3
#[derive(Debug, Clone)]
pub struct EvictPolicy {
    /// The `[claims]` windows, `evict_agent` and `evict_rate`.
    pub windows: ClaimWindows,
    /// Offset of the local timezone from UTC, for the daily eviction count.
    pub utc_offset_secs: i64,
    /// True when running in CI, where eviction never happens.
    pub in_ci: bool,
}

/// A claim `work --next` evicted to make room for itself.
// frob:ticket 01M5DJW52ZBQRYN9ZSTGSJJYF3
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evicted {
    /// Handle of the evicted ticket.
    pub handle: String,
    /// The previous holder.
    pub holder: String,
    /// The parked ref that preserves the holder's work.
    pub parked: String,
}

/// True when a refused explicit `work ~X` should try evicting the holder: the claim was lost and the policy auto-evicts agents.
// frob:ticket 01M5DFKXZZDX2431STJ5W10BBD
#[must_use]
pub fn evicts_over_lost_claim(code: &str, policy: Option<&EvictPolicy>) -> bool {
    let go = code == E_CLAIM_LOST && policy.is_some_and(|p| p.windows.evict_agent_auto());
    tracing::debug!(
        code,
        go,
        "work ~X: considering eviction of the claim holder"
    );
    go
}

impl Workspace<'_> {
    /// [`Workspace::work`] for one named ticket; when its claim is held by an idle holder the policy lets us evict, evict it and claim again.
    ///
    /// # Errors
    ///
    /// As [`Workspace::work`]; eviction trouble (not idle, human holder, flap, offline) is logged
    /// and ends in the original refusal.
    // frob:ticket 01M5DFKXZZDX2431STJ5W10BBD
    pub fn work_over_idle_claim(
        &self,
        ticket: &str,
        opts: &WorkOptions,
        policy: Option<&EvictPolicy>,
    ) -> Result<Started, WorktreeError> {
        let first = self.work(ticket, opts);
        let (Err(WorktreeError::Refused(r)), Some(p)) = (&first, policy) else {
            return first;
        };
        if !evicts_over_lost_claim(&r.code, policy) {
            return first;
        }
        match self.evict_claim_confirming(ticket, "idle claim evicted by work", p, &mut |_| false) {
            Ok(done) => {
                tracing::info!(handle = %done.handle, holder = %done.holder, parked = %done.parked, "work ~X: evicted an idle claim");
                self.work(ticket, opts)
            }
            Err(e) => {
                tracing::info!(error = %e, "work ~X: claim not evictable; keeping the original refusal");
                first
            }
        }
    }
}

impl Workspace<'_> {
    /// [`Workspace::work_next`], and when nothing is claimable and the policy allows it, evict one idle agent claim and claim that ticket.
    ///
    /// # Errors
    ///
    /// As [`Workspace::work_next`]; eviction trouble is logged and ends in the
    /// original [`E_NO_DOABLE`] refusal.
    // frob:ticket 01M5DJW52ZBQRYN9ZSTGSJJYF3
    pub fn work_next_evicting(
        &self,
        opts: &WorkOptions,
        max_attempts: usize,
        policy: Option<&EvictPolicy>,
    ) -> Result<Started, WorktreeError> {
        let first = self.work_next(opts, max_attempts);
        let (Err(WorktreeError::Refused(r)), Some(policy)) = (&first, policy) else {
            return first;
        };
        if r.code != E_NO_DOABLE || !policy.windows.evict_agent_auto() {
            return first;
        }
        match self.evict_one_idle_agent(policy) {
            Ok(Some(done)) => {
                tracing::info!(handle = %done.handle, holder = %done.holder, parked = %done.parked, "work --next: evicted an idle agent claim");
                self.work_next(opts, max_attempts)
            }
            Ok(None) => first,
            Err(e) => {
                tracing::warn!(error = %e, "work --next: eviction failed; reporting nothing claimable");
                first
            }
        }
    }

    /// Evict the first agent-held in-progress claim whose idle window has elapsed, if any qualifies.
    ///
    /// Preconditions are those of `check_evictable`: online, window elapsed
    /// by this clone's own observation, under `evict_rate`, not in CI.
    ///
    /// # Errors
    ///
    /// [`WorktreeError`] from the ledger, the lease store or git.
    // frob:ticket 01M5DJW52ZBQRYN9ZSTGSJJYF3
    // frob:ticket 01MB7ZX9AS8ZNY1029N0CWEXPW
    #[allow(clippy::too_many_lines)]
    pub fn evict_one_idle_agent(
        &self,
        policy: &EvictPolicy,
    ) -> Result<Option<Evicted>, WorktreeError> {
        let repo = self.ledger.repo();
        let (remote, timeout) = sync_settings(repo);
        let path = observed_path(repo);
        let mut observed = ObservedClaims::load(&path);
        let now = self.ledger.clock().now().unix();
        let evictor = self.ledger.actor()?;
        for lease in self.leases.live_snapshot()? {
            if lease.queued || lease.holder_kind() != HolderKind::Agent {
                continue;
            }
            let view = self.ledger.show(lease.ticket)?;
            if view.summary.category != Category::InProgress {
                continue;
            }
            let handle = view.summary.handle.clone();
            let branch = format!("ticket/{}", handle.trim_start_matches('~'));
            let tip = match remote_claim(repo, &remote, &branch, timeout)? {
                Ok(Some(tip)) => tip,
                Ok(None) => {
                    tracing::debug!(%handle, "no remote claim; not evictable");
                    continue;
                }
                Err(why) => {
                    tracing::warn!(%why, "remote unreachable; eviction never happens offline");
                    return Ok(None);
                }
            };
            let key = lease.ticket.to_string();
            if !fetch_claim_tip(repo, &remote, &branch, timeout)? {
                tracing::warn!(%handle, "could not fetch the claim tip; skipping");
                continue;
            }
            let record = self.note_reclaim(lease.ticket, &lease, now)?;
            let events = self.ledger.events(lease.ticket)?;
            let ctx = assess_claim(
                repo,
                &mut observed,
                &Assessed {
                    key: &key,
                    tip: &tip,
                    lease: &lease,
                    class: view.summary.class,
                    ticket_days: view.ticket.front.claim_idle_days,
                    now,
                    policy,
                    record: &record,
                    events: &events,
                    pauses: &Self::claim_pauses(&view, &lease, &events),
                },
            )?;
            if let Err(refusal) = check_evictable(&ctx) {
                tracing::debug!(%handle, refusal = ?refusal, "claim not evictable");
                continue;
            }
            let req = idle_request(&lease, &handle, (evictor.clone(), tip), &ctx);
            match evict(repo, &req)? {
                EvictOutcome::Evicted { parked } => {
                    observed.note_evicted(now, &key);
                    observed.save_if(true, &path, "could not save the observation file");
                    let parked_record = idle_park_record(&req);
                    // The remote claim is already gone: do both local steps, then report the first failure.
                    let released = self.leases.release(lease.ticket, None);
                    let recorded = self.record_eviction(
                        lease.ticket,
                        &handle,
                        &parked_record,
                        &parked,
                        &req.reason,
                    );
                    released?;
                    recorded?;
                    return Ok(Some(Evicted {
                        handle,
                        holder: lease.holder.actor,
                        parked,
                    }));
                }
                other => tracing::info!(%handle, outcome = ?other, "eviction did not happen"),
            }
        }
        observed.save_if(true, &path, "could not save the observation file");
        Ok(None)
    }
}

// frob:ticket 01MB7ZX9AS8ZNY1029N0CWEXPW
/// The eviction request for an idle agent claim: `evictor` and the observed `tip` of the claim branch.
fn idle_request(
    lease: &frob_lease::Lease,
    handle: &str,
    (evictor, tip): (String, String),
    ctx: &EvictContext,
) -> EvictRequest {
    EvictRequest {
        handle: handle.trim_start_matches('~').to_owned(),
        holder: lease.holder.actor.clone(),
        evictor,
        observed: tip,
        idle_secs: ctx.idle_secs,
        window_secs: ctx.window_secs.unwrap_or(0),
        reason: "idle agent claim evicted by work --next".to_owned(),
    }
}

// frob:ticket 01MB7ZX9AS8ZNY1029N0CWEXPW
/// The park record an idle-agent eviction writes to the ticket, as `req` states it.
fn idle_park_record(req: &EvictRequest) -> ParkRecord {
    ParkRecord {
        handle: req.handle.clone(),
        evictor: req.evictor.clone(),
        holder: req.holder.clone(),
        observed: req.observed.clone(),
        idle_secs: req.idle_secs,
        window_secs: req.window_secs,
        reason: req.reason.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use frob_ledger::claim_hold::reclaim_event;
    use frob_ledger::event::LeaseData;
    use gob_time::Stamp;

    fn lease_ev(at: i64, body: EventBody) -> Event {
        Event {
            id: "01M5DYSEK61W37DS2C48FYT158".parse().unwrap(),
            at: Stamp::from_unix(at),
            rev: 1,
            actor: "x".to_owned(),
            kind: "lease".to_owned(),
            body,
        }
    }

    fn evict_body(holder: &str) -> EventBody {
        EventBody::Lease(LeaseData {
            op: LeaseOp::Evict,
            holder: Some(holder.to_owned()),
            observed: None,
            parked: None,
            tip: None,
            idle_secs: None,
            window_secs: None,
            reason: None,
            clone_id: None,
            agent: None,
            branch: None,
        })
    }

    // frob:tests crates/frob-worktree/src/next.rs::evicts_over_lost_claim
    // frob:ticket 01M5DFKXZZDX2431STJ5W10BBD
    #[test]
    fn explicit_work_evicts_only_over_a_lost_claim_under_auto_policy() {
        let auto = EvictPolicy {
            windows: ClaimWindows::default(),
            utc_offset_secs: 0,
            in_ci: false,
        };
        assert!(!evicts_over_lost_claim(E_CLAIM_LOST, None));
        assert!(!evicts_over_lost_claim("E-OTHER", Some(&auto)));
        assert!(evicts_over_lost_claim(E_CLAIM_LOST, Some(&auto)));
    }

    // frob:tests is_unrecorded_reclaim
    #[test]
    fn reclaim_needs_the_evicted_holder_after_the_eviction() {
        let events = [lease_ev(100, evict_body("agent-a"))];
        let none = ClaimRecord::default();
        assert!(is_unrecorded_reclaim(&events, &none, "agent-a", 150));
        assert!(!is_unrecorded_reclaim(&events, &none, "agent-b", 150));
        assert!(!is_unrecorded_reclaim(&events, &none, "agent-a", 50));
        assert!(!is_unrecorded_reclaim(&[], &none, "agent-a", 150));
        let done = [events[0].clone(), lease_ev(120, reclaim_event("agent-a"))];
        let rec = frob_ledger::claim_hold::fold_claim_record(&done);
        assert!(!is_unrecorded_reclaim(&done, &rec, "agent-a", 150));
    }

    fn link(
        kind: LinkKind,
        id: &str,
        handle: Option<&str>,
        cat: Option<Category>,
    ) -> frob_ledger::ops::LinkView {
        frob_ledger::ops::LinkView {
            kind,
            id: id.parse().unwrap(),
            handle: handle.map(str::to_owned),
            title: None,
            category: cat,
        }
    }

    // frob:tests claim_pauses
    #[test]
    fn open_blockers_and_the_train_pause_a_claim() {
        let open = link(
            LinkKind::BlockedBy,
            "01M5DYSEK61W37DS2C48FYT158",
            Some("~AAA"),
            Some(Category::Todo),
        );
        let done = link(
            LinkKind::BlockedBy,
            "01M5DYSEK61W37DS2C48FYT159",
            Some("~BBB"),
            Some(Category::Done),
        );
        let dangling = link(
            LinkKind::BlockedBy,
            "01M5DYSEK61W37DS2C48FYT15A",
            None,
            None,
        );
        let other = link(
            LinkKind::Relates,
            "01M5DYSEK61W37DS2C48FYT15B",
            Some("~CCC"),
            Some(Category::Todo),
        );
        let links = [&open, &done, &dangling, &other];
        let pauses = pauses_from_links(&links, 50, Some(90), &[]);
        assert_eq!(pauses.len(), 2);
        assert_eq!(pauses[0].by, "~AAA");
        assert_eq!(pauses[0].since, 50);
        assert_eq!(pauses[1].since, 90);
        assert_eq!(pauses_from_links(&links, 50, None, &[]).len(), 1);
    }
}
