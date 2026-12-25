//! `ticket evidence add --from-summary`: a `measured` record bound from a run summary instead of a test run
//! (`docs/design/frob/evidence-classes.md` 5.4).
//!
//! Five static checks, each with its own refusal:
//!
//! - **S1** the summary's commit is on the base and holds the ticket's commits (`E-EVIDENCE-SUMMARY-MISSING` when none is
//!   stored, `E-EVIDENCE-SUMMARY-STALE` when the commit is off the base or lacks the ticket's work).
//! - **S2** the filter resolves to exact test ids, at most `[pm.evidence] max_tests_per_criterion`, each `pass` (or
//!   `flaky`, shown) in the manifest; a `skip`, a `fail` or an id the run never listed binds nothing (`E-EVIDENCE-SUMMARY-TEST`).
//! - **S3** rule M2 holds for the selection; `ticket evidence add` runs [`super::tie::judge`] on the record this builds
//!   (`E-EVIDENCE-UNRELATED`).
//! - **S4** no test that failed in the manifest reaches the ticket's diff; the run may be red elsewhere
//!   (`E-EVIDENCE-SUMMARY-RED`). Where the selection graph has no answer a failed test counts as reaching: unknown fails closed.
//! - **S5** the summary's source is in `[pm.evidence] summary_sources` and its blob matches the digest (`E-EVIDENCE-SUMMARY-SOURCE`).
//!
//! The record is the runner's own provider with `head` at the summary's commit, the selected names as its tests and a
//! `[summary]` block copying the manifest digest and identity.

use std::collections::BTreeSet;

use frob_ledger::TicketId;

use super::tie::{Reach, failed_reaching, is_ancestor, landed};
use super::{Ctx, context, resolve};
use crate::error::{EvidenceError, Result};
use crate::provider::{Capture, build_record};
use crate::record::{EvidenceRecord, Provider, SummaryAt, SummaryBlock};
use crate::summary::{self, Header, Loaded, Manifest, Outcome};
use crate::workspace::Workspace;

/// What `--from-summary` was asked for.
#[derive(Debug, Clone)]
pub struct Request<'a> {
    /// The runner whose test ids the filter names.
    pub provider: Provider,
    /// The `--ref` filter.
    pub filter: &'a str,
    /// The criteria (1-based) the record is offered for.
    pub accepts: &'a [usize],
    /// The commit named on the command line; `None` or empty takes the newest summary that holds the ticket's work.
    pub from: Option<&'a str>,
    /// `[pm.evidence] max_tests_per_criterion`.
    pub max_tests: usize,
    /// `[pm.evidence] summary_sources`.
    pub sources: &'a [String],
}

/// The refusal `code` with `message` and the command or edit that fixes it.
fn refuse(code: &'static str, message: String, remedy: String) -> EvidenceError {
    EvidenceError::Summary {
        code,
        message,
        remedy,
    }
}

/// The first 12 characters of a commit id.
pub(super) fn short(commit: &str) -> String {
    commit.chars().take(12).collect()
}

/// One filter term: an id, or a part of one.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Term {
    /// `test(=ID)`: the id, or the id after a nextest binary id and a space.
    Exact(String),
    /// `test(~PART)`, `test(PART)`: ids containing the text.
    Contains(String),
    /// A bare word: an id when the run has it, else the ids containing it.
    Bare(String),
}

