//! Language-neutral verdicts of the concurrency rules RACE003, RACE004, RACE006 and RACE008
//! (docs/design/grimble/concurrency.md 4.2, slices C1 and C2).
//!
//! Each function takes one fact a language adapter extracts (a spawn site, a guard region, a
//! call from an async unit) and returns one [`Verdict`]. The logic lives here once; an adapter
//! only fills the fact structs, so a language costs extraction, never a second copy of a rule.
//! Polarity follows the design: a fact the adapter could not decide is [`Verdict::Unresolved`],
//! never [`Verdict::Clean`].

/// What a rule decided about one fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The fact is fine.
    Clean,
    /// The rule fires, for this reason.
    Finding(&'static str),
    /// The adapter could not decide; the obligation stands and the finding is `required`.
    Unresolved(&'static str),
}

/// What the code does with the handle a spawn or an async call returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandleUse {
    /// Awaited, or joined, on a path the adapter saw.
    Joined,
    /// Returned to the caller or passed on to another call.
    Escapes,
    /// Stored in a container that a joined or supervised set drains.
    StoredSupervised,
    /// Stored in a container nobody drains.
    StoredUndrained,
    /// A bare expression statement: the handle is thrown away.
    Discarded,
}

/// One spawn site, or one call of an async unit, as RACE006 reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpawnSite {
    /// What the handle becomes.
    pub handle: HandleUse,
    /// The callee is known to be async or a spawn (a `thread` row); false for an unknown callee.
    pub callee_known: bool,
    /// A grant `may thread(op=spawn, join=detached) at ...` covers this site.
    pub detached_grant: bool,
    /// The spawned unit reaches a state-changing atom (`store.write`, `fs.write`, `net.connect`).
    pub target_changes_state: bool,
}

/// RACE006 `task-dropped`: a handle that is not awaited, joined, returned, passed on or stored in
/// a supervised set. A detached spawn needs a grant when its target changes state.
#[must_use]
pub fn task_dropped(site: &SpawnSite) -> Verdict {
    match site.handle {
        HandleUse::Joined | HandleUse::Escapes | HandleUse::StoredSupervised => Verdict::Clean,
        HandleUse::StoredUndrained => Verdict::Finding("handle-stored-undrained"),
        HandleUse::Discarded if !site.callee_known => Verdict::Unresolved("callee-async-unknown"),
        HandleUse::Discarded if site.detached_grant => Verdict::Clean,
        HandleUse::Discarded if site.target_changes_state => {
            Verdict::Finding("detached-state-change")
        }
        HandleUse::Discarded => Verdict::Finding("handle-discarded"),
    }
}

/// How far a growth bound could be folded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    /// No bound at all.
    None,
    /// A literal or a constant that folds to a number.
    Folds(u64),
    /// A bound read from committed config: May.
    Config,
    /// A bound read from the environment or a runtime value: Unresolved.
    Runtime,
}

/// One place that can grow without limit, as RACE008 reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrowthSite {
    /// The site sits in a loop or is reached from a `many` root.
    pub repeated: bool,
    /// The bound on the pool size, semaphore, queue capacity or attempt count.
    pub bound: Bound,
    /// The model's `retry max` this site must stay within, when the site is a requeue cycle.
    pub model_max: Option<u64>,
}

/// RACE008 `unbounded-growth`: a repeated spawn, a queue with no capacity or a requeue cycle with
/// no bound, or one above the model's `retry max`.
#[must_use]
pub fn unbounded_growth(site: &GrowthSite) -> Verdict {
    if !site.repeated {
        return Verdict::Clean;
    }
    match (site.bound, site.model_max) {
        (Bound::None, _) => Verdict::Finding("no-bound"),
        (Bound::Folds(n), Some(max)) if n > max => Verdict::Finding("above-model-bound"),
        (Bound::Folds(_), _) => Verdict::Clean,
        (Bound::Config, _) => Verdict::Unresolved("bound-from-config"),
        (Bound::Runtime, _) => Verdict::Unresolved("bound-from-environment"),
    }
}

/// The kind of a guard, which decides whether holding it across a suspension is a bug.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardKind {
    /// A thread lock (`threading.Lock`, `Mutex`, `synchronized`): blocks the whole thread.
    Blocking,
    /// A lock made for await (`asyncio.Lock`, `tokio::sync::Mutex`, `SemaphoreSlim`).
    Async,
}

