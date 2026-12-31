//! `PM052` and `PM053`: the share of recent leased closes that rest on `landed` evidence or on a waiver (evidence-classes.md sections 3.2, 7 and 8).

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B

use gob_rules::{Finding, Severity};

use crate::eval::id_of;
use crate::rules::{pm052::Pm052, pm053::Pm053};

/// What the last `[pm.evidence] share_window` leased closes rest on; backfilled closes are counted apart and never fire the rules.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShareCounts {
    /// Leased closes in the window (at most `share_window`).
    pub leased: usize,
    /// Of them, tickets whose weakest criterion is `landed`.
    pub landed: usize,
    /// Of them, tickets closed with a waiver (`--no-evidence` or `--no-regression`).
    pub waived: usize,
    /// Closes seen while filling the window that no lease preceded (`ticket backfill`, host land of work done elsewhere).
    pub backfilled: usize,
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// `part` over `whole` as a share; zero when there is no whole.
#[allow(clippy::cast_precision_loss)] // window counts are tiny
fn share(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        return 0.0;
    }
    part as f64 / whole as f64
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// One finding when `part` of the window passes `max` (a share); none while the window is not yet full, since a handful of closes proves nothing.
fn over<R: gob_rules::RuleDecl>(
    counts: &ShareCounts,
    window: u32,
    part: usize,
    max: f64,
    what: &str,
) -> Vec<Finding> {
    let got = share(part, counts.leased);
    if counts.leased < window as usize || got <= max {
        return Vec::new();
    }
    let message = format!(
        "{part} of the last {} leased closes ({:.0}%) {what}, over the {:.0}% allowed; see `frob ticket doctor --evidence`, then raise evidence with `frob explain E-DONE-CLASS-LOW`",
        counts.leased,
        got * 100.0,
        max * 100.0
    );
    vec![Finding::new(
        id_of::<R>(),
        Severity::Error,
        None,
        message,
        "ticket-ledger",
    )]
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// `PM052`: too many recent closes rest on `landed` evidence alone.
pub fn pm052(counts: &ShareCounts, window: u32, max_landed_share: f64) -> Vec<Finding> {
    over::<Pm052>(
        counts,
        window,
        counts.landed,
        max_landed_share,
        "rest on `landed` evidence alone",
    )
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// `PM053`: too many recent closes were waived.
pub fn pm053(counts: &ShareCounts, window: u32, max_waived_share: f64) -> Vec<Finding> {
    over::<Pm053>(
        counts,
        window,
        counts.waived,
        max_waived_share,
        "were closed on a waiver",
    )
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// The findings of rule `R` (`PM052` or `PM053`) over what `host` counts; an unreadable ledger or config is the rule's Unresolved finding, never silence.
pub fn judge<R: gob_rules::RuleDecl, P: ?Sized + crate::host::PmHost>(host: &P) -> Vec<Finding> {
    let counts = match host.evidence_shares() {
        Ok(Some(counts)) => counts,
        Ok(None) => return Vec::new(),
        Err(err) => return vec![unresolved::<R>(&err)],
    };
    let cfg = match host.evidence_config() {
        Ok(cfg) => cfg,
        Err(err) => return vec![unresolved::<R>(&err)],
    };
    if R::DEF.id == "PM052" {
        pm052(&counts, cfg.share_window, cfg.max_landed_share)
    } else {
        pm053(&counts, cfg.share_window, cfg.max_waived_share)
    }
}

fn unresolved<R: gob_rules::RuleDecl>(err: &str) -> Finding {
    Finding::new(
        id_of::<R>(),
        Severity::Unresolved,
        None,
        format!(
            "the evidence shares could not be read ({err}); run `frob ticket doctor --evidence`"
        ),
        "ticket-ledger",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full(landed: usize, waived: usize) -> ShareCounts {
        ShareCounts {
            leased: 10,
            landed,
            waived,
            backfilled: 40,
        }
    }

    #[test]
    fn a_share_over_the_cap_fires_and_one_at_it_does_not() {
        assert_eq!(pm052(&full(4, 0), 10, 0.3).len(), 1);
        assert!(pm052(&full(3, 0), 10, 0.3).is_empty());
        assert_eq!(pm053(&full(0, 1), 10, 0.05).len(), 1);
        assert!(pm053(&full(0, 0), 10, 0.05).is_empty());
    }

    #[test]
    fn a_window_not_yet_full_never_fires() {
        let few = ShareCounts {
            leased: 3,
            landed: 3,
            waived: 3,
            backfilled: 0,
        };
        assert!(pm052(&few, 10, 0.3).is_empty());
        assert!(pm053(&few, 10, 0.05).is_empty());
    }
}