/// `text` without one pair of enclosing quotes.
fn unquote(text: &str) -> &str {
    let t = text.trim();
    for q in ['\'', '"'] {
        if let Some(inner) = t.strip_prefix(q).and_then(|r| r.strip_suffix(q)) {
            return inner.trim();
        }
    }
    t
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// The terms of `filter`: `test(=ID)`, `test(~PART)`, `test(PART)` and bare words, joined by `|`, `or` or spaces.
///
/// Anything that would select by something else (`package(..)`, `&`, `not`, a regex) is refused, not guessed at.
fn parse_filter(filter: &str) -> std::result::Result<Vec<Term>, String> {
    let mut rest = filter.trim();
    for flag in ["-E ", "--filterset "] {
        if let Some(r) = rest.strip_prefix(flag) {
            rest = unquote(r);
        }
    }
    let mut terms = Vec::new();
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '|');
        if rest.is_empty() {
            break;
        }
        if let Some(after) = rest.strip_prefix("test(") {
            let mut depth = 1usize;
            let mut end = None;
            for (i, c) in after.char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            end = Some(i);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let end = end.ok_or_else(|| format!("`{rest}` has no closing `)`"))?;
            let inner = unquote(&after[..end]);
            rest = &after[end + 1..];
            terms.push(match inner.chars().next() {
                Some('=') => Term::Exact(unquote(&inner[1..]).to_owned()),
                Some('~') => Term::Contains(unquote(&inner[1..]).to_owned()),
                Some('/') => {
                    return Err(format!(
                        "`test({inner})` is a regex; name tests with `test(=ID)`"
                    ));
                }
                _ => Term::Contains(inner.to_owned()),
            });
            continue;
        }
        let end = rest
            .find(|c: char| c.is_whitespace() || c == '|')
            .unwrap_or(rest.len());
        let word = unquote(&rest[..end]);
        rest = &rest[end..];
        if word == "or" {
            continue;
        }
        let operator = matches!(word, "&" | "&&" | "and" | "not" | "!" | "-" | "+")
            || word.contains(['(', ')']);
        if operator {
            return Err(format!(
                "`{word}` is not a test name; a summary selection is test(=ID), test(~PART) or an id, joined by `|`"
            ));
        }
        terms.push(Term::Bare(word.to_owned()));
    }
    if terms.is_empty()
        || terms.iter().any(
            |t| matches!(t, Term::Exact(x) | Term::Contains(x) | Term::Bare(x) if x.is_empty()),
        )
    {
        return Err("the filter names no test".to_owned());
    }
    Ok(terms)
}

/// Whether `id` is the test `wanted`, with or without its nextest binary id.
fn is_id(id: &str, wanted: &str) -> bool {
    id == wanted || id.strip_suffix(wanted).is_some_and(|p| p.ends_with(' '))
}

/// The ids of `manifest` one term selects.
fn matches(manifest: &Manifest, term: &Term) -> Vec<String> {
    let pick = |f: &dyn Fn(&str) -> bool| -> Vec<String> {
        manifest
            .iter()
            .filter(|(id, _)| f(id))
            .map(|(id, _)| id.to_owned())
            .collect()
    };
    match term {
        Term::Exact(x) => pick(&|id| is_id(id, x)),
        Term::Contains(x) => pick(&|id| id.contains(x.as_str())),
        Term::Bare(x) => {
            let exact = pick(&|id| is_id(id, x));
            if exact.is_empty() {
                pick(&|id| id.contains(x.as_str()))
            } else {
                exact
            }
        }
    }
}

/// The tests a filter selected.
struct Selected {
    ids: Vec<String>,
    flaky: Vec<String>,
}

