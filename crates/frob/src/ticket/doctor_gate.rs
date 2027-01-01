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

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// The base branch name and the ref that resolves it (`origin/<base>` first), or `None` with no base history.
pub(crate) fn base_and_ref(ledger: &frob_ledger::Ledger) -> Option<(String, String)> {
    let base = frob_worktree::work::base_branch(ledger);
    let remote = format!("origin/{base}");
    let found = [remote, base.clone()]
        .into_iter()
        .find(|r| ledger.repo().rev_parse(r).is_ok())?;
    Some((base, found))
}

// frob:ticket 01MA2Z2C642RTNQS6CR82EHS7F
/// The work-truth report (work-truth.md section 3.3, slice W1): ledger against the base's history, no model.
///
/// `WORK010` a done or fixed ticket no commit on the base names and with no `land-exempt` event; `WORK011` an open ticket a commit on the base names (trailer, `ticket <ULID>`, `~ULID` or an added fragment); `WORK013` an open non-epic ticket with no acceptance criteria (no model exists yet, so none implements an item). `WORK012` (an open ticket whose plan item reads built) needs the plan report, so it runs only under `--plan FILE` ([`plan_issues`]). Nothing here fails a run on its own: the ratchet baseline holds the counts.
///
/// # Errors
/// [`CliError`] when the ledger or the base history cannot be read.
pub fn work_truth_issues(ledger: &frob_ledger::Ledger) -> Result<Vec<Issue>, CliError> {
    let repo = ledger.repo();
    let Some((_, base_ref)) = base_and_ref(ledger) else {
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
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
pub fn write_baseline(root: &Path, now: &BTreeMap<String, usize>) -> Result<(), CliError> {
    refuse_growth(root, now)?;
    std::fs::write(root.join(BASELINE_FILE), baseline_text(now)).map_err(CliError::internal)
}

/// Refuse when a count in `now` is above the existing baseline of `root`.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn refuse_growth(root: &Path, now: &BTreeMap<String, usize>) -> Result<(), CliError> {
    let Some(base) = read_baseline(root)? else {
        return Ok(());
    };
    let up = grown(now, &base);
    if up.is_empty() {
        Ok(())
    } else {
        Err(ratchet_refusal(&up))
    }
}

/// The baseline file text for the counts `now`.
// frob:ticket 01MB8AH2D68XEKWGDJ3KV9NR8N
fn baseline_text(now: &BTreeMap<String, usize>) -> String {
    let mut text = format!(
        "# Ratchet for `frob ticket doctor --ratchet`: issues per code; counts may only fall.\n[{TABLE}]\n"
    );
    for (code, n) in now {
        writeln!(text, "{code} = {n}").ok();
    }
    text
}

// frob:ticket 01MAH5QFR9VXQYX4D7KJJ9WAQ3
/// The plan rows of `grimble status --view plan --json` (the `data.plan.items` array, or `plan.items` or `items` of a bare report).
fn plan_rows(report: &serde_json::Value) -> Option<&Vec<serde_json::Value>> {
    ["/data/plan/items", "/plan/items", "/items"]
        .iter()
        .find_map(|p| report.pointer(p))
        .and_then(serde_json::Value::as_array)
}

// frob:ticket 01MAH5QFR9VXQYX4D7KJJ9WAQ3
/// `WORK012` (work-truth.md section 3.3): an open ticket named by a plan item whose `delivers` probes all read built.
///
/// `report` is the JSON of `grimble status --view plan --json`; a row counts when its `state` is `built` and its `ticket` is a ULID or handle of a ticket that is not done.
///
/// # Errors
/// [`CliError`] when `report` has no plan rows.
pub fn plan_findings(all: &[Summary], report: &serde_json::Value) -> Result<Vec<Issue>, CliError> {
    let rows = plan_rows(report).ok_or_else(|| {
        CliError::Usage(
            "the --plan file has no plan rows (data.plan.items); write it with `grimble status --view plan --json > plan.json`".to_owned(),
        )
    })?;
    let mut issues = Vec::new();
    for row in rows {
        let field = |k: &str| row.get(k).and_then(serde_json::Value::as_str);
        let (Some(item), Some(ticket)) = (field("item"), field("ticket")) else {
            continue;
        };
        if field("state") != Some("built") {
            continue;
        }
        let Some(s) = all
            .iter()
            .find(|s| s.id.to_string() == ticket || s.handle == ticket)
        else {
            continue;
        };
        if s.category == Category::Done {
            continue;
        }
        issues.push(Issue {
            code: "WORK012".to_owned(),
            ticket: s.id,
            message: format!(
                "{} is {} but plan item `{item}` reads built (every delivers probe is found); record evidence for its criteria (`frob ticket evidence add {0} --help`) then `frob ticket closeout {0} --reason \"built: {item}\"`, or fix the item's `delivers` if the probe is too weak",
                s.handle, s.category
            ),
        });
    }
    Ok(issues)
}

// frob:ticket 01MAH5QFR9VXQYX4D7KJJ9WAQ3
/// Read the `--plan` report at `path` and return its `WORK012` findings against the ledger.
///
/// # Errors
/// [`CliError`] when the file or the ledger cannot be read, or the file is not a plan report.
pub fn plan_issues(ledger: &frob_ledger::Ledger, path: &Path) -> Result<Vec<Issue>, CliError> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        CliError::Usage(format!(
            "cannot read --plan {}: {e}",
            gob_path::Shown::with_home(path, None)
        ))
    })?;
    let report: serde_json::Value = serde_json::from_str(&text).map_err(|e| {
        CliError::Usage(format!(
            "--plan {} is not JSON ({e}); write it with `grimble status --view plan --json > plan.json`",
            gob_path::Shown::with_home(path, None)
        ))
    })?;
    let all = ledger.list(&ListFilter::default()).map_err(cli_err)?;
    plan_findings(&all, &report)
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

    // frob:tests plan_findings
    // frob:ticket 01MAH5QFR9VXQYX4D7KJJ9WAQ3
    #[test]
    fn an_open_ticket_of_a_built_plan_item_is_flagged() {
        let stamp: frob_ledger::model::Stamp = "2026-10-02T14:03:11Z".parse().expect("stamp");
        let mk = |category| Summary {
            id: TicketId::mint(),
            handle: "~T".to_owned(),
            title: "t".to_owned(),
            ty: TicketType::Task,
            category,
            outcome: None,
            priority: frob_ledger::model::Priority::Medium,
            class: frob_ledger::model::Class::default(),
            due: None,
            points: None,
            parent: None,
            created: stamp,
            updated: stamp,
            blocked: false,
            crates: Vec::new(),
            products: Vec::new(),
        };
        let (open, planned, done) = (mk(Category::Todo), mk(Category::Todo), mk(Category::Done));
        let row = |item: &str, state: &str, t: &TicketId| serde_json::json!({"item": item, "state": state, "ticket": t.to_string()});
        let report = serde_json::json!({"data": {"plan": {"items": [
            row("a", "built", &open.id),
            row("b", "planned", &planned.id),
            row("c", "built", &done.id),
            {"item": "d", "state": "built", "ticket": null},
        ]}}});
        let all = vec![open.clone(), planned, done];
        let got = plan_findings(&all, &report).expect("rows");
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!((got[0].code.as_str(), got[0].ticket), ("WORK012", open.id));
        assert!(got[0].message.contains("plan item `a`"));
        assert!(plan_findings(&all, &serde_json::json!({})).is_err());
    }

    fn summary(handle: &str, ty: TicketType, category: Category) -> Summary {
        let stamp: frob_ledger::model::Stamp = "2026-10-02T14:03:11Z".parse().expect("stamp");
        Summary {
            id: TicketId::mint(),
            handle: handle.to_owned(),
            title: "t".to_owned(),
            ty,
            category,
            outcome: None,
            priority: frob_ledger::model::Priority::Medium,
            class: frob_ledger::model::Class::default(),
            due: None,
            points: None,
            parent: None,
            created: stamp,
            updated: stamp,
            blocked: false,
            crates: Vec::new(),
            products: Vec::new(),
        }
    }

    // frob:tests work_findings
    // frob:ticket 01MAK6SHMT6S7PN2GRRZ5VEY6C
    #[test]
    fn work_findings_flag_unnamed_done_named_open_and_criteria_less_tickets() {
        let done_unnamed = summary("~D1", TicketType::Task, Category::Done);
        let done_named = summary("~D2", TicketType::Task, Category::Done);
        let done_exempt = summary("~D3", TicketType::Task, Category::Done);
        let open_named = summary("~O1", TicketType::Task, Category::Todo);
        let open_bare = summary("~O2", TicketType::Task, Category::Todo);
        let epic_bare = summary("~E1", TicketType::Epic, Category::Todo);
        let all = vec![
            done_unnamed.clone(),
            done_named.clone(),
            done_exempt.clone(),
            open_named.clone(),
            open_bare.clone(),
            epic_bare.clone(),
        ];
        let named = BTreeMap::from([
            (done_named.id.to_string(), "c1".to_owned()),
            (open_named.id.to_string(), "c2".to_owned()),
        ]);
        let exempt = BTreeSet::from([done_exempt.id]);
        let none = BTreeSet::from([open_bare.id, epic_bare.id]);
        let got = work_findings(&all, &named, &exempt, &none, "origin/main");
        let codes: Vec<(&str, TicketId)> =
            got.iter().map(|i| (i.code.as_str(), i.ticket)).collect();
        assert_eq!(
            codes,
            [
                ("WORK010", done_unnamed.id),
                ("WORK011", open_named.id),
                ("WORK013", open_bare.id),
            ]
        );
        assert!(got[0].message.contains("origin/main"));
        assert!(got[1].message.contains("c2"));
    }

    // frob:tests plan_rows
    // frob:ticket 01MAK6SHMT6S7PN2GRRZ5VEY6C
    #[test]
    fn plan_rows_are_found_under_any_of_the_three_report_shapes() {
        let items = serde_json::json!([{"item": "a"}]);
        for report in [
            serde_json::json!({"data": {"plan": {"items": items}}}),
            serde_json::json!({"plan": {"items": items}}),
            serde_json::json!({"items": items}),
        ] {
            assert_eq!(plan_rows(&report).map(Vec::len), Some(1), "{report}");
        }
        assert!(plan_rows(&serde_json::json!({"items": "no"})).is_none());
        assert!(plan_rows(&serde_json::json!({})).is_none());
    }

    // frob:tests ratchet_refusal
    // frob:ticket 01MAK6SHMT6S7PN2GRRZ5VEY6C
    #[test]
    fn the_ratchet_refusal_names_every_grown_code() {
        let err = ratchet_refusal(&[
            "A: now 3, baseline 2".to_owned(),
            "B: now 1, baseline 0".to_owned(),
        ]);
        let text = format!("{err:?} {err}");
        assert!(text.contains("E-DOCTOR-RATCHET"), "{text}");
        assert!(
            text.contains("A: now 3, baseline 2; B: now 1, baseline 0"),
            "{text}"
        );
    }

    // frob:ticket 01MAK6SHMT6S7PN2GRRZ5VEY6C
    /// Run `git` in `dir` through the runner and assert it exited 0.
    fn run_test_git(dir: &std::path::Path, args: &[&str]) {
        let spec = gob_git::git_spec(dir, args, std::time::Duration::from_secs(30));
        let out = gob_exec::Runner::new(gob_exec::Limits { jobs: 1 })
            .run(&spec)
            .expect("run git");
        assert!(
            matches!(out.status, gob_exec::Outcome::Exited(0)),
            "git {args:?}: {}",
            out.stderr
        );
    }

    /// A temp git repository on `main` with a default ref-mode ledger over it.
    fn temp_ledger() -> (tempfile::TempDir, frob_ledger::Ledger) {
        let dir = tempfile::tempdir().expect("tempdir");
        gob_git::Repo::init(dir.path()).expect("git init");
        let git = |args: &[&str]| run_test_git(dir.path(), args);
        git(&["symbolic-ref", "HEAD", "refs/heads/main"]);
        for (k, v) in [
            ("user.name", "Test"),
            ("user.email", "test@example.com"),
            ("core.autocrlf", "false"),
        ] {
            git(&["config", k, v]);
        }
        let repo = gob_git::Repo::discover(dir.path()).expect("discover");
        let ledger = frob_ledger::Ledger::open(
            repo,
            frob_ledger::LedgerConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        );
        (dir, ledger)
    }

    fn file(ledger: &frob_ledger::Ledger, new: frob_ledger::ops::NewTicket) -> TicketId {
        ledger.new_ticket(new).expect("new").ticket.front.id
    }

    // frob:tests unparented_issues
    // frob:ticket 01MAK6SHMT6S7PN2GRRZ5VEY6C
    #[test]
    fn unparented_issues_flag_only_open_parentless_tickets_without_the_standalone_label() {
        use frob_ledger::ops::NewTicket;
        let (_dir, ledger) = temp_ledger();
        let epic = file(&ledger, NewTicket::new("Epic", TicketType::Epic));
        let orphan = file(&ledger, NewTicket::new("Orphan", TicketType::Task));
        let mut child = NewTicket::new("Child", TicketType::Task);
        child.parent = Some(epic);
        file(&ledger, child);
        let mut alone = NewTicket::new("Alone", TicketType::Task);
        alone.labels = vec![super::super::new_gate::STANDALONE_LABEL.to_owned()];
        file(&ledger, alone);
        let got = unparented_issues(&ledger).expect("issues");
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!((got[0].code.as_str(), got[0].ticket), (UNPARENTED, orphan));
    }

    // frob:tests work_truth_issues
    // frob:ticket 01MAK6SHMT6S7PN2GRRZ5VEY6C
    #[test]
    fn work_truth_issues_read_the_ledger_against_the_base_history() {
        use frob_ledger::ops::NewTicket;
        let (dir, ledger) = temp_ledger();
        let mut bare = NewTicket::new("Bare", TicketType::Task);
        bare.acceptance = Vec::new();
        let bare = file(&ledger, bare);
        let mut met = NewTicket::new("Met", TicketType::Task);
        met.acceptance = vec!["it works".to_owned()];
        let met = file(&ledger, met);
        let mut named = NewTicket::new("Named", TicketType::Task);
        named.acceptance = vec!["it works".to_owned()];
        let named = file(&ledger, named);
        let epic = file(&ledger, NewTicket::new("Epic", TicketType::Epic));
        run_test_git(
            dir.path(),
            &[
                "commit",
                "--allow-empty",
                "-q",
                "-m",
                &format!("fix: it\n\nticket {named}"),
            ],
        );
        let got = work_truth_issues(&ledger).expect("issues");
        let has = |code: &str, id: TicketId| got.iter().any(|i| i.code == code && i.ticket == id);
        assert!(has("WORK011", named), "{got:?}");
        assert!(has("WORK013", bare), "{got:?}");
        assert!(!has("WORK013", met), "{got:?}");
        assert!(!has("WORK013", epic), "{got:?}");
        assert!(!has("WORK011", met), "{got:?}");
    }

    // frob:tests work_truth_issues
    // frob:ticket 01MAK6SHMT6S7PN2GRRZ5VEY6C
    #[test]
    fn work_truth_issues_are_empty_when_the_base_has_no_history() {
        let (_dir, ledger) = temp_ledger();
        assert!(work_truth_issues(&ledger).expect("issues").is_empty());
    }

    // frob:tests plan_issues
    // frob:ticket 01MAK6SHMT6S7PN2GRRZ5VEY6C
    #[test]
    fn plan_issues_read_the_report_file_and_refuse_a_missing_or_malformed_one() {
        use frob_ledger::ops::NewTicket;
        let (dir, ledger) = temp_ledger();
        let open = file(&ledger, NewTicket::new("Open", TicketType::Task));
        let plan = dir.path().join("plan.json");
        let report = serde_json::json!({"items": [
            {"item": "a", "state": "built", "ticket": open.to_string()},
            {"item": "b", "state": "planned", "ticket": open.to_string()},
        ]});
        std::fs::write(&plan, report.to_string()).expect("write");
        let got = plan_issues(&ledger, &plan).expect("issues");
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!((got[0].code.as_str(), got[0].ticket), ("WORK012", open));
        assert!(got[0].message.contains("plan item `a`"));
        let bad = dir.path().join("bad.json");
        std::fs::write(&bad, "not json").expect("write");
        let err = plan_issues(&ledger, &bad).expect_err("not json");
        assert!(format!("{err}").contains("is not JSON"), "{err}");
        let err = plan_issues(&ledger, &dir.path().join("none.json")).expect_err("missing");
        assert!(format!("{err}").contains("cannot read --plan"), "{err}");
    }
}