/// One suspension point inside a guard region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suspension {
    /// The suspended callee reaches `net.connect`, `process.spawn` or a sleep.
    pub reaches_remote: bool,
}

/// One guard region (lexical extent of an acquired guard).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardRegion<'a> {
    /// The kind of guard.
    pub kind: GuardKind,
    /// The suspension points inside the region.
    pub suspensions: &'a [Suspension],
    /// The release is on a path the adapter could scope (a `with`, `defer`, `using`, drop).
    pub release_scoped: bool,
}

/// RACE003 `guard-across-suspension`: a blocking guard across any suspension, or any guard across a
/// suspension that reaches a remote call. An async lock around a local await is what it is for.
#[must_use]
pub fn guard_across_suspension(region: &GuardRegion<'_>) -> Verdict {
    if !region.release_scoped {
        return Verdict::Unresolved("release-not-scoped");
    }
    if region.suspensions.is_empty() {
        return Verdict::Clean;
    }
    if region.kind == GuardKind::Blocking {
        return Verdict::Finding("blocking-guard");
    }
    if region.suspensions.iter().any(|s| s.reaches_remote) {
        return Verdict::Finding("guard-across-remote-call");
    }
    Verdict::Clean
}

/// What the callee of a call made from an async unit is, as far as the vocabulary knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Callee {
    /// A row of the blocking vocabulary (sync `net`, `fs`, `store`, `process.spawn`, a sleep).
    BlockingRow,
    /// A sync-over-async wait (`.Result`, `.Wait()`, `block_on`, `run_until_complete`).
    SyncWait,
    /// Anything else: no row, so not known to block (the stated limit of RACE004).
    Other,
}

/// One call from an async unit, as RACE004 reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsyncCall {
    /// What the callee is.
    pub callee: Callee,
    /// An offload boundary (`spawn_blocking`, `to_thread`, an executor) lies between caller and callee.
    pub offloaded: bool,
}

