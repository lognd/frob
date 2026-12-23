//! The `ticket doctor` CI gate: the landed-but-open check and the ratchet baseline.
//!
//! `ticket-doctor-baseline.toml` holds, per issue code, how many issues the
//! ledger had when it was last written. `ticket doctor --ratchet` fails when any
//! code has more than that, so a count can only fall; `--update-baseline` writes
//! the file and refuses to raise a count.

// frob:ticket 01MA2P3JPFHZCPJAKQJZRKTPH7

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use frob_ledger::TicketId;
use frob_ledger::doctor::Issue;
use frob_ledger::index::{ListFilter, Summary};
use frob_ledger::model::{Category, TicketType};
use gob_cli::{CliError, Refusal, RefusalClass};

use super::cli_err;

/// File name of the ratchet baseline under the repository root.
pub const BASELINE_FILE: &str = "ticket-doctor-baseline.toml";

/// The table of [`BASELINE_FILE`] that holds the per-code counts.
const TABLE: &str = "ticket-doctor";

// frob:ticket 01MA2Z2C642RTNQS6CR82EHS7F
/// The work-truth report (work-truth.md section 3.3, slice W1): ledger against the base's history, no model.
///
/// `WORK010` a done or fixed ticket no commit on the base names and with no `land-exempt` event; `WORK011` an open ticket a commit on the base names (trailer, `ticket <ULID>`, `~ULID` or an added fragment); `WORK013` an open non-epic ticket with no acceptance criteria (no model exists yet, so none implements an item). `WORK012` (an open ticket whose plan item reads built) waits until a plan item names a ticket: no item in `design/plan` does yet. Nothing here fails a run on its own: the ratchet baseline holds the counts.
///
/// # Errors
/// [`CliError`] when the ledger or the base history cannot be read.
pub fn work_truth_issues(ledger: &frob_ledger::Ledger) -> Result<Vec<Issue>, CliError> {
    let base = frob_worktree::work::base_branch(ledger);
    let repo = ledger.repo();
    let remote = format!("origin/{base}");
    let Some(base_ref) = [remote, base]
        .into_iter()
        .find(|r| repo.rev_parse(r).is_ok())
    else {
        tracing::info!("no base ref; work-truth report skipped");
        return Ok(Vec::new());
    };
    let named = frob_land::named::scan(repo, &base_ref).map_err(CliError::internal)?;
    let all = ledger.list(&ListFilter::default()).map_err(cli_err)?;
    let unnamed_done: BTreeSet<TicketId> = all
        .iter()
        .filter(|s| s.category == Category::Done && frob_evidence::done::guards_apply(s.outcome))
        .filter(|s| !named.contains_key(&s.id.to_string()))
        .map(|s| s.id)
        .collect();
    let events = ledger.events_many(&unnamed_done).map_err(cli_err)?;
    let exempt: BTreeSet<TicketId> = events
        .iter()
        .filter(|(_, e)| frob_ledger::event::land_exemption(e).is_some())
        .map(|(id, _)| *id)
        .collect();
    let open_leaves: Vec<TicketId> = all
        .iter()
        .filter(|s| s.category != Category::Done && s.ty != TicketType::Epic)
        .map(|s| s.id)
        .collect();
    let no_criteria: BTreeSet<TicketId> = ledger
        .show_many(&open_leaves)
        .map_err(cli_err)?
        .into_iter()
        .filter(|(_, v)| v.ticket.front.acceptance.is_empty())
        .map(|(id, _)| id)
        .collect();
    Ok(work_findings(
        &all,
        &named,
        &exempt,
        &no_criteria,
        &base_ref,
    ))
}

