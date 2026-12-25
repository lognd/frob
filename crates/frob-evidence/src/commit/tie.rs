//! Rules M2 to M4 of `docs/design/frob/evidence-classes.md` 3.2: a `measured` record has to be tied to the change.
//!
//! - **M2 tied to the change**: one executed test is (a) defined in lines the ticket's diff added, (b) reached from
//!   a symbol the diff touched in the selection graph, or (c) carries a `frob:tests` directive naming a symbol or
//!   file the diff touched. Where the graph has no answer only (a) and (c) count: unknown fails closed.
//! - **M3 narrow**: a record over more than `[pm.evidence] max_tests_per_criterion` tests meets M2 only through (a) or (c).
//! - **M4 on the landed tree**: when the ticket's commits are on the base, the record's `head` is on the base and holds
//!   them, or it is off the base and its patch equals the ticket's base commits (`patch-equal`).
//!
//! The checks are static (they read git objects, never run a test), so `ticket evidence add`, `ticket close` and
//! `frob land` all run the same [`judge`]. A ticket with no change to tie to (no commit on the base names it and the
//! record's `head` adds nothing over the base) has nothing the record could be unrelated to, so it is not judged.

use std::collections::{BTreeMap, BTreeSet};

use frob_ledger::guards::GuardFailure;
use frob_ledger::{EventId, Ledger, TicketId};

use super::changes::commits_of;
use super::{Ctx, context_of};
use crate::error::{EvidenceError, Result};
use crate::record::{EvidenceClass, EvidenceRecord};
use crate::store::BlobStore;

/// Most test names looked up in one `git grep`.
const GREP_CHUNK: usize = 100;

/// Most distinct test names the directive scan (c) looks up; the rest stay unresolved, which fails closed.
const GREP_NAMES_MAX: usize = 1000;

/// How many lines above a test definition its directives may sit.
const DIRECTIVE_REACH: usize = 12;

/// The selection graph's answer for rule M2 (b).
///
/// The graph lives in `frob-tests`, which depends on this crate, so the caller supplies it; [`NoGraph`] is the
/// answer when it has none, and then only (a) and (c) count.
pub trait Reach {
    /// Whether any of `tests` reaches a symbol in one of the `touched` files; `None` when the graph has no answer.
    fn reaches(&self, tests: &[String], touched: &BTreeSet<String>) -> Option<bool>;
}

/// The graph that has no answer.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoGraph;

impl Reach for NoGraph {
    fn reaches(&self, _tests: &[String], _touched: &BTreeSet<String>) -> Option<bool> {
        None
    }
}

/// How a record met M2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Tie {
    /// (a) a test is defined in the diff.
    Added(String),
    /// (b) the graph reaches a touched symbol from a test.
    Graph,
    /// (c) a test carries a `frob:tests` directive naming what the diff touched.
    Directive(String),
}

/// A unified diff, split into the parts the checks read.
#[derive(Debug, Clone, Default)]
pub(crate) struct Diff {
    /// Added lines by file, in order.
    added: BTreeMap<String, Vec<String>>,
    /// Removed lines by file.
    removed: BTreeMap<String, Vec<String>>,
    /// The text after `@@ ... @@` (the enclosing definition git shows) by file.
    headers: BTreeMap<String, Vec<String>>,
}