/// RACE004 `blocking-in-async`: an async unit reaches a blocking row with no offload boundary.
#[must_use]
pub fn blocking_in_async(call: &AsyncCall) -> Verdict {
    match (call.callee, call.offloaded) {
        (Callee::Other, _) | (_, true) => Verdict::Clean,
        (Callee::BlockingRow, false) => Verdict::Finding("blocking-call"),
        (Callee::SyncWait, false) => Verdict::Finding("sync-over-async"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(handle: HandleUse) -> SpawnSite {
        SpawnSite {
            handle,
            callee_known: true,
            detached_grant: false,
            target_changes_state: false,
        }
    }

    // frob:tests crates/grimble-check/src/race.rs::task_dropped
    #[test]
    fn a_joined_returned_or_supervised_handle_is_clean() {
        for h in [
            HandleUse::Joined,
            HandleUse::Escapes,
            HandleUse::StoredSupervised,
        ] {
            assert_eq!(task_dropped(&site(h)), Verdict::Clean);
        }
    }

    // frob:tests crates/grimble-check/src/race.rs::task_dropped
    #[test]
    fn a_discarded_handle_fires_and_a_state_changing_target_says_so() {
        assert_eq!(
            task_dropped(&site(HandleUse::Discarded)),
            Verdict::Finding("handle-discarded")
        );
        let writes = SpawnSite {
            target_changes_state: true,
            ..site(HandleUse::Discarded)
        };
        assert_eq!(
            task_dropped(&writes),
            Verdict::Finding("detached-state-change")
        );
        assert_eq!(
            task_dropped(&site(HandleUse::StoredUndrained)),
            Verdict::Finding("handle-stored-undrained")
        );
    }

    // frob:tests crates/grimble-check/src/race.rs::task_dropped
    #[test]
    fn a_detached_grant_passes() {
        let granted = SpawnSite {
            detached_grant: true,
            target_changes_state: true,
            ..site(HandleUse::Discarded)
        };
        assert_eq!(task_dropped(&granted), Verdict::Clean);
    }

    // frob:tests crates/grimble-check/src/race.rs::task_dropped
    #[test]
    fn an_unknown_callee_is_unresolved() {
        let unknown = SpawnSite {
            callee_known: false,
            ..site(HandleUse::Discarded)
        };
        assert_eq!(
            task_dropped(&unknown),
            Verdict::Unresolved("callee-async-unknown")
        );
    }

    fn growth(repeated: bool, bound: Bound, model_max: Option<u64>) -> GrowthSite {
        GrowthSite {
            repeated,
            bound,
            model_max,
        }
    }

    // frob:tests crates/grimble-check/src/race.rs::unbounded_growth
    #[test]
    fn a_site_that_is_not_repeated_never_grows() {
        assert_eq!(
            unbounded_growth(&growth(false, Bound::None, None)),
            Verdict::Clean
        );
    }

    // frob:tests crates/grimble-check/src/race.rs::unbounded_growth
    #[test]
    fn a_repeated_site_needs_a_bound_that_folds() {
        assert_eq!(
            unbounded_growth(&growth(true, Bound::None, None)),
            Verdict::Finding("no-bound")
        );
        assert_eq!(
            unbounded_growth(&growth(true, Bound::Folds(8), None)),
            Verdict::Clean
        );
        assert_eq!(
            unbounded_growth(&growth(true, Bound::Config, None)),
            Verdict::Unresolved("bound-from-config")
        );
        assert_eq!(
            unbounded_growth(&growth(true, Bound::Runtime, None)),
            Verdict::Unresolved("bound-from-environment")
        );
    }

    // frob:tests crates/grimble-check/src/race.rs::unbounded_growth
    #[test]
    fn a_bound_above_the_models_retry_max_fires() {
        assert_eq!(
            unbounded_growth(&growth(true, Bound::Folds(5), Some(2))),
            Verdict::Finding("above-model-bound")
        );
        assert_eq!(
            unbounded_growth(&growth(true, Bound::Folds(2), Some(2))),
            Verdict::Clean
        );
    }

    const LOCAL: Suspension = Suspension {
        reaches_remote: false,
    };
    const REMOTE: Suspension = Suspension {
        reaches_remote: true,
    };

    fn region(kind: GuardKind, suspensions: &[Suspension]) -> GuardRegion<'_> {
        GuardRegion {
            kind,
            suspensions,
            release_scoped: true,
        }
    }

    // frob:tests crates/grimble-check/src/race.rs::guard_across_suspension
    #[test]
    fn a_blocking_guard_across_any_suspension_fires() {
        assert_eq!(
            guard_across_suspension(&region(GuardKind::Blocking, &[LOCAL])),
            Verdict::Finding("blocking-guard")
        );
        assert_eq!(
            guard_across_suspension(&region(GuardKind::Blocking, &[])),
            Verdict::Clean
        );
    }

    // frob:tests crates/grimble-check/src/race.rs::guard_across_suspension
    #[test]
    fn an_async_guard_fires_only_across_a_remote_call() {
        assert_eq!(
            guard_across_suspension(&region(GuardKind::Async, &[LOCAL])),
            Verdict::Clean
        );
        assert_eq!(
            guard_across_suspension(&region(GuardKind::Async, &[LOCAL, REMOTE])),
            Verdict::Finding("guard-across-remote-call")
        );
    }

    // frob:tests crates/grimble-check/src/race.rs::guard_across_suspension
    #[test]
    fn an_unscoped_release_is_unresolved_even_with_no_suspension() {
        let r = GuardRegion {
            kind: GuardKind::Blocking,
            suspensions: &[REMOTE],
            release_scoped: false,
        };
        assert_eq!(
            guard_across_suspension(&r),
            Verdict::Unresolved("release-not-scoped")
        );
    }

    // frob:tests crates/grimble-check/src/race.rs::blocking_in_async
    #[test]
    fn a_blocking_row_or_sync_wait_fires_unless_offloaded() {
        let call = |callee, offloaded| AsyncCall { callee, offloaded };
        assert_eq!(
            blocking_in_async(&call(Callee::BlockingRow, false)),
            Verdict::Finding("blocking-call")
        );
        assert_eq!(
            blocking_in_async(&call(Callee::SyncWait, false)),
            Verdict::Finding("sync-over-async")
        );
        assert_eq!(
            blocking_in_async(&call(Callee::BlockingRow, true)),
            Verdict::Clean
        );
        assert_eq!(
            blocking_in_async(&call(Callee::SyncWait, true)),
            Verdict::Clean
        );
    }

    // frob:tests crates/grimble-check/src/race.rs::blocking_in_async
    #[test]
    fn a_callee_with_no_row_is_not_blocking() {
        let call = AsyncCall {
            callee: Callee::Other,
            offloaded: false,
        };
        assert_eq!(blocking_in_async(&call), Verdict::Clean);
    }
}
