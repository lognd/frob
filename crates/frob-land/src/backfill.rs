//! `frob ticket backfill`: the open tickets whose work a commit on the base already names, closed by the `commit` record where the floors allow (evidence-classes.md section 5.6, slice EC10).
//!
//! A ticket whose criteria need `measured` is listed with what it needs, and [`hints`] proposes candidate tests for it from the newest stored run summary that holds its work (the tests its commits added or changed that pass there), as ready-to-run `frob ticket evidence add --from-summary` commands. Nothing is written for those: the author confirms each one. With no stored summary the hint says how to write one.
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
    /// Every criterion floor is within reach of `landed`, but the close guard still wants a measured record (the type-level rule for task, bug and security tickets): record one, then close.
    NeedsRecord(RecordNeed),
    /// A close was already refused at this commit (a host-land comment says why, under this code); named explicitly it is tried again.
    Refused(String),
}

/// What the close guard asks for beyond the commit record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordNeed {
    /// The guard's stable code, such as `E-EVIDENCE-MISSING`.
    pub code: String,
    /// What the guard says is missing.
    pub message: String,
    /// The command it names, when it names one.
    pub remedy: Option<String>,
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
    out.sort_by_key(|a| a.id.to_string());
    Ok(out)
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
/// The code a host-land comment gives for the refusal of the close at `commit` (`unknown` when it names none), or `None` when none was refused.
fn refused_at(ledger: &Ledger, c: &Candidate) -> Result<Option<String>, LandError> {
    let marker = format!("host-land: landed at {} but not closed", c.commit);
    Ok(ledger.events(c.id)?.iter().find_map(|e| match &e.body {
        EventBody::Comment(b) if b.body.starts_with(&marker) => Some(refusal_code(&b.body)),
        _ => None,
    }))
}

// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
/// The first `E-...` code in a refusal comment, or `unknown`.
fn refusal_code(body: &str) -> String {
    body.split(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-'))
        .find(|w| w.len() > 2 && w.starts_with("E-"))
        .map_or_else(|| "unknown".to_owned(), str::to_owned)
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
/// Judge each candidate without writing anything: the per-criterion floors, then the measured-evidence close guard itself, then an earlier refusal.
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
        } else if let Some(gap) = frob_evidence::host_commit::measured_gap(ws, candidate.id)? {
            Verdict::NeedsRecord(RecordNeed {
                code: gap.code,
                message: gap.message,
                remedy: gap.remedy,
            })
        } else if let Some(code) = refused_at(ledger, &candidate)?.filter(|_| !explicit) {
            Verdict::Refused(code)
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

/// What the newest run summary offers one ticket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hint {
    /// Tests that pass in a stored summary, with the commands that bind them.
    Tests {
        /// The ready-to-run commands, one per criterion (or one for all).
        commands: Vec<String>,
        /// How many matching tests did not fit under the per-criterion cap.
        omitted: usize,
    },
    /// A summary holds the work and passes, but none of the ticket's added or changed tests is in it.
    NoTests,
    /// No summary can be used; the refusal's code and the command that fixes it.
    Refused {
        /// The refusal's stable code.
        code: String,
        /// What is wrong.
        message: String,
        /// How to produce a usable summary.
        remedy: String,
    },
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// The `--ref` filter that selects exactly `tests`, quoted for a shell.
fn filter_of(tests: &[String]) -> String {
    let terms: Vec<String> = tests.iter().map(|t| format!("test(={t})")).collect();
    format!("'{}'", terms.join(" | ").replace('\'', ""))
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// The commands that bind `found` for `p`: one per criterion it needs, or one for all of them when the guard asks for a record.
fn commands_for(p: &Planned, found: &frob_evidence::commit::Suggestion) -> Vec<String> {
    let handle = &p.candidate.handle;
    let head = format!(
        "frob ticket evidence add {handle} --provider {} --ref {}",
        found.provider.as_str(),
        filter_of(&found.tests)
    );
    let from = format!("--from-summary {}", found.commit);
    match &p.verdict {
        Verdict::Needs(needs) => needs
            .iter()
            .map(|n| format!("{head} --accepts {} {from}", n.n))
            .collect(),
        _ => vec![format!("{head} --accepts-all {from}")],
    }
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// The hint for one ticket that needs measured evidence.
fn hint_for(ws: &frob_evidence::Workspace, p: &Planned) -> Result<Hint, LandError> {
    let c = &p.candidate;
    match frob_evidence::commit::suggest_configured(ws, c.id, &c.handle) {
        Ok(Some(found)) => Ok(Hint::Tests {
            commands: commands_for(p, &found),
            omitted: found.omitted,
        }),
        Ok(None) => Ok(Hint::NoTests),
        Err(frob_evidence::EvidenceError::Summary {
            code,
            message,
            remedy,
        }) => Ok(Hint::Refused {
            code: code.to_owned(),
            message,
            remedy,
        }),
        Err(other) => Err(other.into()),
    }
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// For each planned ticket that needs a measured record, candidate tests from the newest stored run summary that holds its work; read-only, nothing is applied. Tickets `commit` evidence can finish get no hint.
///
/// # Errors
///
/// Ledger and git failures; a summary that cannot be used is a [`Hint::Refused`], not an error.
pub fn hints(
    ws: &frob_evidence::Workspace,
    planned: &[Planned],
) -> Result<Vec<(Candidate, Hint)>, LandError> {
    let mut out = Vec::new();
    for p in planned {
        if matches!(p.verdict, Verdict::Needs(_) | Verdict::NeedsRecord(_)) {
            out.push((p.candidate.clone(), hint_for(ws, p)?));
        }
    }
    Ok(out)
}
