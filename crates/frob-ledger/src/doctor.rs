//! `doctor`: ledger integrity (fold equals frontmatter, dangling links, event order).

use gob_rules::Finding;
use schemars::JsonSchema;
use serde::Serialize;

use crate::error::Result;
use crate::event::EventBody;
use crate::fold::fold;
use crate::id::TicketId;
use crate::ledger::Ledger;
use crate::tick::{tick001, tick001_unreadable, tick003};

/// Seconds an event's `at` may differ from its ULID time before it is flagged.
pub const CLOCK_SKEW_SECS: i64 = 600;

/// Seconds an event's ULID may be later than its `at` before it is flagged.
///
/// A command stamps every event with one clock reading taken when it starts, while each ULID is
/// minted when the event is built; long commands (`land`, evidence runs, transitions after a
/// test run) therefore legitimately lag `at` behind the ULID, up to the command's duration.
pub const MINT_LAG_SECS: i64 = 6 * 3600;

/// Why an event's `at` and ULID time disagree, or `None` when they are consistent.
///
/// An `at` later than the ULID by more than [`CLOCK_SKEW_SECS`] is impossible for an honest
/// writer; a ULID later than `at` is flagged only beyond [`MINT_LAG_SECS`].
// frob:ticket 01M4HQ2VER5JCH39RCHY8NVYNZ
pub fn order_skew(at_secs: i64, ulid_secs: i64) -> Option<i64> {
    let ahead = at_secs - ulid_secs;
    let lag = -ahead;
    if ahead > CLOCK_SKEW_SECS || lag > MINT_LAG_SECS {
        Some(ahead.abs())
    } else {
        None
    }
}

/// A problem that is not one of the TICK rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Issue {
    /// Stable code: `E-DOCTOR-UNREADABLE`, `E-DOCTOR-ORDER`, `E-DOCTOR-CONFLICT`, `E-DOCTOR-ID`, `E-DOCTOR-DUPLICATE-ID`, `E-DOCTOR-POINTS-ROLLUP`, `E-DOCTOR-CITED-MISSING`, `E-DOCTOR-CITED-UNPUSHED`.
    pub code: String,
    /// The ticket concerned.
    pub ticket: TicketId,
    /// What is wrong.
    pub message: String,
}

/// The result of [`Ledger::doctor`].
#[derive(Debug, Clone)]
pub struct DoctorReport {
    /// Tickets examined.
    pub tickets: usize,
    /// Events examined.
    pub events: usize,
    /// `TICK001` and `TICK003` findings.
    pub findings: Vec<Finding>,
    /// Other problems.
    pub issues: Vec<Issue>,
    /// Tickets whose frontmatter `--fix` rewrote.
    pub fixed: Vec<TicketId>,
}

impl DoctorReport {
    /// True when nothing is wrong.
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty() && self.issues.is_empty()
    }
}

/// One ticket's card and events from the bulk walks; `None` where a bulk read failed.
struct Prefetched {
    card: Option<Result<Option<crate::model::Ticket>>>,
    events: Option<Vec<crate::event::Event>>,
}

impl Ledger {
    /// Re-fold every ticket from the ledger tip and compare with its frontmatter.
    ///
    /// With `fix`, tickets whose frontmatter differs from the fold are
    /// rewritten (one `reconcile` commit each).
    ///
    /// # Errors
    ///
    /// Git read or commit failures; unreadable tickets are reported as issues, not errors.
    pub fn doctor(&self, fix: bool) -> Result<DoctorReport> {
        self.doctor_visiting(fix, &mut |_, _| Vec::new())
    }

    // frob:ticket 01MA2P3JPFHZCPJAKQJZRKTPH7
    /// The checks that read the whole ledger at once: points rollup, closable epics, done blockers.
    fn whole_ledger_checks(&self, report: &mut DoctorReport) {
        match self.list(&crate::index::ListFilter::default()) {
            Ok(all) => {
                report.issues.extend(points_mismatch_issues(&all));
                report
                    .issues
                    .extend(crate::doctor_open::closable_epic_issues(&all));
                match self.all_edges() {
                    Ok(edges) => report
                        .issues
                        .extend(crate::doctor_open::done_blocker_issues(&all, &edges)),
                    Err(e) => tracing::warn!(error = %e, "doctor skipped the done-blocker check"),
                }
            }
            Err(e) => tracing::warn!(error = %e, "doctor skipped the points rollup check"),
        }
    }

