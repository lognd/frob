//! The host the declared rules of frob's rule crates run against: [`FrobInputs`] behind one trait.

// frob:ticket 01M48R02V2J0R5ZXWP9MXXGNZ3

use std::collections::BTreeSet;
use std::time::Duration;

use frob_ack::{AckHost, Inputs};
use frob_lease::{LeaseConfig, LeaseGuard, LeaseStore};
use frob_ledger::guards::{LeaseCheck, NoLeases};
use frob_ledger::{LedgerHost, LedgerView, TicketId};
use frob_obligations::{ObligationHost, ObligationInputs};
use frob_pm::{PmConfig, PmHost};
use frob_tests::TestsHost;
use gob_directives::DirectiveRecord;
use gob_rules::{Baseline, BaselineHost, Finding, HandMove, RefactorHost, TicketLife};
use gob_symbols::SymbolGraph;

use crate::snapshot::FrobInputs;

/// Everything the migrated rule crates ask of frob: obligations, ack, test-coverage, ledger and PM facts.
pub trait FrobHost:
    ObligationHost + AckHost + TestsHost + LedgerHost + PmHost + BaselineHost + RefactorHost
{
}

impl<
    T: ObligationHost
        + AckHost
        + TestsHost
        + LedgerHost
        + PmHost
        + BaselineHost
        + RefactorHost
        + ?Sized,
> FrobHost for T
{
}

// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
impl RefactorHost for FrobInputs {
    fn hand_moves(&self) -> &[HandMove] {
        &self.hand_moves
    }
}

impl ObligationHost for FrobInputs {
    fn obligations(&self) -> ObligationInputs<'_> {
        FrobInputs::obligations(self)
    }

    // frob:ticket 01M561ZF9TSJF59M2CAXW3KTP0
    fn has_test_capable_files(&self) -> bool {
        self.test_capable_files > 0
    }

    // frob:ticket 01M561ZF9TSJF59M2CAXW3KTP0
    fn ledger_facts(&self) -> Option<LedgerView<'_>> {
        Some(LedgerHost::ledger_view(self))
    }
}

impl AckHost for FrobInputs {
    fn inputs(&self) -> &Inputs {
        &self.ack
    }
}

impl TestsHost for FrobInputs {
    fn directives(&self) -> &[DirectiveRecord] {
        &self.directives
    }

    fn graph(&self) -> &SymbolGraph {
        &self.ack.graph
    }

    fn read_source(&self, path: &str) -> Option<String> {
        self.test_sources.get(path).cloned()
    }

    // frob:ticket 01M4P2N1XMDZAGS1EAZPR6WQMQ
    fn repo_root(&self) -> Option<&std::path::Path> {
        Some(&self.root)
    }
}

// frob:ticket 01M48R03CM670YGJ6V3P8VPKKP
impl LedgerHost for FrobInputs {
    fn ledger_view(&self) -> LedgerView<'_> {
        LedgerView {
            root: &self.root,
            ledger: self.ledger.as_ref().map(|l| &l.ledger),
            error: self.ledger_error.as_deref(),
            missing: self.ledger_missing.as_deref(),
            milestones: self.ledger.as_ref().map_or(0, |l| l.milestones),
            tickets: self.ledger.as_ref().map_or(0, |l| l.tickets),
            configured: self.ledger.is_some()
                || self.ledger_error.is_some()
                || self.tickets_configured,
        }
    }

    fn doctor_findings(&self) -> Result<Vec<Finding>, String> {
        self.doctor
            .get_or_init(|| match &self.ledger {
                Some(state) => state
                    .ledger
                    .doctor(false)
                    .map(|r| r.findings)
                    .map_err(|e| e.to_string()),
                None => Ok(Vec::new()),
            })
            .clone()
    }
}