// frob:ticket 01MA2Z2C642RTNQS6CR82EHS7F
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
/// `WORK010`, `WORK011` and `WORK013` from already-read facts: `named` maps a ticket id to the newest base commit naming it.
#[must_use]
pub fn work_findings(
    all: &[Summary],
    named: &BTreeMap<String, String>,
    exempt: &BTreeSet<TicketId>,
    no_criteria: &BTreeSet<TicketId>,
    base_ref: &str,
) -> Vec<Issue> {
    let mut issues = Vec::new();
    for s in all {
        let commit = named.get(&s.id.to_string());
        let (code, message) = if s.category == Category::Done {
            if commit.is_some()
                || exempt.contains(&s.id)
                || !frob_evidence::done::guards_apply(s.outcome)
            {
                continue;
            }
            (
                "WORK010",
                format!(
                    "{} is done but no commit on {base_ref} names it and no land-exempt event records why; land the work, or close it with `--no-land --reason`",
                    s.handle
                ),
            )
        } else if let Some(commit) = commit {
            (
                "WORK011",
                format!(
                    "{} is {} but {commit} on {base_ref} names it; if the work really landed, record evidence for its criteria (`frob ticket evidence add {0} --help`) then run `frob ticket closeout {0} --reason \"landed in {commit}\"`; if it did not, the naming commit is a mention only (list all with `frob ticket doctor --only WORK011`)",
                    s.handle, s.category
                ),
            )
        } else if s.ty != TicketType::Epic && no_criteria.contains(&s.id) {
            (
                "WORK013",
                format!(
                    "{} implements no item and has no acceptance criteria; add criteria with `frob ticket update --add-acceptance`",
                    s.handle
                ),
            )
        } else {
            continue;
        };
        issues.push(Issue {
            code: code.to_owned(),
            ticket: s.id,
            message,
        });
    }
    issues
}

// frob:ticket 01MAFYZ5XWEB8NX5R6QM80FFM1
/// The code of an open ticket that sits under no epic or other parent.
pub const UNPARENTED: &str = "E-DOCTOR-UNPARENTED";

// frob:ticket 01MAGDWZBMVWJ8M0DVSTCZ9CJB
// frob:ticket 01MAFYZ5XWEB8NX5R6QM80FFM1
/// One `E-DOCTOR-UNPARENTED` issue per open non-epic ticket with no parent; triage intake and `standalone`-labelled tickets (created with `--standalone --reason`) are not judged.
#[must_use]
pub fn unparented_findings(all: &[Summary], standalone: &BTreeSet<TicketId>) -> Vec<Issue> {
    all.iter()
        .filter(|s| !matches!(s.category, Category::Done | Category::Triage))
        .filter(|s| s.ty != TicketType::Epic && s.parent.is_none())
        .filter(|s| !standalone.contains(&s.id))
        .map(|s| Issue {
            code: UNPARENTED.to_owned(),
            ticket: s.id,
            message: format!(
                "{} is open and has no parent; file it under an epic with `frob ticket link {} EPIC --kind parent`, or recreate with `--standalone --reason`",
                s.handle, s.handle
            ),
        })
        .collect()
}

// frob:ticket 01MAFYZ5XWEB8NX5R6QM80FFM1
/// The unparented-ticket report of `ledger`: counted by `--ratchet`, so the number can only fall.
///
/// # Errors
/// [`CliError`] when the ledger cannot be listed.
pub fn unparented_issues(ledger: &frob_ledger::Ledger) -> Result<Vec<Issue>, CliError> {
    let all = ledger.list(&ListFilter::default()).map_err(cli_err)?;
    let tagged = ListFilter {
        label: Some(super::new_gate::STANDALONE_LABEL.to_owned()),
        ..Default::default()
    };
    let standalone = ledger
        .list(&tagged)
        .map_err(cli_err)?
        .into_iter()
        .map(|s| s.id)
        .collect();
    Ok(unparented_findings(&all, &standalone))
}

/// How many times each code in `codes` occurs.
pub fn counts<'a>(codes: impl Iterator<Item = &'a str>) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for c in codes {
        *out.entry(c.to_owned()).or_default() += 1;
    }
    out
}

/// The counts stored in the baseline under `root`; empty when the file is absent.
///
/// # Errors
/// [`CliError`] when the baseline file exists but is unreadable or malformed.
pub fn read_baseline(root: &Path) -> Result<Option<BTreeMap<String, usize>>, CliError> {
    let path = root.join(BASELINE_FILE);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Ok(None);
    };
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| CliError::Usage(format!("{BASELINE_FILE}: {e}")))?;
    let codes = table.get(TABLE).and_then(toml::Value::as_table);
    Ok(Some(
        codes
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((k.clone(), usize::try_from(v.as_integer()?).ok()?)))
            .collect(),
    ))
}

