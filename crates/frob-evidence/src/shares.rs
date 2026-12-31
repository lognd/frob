//! What recent closes rest on: the shares behind `PM052`, `PM053` and `frob ticket doctor --evidence` (evidence-classes.md section 3.5).

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B

use std::collections::{BTreeMap, BTreeSet};

use frob_ledger::event::{Event, EventBody};
use frob_ledger::index::Summary;
use frob_ledger::model::Category;
use frob_ledger::{Ledger, TicketId};
use frob_pm::ShareCounts;
use schemars::JsonSchema;
use serde::Serialize;

use crate::done::guards_apply;
use crate::error::Result;
use crate::events::list;
use crate::record::{EvidenceClass, Provider, RegressionTier};

/// A ticket that closed, with what its close rested on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Close {
    /// The ticket handle.
    pub handle: String,
    /// The ticket type.
    pub ty: String,
    /// A lease (the ticket went in progress) preceded the close; `false` for work closed from the base (`ticket backfill`, host land).
    pub leased: bool,
    /// The weakest class among the criteria that have evidence; `None` when none has.
    pub weakest: Option<EvidenceClass>,
    /// The close used `--no-evidence` or `--no-regression`.
    pub waived: bool,
    /// The commits its `commit` records name.
    pub commits: Vec<String>,
    /// The tests its records list inline.
    pub tests: Vec<String>,
    /// Records that executed tests but keep the names in an artifact this report does not open.
    pub unread_tests: usize,
    /// The tier of the newest regression record, when it has one.
    pub tier: Option<RegressionTier>,
    /// The newest audit replay verdict per regression test.
    pub audits: Vec<String>,
}

/// One commit several tickets cite as their `landed` evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Shared {
    /// The commit, or the test name for a cited test.
    pub name: String,
    /// The tickets citing it.
    pub tickets: Vec<String>,
}

/// The report of `ticket doctor --evidence`.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ShareReport {
    /// `[pm.evidence] share_window`: leased closes counted.
    pub window: u32,
    /// Leased closes in the window.
    pub leased: usize,
    /// Closes met while filling the window that no lease preceded, counted apart and never firing PM052 or PM053.
    pub backfilled: usize,
    /// Leased closes by weakest criterion class (`none` for a close with no bound evidence).
    pub by_class: BTreeMap<String, usize>,
    /// Leased closes by ticket type.
    pub by_type: BTreeMap<String, usize>,
    /// Leased closes that were waived.
    pub waived: usize,
    /// Commits cited by more than one leased close.
    pub shared_commits: Vec<Shared>,
    /// Tests cited by more than five leased closes.
    pub cited_tests: Vec<Shared>,
    /// Records whose test names sit in an artifact and so were not counted in `cited_tests`.
    pub unread_tests: usize,
    // frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
    /// Leased closes by the tier of their newest regression record (`added`, `fails-before`, or `none`).
    pub regression_tiers: BTreeMap<String, usize>,
    /// Audit replays by their newest verdict per test: `confirmed`, `unproven` and `inconclusive` (always listed; the audit writes nothing for an inconclusive replay, so that count stays 0).
    pub audit_replays: BTreeMap<String, usize>,
    /// Seconds since the newest stored run summary was written; `None` when none is stored or its time cannot be read.
    pub newest_summary_age_secs: Option<i64>,
}