// frob:ticket 01M48R03CM670YGJ6V3P8VPKKP
impl PmHost for FrobInputs {
    // frob:ticket 01M9GNEFYWF8KTPV3HZ0APFXK1
    // frob:ticket 01M9KP6T7ME629263NJ1B0SRBJ
    fn design_graph(&self) -> Option<frob_ledger::design::DesignGraph> {
        self.design_graph
            .get_or_init(|| {
                // A cold `grimble graph show` binds the whole repository: bound it by the sibling timeout
                // (the same run, the same cost) rather than a fixed 120 s that kills it mid-bind.
                let timeout = gob_check::CheckTable::load(&self.root, "frob")
                    .map_or(Duration::from_secs(120), |t| {
                        Duration::from_secs(t.sibling_timeout_secs)
                    });
                match frob_ledger::design::DesignGraph::load_with_timeout(&self.root, timeout) {
                    Ok(graph) => Some(graph),
                    Err(err) => {
                        tracing::debug!(%err, "no design graph; PM037 skipped");
                        None
                    }
                }
            })
            .clone()
    }

    // frob:ticket 01M9X0DSEJ3WPQASHJCPFDVV8E
    fn passing_runs(&self) -> Option<frob_pm::PassingRuns> {
        match passing_runs_at_head(&self.root) {
            Ok(runs) => Some(runs),
            Err(err) => {
                tracing::debug!(%err, "evidence store unreadable; PM051 Unresolved");
                None
            }
        }
    }

    // frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
    fn evidence_shares(&self) -> Result<Option<frob_pm::ShareCounts>, String> {
        let Some(state) = self.ledger.as_ref() else {
            return Ok(None);
        };
        let window = self.evidence_config()?.share_window;
        frob_evidence::shares::report(&state.ledger, window)
            .map(|r| Some(r.counts()))
            .map_err(|e| e.to_string())
    }

    // frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
    fn evidence_config(&self) -> Result<frob_pm::config::PmEvidenceTable, String> {
        let Some(state) = self.ledger.as_ref() else {
            return self.pm_config().map(|c| c.evidence);
        };
        let r = &state.ledger.config().ref_name;
        let base = r.strip_prefix("refs/heads/").unwrap_or(r);
        PmConfig::load_repo_wide(&self.root, base)
            .map(|c| c.evidence)
            .map_err(|e| e.to_string())
    }

    // frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
    fn milestone_findings(&self, ledger: &frob_ledger::Ledger) -> Result<Vec<Finding>, String> {
        self.milestone_eval
            .get_or_init(|| {
                frob_pm::eval::milestone::evaluate(ledger)
                    .map(|e| e.findings)
                    .map_err(|e| e.to_string())
            })
            .clone()
    }

    fn pm_config(&self) -> Result<PmConfig, String> {
        PmConfig::load(&self.root).map_err(|e| e.to_string())
    }

    fn live_leases(&self) -> Option<BTreeSet<TicketId>> {
        let state = self.ledger.as_ref()?;
        let cfg = self.lease_config().unwrap_or_else(|err| {
            tracing::warn!(%err, "lease config unreadable; default used for PM013 liveness");
            LeaseConfig::default()
        });
        match LeaseStore::open(state.ledger.repo(), cfg, state.ledger.clock().clone())
            .and_then(|s| s.live_snapshot())
        {
            // frob:ticket 01M4H5Y68GYFTMG9Y73F696589
            // Queued leases hold no worktree, so they hold no in-progress slot.
            Ok(live) => Some(
                live.into_iter()
                    .filter(|l| !l.queued)
                    .map(|l| l.ticket)
                    .collect(),
            ),
            Err(err) => {
                tracing::warn!(%err, "leases unreadable; PM013 counts every in-progress ticket");
                None
            }
        }
    }

    fn lease_check(&self) -> Box<dyn LeaseCheck + '_> {
        let Some(state) = self.ledger.as_ref() else {
            return Box::new(NoLeases);
        };
        let guard = self
            .lease_config()
            .and_then(|c| {
                frob_lease::open_store(&self.root, c, state.ledger.clock().clone())
                    .map_err(|e| e.to_string())
            })
            .and_then(|(store, _)| LeaseGuard::new(store).map_err(|e| e.to_string()));
        match guard {
            Ok(g) => Box::new(g),
            Err(msg) => {
                tracing::warn!(error = %msg, "lease check unavailable; PM033 counts every doable ticket");
                Box::new(NoLeases)
            }
        }
    }
}

