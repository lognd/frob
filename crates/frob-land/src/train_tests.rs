//! The train's own test run (frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA).
//!
//! A member that deferred its tests (`ticket evidence add --defer`) promised the train would run them. The train runs them
//! once, on the final candidate, through a [`TrainTestRunner`] the product injects (`frob-land` does not depend on the test
//! runners), stores the result as a `train` run summary of the candidate, and only then resolves each member's records
//! against it. A failed test no member named cannot be blamed on anyone, so the round refuses (S4, unknown fails closed).

use std::fmt;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use frob_evidence::Workspace;
use frob_evidence::commit::defer;
use frob_evidence::record::Provider;
use frob_evidence::summary::{self, Header, Identity, Manifest, Source};
use frob_ledger::TicketId;
use gob_git::Repo;
use gob_time::Clock;

use crate::error::{LandError, needs_action};

/// What the train asks its runner to run.
#[derive(Debug)]
pub struct TrainTestRequest<'a> {
    /// The checkout of the final candidate: run here.
    pub root: &'a Path,
    /// The base commit; the runner runs the tests reaching `base..root` (the `frob test run --base` selection).
    pub base: &'a str,
    /// The provider and filter of every pending deferred record of every member: run these too.
    pub filters: &'a [(Provider, String)],
    /// The clock the workspace the runner opens is stamped from.
    pub clock: &'a Arc<dyn Clock>,
}

/// Runs the train's tests; the product implements it over its test runners.
pub trait TrainTestRunner: fmt::Debug + Send + Sync {
    /// Run the selection and the named filters in [`TrainTestRequest::root`] and return one manifest of every test that ran.
    ///
    /// # Errors
    ///
    /// Why the tests could not be run (a provider the runner cannot run, a missing tool): the members with deferred
    /// evidence are then evicted, never landed on a promise.
    fn run(&self, req: &TrainTestRequest<'_>) -> Result<Manifest, String>;
}

static INSTALLED: OnceLock<Arc<dyn TrainTestRunner>> = OnceLock::new();

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// Install the process's train test runner; the first install wins. `false` when one was already installed.
pub fn install(runner: Arc<dyn TrainTestRunner>) -> bool {
    INSTALLED.set(runner).is_ok()
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The installed runner, if the product installed one.
pub(crate) fn installed() -> Option<Arc<dyn TrainTestRunner>> {
    INSTALLED.get().cloned()
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// Every pending deferred filter of `members`.
pub(crate) fn member_filters(
    ws: &Workspace,
    members: &[TicketId],
) -> Result<Vec<(Provider, String)>, LandError> {
    let mut out = Vec::new();
    for id in members {
        out.extend(defer::pending_filters(&ws.ledger, *id)?);
    }
    Ok(out)
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The S4 refusal: tests failed in the train's run that no member named, so nobody can be blamed and nothing lands.
pub(crate) fn unnamed_failure(
    manifest: &Manifest,
    filters: &[(Provider, String)],
) -> Option<LandError> {
    let named: Vec<String> = filters.iter().map(|(_, f)| f.clone()).collect();
    let unnamed = defer::unnamed_failures(manifest, &named);
    if unnamed.is_empty() {
        return None;
    }
    Some(needs_action(
        "E-LAND-TRAIN-UNNAMED-FAILURE",
        format!(
            "the train's test run failed tests no queued ticket named with --defer, so it cannot tell whose they are: {}",
            unnamed.join(", ")
        ),
        "fix the failing tests (on the base, or on the ticket whose change broke them) and run `frob train run` again; the tickets are still queued",
    ))
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// Store `manifest` as the `train` run summary of `candidate`; the reason when it cannot be stored.
pub(crate) fn store_summary(
    ws: &Workspace,
    repo: &Repo,
    candidate: &str,
    manifest: &Manifest,
    clock: &Arc<dyn Clock>,
) -> Result<Header, String> {
    let tree = repo
        .rev_parse(&format!("{candidate}^{{tree}}"))
        .map_err(|e| format!("no train run summary stored: {e}"))?;
    let id = Identity {
        commit: candidate.to_owned(),
        tree: tree.to_string(),
        suite: "train".to_owned(),
        platform: summary::platform(),
        toolchain: "unknown".to_owned(),
        source: Source::Train,
        partial: true,
        recorded_at: clock.now().to_string(),
    };
    summary::write(&ws.store, &id, manifest)
        .map_err(|e| format!("no train run summary stored: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Never;

    impl TrainTestRunner for Never {
        fn run(&self, _req: &TrainTestRequest<'_>) -> Result<Manifest, String> {
            Err("never run".to_owned())
        }
    }

    // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
    // frob:tests crates/frob-land/src/train_tests.rs::install
    #[test]
    fn the_first_installed_runner_wins_and_a_second_install_says_so() {
        let first = install(Arc::new(Never));
        let second = install(Arc::new(Never));
        assert!(!second, "a second install is refused");
        assert!(installed().is_some());
        // The process-wide slot is set once: the second call never wins, whoever held the first.
        let _ = first;
    }
}
