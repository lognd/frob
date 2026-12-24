//! `frob ticket backfill`: the open tickets whose work a commit on the base already names, closed by the `commit` record where the floors allow (evidence-classes.md section 5.6, slice EC10).
//!
//! The run summary half of the backlog (candidate tests from a manifest, `--from-summary`) needs EC8 and EC9 and is not here; a ticket whose criteria need `measured` is listed with what it needs.
// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR

use std::collections::BTreeMap;

use frob_evidence::record::EvidenceClass;
use frob_ledger::event::EventBody;
use frob_ledger::index::ListFilter;
use frob_ledger::model::Category;
use frob_ledger::{Ledger, TicketId};

use crate::error::LandError;
use crate::hostland::{HostLand, LeftOpen, One, record_one};

/// An open ticket a commit on the base names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The ticket.
    pub id: TicketId,
    /// Its handle.
    pub handle: String,
    /// The newest commit on the base that names it.
    pub commit: String,
}

/// One criterion a `commit` record cannot meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Need {
    /// Its number, from 1.
    pub n: usize,
    /// Its text.
    pub text: String,
    /// The class its floor asks for.
    pub class: EvidenceClass,
}

/// What the plan says about one candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Every criterion's floor is within reach of `landed`: apply tries the close.
    Closable,
    /// Some criteria need a stronger class; the commit record still binds the rest.
    Needs(Vec<Need>),
    /// A close was already refused at this commit (a host-land comment says why); named explicitly it is tried again.
    Refused,
}

/// A candidate with its verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    /// The ticket.
    pub candidate: Candidate,
    /// What backfill expects of it.
    pub verdict: Verdict,
}

/// What an applied batch did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Applied {
    /// Closed.
    pub closed: Vec<HostLand>,
    /// Recorded, still open.
    pub left_open: Vec<LeftOpen>,
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// Open tickets named by a commit on `base_ref`, by trailer, `ticket <ULID>` or an added fragment; `only` (handles or ids) narrows them.
///
/// # Errors
///
/// Ledger and git failures.
pub fn candidates(
    ledger: &Ledger,
    base_ref: &str,
    only: &[String],
) -> Result<Vec<Candidate>, LandError> {
    let repo = ledger.repo();
    let mut named: BTreeMap<String, String> = crate::named::scan(repo, base_ref)?;
    named.extend(crate::hostland::trailer_commits(repo, base_ref)?);
    let mut out = Vec::new();
    for category in [Category::InProgress, Category::Todo, Category::Triage] {
        let listed = ledger.list(&ListFilter {
            category: Some(category),
            ..ListFilter::default()
        })?;
        for s in listed {
            let wanted = only.is_empty()
                || only.iter().any(|o| {
                    o.trim_start_matches('~') == s.handle.trim_start_matches('~')
                        || *o == s.id.to_string()
                });
            if let (true, Some(commit)) = (wanted, named.get(&s.id.to_string())) {
                out.push(Candidate {
                    id: s.id,
                    handle: s.handle,
                    commit: commit.clone(),
                });
            }
        }
    }
    out.sort_by(|a, b| a.id.to_string().cmp(&b.id.to_string()));
    Ok(out)
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// Whether a host-land comment already says the close at `commit` was refused.
fn refused_at(ledger: &Ledger, c: &Candidate) -> Result<bool, LandError> {
    let marker = format!("host-land: landed at {} but not closed", c.commit);
    Ok(ledger.events(c.id)?.iter().any(|e| match &e.body {
        EventBody::Comment(b) => b.body.starts_with(&marker),
        _ => false,
    }))
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// Judge each candidate without writing anything.
///
/// # Errors
///
/// Ledger, evidence and git failures.
pub fn plan(
    ledger: &Ledger,
    ws: &frob_evidence::Workspace,
    found: Vec<Candidate>,
    explicit: bool,
) -> Result<Vec<Planned>, LandError> {
    let mut out = Vec::new();
    for candidate in found {
        let more = frob_evidence::host_commit::needs_more(ws, candidate.id)?;
        let verdict = if !more.is_empty() {
            Verdict::Needs(
                more.into_iter()
                    .map(|(n, text, class)| Need { n, text, class })
                    .collect(),
            )
        } else if !explicit && refused_at(ledger, &candidate)? {
            Verdict::Refused
        } else {
            Verdict::Closable
        };
        out.push(Planned { candidate, verdict });
    }
    Ok(out)
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// Whether applying `p` can close it: every floor is within reach of a `commit` record. A ticket that needs stronger evidence is only listed; the record that binds its other criteria is written when that evidence is added.
#[must_use]
pub fn actionable(p: &Planned) -> bool {
    p.verdict == Verdict::Closable
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// Write the `commit` record of each planned ticket and close those the guards allow, the same path as host land; never waives anything.
///
/// # Errors
///
/// Ledger and git failures.
pub fn apply(
    ledger: &Ledger,
    base: &str,
    base_ref: &str,
    batch: &[Planned],
) -> Result<Applied, LandError> {
    let mut done = Applied::default();
    for p in batch {
        let c = &p.candidate;
        let summary = ledger.show(c.id)?.summary;
        let by = BTreeMap::from([(c.id.to_string(), c.commit.clone())]);
        match record_one(ledger, base, base_ref, &by, &summary)? {
            One::Closed(land) => done.closed.push(land),
            One::Open(open) => done.left_open.push(open),
            One::Unseen => {}
        }
        tracing::info!(handle = %c.handle, commit = %c.commit, "backfill applied");
    }
    Ok(done)
}