// frob:ticket 01M7KME88Y8N7JD506Y0WRG2MX
impl BaselineHost for FrobInputs {
    fn baseline_head(&self) -> Option<&Baseline> {
        self.baseline_head.as_ref()
    }

    fn baseline_base(&self) -> Option<&Baseline> {
        self.baseline_base.as_ref()
    }

    fn ticket_life(&self, ticket: &str) -> TicketLife {
        let Some(state) = &self.ledger else {
            return TicketLife::Unknown;
        };
        life_in(&state.ledger, ticket)
    }

    // frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
    fn ticket_closed(&self, ticket: &str) -> Option<bool> {
        let state = self.ledger.as_ref()?;
        closed_in(&state.ledger, ticket)
    }
}

/// The ledger view of `ticket`, `None` when it is absent or unreadable.
// frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
// frob:ticket 01M9X0DSEJ3WPQASHJCPFDVV8E
/// The test names of every measured, passing, clean-tree evidence record taken at the checked-out commit.
fn passing_runs_at_head(root: &std::path::Path) -> Result<frob_pm::PassingRuns, String> {
    let ws =
        frob_evidence::Workspace::open(root, std::sync::Arc::new(gob_time::SystemClock::pin()))
            .map_err(|e| e.to_string())?;
    let head = ws
        .ledger
        .repo()
        .head()
        .map_err(|e| e.to_string())?
        .oid
        .ok_or_else(|| "no commit at HEAD".to_owned())?
        .to_string();
    let mut runs = frob_pm::PassingRuns {
        head: head.clone(),
        ..frob_pm::PassingRuns::default()
    };
    for id in ws.ledger.ticket_ids().map_err(|e| e.to_string())? {
        for stored in frob_evidence::events::list(&ws.ledger, id).map_err(|e| e.to_string())? {
            let r = &stored.record;
            if r.head.as_deref() != Some(head.as_str())
                || r.dirty
                || r.passed != Some(true)
                || !r.satisfies_close(&ws.store)
            {
                continue;
            }
            match r.test_names(&ws.store) {
                Some(names) => runs.names.extend(names),
                None => runs.unreadable += 1,
            }
        }
    }
    Ok(runs)
}

fn view_of(ledger: &frob_ledger::Ledger, ticket: &str) -> Option<frob_ledger::ops::TicketView> {
    let Ok(id) = ledger.resolve(ticket) else {
        tracing::debug!(ticket, "baseline ticket not in the ledger");
        return None;
    };
    ledger
        .show(id)
        .map_err(|err| tracing::warn!(ticket, %err, "baseline ticket unreadable; state unknown"))
        .ok()
}

/// Whether `ticket` is closed or dropped in `ledger`; absent or unreadable is unknown.
// frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
fn closed_in(ledger: &frob_ledger::Ledger, ticket: &str) -> Option<bool> {
    view_of(ledger, ticket).map(|v| v.summary.category.is_terminal())
}

/// Liveness of `ticket` in `ledger`: open is live, done is live only through a live supersession link, absent is unknown.
// frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
fn life_in(ledger: &frob_ledger::Ledger, ticket: &str) -> TicketLife {
    let Some(view) = view_of(ledger, ticket) else {
        return TicketLife::Unknown;
    };
    if !view.summary.category.is_terminal() {
        return TicketLife::Live;
    }
    let successor_live = view
        .outgoing
        .iter()
        .chain(&view.incoming)
        .filter(|l| l.kind == frob_ledger::model::LinkKind::SupersededBy)
        .any(|l| l.category.is_some_and(|c| !c.is_terminal()));
    if successor_live {
        TicketLife::Live
    } else {
        TicketLife::Dead
    }
}

impl FrobInputs {
    /// The caller's lease settings, else those of `frob.toml`.
    fn lease_config(&self) -> Result<LeaseConfig, String> {
        match &self.lease {
            Some(c) => Ok(c.clone()),
            None => LeaseConfig::load(&self.root).map_err(|e| e.to_string()),
        }
    }
}