impl Diff {
    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    /// Read `patch`, leaving out the files whose lines never count (lock files, generated files, `changelog.d/`, the ledger).
    pub(crate) fn parse(patch: &str) -> Self {
        let mut out = Self::default();
        let mut file: Option<String> = None;
        let mut in_hunk = false;
        for line in patch.lines() {
            if line.starts_with("diff --git ") {
                (file, in_hunk) = (None, false);
            } else if let Some(rest) = line.strip_prefix("@@") {
                in_hunk = true;
                if let (Some(p), Some((_, ctx))) = (&file, rest.split_once("@@")) {
                    out.headers
                        .entry(p.clone())
                        .or_default()
                        .push(ctx.trim().to_owned());
                }
            } else if in_hunk {
                let Some(p) = &file else { continue };
                if let Some(text) = line.strip_prefix('+') {
                    out.added
                        .entry(p.clone())
                        .or_default()
                        .push(text.to_owned());
                } else if let Some(text) = line.strip_prefix('-') {
                    out.removed
                        .entry(p.clone())
                        .or_default()
                        .push(text.to_owned());
                }
            } else if let Some(rest) = line.strip_prefix("+++ ") {
                file = rest
                    .strip_prefix("b/")
                    .map(str::to_owned)
                    .filter(|p| !super::checks::excluded(p));
            } else if line.starts_with("--- ") {
                // The old side names the file of a deletion (`+++ /dev/null`); nothing to record for it.
            }
        }
        out
    }

    /// The files the diff touches.
    pub(crate) fn files(&self) -> BTreeSet<String> {
        self.added
            .keys()
            .chain(self.removed.keys())
            .chain(self.headers.keys())
            .cloned()
            .collect()
    }

    /// Whether the diff changes nothing that counts.
    pub(crate) fn is_empty(&self) -> bool {
        self.files().is_empty()
    }

    /// Every added or removed line, squeezed of whitespace, counted: the multiset a patch fingerprint stands for.
    fn changed_lines(&self) -> BTreeMap<String, usize> {
        let mut out = BTreeMap::new();
        for (sign, side) in [('+', &self.added), ('-', &self.removed)] {
            for line in side.values().flatten() {
                let squeezed: String = line.chars().filter(|c| !c.is_whitespace()).collect();
                *out.entry(format!("{sign}{squeezed}")).or_insert(0) += 1;
            }
        }
        out
    }

    /// Whether `word` is in a changed line or a hunk header, of `file` when given, else of any file.
    fn mentions(&self, word: &str, file: Option<&str>) -> bool {
        let keep = |p: &&String| file.is_none_or(|f| p.as_str() == f);
        [&self.added, &self.removed, &self.headers]
            .into_iter()
            .flat_map(|m| m.iter().filter(|(p, _)| keep(p)))
            .flat_map(|(_, lines)| lines)
            .any(|l| has_word(l, word))
    }
}

/// Whether `word` appears in `line` bounded by non-identifier characters.
fn has_word(line: &str, word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    line.match_indices(word).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + word.len()..].chars().next();
        !before.is_some_and(ident) && !after.is_some_and(ident)
    })
}

/// The name a test is defined by: the last segment of a nextest path, pytest node id, vitest id or C# name, without a parametrization.
fn leaf(test: &str) -> String {
    let t = test.split('[').next().unwrap_or(test);
    let t = t.rsplit("::").next().unwrap_or(t);
    let t = t.rsplit('$').next().unwrap_or(t);
    let t = if t.contains(['(', ' ']) {
        t
    } else {
        t.rsplit('.').next().unwrap_or(t)
    };
    t.trim().to_owned()
}