    /// [`Ledger::doctor`], also handing each ticket's folded-order events to `visit` and adding the issues it returns.
    ///
    /// The events are the ones the doctor already read, so a caller that checks every ticket's
    /// events (attestations, for one) does not read all of them a second time.
    ///
    /// # Errors
    ///
    /// Git read or commit failures; unreadable tickets are reported as issues, not errors.
    // frob:ticket 01M9Q8PGBE2MF4EBQW6K8X5T5N
    pub fn doctor_visiting(
        &self,
        fix: bool,
        visit: &mut dyn FnMut(TicketId, &[crate::event::Event]) -> Vec<Issue>,
    ) -> Result<DoctorReport> {
        // frob:ticket 01M4GSTXC34Q811RXW8SH36RMT
        let ref_name = if fix {
            self.ledger_write_ref()?
        } else {
            self.ledger_ref()?
        };
        let mut report = DoctorReport {
            tickets: 0,
            events: 0,
            findings: Vec::new(),
            issues: Vec::new(),
            fixed: Vec::new(),
        };
        let Some(tip) = self.tip_of(&ref_name)? else {
            return Ok(report);
        };
        let hex = tip.to_string();
        let ids = self.ticket_ids_at(&hex)?;
        let known: std::collections::BTreeSet<TicketId> = ids.iter().copied().collect();
        let mut to_fix = Vec::new();
        if self.layout() == crate::layout::Layout::Branch {
            // frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
            let scan = self.branch_scan_at(&hex)?;
            for (id, first, second) in &scan.duplicates {
                report.issues.push(Issue {
                    code: "E-DOCTOR-DUPLICATE-ID".to_owned(),
                    ticket: *id,
                    message: format!("`{first}` and `{second}` both claim ticket id {id}"),
                });
            }
            for path in &scan.unreadable {
                report.issues.push(Issue {
                    code: "E-DOCTOR-UNREADABLE".to_owned(),
                    ticket: TicketId::from_ulid(ulid::Ulid::nil()),
                    message: format!(
                        "`{path}` is in a ticket position but names no readable ticket id"
                    ),
                });
            }
            for id in &self.branch_scan_at(&hex)?.with_events {
                if !known.contains(id) {
                    report.issues.push(Issue {
                        code: "E-DOCTOR-ORPHAN-EVENTS".to_owned(),
                        ticket: *id,
                        message: format!("`.events/{id}/` has no ticket file naming that id"),
                    });
                }
            }
        }
        // One tree walk each for every card and every event; a failed bulk read falls back to
        // per-ticket reads, which report the unreadable ticket individually.
        let mut cards = self.read_tickets_many_at(&hex, &ids).ok();
        // frob:ticket 01M92B47A6WAQYJRJ2V6R7TMMT
        // A malformed event file is reported with its path; the ticket's other events still fold.
        let mut event_sets = self.read_events_report_at(&hex, &known).ok().map(|reads| {
            report.issues.extend(reads.bad.iter().map(bad_event_issue));
            reads.events
        });
        tracing::debug!(
            bulk_cards = cards.is_some(),
            bulk_events = event_sets.is_some(),
            "doctor prefetch"
        );
        for id in &ids {
            report.tickets += 1;
            let pre = Prefetched {
                card: cards.as_mut().and_then(|m| m.remove(id)),
                events: event_sets.as_mut().and_then(|m| m.remove(id)),
            };
            if self.check_ticket(&hex, *id, &known, pre, visit, &mut report) {
                to_fix.push(*id);
            }
        }
        if fix {
            for id in to_fix {
                if self.reconcile(id)?.is_some() {
                    report.fixed.push(id);
                }
            }
            let fixed = &report.fixed;
            report.findings.retain(|f| {
                !(f.rule.as_str() == "TICK001"
                    && fixed.iter().any(|i| f.message.contains(&i.to_string())))
            });
        }
        self.whole_ledger_checks(&mut report);
        tracing::info!(
            tickets = report.tickets,
            findings = report.findings.len(),
            issues = report.issues.len(),
            fixed = report.fixed.len(),
            "doctor finished"
        );
        Ok(report)
    }