/// More tickets than this citing one test is worth a look.
const TEST_CITES: usize = 5;

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// Whether an `evidence-bypass` event excuses the evidence itself or the regression test (the review verdicts do not count as waivers).
fn is_waiver(scope: Option<&str>) -> bool {
    matches!(scope, None | Some("regression"))
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
// frob:ticket 01MB6XR1CY45F3J3QVPH31F3HD
/// What the close of `summary` rested on. A close no lease preceded is only ever counted as backfilled
/// (`summarize`, `bugs_without_regression`), so its evidence is not read: that read costs several ledger
/// walks per ticket and `frob next` meets hundreds of such closes before it fills the window.
fn read_close(ledger: &Ledger, summary: &Summary, events: &[Event]) -> Result<Close> {
    let id: TicketId = summary.id;
    let mut leased = false;
    let mut waived = false;
    for event in events {
        match &event.body {
            EventBody::Transition(t) if t.to == Category::InProgress => leased = true,
            EventBody::EvidenceBypass(b) if is_waiver(b.scope.as_deref()) => waived = true,
            _ => {}
        }
    }
    let mut close = Close {
        handle: summary.handle.clone(),
        ty: summary.ty.to_string(),
        leased,
        weakest: None,
        waived,
        commits: Vec::new(),
        tests: Vec::new(),
        unread_tests: 0,
        tier: None,
        audits: Vec::new(),
    };
    if !leased {
        tracing::debug!(handle = %close.handle, waived, "close read without a lease; evidence not read");
        return Ok(close);
    }
    close.audits = crate::commit::audit::latest_verdicts(events)
        .into_values()
        .collect();
    close.weakest = crate::class_low::newest_per_criterion(ledger, id)?
        .values()
        .map(|n| n.class)
        .min();
    for stored in list(ledger, id)? {
        let r = stored.record;
        if let Some(block) = r.regression.as_ref() {
            close.tier = Some(block.tier);
        }
        if r.provider == Provider::Commit {
            close.commits.push(r.reference.clone());
        }
        if r.tests.is_empty() && r.tests_executed() > 0 {
            close.unread_tests += 1;
        }
        close.tests.extend(r.tests);
    }
    tracing::debug!(handle = %close.handle, leased, waived, "close read");
    Ok(close)
}

/// Closes whose events the first ledger walk reads.
const CLOSE_BATCH: usize = 512;

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
// frob:ticket 01MB6XR1CY45F3J3QVPH31F3HD
/// The newest closes that claimed a change, newest first, read until `window` of them were leased.
///
/// # Errors
///
/// Ledger, git or format failures.
pub fn recent_closes(ledger: &Ledger, window: u32) -> Result<Vec<Close>> {
    let filter = frob_ledger::index::ListFilter {
        category: Some(Category::Done),
        ..Default::default()
    };
    let mut done: Vec<Summary> = ledger
        .list(&filter)?
        .into_iter()
        .filter(|s| guards_apply(s.outcome))
        .collect();
    done.sort_by_key(|s| std::cmp::Reverse(s.updated));
    let mut out = Vec::new();
    let mut leased = 0usize;
    // One sync and one tree walk per batch of closes, not per close; a batch walk reads the whole
    // ledger tree whatever its size, so the batches double.
    let mut rest: &[Summary] = &done;
    let mut size = CLOSE_BATCH;
    while !rest.is_empty() && leased < window as usize {
        let (batch, tail) = rest.split_at(size.min(rest.len()));
        rest = tail;
        size = size.saturating_mul(2);
        let ids: BTreeSet<TicketId> = batch.iter().map(|s| s.id).collect();
        let mut events = ledger.events_many(&ids)?;
        for s in batch {
            if leased >= window as usize {
                break;
            }
            let close = read_close(ledger, s, &events.remove(&s.id).unwrap_or_default())?;
            leased += usize::from(close.leased);
            out.push(close);
        }
    }
    tracing::info!(closes = out.len(), leased, window, "recent closes read");
    Ok(out)
}

// frob:ticket 01MAMTBVSQM1YMG06YVNHFBP7T
/// How many leased bug closes in `closes` cite no test and carry no waiver (the `frob next` row).
#[must_use]
pub fn bugs_without_regression(closes: &[Close]) -> usize {
    closes
        .iter()
        .filter(|c| {
            c.leased && c.ty == "bug" && !c.waived && c.tests.is_empty() && c.unread_tests == 0
        })
        .count()
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// `name` -> tickets for every name in `per_ticket` that more than `over` tickets cite.
fn cited(per_ticket: &[(String, Vec<String>)], over: usize) -> Vec<Shared> {
    let mut by_name: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (handle, names) in per_ticket {
        let mut seen: Vec<&str> = names.iter().map(String::as_str).collect();
        seen.sort_unstable();
        seen.dedup();
        for n in seen {
            by_name.entry(n).or_default().push(handle.clone());
        }
    }
    by_name
        .into_iter()
        .filter(|(_, t)| t.len() > over)
        .map(|(name, tickets)| Shared {
            name: name.to_owned(),
            tickets,
        })
        .collect()
}

// frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
/// Count the regression tier and audit verdicts of one leased close into `report`.
fn count_regression(report: &mut ShareReport, c: &Close) {
    let tier = c.tier.map_or("none", RegressionTier::as_str);
    *report.regression_tiers.entry(tier.to_owned()).or_default() += 1;
    for verdict in &c.audits {
        *report.audit_replays.entry(verdict.clone()).or_default() += 1;
    }
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// Summarise `closes` (newest first): the first `window` leased ones are counted, the others only as backfilled.
pub fn summarize(closes: &[Close], window: u32) -> ShareReport {
    let mut report = ShareReport {
        window,
        leased: 0,
        backfilled: closes.iter().filter(|c| !c.leased).count(),
        by_class: BTreeMap::new(),
        by_type: BTreeMap::new(),
        waived: 0,
        shared_commits: Vec::new(),
        cited_tests: Vec::new(),
        unread_tests: 0,
        regression_tiers: BTreeMap::new(),
        audit_replays: ["confirmed", "unproven", "inconclusive"]
            .map(|v| (v.to_owned(), 0))
            .into(),
        newest_summary_age_secs: None,
    };
    let mut commits = Vec::new();
    let mut tests = Vec::new();
    for c in closes.iter().filter(|c| c.leased).take(window as usize) {
        report.leased += 1;
        let class = if c.waived {
            "waived".to_owned()
        } else {
            c.weakest.map_or("none".to_owned(), |w| w.to_string())
        };
        *report.by_class.entry(class).or_default() += 1;
        *report.by_type.entry(c.ty.clone()).or_default() += 1;
        report.waived += usize::from(c.waived);
        report.unread_tests += c.unread_tests;
        count_regression(&mut report, c);
        commits.push((c.handle.clone(), c.commits.clone()));
        tests.push((c.handle.clone(), c.tests.clone()));
    }
    report.shared_commits = cited(&commits, 1);
    report.cited_tests = cited(&tests, TEST_CITES);
    report
}

impl ShareReport {
    // frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
    /// The counts `PM052` and `PM053` judge: waived closes are not also counted as `landed`.
    pub fn counts(&self) -> ShareCounts {
        ShareCounts {
            leased: self.leased,
            landed: self.by_class.get("landed").copied().unwrap_or(0),
            waived: self.waived,
            backfilled: self.backfilled,
        }
    }
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// The report over the ledger's newest closes, with `window` from `[pm.evidence] share_window`.
///
/// # Errors
///
/// Ledger, git or format failures.
pub fn report(ledger: &Ledger, window: u32) -> Result<ShareReport> {
    Ok(summarize(&recent_closes(ledger, window)?, window))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(handle: &str, leased: bool, weakest: Option<EvidenceClass>) -> Close {
        Close {
            handle: handle.to_owned(),
            ty: "task".to_owned(),
            leased,
            weakest,
            waived: false,
            commits: Vec::new(),
            tests: Vec::new(),
            unread_tests: 0,
            tier: None,
            audits: Vec::new(),
        }
    }

    // frob:ticket 01MAMTBVSQM1YMG06YVNHFBP7T
    #[test]
    fn bug_closes_without_a_test_or_waiver_are_counted() {
        let bare = |h: &str| Close {
            ty: "bug".to_owned(),
            ..close(h, true, None)
        };
        let mut tested = bare("~B");
        tested.tests = vec!["t".to_owned()];
        let mut waived = bare("~C");
        waived.waived = true;
        let mut task = bare("~D");
        task.ty = "task".to_owned();
        let mut backfilled = bare("~E");
        backfilled.leased = false;
        let closes = vec![bare("~A"), tested, waived, task, backfilled];
        assert_eq!(bugs_without_regression(&closes), 1);
    }

    #[test]
    fn backfilled_closes_are_counted_apart() {
        let closes = vec![
            close("~A", true, Some(EvidenceClass::Landed)),
            close("~B", false, Some(EvidenceClass::Landed)),
            close("~C", true, Some(EvidenceClass::Measured)),
        ];
        let r = summarize(&closes, 10);
        assert_eq!((r.leased, r.backfilled), (2, 1));
        assert_eq!(r.counts().landed, 1);
    }

    #[test]
    fn the_window_counts_only_the_newest_leased_closes() {
        let closes: Vec<Close> = (0..5)
            .map(|i| close(&format!("~{i}"), true, Some(EvidenceClass::Landed)))
            .collect();
        assert_eq!(summarize(&closes, 3).leased, 3);
    }

    #[test]
    fn a_waived_close_is_a_waiver_not_a_landed_one() {
        let mut c = close("~A", true, Some(EvidenceClass::Landed));
        c.waived = true;
        let r = summarize(&[c], 5);
        assert_eq!((r.counts().landed, r.counts().waived), (0, 1));
    }

    #[test]
    fn a_commit_cited_twice_is_shared_and_a_test_needs_six_citers() {
        let mut a = close("~A", true, None);
        let mut b = close("~B", true, None);
        a.commits = vec!["abc".to_owned()];
        b.commits = vec!["abc".to_owned()];
        a.tests = vec!["t".to_owned()];
        b.tests = vec!["t".to_owned()];
        let r = summarize(&[a, b], 5);
        assert_eq!(r.shared_commits.len(), 1);
        assert!(r.cited_tests.is_empty());
    }

    // frob:ticket 01MAMTBV3EHK0M7BXC04GN181M
    #[test]
    fn tiers_and_audit_verdicts_are_counted_over_the_window() {
        let mut a = close("~A", true, None);
        a.tier = Some(RegressionTier::FailsBefore);
        a.audits = vec!["unproven".to_owned()];
        let b = close("~B", true, None);
        let r = summarize(&[a, b], 5);
        assert_eq!(r.regression_tiers.get("fails-before"), Some(&1));
        assert_eq!(r.regression_tiers.get("none"), Some(&1));
        assert_eq!(r.audit_replays.get("unproven"), Some(&1));
        assert_eq!(r.audit_replays.get("confirmed"), Some(&0));
    }

    #[test]
    fn review_verdicts_are_not_waivers() {
        assert!(is_waiver(None) && is_waiver(Some("regression")));
        assert!(!is_waiver(Some("evidence-review")));
    }
}