/// The codes whose current count exceeds the baseline, as `CODE: now N, baseline M`.
pub fn grown(now: &BTreeMap<String, usize>, base: &BTreeMap<String, usize>) -> Vec<String> {
    now.iter()
        .filter(|(c, n)| **n > base.get(*c).copied().unwrap_or(0))
        .map(|(c, n)| {
            format!(
                "{c}: now {n}, baseline {}",
                base.get(c).copied().unwrap_or(0)
            )
        })
        .collect()
}

/// The refusal for counts above the baseline.
pub fn ratchet_refusal(grown: &[String]) -> CliError {
    Refusal::new(
        "E-DOCTOR-RATCHET",
        RefusalClass::DomainNegative,
        format!(
            "ticket doctor issues grew past {BASELINE_FILE}: {}",
            grown.join("; ")
        ),
    )
    .with_remedy("fix the new issues; the baseline only ever shrinks")
    .into()
}

/// Write the baseline with the current counts; a count above an existing baseline is refused.
///
/// # Errors
/// [`CliError`] when a count is above the existing baseline, or the file cannot be written.
pub fn write_baseline(root: &Path, now: &BTreeMap<String, usize>) -> Result<(), CliError> {
    if let Some(base) = read_baseline(root)? {
        let up = grown(now, &base);
        if !up.is_empty() {
            return Err(ratchet_refusal(&up));
        }
    }
    let mut text = format!(
        "# Ratchet for `frob ticket doctor --ratchet`: issues per code; counts may only fall.\n[{TABLE}]\n"
    );
    for (code, n) in now {
        writeln!(text, "{code} = {n}").ok();
    }
    std::fs::write(root.join(BASELINE_FILE), text).map_err(CliError::internal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect()
    }

    // frob:tests grown
    #[test]
    fn only_counts_above_the_baseline_or_new_codes_grow() {
        let base = m(&[("A", 2), ("B", 1)]);
        assert!(grown(&m(&[("A", 2), ("B", 0)]), &base).is_empty());
        assert_eq!(grown(&m(&[("A", 3)]), &base), ["A: now 3, baseline 2"]);
        assert_eq!(grown(&m(&[("C", 1)]), &base), ["C: now 1, baseline 0"]);
    }

    // frob:tests write_baseline
    #[test]
    fn the_baseline_round_trips_and_refuses_to_rise() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert_eq!(read_baseline(dir.path()).expect("read"), None);
        write_baseline(dir.path(), &m(&[("A", 2)])).expect("create");
        assert_eq!(
            read_baseline(dir.path()).expect("read"),
            Some(m(&[("A", 2)]))
        );
        write_baseline(dir.path(), &m(&[("A", 1)])).expect("fall");
        assert!(write_baseline(dir.path(), &m(&[("A", 4)])).is_err());
    }

    // frob:tests unparented_findings
    #[test]
    fn only_open_parentless_non_epic_unexempt_tickets_are_flagged() {
        let mk = |ty, category, parented: bool| {
            let stamp: frob_ledger::model::Stamp = "2026-10-02T14:03:11Z".parse().expect("stamp");
            Summary {
                id: TicketId::mint(),
                handle: "~T".to_owned(),
                title: "t".to_owned(),
                ty,
                category,
                outcome: None,
                priority: frob_ledger::model::Priority::Medium,
                class: frob_ledger::model::Class::default(),
                due: None,
                points: None,
                parent: parented.then(TicketId::mint),
                created: stamp,
                updated: stamp,
                blocked: false,
                crates: Vec::new(),
                products: Vec::new(),
            }
        };
        let open = mk(TicketType::Task, Category::Todo, false);
        let exempt = mk(TicketType::Task, Category::Todo, false);
        let all = vec![
            open.clone(),
            exempt.clone(),
            mk(TicketType::Epic, Category::Todo, false),
            mk(TicketType::Task, Category::Done, false),
            mk(TicketType::Task, Category::Triage, false),
            mk(TicketType::Task, Category::Todo, true),
        ];
        let skip = BTreeSet::from([exempt.id]);
        let got = unparented_findings(&all, &skip);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].ticket, open.id);
        assert_eq!(got[0].code, UNPARENTED);
    }

    // frob:tests counts
    #[test]
    fn counts_tally_each_code() {
        assert_eq!(
            counts(["A", "B", "A"].into_iter()),
            m(&[("A", 2), ("B", 1)])
        );
    }
}