    /// Issues for ticket ids cited in code (`frob:ticket`) that the ledger cannot vouch for.
    ///
    /// `cited` pairs a location (for the message) with an id string found in tracked text. An id
    /// absent from the local ledger is `E-DOCTOR-CITED-MISSING`; an id present locally but absent
    /// from the `origin` remote-tracking ledger (when one exists) is `E-DOCTOR-CITED-UNPUSHED`.
    /// These are issues, not rule findings, so no `frob:waive` can silence them, and the only
    /// remedy is to recover or push the ticket, never to delete the citation. Ids that do not
    /// parse are skipped here: `TICK002` already reports them.
    ///
    /// # Errors
    ///
    /// Git read failures.
    // frob:ticket 01M7AV6DFBVMPWMR9KED4YR4SJ
    pub fn cited_ticket_issues(&self, cited: &[(&str, &str)]) -> Result<Vec<Issue>> {
        let local = self.ledger_ref()?;
        let remote = self.remote_ledger_ref();
        let mut out = Vec::new();
        for (at, raw) in cited {
            let Ok(id) = raw.parse::<TicketId>() else {
                tracing::debug!(raw, at, "cited id is not a full ULID; left to TICK002");
                continue;
            };
            let sid = id.to_string();
            if !self.ticket_exists_at(&local, &sid)? {
                tracing::error!(%id, at, "cited ticket exists in no ledger");
                out.push(Issue {
                    code: "E-DOCTOR-CITED-MISSING".to_owned(),
                    ticket: id,
                    message: format!(
                        "{at} cites ticket {id}, which exists in no ledger; recover the ticket, do not delete the citation"
                    ),
                });
            } else if let Some(r) = &remote
                && !self.ticket_exists_at(r, &sid)?
            {
                tracing::error!(%id, at, "cited ticket exists only in the unpushed ledger");
                out.push(Issue {
                    code: "E-DOCTOR-CITED-UNPUSHED".to_owned(),
                    ticket: id,
                    message: format!(
                        "{at} cites ticket {id}, which exists only in the local ledger; push the ledger before the code"
                    ),
                });
            }
        }
        Ok(out)
    }