/// Whether `line` reads as the definition of a test or function.
fn defines(line: &str) -> bool {
    const MARKS: [&str; 10] = [
        "fn ",
        "def ",
        "function ",
        "func ",
        "void ",
        "it(",
        "test(",
        "it.each",
        "public ",
        "async ",
    ];
    MARKS.iter().any(|m| line.contains(m))
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// M2 (a): a test is defined in a line the diff added.
pub(super) fn defined_in_diff(diff: &Diff, names: &[String]) -> Option<String> {
    let leaves: BTreeSet<String> = names
        .iter()
        .map(|n| leaf(n))
        .filter(|n| !n.is_empty())
        .collect();
    for line in diff.added.values().flatten() {
        if !defines(line) {
            continue;
        }
        if let Some(hit) = leaves.iter().find(|n| has_word(line, n)) {
            return Some(hit.clone());
        }
    }
    None
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
/// The regression `added` tier's static check: the test is defined in a line the diff added (a new test, a new test file), or sits in a hunk whose header names its definition (a changed test).
pub(super) fn test_in_diff(diff: &Diff, test: &str) -> bool {
    let name = leaf(test);
    if name.is_empty() {
        return false;
    }
    if defined_in_diff(diff, &[test.to_owned()]).is_some() {
        return true;
    }
    diff.headers
        .values()
        .flatten()
        .any(|h| defines(h) && has_word(h, &name))
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// Whether the target a `frob:tests` directive names (`path`, `path::symbol` or `symbol`) is something the diff touched.
fn target_touched(diff: &Diff, target: &str) -> bool {
    let files = diff.files();
    let (path, symbol) = match target.split_once("::") {
        Some((head, rest)) if head.contains('/') || head.contains('.') => {
            (Some(head), rest.rsplit("::").next())
        }
        None if target.contains('/') || target.contains('.') => (Some(target), None),
        _ => (None, target.rsplit("::").next()),
    };
    match (path, symbol) {
        (Some(p), Some(s)) => files.contains(p) && diff.mentions(s, Some(p)),
        (Some(p), None) => files.contains(p),
        (None, Some(s)) => diff.mentions(s, None),
        (None, None) => false,
    }
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// The targets of the `frob:tests` directives in the comment and attribute lines just above line `at` (1-based) of `text`.
fn directives_above(text: &str, at: usize) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = at.saturating_sub(1);
    let stop = i.saturating_sub(DIRECTIVE_REACH);
    while i > stop {
        i -= 1;
        let l = lines.get(i).map_or("", |l| l.trim());
        let note = l.trim_start_matches(['/', '#', '*', '!', ' ']);
        if let Some(rest) = note.strip_prefix("frob:tests") {
            out.extend(
                rest.split_whitespace()
                    .take_while(|t| !t.contains('=') && *t != "\\")
                    .map(str::to_owned),
            );
        } else if !(l.starts_with("//")
            || l.starts_with('#')
            || l.starts_with('@')
            || l.starts_with("/*")
            || l.starts_with('*'))
        {
            break;
        }
    }
    out
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// The `(path, line)` of every definition of one of `names` in the tree of `tree`; `git grep` finding nothing is an empty answer.
fn definitions(ctx: &Ctx<'_>, tree: &str, names: &[&str]) -> Result<Vec<(String, usize)>> {
    let pattern = format!(
        "(fn|def|function|func|void)[[:space:]]+({})([^A-Za-z0-9_]|$)",
        names.join("|")
    );
    let opts = gob_git::GitOpts::with_timeout(std::time::Duration::from_secs(60));
    let run = ctx.probe.repo.git(
        ctx.probe.cwd,
        &["grep", "-n", "-I", "-E", "-e", &pattern, tree],
        &opts,
    )?;
    if !run.ok() && run.code != 1 {
        return Err(EvidenceError::BadReference(format!(
            "git grep failed: {}",
            run.text.trim()
        )));
    }
    let prefix = format!("{tree}:");
    Ok(run
        .stdout
        .lines()
        .filter_map(|l| {
            let l = l.strip_prefix(&prefix)?;
            let (path, rest) = l.split_once(':')?;
            let (no, _) = rest.split_once(':')?;
            Some((path.to_owned(), no.parse().ok()?))
        })
        .collect())
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// M2 (c): a test whose definition carries a `frob:tests` directive naming what the diff touched; the directive's target.
fn directive_tie(
    ctx: &Ctx<'_>,
    tree: &str,
    diff: &Diff,
    names: &[String],
) -> Result<Option<String>> {
    let mut leaves: Vec<String> = names
        .iter()
        .map(|n| leaf(n))
        .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_'))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    leaves.truncate(GREP_NAMES_MAX);
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for chunk in leaves.chunks(GREP_CHUNK) {
        let refs: Vec<&str> = chunk.iter().map(String::as_str).collect();
        for (path, line) in definitions(ctx, tree, &refs)? {
            let text = texts.entry(path.clone()).or_insert_with(|| {
                ctx.probe
                    .out(&["show", &format!("{tree}:{path}")])
                    .unwrap_or_default()
            });
            if let Some(hit) = directives_above(text, line)
                .into_iter()
                .find(|t| target_touched(diff, t))
            {
                return Ok(Some(hit));
            }
        }
    }
    Ok(None)
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// M2 and M3 for the executed `names`: how the record is tied to `diff`, or `None`.
///
/// `max` is `[pm.evidence] max_tests_per_criterion`; over it the graph answer (b) does not count.
fn tied(
    ctx: &Ctx<'_>,
    tree: &str,
    diff: &Diff,
    names: &[String],
    max: usize,
    graph: &dyn Reach,
) -> Result<Option<Tie>> {
    if let Some(name) = defined_in_diff(diff, names) {
        return Ok(Some(Tie::Added(name)));
    }
    if names.len() <= max && graph.reaches(names, &diff.files()) == Some(true) {
        return Ok(Some(Tie::Graph));
    }
    Ok(directive_tie(ctx, tree, diff, names)?.map(Tie::Directive))
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// Whether `a` is an ancestor of (or the same commit as) `b`.
pub(super) fn is_ancestor(ctx: &Ctx<'_>, a: &str, b: &str) -> bool {
    let repo = ctx.probe.repo;
    let Ok(oid) = repo.rev_parse(a) else {
        return false;
    };
    repo.merge_base(a, b).ok().flatten() == Some(oid)
}

/// The ticket's commits on the base, oldest first, and their patches read as one diff.
pub(super) struct Landed {
    pub(super) commits: Vec<String>,
    pub(super) patches: Vec<String>,
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// The ticket's commits on the base with their patches.
pub(super) fn landed(ctx: &Ctx<'_>) -> Result<Landed> {
    let mut commits = commits_of(ctx)?;
    commits.reverse();
    let patches = commits
        .iter()
        .map(|c| ctx.probe.patch(c))
        .collect::<Result<_>>()?;
    Ok(Landed { commits, patches })
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// The diff of `head` over its merge base with the base, and the diff of each commit between them; `None` when there is no merge base.
pub(super) fn branch_diffs(ctx: &Ctx<'_>, head: &str) -> Result<Option<(String, Vec<String>)>> {
    let Some(mb) = ctx.probe.repo.merge_base(head, &ctx.base).ok().flatten() else {
        return Ok(None);
    };
    let mb = mb.to_string();
    let whole = ctx.probe.out(&[
        "diff",
        "--no-color",
        "--no-ext-diff",
        "--no-renames",
        &mb,
        head,
    ])?;
    let listed = ctx.probe.out(&[
        "log",
        "--reverse",
        "--first-parent",
        "--format=%H",
        &format!("{mb}..{head}"),
    ])?;
    let each = listed
        .lines()
        .map(|c| ctx.probe.patch(c.trim()))
        .collect::<Result<Vec<_>>>()?;
    Ok(Some((whole, each)))
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// M4: why the record's `head` does not hold the landed ticket, or `None` when it does (or there is nothing to judge).
fn stale_head(ctx: &Ctx<'_>, record: &EvidenceRecord, landed: &Landed) -> Result<Option<String>> {
    let base = &ctx.base;
    let Some(head) = record
        .head
        .as_deref()
        .filter(|_| !landed.commits.is_empty())
    else {
        return Ok(None);
    };
    if ctx.probe.repo.rev_parse(head).is_err() {
        return Ok(None);
    }
    if ctx.on_base(head) {
        let missing: Vec<String> = landed
            .commits
            .iter()
            .filter(|c| !is_ancestor(ctx, c, head))
            .map(|c| c.chars().take(12).collect())
            .collect();
        return Ok((!missing.is_empty()).then(|| {
            format!(
                "is on {base} but does not contain the ticket's commit(s) {}, so the tests ran before they landed",
                missing.join(", ")
            )
        }));
    }
    let want = Diff::parse(&landed.patches.concat()).changed_lines();
    let off_base =
        format!("is not on {base} and its change is not the patch the ticket landed there");
    let Some((whole, each)) = branch_diffs(ctx, head)? else {
        return Ok(Some(off_base));
    };
    if Diff::parse(&whole).changed_lines() == want {
        return Ok(None);
    }
    let per_commit = |patches: &[String]| {
        let mut v: Vec<_> = patches
            .iter()
            .map(|p| Diff::parse(p).changed_lines())
            .collect();
        v.sort();
        v
    };
    Ok((per_commit(&each) != per_commit(&landed.patches)).then_some(off_base))
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// S4: the failed tests of a run summary that may reach the ticket's diff; empty when none is shown to.
///
/// A failed test reaches the diff when it is defined in a line the diff added, carries a `frob:tests` directive naming
/// what the diff touched, or the selection graph reaches a touched symbol from it. Where the graph has no answer the
/// test is not shown unrelated, so it counts as reaching: unknown fails closed. Nothing in the diff, nothing to reach.
pub(super) fn failed_reaching(
    ctx: &Ctx<'_>,
    tree: &str,
    landed: &Landed,
    failed: &[String],
    graph: &dyn Reach,
) -> Result<Vec<String>> {
    let diff = Diff::parse(&landed.patches.concat());
    if failed.is_empty() || diff.is_empty() {
        return Ok(Vec::new());
    }
    if tied(ctx, tree, &diff, failed, usize::MAX, graph)?.is_some() {
        return Ok(failed.to_vec());
    }
    Ok(match graph.reaches(failed, &diff.files()) {
        Some(false) => Vec::new(),
        _ => failed.to_vec(),
    })
}

/// What one record is judged against.
#[derive(Debug)]
pub struct Subject<'a> {
    /// The ticket's handle, for the remedy.
    pub handle: &'a str,
    /// The record.
    pub record: &'a EvidenceRecord,
    /// The criteria (1-based, current numbering) it binds.
    pub criteria: &'a [usize],
    /// `[pm.evidence] max_tests_per_criterion`.
    pub max_tests: usize,
}

fn criteria_text(criteria: &[usize]) -> String {
    criteria
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// M2 to M4 for one record: the refusal when it is a `measured` record that is stale or unrelated to the ticket's change.
///
/// # Errors
///
/// [`EvidenceError::StaleHead`] (M4), [`EvidenceError::Unrelated`] (M2, M3), git failures.
pub fn judge(
    ledger: &Ledger,
    store: &BlobStore,
    id: TicketId,
    subject: &Subject<'_>,
    graph: &dyn Reach,
) -> Result<()> {
    let record = subject.record;
    if record.class() != EvidenceClass::Measured || record.passed == Some(false) {
        return Ok(());
    }
    let Ok(ctx) = context_of(ledger, id) else {
        tracing::debug!("base ref absent; tie checks skipped");
        return Ok(());
    };
    let landed = landed(&ctx)?;
    if let Some(why) = stale_head(&ctx, record, &landed)? {
        return Err(EvidenceError::StaleHead {
            handle: subject.handle.to_owned(),
            reference: record.reference.clone(),
            criteria: criteria_text(subject.criteria),
            head: record
                .head
                .clone()
                .unwrap_or_default()
                .chars()
                .take(12)
                .collect(),
            why,
        });
    }
    let head_on_branch = record
        .head
        .as_deref()
        .filter(|h| ctx.probe.repo.rev_parse(h).is_ok() && !ctx.on_base(h));
    let mut patch = landed.patches.concat();
    if let Some((whole, _)) = head_on_branch
        .map(|h| branch_diffs(&ctx, h))
        .transpose()?
        .flatten()
    {
        patch.push_str(&whole);
    }
    let diff = Diff::parse(&patch);
    if diff.is_empty() {
        tracing::debug!(handle = subject.handle, "no change to tie the record to");
        return Ok(());
    }
    let Some(names) = record.test_names(store) else {
        return Ok(());
    };
    let tree = record
        .head
        .as_deref()
        .filter(|h| ctx.probe.repo.rev_parse(h).is_ok())
        .unwrap_or(&ctx.base);
    let how = tied(&ctx, tree, &diff, &names, subject.max_tests, graph)?;
    tracing::info!(
        handle = subject.handle,
        tests = names.len(),
        ?how,
        "tie checked"
    );
    if how.is_some() {
        return Ok(());
    }
    let narrow = names.len() > subject.max_tests;
    let counted = if narrow {
        format!(
            "it offers {} tests, over [pm.evidence] max_tests_per_criterion ({}), so only a test defined in the ticket's diff or carrying a `frob:tests` directive naming what the diff touched counts",
            names.len(),
            subject.max_tests
        )
    } else {
        format!(
            "none of its {} executed test(s) is defined in the ticket's diff, carries a `frob:tests` directive naming a symbol or file the diff touched, or is reached from one in the selection graph (the graph has no answer for it here, and an unknown fails closed)",
            names.len()
        )
    };
    Err(EvidenceError::Unrelated {
        handle: subject.handle.to_owned(),
        reference: record.reference.clone(),
        criteria: criteria_text(subject.criteria),
        why: counted,
    })
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// The newest record per criterion of ticket `id`, with the criteria (current numbering) it is newest for.
pub(super) fn newest_records(
    ledger: &Ledger,
    id: TicketId,
) -> Result<Vec<(EvidenceRecord, Vec<usize>)>> {
    let stored = crate::events::list(ledger, id)?;
    let mut newest: BTreeMap<usize, usize> = BTreeMap::new();
    for (i, s) in stored.iter().enumerate() {
        let event: EventId = s
            .event
            .parse()
            .map_err(|e: frob_ledger::id::ParseIdError| EvidenceError::Malformed(e.to_string()))?;
        for now in ledger
            .criteria_now(id, event, &s.record.accepts)?
            .into_iter()
            .flatten()
        {
            newest.insert(now, i);
        }
    }
    let mut by_record: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (criterion, i) in newest {
        by_record.entry(i).or_default().push(criterion);
    }
    Ok(by_record
        .into_iter()
        .map(|(i, criteria)| (stored[i].record.clone(), criteria))
        .collect())
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// The close-time verdict of ticket `id`: the first criterion-bound `measured` record that is stale (M4) or unrelated (M2, M3), as a guard failure.
///
/// Only the newest record per criterion is judged: an older one no longer decides. A record offered for no criterion binds nothing and is not judged.
///
/// # Errors
///
/// Ledger and git failures reading the ticket.
pub fn close_failure(
    ledger: &Ledger,
    store: &BlobStore,
    id: TicketId,
    handle: &str,
    max_tests: usize,
    graph: &dyn Reach,
) -> Result<Option<GuardFailure>> {
    for (record, criteria) in newest_records(ledger, id)? {
        let subject = Subject {
            handle,
            record: &record,
            criteria: &criteria,
            max_tests,
        };
        if let Err(e) = judge(ledger, store, id, &subject, graph) {
            return match e.guard_failure() {
                Some(failure) => Ok(Some(failure)),
                None => Err(e),
            };
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATCH: &str = "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1,2 +1,4 @@ fn parse_date\n-let old = 1;\n+let new = 2;\n+#[test]\n+fn parses_a_date() {}\ndiff --git a/Cargo.lock b/Cargo.lock\n--- a/Cargo.lock\n+++ b/Cargo.lock\n@@ -1 +1 @@\n+x\n";

    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    // frob:tests crates/frob-evidence/src/commit/tie.rs::Diff.parse
    #[test]
    fn a_diff_keeps_changed_lines_and_headers_and_drops_lock_files() {
        let d = Diff::parse(PATCH);
        assert_eq!(d.files(), BTreeSet::from(["src/a.rs".to_owned()]));
        assert!(d.mentions("parse_date", None), "hunk header context");
        assert!(d.mentions("old", Some("src/a.rs")), "removed line");
        assert!(!d.mentions("old", Some("src/b.rs")));
        assert!(!d.mentions("parse", None), "whole words only");
    }

    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    // frob:tests crates/frob-evidence/src/commit/tie.rs::defined_in_diff
    #[test]
    fn a_test_defined_in_added_lines_is_tied_and_a_called_name_is_not() {
        let d = Diff::parse(PATCH);
        let names = ["tests::parses_a_date".to_owned()];
        assert_eq!(
            defined_in_diff(&d, &names).as_deref(),
            Some("parses_a_date")
        );
        assert_eq!(defined_in_diff(&d, &["tests::other".to_owned()]), None);
        assert_eq!(
            defined_in_diff(&d, &["tests::old".to_owned()]),
            None,
            "a removed line defines nothing"
        );
    }

    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    // frob:tests crates/frob-evidence/src/commit/tie.rs::leaf
    #[test]
    fn leaves_cover_nextest_pytest_vitest_and_csharp_names() {
        assert_eq!(leaf("it::commit::a_test"), "a_test");
        assert_eq!(leaf("tests/test_a.py::TestC::test_m[param-1]"), "test_m");
        assert_eq!(leaf("src/a.test.ts::suite$s::test$t"), "t");
        assert_eq!(leaf("Ns.Type.Method"), "Method");
    }

    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    // frob:tests crates/frob-evidence/src/commit/tie.rs::target_touched
    #[test]
    fn a_directive_target_must_name_a_touched_file_or_symbol() {
        let d = Diff::parse(PATCH);
        assert!(target_touched(&d, "src/a.rs"));
        assert!(target_touched(&d, "src/a.rs::new"));
        assert!(!target_touched(&d, "src/a.rs::absent"));
        assert!(!target_touched(&d, "src/b.rs"));
        assert!(target_touched(&d, "parse_date"));
        assert!(target_touched(&d, "crate::module::parse_date"));
        assert!(!target_touched(&d, "unrelated"));
    }

    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    // frob:tests crates/frob-evidence/src/commit/tie.rs::directives_above
    #[test]
    fn directives_are_read_from_the_comment_block_above_a_definition() {
        let text = "fn earlier() {}\n\n// frob:ticket T\n// frob:tests src/a.rs::new kind=\"unit\"\n#[test]\nfn the_test() {}\n";
        assert_eq!(directives_above(text, 6), ["src/a.rs::new"]);
    }

    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    // frob:tests crates/frob-evidence/src/commit/tie.rs::directives_above
    #[test]
    fn a_python_hash_comment_directive_is_read() {
        let py = "x = 1\n# frob:tests parse_date\ndef test_it():\n    pass\n";
        assert_eq!(directives_above(py, 3), ["parse_date"]);
    }

    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    // frob:tests crates/frob-evidence/src/commit/tie.rs::directives_above
    #[test]
    fn code_between_a_directive_and_the_definition_stops_the_scan() {
        let far = "// frob:tests a\nlet x = 1;\nfn t() {}\n";
        assert!(directives_above(far, 3).is_empty(), "code stops the scan");
    }

    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    // frob:tests crates/frob-evidence/src/commit/tie.rs::Diff.changed_lines
    #[test]
    fn changed_lines_ignore_whitespace_and_order() {
        let a =
            Diff::parse("diff --git a/f b/f\n--- a/f\n+++ b/f\n@@ -1 +1,2 @@\n-x  = 1\n+x=2\n+y\n");
        let b = Diff::parse(
            "diff --git a/g b/g\n--- a/g\n+++ b/g\n@@ -1 +1,2 @@\n+y\n-x = 1\n+x = 2\n",
        );
        assert_eq!(a.changed_lines(), b.changed_lines());
    }
}