/// A list of at most five names, then how many more.
fn listed(names: &[String]) -> String {
    let shown: Vec<String> = names.iter().take(5).map(|n| format!("`{n}`")).collect();
    let more = names.len().saturating_sub(5);
    if more == 0 {
        shown.join(", ")
    } else {
        format!("{} and {more} more", shown.join(", "))
    }
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// S2: resolve `filter` against `manifest`, or say which part cannot bind.
fn select(manifest: &Manifest, req: &Request<'_>, handle: &str, commit: &str) -> Result<Selected> {
    let fail = |why: String| {
        refuse(
            "E-EVIDENCE-SUMMARY-TEST",
            format!(
                "the filter `{}` cannot bind criteria from the run summary at {}: {why}",
                req.filter,
                short(commit)
            ),
            format!(
                "frob test show --commit {short} lists the run's failing tests; name passing tests exactly: frob ticket evidence add {handle} --provider {provider} --ref 'test(=ID)' --accepts N --from-summary {short}",
                short = short(commit),
                provider = req.provider.as_str()
            ),
        )
    };
    let terms = parse_filter(req.filter).map_err(&fail)?;
    let mut ids: BTreeSet<String> = BTreeSet::new();
    for term in &terms {
        let found = matches(manifest, term);
        if found.is_empty() {
            let (Term::Exact(x) | Term::Contains(x) | Term::Bare(x)) = term;
            return Err(fail(format!(
                "`{x}` matches no test the run listed (a run that did not execute a test cannot show it)"
            )));
        }
        ids.extend(found);
    }
    if ids.len() > req.max_tests {
        return Err(fail(format!(
            "it selects {} tests, over [pm.evidence] max_tests_per_criterion ({}); name the tests that show the criterion exactly",
            ids.len(),
            req.max_tests
        )));
    }
    let mut bad = Vec::new();
    let mut flaky = Vec::new();
    for id in &ids {
        match manifest.get(id) {
            Some(Outcome::Pass) => {}
            Some(Outcome::Flaky) => flaky.push(id.clone()),
            Some(other) => bad.push(format!("{id} ({})", other.as_str())),
            None => bad.push(format!("{id} (not listed)")),
        }
    }
    if !bad.is_empty() {
        return Err(fail(format!(
            "{} of the {} selected test(s) did not pass: {} (a skipped or failed test never binds a criterion)",
            bad.len(),
            ids.len(),
            listed(&bad)
        )));
    }
    Ok(Selected {
        ids: ids.into_iter().collect(),
        flaky,
    })
}

/// The commits of `commits` newest first by commit date; unchanged when git cannot order them.
fn newest_first(ctx: &Ctx<'_>, commits: Vec<String>) -> Vec<String> {
    if commits.len() < 2 {
        return commits;
    }
    let mut args = vec!["rev-list", "--no-walk=sorted"];
    args.extend(commits.iter().map(String::as_str));
    match ctx.probe.out(&args) {
        Ok(text) => {
            let sorted: Vec<String> = text.lines().map(|l| l.trim().to_owned()).collect();
            if sorted.len() == commits.len() {
                sorted
            } else {
                commits
            }
        }
        Err(_) => commits,
    }
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// S1 for `commit`: `None` when it is on the base and holds the ticket's commits, else why not.
fn holds_work(ctx: &Ctx<'_>, commit: &str, ticket_commits: &[String]) -> Option<String> {
    if !ctx.on_base(commit) {
        return Some(format!("is not on {}", ctx.base));
    }
    let missing: Vec<String> = ticket_commits
        .iter()
        .filter(|c| !is_ancestor(ctx, c, commit))
        .map(|c| short(c))
        .collect();
    (!missing.is_empty()).then(|| {
        format!(
            "is on {} but does not contain the ticket's commit(s) {}, so its tests ran before the work landed",
            ctx.base,
            missing.join(", ")
        )
    })
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// S5 for one stored summary: its manifest, when its source is listed in `sources` and its blob matches the digest.
pub(super) fn trusted_manifest(
    ws: &Workspace,
    ctx: &Ctx<'_>,
    header: &Header,
    sources: &[String],
) -> Result<Manifest> {
    let source = header.source.as_str();
    let commit = &header.commit;
    if !sources.iter().any(|s| s == source) {
        return Err(refuse(
            "E-EVIDENCE-SUMMARY-SOURCE",
            format!(
                "the run summary at {} was written by source `{source}`, which [pm.evidence] summary_sources ({}) does not list",
                short(commit),
                sources.join(", ")
            ),
            format!(
                "bind from a summary of a listed source, or add `{source}` to summary_sources in frob.toml on {} (a branch cannot widen it for itself)",
                ctx.base
            ),
        ));
    }
    match summary::load(&ws.store, header) {
        Loaded::Manifest(m) => Ok(m),
        Loaded::Unmeasured(reason) => Err(refuse(
            "E-EVIDENCE-SUMMARY-SOURCE",
            format!(
                "the manifest of the {source} run summary at {} cannot be read or does not match its digest ({reason}), so nothing can be bound from it",
                short(commit)
            ),
            format!(
                "write the summary again: frob test run --all, or frob test record --junit PATH --commit {}",
                short(commit)
            ),
        )),
    }
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
/// The ids `manifest` lists as failed.
pub(super) fn failed_ids(manifest: &Manifest) -> Vec<String> {
    manifest
        .iter()
        .filter(|(_, o)| *o == Outcome::Fail)
        .map(|(id, _)| id.to_owned())
        .collect()
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// S5, S2 and S4 for one stored summary: the selection it binds, or the refusal.
fn attempt(
    ws: &Workspace,
    ctx: &Ctx<'_>,
    header: &Header,
    handle: &str,
    req: &Request<'_>,
    ticket_commits: &super::tie::Landed,
    graph: &dyn Reach,
) -> Result<Selected> {
    let commit = &header.commit;
    let manifest = trusted_manifest(ws, ctx, header, req.sources)?;
    let selected = select(&manifest, req, handle, commit)?;
    let failed = failed_ids(&manifest);
    let reaching = failed_reaching(ctx, commit, ticket_commits, &failed, graph)?;
    if !reaching.is_empty() {
        return Err(refuse(
            "E-EVIDENCE-SUMMARY-RED",
            format!(
                "{} test(s) failed in the run summary at {} and none is shown unrelated to the ticket's diff: {} (the run may be red elsewhere, but a failing test the selection graph cannot tie away from the diff blocks binding)",
                reaching.len(),
                short(commit),
                listed(&reaching)
            ),
            format!(
                "fix the failing test(s) and record a fresh run: frob test run --all, then frob ticket evidence add {handle} --provider {} --ref <filter> --accepts N --from-summary; or bind from a green summary at another commit that holds the work: frob test show --commit <OID>",
                req.provider.as_str()
            ),
        ));
    }
    Ok(selected)
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// The commits whose run summaries may be bound, best first: the one `req.from` names, or every stored one that holds the work.
pub(super) fn candidate_commits(
    ws: &Workspace,
    ctx: &Ctx<'_>,
    handle: &str,
    req: &Request<'_>,
    ticket_commits: &[String],
) -> Result<Vec<String>> {
    let base = &ctx.base;
    let named = req.from.map(str::trim).filter(|f| !f.is_empty());
    if let Some(oid) = named {
        let commit = resolve(ws.ledger.repo(), oid).map_err(|_| {
            refuse(
                "E-EVIDENCE-SUMMARY-MISSING",
                format!("`{oid}` is not a commit in this repository, so no run summary is stored for it"),
                "name a commit from `git log --oneline` on the base branch, or leave the OID out for the newest summary that holds the work".to_owned(),
            )
        })?;
        if let Some(why) = holds_work(ctx, &commit, ticket_commits) {
            return Err(refuse(
                "E-EVIDENCE-SUMMARY-STALE",
                format!("the commit {} {why}", short(&commit)),
                format!(
                    "bind from a summary of a commit on {base} that holds the work: frob ticket evidence add {handle} --provider {} --ref <filter> --accepts N --from-summary (the newest one), or write one at the base tip with frob test run --all",
                    req.provider.as_str()
                ),
            ));
        }
        Ok(vec![commit])
    } else {
        let all = summary::all(&ws.store);
        let stored: BTreeSet<String> = all.iter().map(|h| h.commit.clone()).collect();
        if stored.is_empty() {
            return Err(refuse(
                "E-EVIDENCE-SUMMARY-MISSING",
                "no run summary is stored in this clone".to_owned(),
                "write one: frob test run --all (the whole suite at HEAD), or frob test record --junit PATH; a train or CI summary arrives with frob test fetch".to_owned(),
            ));
        }
        let holding: Vec<String> = stored
            .iter()
            .filter(|c| holds_work(ctx, c, ticket_commits).is_none())
            .cloned()
            .collect();
        if holding.is_empty() {
            return Err(refuse(
                "E-EVIDENCE-SUMMARY-STALE",
                format!(
                    "{} run summar{} stored, none at a commit on {base} that holds {handle}'s commit(s) {}",
                    stored.len(),
                    if stored.len() == 1 { "y is" } else { "ies are" },
                    ticket_commits
                        .iter()
                        .map(|c| short(c))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                format!(
                    "write one at or after the landed work: frob test run --all from a checkout of {base}"
                ),
            ));
        }
        Ok(newest_first(ctx, holding))
    }
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// The `measured` record of ticket `id` bound from a run summary, after checks S1, S2, S4 and S5.
///
/// The caller runs the tie checks (S3, M2 to M4) on the returned record, as it does for any measured record.
///
/// # Errors
///
/// [`EvidenceError::Summary`] with `E-EVIDENCE-SUMMARY-MISSING`, `-STALE`, `-TEST`, `-RED` or `-SOURCE`; git failures.
pub fn summary_record(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
    req: &Request<'_>,
    graph: &dyn Reach,
) -> Result<EvidenceRecord> {
    let ctx = context(ws, id)?;
    let ticket_commits = landed(&ctx)?;
    let base = ctx.base.clone();
    if ticket_commits.commits.is_empty() {
        return Err(refuse(
            "E-EVIDENCE-SUMMARY-STALE",
            format!("no commit on {base} names {handle}, so no run summary can hold its work"),
            format!(
                "land the work first (frob land {handle}), or measure it yourself: frob ticket evidence add {handle} --provider {} --ref <filter> --accepts N",
                req.provider.as_str()
            ),
        ));
    }
    let candidates = candidate_commits(ws, &ctx, handle, req, &ticket_commits.commits)?;
    let mut first: Option<EvidenceError> = None;
    for commit in &candidates {
        let mut headers = summary::find(&ws.store, commit);
        headers.reverse();
        if headers.is_empty() {
            first.get_or_insert_with(|| {
                refuse(
                    "E-EVIDENCE-SUMMARY-MISSING",
                    format!("no run summary is stored for {}", short(commit)),
                    format!(
                        "write one at that commit: frob test run --all, or frob test record --junit PATH --commit {}",
                        short(commit)
                    ),
                )
            });
            continue;
        }
        for header in &headers {
            match attempt(ws, &ctx, header, handle, req, &ticket_commits, graph) {
                Ok(selected) => return build(ws, header, req, &selected),
                Err(e @ EvidenceError::Summary { .. }) => {
                    first.get_or_insert(e);
                }
                Err(other) => return Err(other),
            }
        }
    }
    Err(first.unwrap_or_else(|| {
        refuse(
            "E-EVIDENCE-SUMMARY-MISSING",
            "no run summary could be read".to_owned(),
            "write one: frob test run --all".to_owned(),
        )
    }))
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// The record of the `selected` tests of the summary `header`.
fn build(
    ws: &Workspace,
    header: &Header,
    req: &Request<'_>,
    selected: &Selected,
) -> Result<EvidenceRecord> {
    let mut transcript = format!(
        "run summary {} ({}, suite {}, platform {}) at {}\n",
        header.digest,
        header.source.as_str(),
        header.suite,
        header.platform,
        header.commit
    );
    for id in &selected.ids {
        let flaky = selected.flaky.contains(id);
        transcript.push_str(if flaky { "flaky\t" } else { "pass\t" });
        transcript.push_str(id);
        transcript.push('\n');
    }
    let capture = Capture {
        exit_code: Some(0),
        passed: true,
        measured: true,
        tests: selected.ids.clone(),
        failed_tests: Vec::new(),
        non_passing: crate::provider::NonPassing::default(),
        transcript,
    };
    let mut record = build_record(
        &ws.store,
        &ws.scrub(),
        req.provider,
        req.filter,
        &capture,
        req.accepts,
        ws.ledger.clock().now(),
    )?;
    record.head = Some(header.commit.clone());
    record.summary = Some(SummaryBlock {
        digest: header.digest.clone(),
        at: SummaryAt {
            commit: header.commit.clone(),
            tree: header.tree.clone(),
            suite: header.suite.clone(),
            platform: header.platform.clone(),
        },
        source: header.source.as_str().to_owned(),
        run: None,
        flaky: selected.flaky.clone(),
    });
    tracing::info!(
        commit = %header.commit,
        source = header.source.as_str(),
        tests = selected.ids.len(),
        flaky = selected.flaky.len(),
        "evidence bound from a run summary"
    );
    Ok(record)
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// S2 and the record for `req` against one run's `manifest` (the train's own run, EC14): no ticket-commit check, since the
/// caller has just run the tests on the candidate that holds the work.
///
/// # Errors
///
/// [`EvidenceError::Summary`] with `E-EVIDENCE-SUMMARY-TEST` when the filter does not resolve to passing tests.
pub(super) fn bind_manifest(
    ws: &Workspace,
    header: &Header,
    manifest: &Manifest,
    req: &Request<'_>,
    handle: &str,
) -> Result<EvidenceRecord> {
    let selected = select(manifest, req, handle, &header.commit)?;
    build(ws, header, req, &selected)
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// Refuse `filter` at `--defer` time when [`parse_filter`] cannot read it: a term the binder could not resolve would bind nothing later.
pub(super) fn check_filter(filter: &str, handle: &str) -> Result<()> {
    parse_filter(filter).map(|_| ()).map_err(|why| {
        refuse(
            "E-EVIDENCE-SUMMARY-TEST",
            format!("the filter `{filter}` cannot be deferred: {why}"),
            format!(
                "name tests exactly so the train can resolve them: frob ticket evidence add {handle} --provider nextest --ref 'test(=ID)' --accepts N --defer"
            ),
        )
    })
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// One nextest filterset (`-E`) that selects everything `filters` name, for the train's own run.
///
/// A bare word selects by containment (a superset of what the binder takes), so the run always covers it.
///
/// # Errors
///
/// The reason a filter cannot be read.
pub(super) fn nextest_expression(filters: &[String]) -> std::result::Result<String, String> {
    let mut parts = Vec::new();
    for filter in filters {
        for term in parse_filter(filter)? {
            parts.push(match term {
                Term::Exact(x) => format!("test(={x})"),
                Term::Contains(x) | Term::Bare(x) => format!("test(~{x})"),
            });
        }
    }
    parts.dedup();
    Ok(parts.join(" | "))
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// Tests of `manifest` that failed and that no filter of `filters` names.
///
/// An unreadable filter names nothing, so what it would have covered counts as unnamed: unknown fails closed.
pub(super) fn unnamed_failures(manifest: &Manifest, filters: &[String]) -> Vec<String> {
    let mut named = BTreeSet::new();
    for filter in filters {
        for term in parse_filter(filter).unwrap_or_default() {
            named.extend(matches(manifest, &term));
        }
    }
    manifest
        .iter()
        .filter(|(id, outcome)| outcome == &Outcome::Fail && !named.contains(*id))
        .map(|(id, _)| id.to_owned())
        .collect()
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The names `filter` selected in `manifest` that do not bind: a term matching no listed test, or a test that did not pass.
///
/// An unreadable filter is one entry saying so: unknown fails closed.
pub(super) fn shortfall(manifest: &Manifest, filter: &str) -> Vec<String> {
    let terms = match parse_filter(filter) {
        Ok(t) => t,
        Err(why) => return vec![format!("`{filter}` ({why})")],
    };
    let mut out = BTreeSet::new();
    for term in &terms {
        let found = matches(manifest, term);
        if found.is_empty() {
            let (Term::Exact(x) | Term::Contains(x) | Term::Bare(x)) = term;
            out.insert(format!("{x} (did not run)"));
        }
        for id in found {
            match manifest.get(&id) {
                Some(Outcome::Pass | Outcome::Flaky) => {}
                Some(other) => {
                    out.insert(format!("{id} ({})", other.as_str()));
                }
                None => {
                    out.insert(format!("{id} (not listed)"));
                }
            }
        }
    }
    out.into_iter().collect()
}

/// The registry entries of the `E-EVIDENCE-SUMMARY-*` refusals: `frob explain CODE` prints them.
mod docs {
    macro_rules! doc {
        ($name:ident, $code:literal, $summary:literal, $next:literal) => {
            // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
            pub(super) const $name: gob_cli::ErrorDoc = gob_cli::ErrorDoc {
                code: $code,
                product: Some("frob"),
                summary: $summary,
                next: $next,
                topic: "tickets",
            };
        };
    }

    doc!(
        MISSING,
        "E-EVIDENCE-SUMMARY-MISSING",
        "`--from-summary` found no run summary stored for the commit (or for any commit); a summary is a manifest of every test that ran at a commit, written by `frob test run`, `frob test record` or fetched from CI.",
        "test run --all"
    );
    doc!(
        STALE,
        "E-EVIDENCE-SUMMARY-STALE",
        "The run summary's commit is not on the base branch or does not contain the ticket's commits, so its tests ran before the work landed (check S1); bind from a summary at or after the landed work.",
        "test show --commit <OID>"
    );
    doc!(
        TEST,
        "E-EVIDENCE-SUMMARY-TEST",
        "The `--ref` filter does not resolve to exact tests that pass in the manifest: it matched no listed test, selected more than `[pm.evidence] max_tests_per_criterion`, used an unsupported term, or selected a skipped or failed test (check S2).",
        "test show --commit <OID>"
    );
    doc!(
        RED,
        "E-EVIDENCE-SUMMARY-RED",
        "A test that failed in the run summary is not shown unrelated to the ticket's diff (check S4); the run may be red elsewhere, but where the selection graph has no answer a failed test counts as reaching the diff.",
        "test run --all"
    );
    doc!(
        SOURCE,
        "E-EVIDENCE-SUMMARY-SOURCE",
        "The run summary's source (`local`, `train` or `ci`) is not in `[pm.evidence] summary_sources` at the base, or its manifest blob is missing or does not match its digest (check S5).",
        "test record --junit <path>"
    );

    gob_cli::error_docs!(MISSING, STALE, TEST, RED, SOURCE);
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
    // frob:tests crates/frob-evidence/src/commit/bind.rs::parse_filter
    #[test]
    fn a_filter_reads_exact_contains_and_bare_terms_and_refuses_the_rest() {
        let t = parse_filter("-E 'test(=a::b) | test(~part) or test(c) bare::id'").expect("parses");
        assert_eq!(
            t,
            [
                Term::Exact("a::b".to_owned()),
                Term::Contains("part".to_owned()),
                Term::Contains("c".to_owned()),
                Term::Bare("bare::id".to_owned()),
            ]
        );
        for bad in [
            "test(/re/)",
            "test(=a) & test(=b)",
            "package(x)",
            "not test(=a)",
            "",
            "test(=)",
            "test(=a",
        ] {
            assert!(parse_filter(bad).is_err(), "{bad}");
        }
    }

    // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
    // frob:tests crates/frob-evidence/src/commit/bind.rs::matches
    #[test]
    fn an_exact_term_matches_the_id_or_the_id_after_a_binary_id() {
        let mut m = Manifest::default();
        m.note("pkg it::feature_x", Outcome::Pass);
        m.note("pkg it::feature_xy", Outcome::Pass);
        assert_eq!(
            matches(&m, &Term::Exact("it::feature_x".to_owned())),
            ["pkg it::feature_x"]
        );
        assert_eq!(
            matches(&m, &Term::Exact("pkg it::feature_x".to_owned())),
            ["pkg it::feature_x"]
        );
        assert_eq!(
            matches(&m, &Term::Contains("feature_x".to_owned())).len(),
            2
        );
        assert_eq!(
            matches(&m, &Term::Bare("it::feature_xy".to_owned())),
            ["pkg it::feature_xy"]
        );
        assert!(matches(&m, &Term::Exact("feature_x".to_owned())).is_empty());
    }
}