    /// Check one ticket against its events; true when its frontmatter needs re-folding.
    fn check_ticket(
        &self,
        hex: &str,
        id: TicketId,
        known: &std::collections::BTreeSet<TicketId>,
        pre: Prefetched,
        visit: &mut dyn FnMut(TicketId, &[crate::event::Event]) -> Vec<Issue>,
        report: &mut DoctorReport,
    ) -> bool {
        let issue = |code: &str, message: String| Issue {
            code: code.to_owned(),
            ticket: id,
            message,
        };
        let stored = match pre.card.unwrap_or_else(|| self.read_ticket_at(hex, id)) {
            Ok(Some(t)) => t,
            Ok(None) => return false,
            Err(e) => {
                // The events are the source of truth: a foldable ticket is repairable.
                let foldable = self
                    .read_events_at(hex, id)
                    .is_ok_and(|ev| fold(id, &ev).is_ok());
                if foldable {
                    report.findings.push(tick001_unreadable(id, &e.to_string()));
                } else {
                    report
                        .issues
                        .push(issue("E-DOCTOR-UNREADABLE", e.to_string()));
                }
                return foldable;
            }
        };
        if stored.front.id != id {
            report.issues.push(issue(
                "E-DOCTOR-ID",
                format!(
                    "directory {id} holds a ticket whose id is {}",
                    stored.front.id
                ),
            ));
        }
        let events = match pre.events.map_or_else(|| self.read_events_at(hex, id), Ok) {
            Ok(e) => e,
            Err(e) => {
                report
                    .issues
                    .push(issue("E-DOCTOR-UNREADABLE", e.to_string()));
                return false;
            }
        };
        report.events += events.len();
        report.issues.extend(visit(id, &events));
        for ev in &events {
            let ulid_secs = i64::try_from(ev.id.timestamp_ms() / 1000).unwrap_or(0);
            if let Some(skew) = order_skew(ev.at.unix(), ulid_secs) {
                report.issues.push(issue(
                    "E-DOCTOR-ORDER",
                    format!(
                        "event {} has at={} but its ULID says a time {skew}s away",
                        ev.id, ev.at
                    ),
                ));
            }
        }
        if let Some(first) = events.first()
            && !matches!(first.body, EventBody::Create(_))
        {
            report.issues.push(issue(
                "E-DOCTOR-ORDER",
                format!(
                    "event {} ({}) sorts before the create event",
                    first.id, first.kind
                ),
            ));
        }
        report
            .findings
            .extend(tick003(&stored.front, &|t| known.contains(&t)));
        match fold(id, &events) {
            Ok(folded) => {
                for c in &folded.conflicts {
                    report.issues.push(issue(
                        "E-DOCTOR-CONFLICT",
                        format!(
                            "event {} changed `{}` expecting {} but found {}",
                            c.event,
                            c.field,
                            c.expected.as_deref().unwrap_or("unset"),
                            c.found.as_deref().unwrap_or("unset")
                        ),
                    ));
                }
                if let Some(f) = tick001(id, &folded.ticket, &stored) {
                    report.findings.push(f);
                    return true;
                }
                false
            }
            Err(e) => {
                report
                    .issues
                    .push(issue("E-DOCTOR-UNREADABLE", e.to_string()));
                false
            }
        }
    }
}

// frob:ticket 01M92B47A6WAQYJRJ2V6R7TMMT
/// The doctor issue for one skipped event file, naming its path.
fn bad_event_issue(bad: &crate::ledger::BadEvent) -> Issue {
    Issue {
        code: "E-DOCTOR-UNREADABLE".to_owned(),
        ticket: bad.ticket,
        message: format!("event file `{}` is unreadable: {}", bad.path, bad.message),
    }
}

/// One `E-DOCTOR-POINTS-ROLLUP` issue per ticket whose entered points differ from its children's sum.
// frob:ticket 01M4FDAKV07ZFX861ZHJKMRAQ6
pub fn points_mismatch_issues(all: &[crate::index::Summary]) -> Vec<Issue> {
    let by_id: std::collections::BTreeMap<TicketId, &str> =
        all.iter().map(|s| (s.id, s.handle.as_str())).collect();
    crate::rollup::Rollup::build(all)
        .mismatches()
        .into_iter()
        .map(|(ticket, r)| Issue {
            code: "E-DOCTOR-POINTS-ROLLUP".to_owned(),
            ticket,
            message: format!(
                "{} has entered {} points but its children derive {}; clear the entered points or fix the children",
                by_id.get(&ticket).copied().unwrap_or("ticket"),
                r.entered.unwrap_or(0),
                r.derived.unwrap_or(0)
            ),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-ledger/src/doctor.rs::order_skew
    #[test]
    fn a_command_frozen_clock_lagging_the_ulid_is_not_flagged() {
        assert_eq!(order_skew(1_000, 1_000 + 1_875), None);
        assert_eq!(order_skew(1_000, 1_000 + MINT_LAG_SECS), None);
    }

    // frob:tests crates/frob-ledger/src/doctor.rs::order_skew
    #[test]
    fn an_at_ahead_of_its_ulid_or_a_huge_lag_is_flagged() {
        assert_eq!(order_skew(1_000 + 601, 1_000), Some(601));
        assert_eq!(order_skew(1_000 + 600, 1_000), None);
        assert_eq!(
            order_skew(1_000, 1_000 + MINT_LAG_SECS + 1),
            Some(MINT_LAG_SECS + 1)
        );
    }
}
