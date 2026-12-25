//! The host the `PM` rules judge: the ledger plus the `[pm]` knobs and the lease facts a product supplies.

// frob:ticket 01M48R03CM670YGJ6V3P8VPKKP

use std::collections::BTreeSet;

use frob_ledger::design::DesignGraph;
use frob_ledger::guards::LeaseCheck;
use frob_ledger::{Ledger, LedgerHost, TicketId, evaluation_failed};
use gob_rules::Finding;

use crate::config::PmConfig;
use crate::eval::apply_strict;

/// A product that can answer the questions the `PM` rules ask beyond the ledger itself.
pub trait PmHost: LedgerHost {
    /// The `[pm]` configuration of the repository, or why it could not be read.
    ///
    /// # Errors
    ///
    /// The config load failure rendered as text.
    fn pm_config(&self) -> Result<PmConfig, String>;

    /// Ticket ids holding a live lease (the liveness input of `PM013`); `None` when the lease store cannot be read.
    fn live_leases(&self) -> Option<BTreeSet<TicketId>>;

    /// The lease check `PM033` counts doable tickets under; every ticket is free when no store can be opened.
    fn lease_check(&self) -> Box<dyn LeaseCheck + '_>;

    /// The grimble planning graph `PM037` joins against; `None` when the repo has no grimble design or it cannot be read.
    fn design_graph(&self) -> Option<DesignGraph> {
        None
    }

    /// The passing test runs frob recorded for the commit under check, which `PM051` joins against critical evidence.
    ///
    /// `None` when the product cannot read the evidence store; a critical obligation is then Unresolved, never passing.
    fn passing_runs(&self) -> Option<crate::eval::critical::PassingRuns> {
        None
    }

    // frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
    /// The `PM001` and `PM002` findings over `ledger`; a product may memoise it, since both rules read the same evaluation.
    ///
    /// # Errors
    ///
    /// The ledger read failure rendered as text.
    fn milestone_findings(&self, ledger: &Ledger) -> Result<Vec<Finding>, String> {
        crate::eval::milestone::evaluate(ledger)
            .map(|e| e.findings)
            .map_err(|e| e.to_string())
    }

    // frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
    /// `[pm.evidence]` as `PM052` and `PM053` judge it: a host with a base ref reads it from there so a branch cannot loosen its own thresholds; the default is the working copy's table.
    ///
    /// # Errors
    ///
    /// The config load failure rendered as text.
    fn evidence_config(&self) -> Result<crate::config::PmEvidenceTable, String> {
        self.pm_config().map(|c| c.evidence)
    }

    // frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
    /// What the last `[pm.evidence] share_window` leased closes rest on, which `PM052` and `PM053` judge; `Ok(None)` when the host has no ledger.
    ///
    /// # Errors
    ///
    /// The ledger read failure rendered as text; the rules then report Unresolved.
    fn evidence_shares(&self) -> Result<Option<crate::eval::shares::ShareCounts>, String> {
        Ok(None)
    }

    /// The design facts of tickets closed `done` that `PM039` judges; `None` when the product cannot read bindings or landed diffs.
    fn landed_design(&self) -> Option<Vec<crate::eval::design::LandedDesign>> {
        None
    }
}

/// Run one `PM` rule body over the host's ledger and report it (the deprecated `[pm] strict` is a no-op that warns).
///
/// An unreadable ledger or a failing body becomes the rule's required Unresolved finding, never zero findings.
pub fn relay_pm<H: ?Sized + PmHost>(
    host: &H,
    rule: &str,
    body: impl FnOnce(&Ledger) -> Result<Vec<Finding>, String>,
) -> Vec<Finding> {
    let found = match host.ledger_view().open(rule) {
        Err(finding) => vec![finding],
        Ok(None) => return Vec::new(),
        Ok(Some(ledger)) => body(ledger).unwrap_or_else(|e| vec![evaluation_failed(rule, e)]),
    };
    tracing::debug!(rule, found = found.len(), "PM rule evaluated");
    if found.is_empty() {
        return found;
    }
    let strict = match host.pm_config() {
        Ok(cfg) => cfg.pm.strict,
        Err(err) => {
            tracing::warn!(%err, "pm config unreadable; [pm] strict deprecation not checked");
            false
        }
    };
    apply_strict(strict, found)
}
