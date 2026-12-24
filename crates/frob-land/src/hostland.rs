//! Hosting-side lands: a ticket merged by squash or rebase in the hosting UI is recognised and recorded (distributed-tickets.md rows 46 and 47, DT22).
//!
//! frob's own lands are fast-forward or merge, so the ticket tip is in base. A
//! squash or rebase merge on the host leaves no such tie; the commit message
//! still carries a `Frob-Ticket: <ULID>` trailer. [`record_host_lands`] scans a
//! base ref for those trailers and, for every in-progress ticket found, records
//! a `land` event at the merging commit and closes the ticket as done.
//!
//! A merge with no trailer is matched by patch id: the ticket branch's whole
//! diff against its merge-base is fingerprinted (hunk positions and whitespace
//! ignored, as `git patch-id` does) and compared with each commit that landed
//! on the base since; an equal fingerprint is a squash or single-commit rebase.

use std::collections::BTreeMap;

use frob_ledger::event::EventBody;
use frob_ledger::guards::{CloseGuard, default_close_guards};
use frob_ledger::index::ListFilter;
use frob_ledger::model::{Category, CommentSubtype, Outcome};
use frob_ledger::{Ledger, LedgerError, TicketId};

use crate::error::LandError;
use crate::events::{LandEvent, append_land};
use crate::git::git;

use frob_evidence::commit::patch_fingerprint;

/// The commit trailer naming the ticket a commit belongs to.
const TRAILER_KEY: &str = "Frob-Ticket";

/// Separator between a commit id and its trailer values in the log format.
const FIELD_SEP: char = '\u{1f}';

/// A ticket recognised as landed by the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostLand {
    /// The ticket.
    pub id: TicketId,
    /// Its handle, for messages.
    pub handle: String,
    /// The commit on the base ref that carries the ticket's trailer.
    pub commit: String,
}

// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
/// A ticket host land recorded as landed but left open: its criteria need stronger evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOpen {
    /// Its handle.
    pub handle: String,
    /// The commit on the base that carries it.
    pub commit: String,
    /// Which criteria need what, with the command that gets it (the close guard's refusal).
    pub why: String,
}

// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
/// What one host-land scan did: tickets closed and tickets left open.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostLandReport {
    /// Landed and closed.
    pub closed: Vec<HostLand>,
    /// Landed, `commit` record written, still open.
    pub left_open: Vec<LeftOpen>,
}

/// Record separator between commits in the `git log -p` output used for patch-id matching.
const RECORD_SEP: char = '\u{1e}';

/// Most commits on the base scanned for a patch-id match, bounding cost on long histories.
const PATCH_SCAN_LIMIT: &str = "--max-count=500";

/// Most base commits scanned for `Frob-Ticket` trailers; an older host land is not recognised.
const TRAILER_SCAN_LIMIT: usize = 20_000;

/// The newest commit in `git log -p` output (records led by [`RECORD_SEP`] and the sha) whose diff fingerprints to `target`.
// frob:ticket 01M5DT8FKY9HJW3R9Q4CZB283M
fn find_patch_match(log: &str, target: blake3::Hash) -> Option<String> {
    log.split(RECORD_SEP).find_map(|record| {
        let (sha, diff) = record.split_once('\n')?;
        (patch_fingerprint(diff) == Some(target)).then(|| sha.trim().to_owned())
    })
}

/// The commit on `base_ref` whose change equals the whole change of `ticket/<handle>`, when the branch still exists.
// frob:ticket 01M5DT8FKY9HJW3R9Q4CZB283M
fn patch_match(
    repo: &gob_git::Repo,
    handle: &str,
    base_ref: &str,
) -> Result<Option<String>, LandError> {
    let cwd = repo.work_dir().unwrap_or_else(|| repo.common_dir());
    let name = handle.trim_start_matches('~');
    let tip = [
        format!("refs/heads/ticket/{name}"),
        format!("refs/remotes/origin/ticket/{name}"),
    ]
    .into_iter()
    .find(|r| repo.rev_parse(r).is_ok());
    let Some(tip) = tip else {
        return Ok(None);
    };
    let Ok(Some(mb)) = repo.merge_base(&tip, base_ref) else {
        return Ok(None);
    };
    let mb = mb.to_string();
    let diff = git(
        repo,
        cwd,
        &[
            "diff",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            "--no-renames",
            &mb,
            &tip,
        ],
    )?;
    if !diff.ok() {
        return Ok(None);
    }
    let Some(target) = patch_fingerprint(&diff.stdout) else {
        return Ok(None);
    };
    let range = format!("{mb}..{base_ref}");
    let log = git(
        repo,
        cwd,
        &[
            "log",
            "-p",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            "--no-renames",
            "--no-merges",
            PATCH_SCAN_LIMIT,
            "--format=%x1e%H",
            &range,
        ],
    )?;
    if !log.ok() {
        return Ok(None);
    }
    let found = find_patch_match(&log.stdout, target);
    tracing::debug!(handle, found = ?found, "patch-id scan");
    Ok(found)
}

/// Ticket ulid to merge commit for every `base_ref` commit carrying the ticket trailer, among the newest [`TRAILER_SCAN_LIMIT`].
pub(crate) fn trailer_commits(
    repo: &gob_git::Repo,
    base_ref: &str,
) -> Result<BTreeMap<String, String>, LandError> {
    trailer_commits_within(repo, base_ref, TRAILER_SCAN_LIMIT)
}

// frob:ticket 01M91ZM2Z4F4HRG3TNG10SP9D6
/// [`trailer_commits`] over at most the newest `limit` commits of `base_ref`.
fn trailer_commits_within(
    repo: &gob_git::Repo,
    base_ref: &str,
    limit: usize,
) -> Result<BTreeMap<String, String>, LandError> {
    let max = format!("--max-count={limit}");
    let format =
        format!("--format=%H{FIELD_SEP}%(trailers:key={TRAILER_KEY},valueonly,separator=%x2c)");
    let grep = format!("--grep=^{TRAILER_KEY}: ");
    let run = git(
        repo,
        repo.work_dir().unwrap_or_else(|| repo.common_dir()),
        &["log", &max, &format, &grep, base_ref],
    )?;
    if !run.ok() {
        return Err(LandError::Config(format!(
            "git log {base_ref} failed: {}",
            run.text
        )));
    }
    Ok(parse_trailer_log(&run.stdout))
}

/// Map each trailer ULID to the newest commit carrying it, from `git log` output of `<sha> US <values>` lines (newest first).
fn parse_trailer_log(text: &str) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for line in text.lines() {
        let Some((sha, values)) = line.split_once(FIELD_SEP) else {
            continue;
        };
        for ulid in values.split(',').map(str::trim).filter(|v| !v.is_empty()) {
            found
                .entry(ulid.to_owned())
                .or_insert_with(|| sha.trim().to_owned());
        }
    }
    found
}

/// Record a `land` event and close every open ticket (triage, todo or in-progress) that a commit on `base_ref` names by `Frob-Ticket` trailer, `ticket <ULID>` in its message or an added `changelog.d` fragment, or (lacking those) whose branch's patch appears there; returns what was closed.
///
/// `base` is the short base branch name (for the recorded `base_ref`); a
/// `base_ref` that does not resolve yields nothing. Idempotent: a ticket
/// already done is skipped. The close runs the same guards as `ticket close`;
/// a ticket they refuse stays open and gets one comment saying why.
///
/// # Errors
///
/// Ledger and git failures.
// frob:ticket 01MA2P3J5F357YRGMZ9638TWC6
pub fn record_host_lands(
    ledger: &Ledger,
    base: &str,
    base_ref: &str,
) -> Result<Vec<HostLand>, LandError> {
    Ok(scan_host_lands(ledger, base, base_ref)?.closed)
}

// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
/// [`record_host_lands`], also reporting each landed ticket the evidence floors left open.
///
/// For every ticket it recognises it first writes the `commit` record (checks L1 to L5, bound to each criterion `landed` can meet), then closes it only when every criterion's floor is met; it never waives anything.
///
/// # Errors
///
/// Ledger and git failures.
pub fn scan_host_lands(
    ledger: &Ledger,
    base: &str,
    base_ref: &str,
) -> Result<HostLandReport, LandError> {
    let repo = ledger.repo();
    if repo.rev_parse(base_ref).is_err() {
        tracing::info!(base_ref, "no base ref to scan for host lands");
        return Ok(HostLandReport::default());
    }
    let mut pending = Vec::new();
    for category in [Category::InProgress, Category::Todo, Category::Triage] {
        pending.extend(ledger.list(&ListFilter {
            category: Some(category),
            ..ListFilter::default()
        })?);
    }
    if pending.is_empty() {
        return Ok(HostLandReport::default());
    }
    let mut by_ulid = crate::named::scan(repo, base_ref)?;
    by_ulid.extend(trailer_commits(repo, base_ref)?);
    let mut report = HostLandReport::default();
    for s in pending {
        match record_one(ledger, base, base_ref, &by_ulid, &s)? {
            One::Closed(land) => report.closed.push(land),
            One::Open(open) => report.left_open.push(open),
            One::Unseen => {}
        }
    }
    Ok(report)
}

/// The close guards `ticket close` applies, with the evidence and done guards built for ticket `id`.
// frob:ticket 01MA2P3J5F357YRGMZ9638TWC6
fn guarded_close(
    ledger: &Ledger,
    id: TicketId,
    reason: String,
) -> Result<frob_ledger::Applied, LandError> {
    let clock: std::sync::Arc<dyn gob_time::Clock> = std::sync::Arc::new(gob_time::SystemClock);
    let ws = frob_evidence::Workspace::open_repo(ledger.repo().clone(), clock)?;
    let evidence = frob_evidence::EvidenceGuard::for_ticket(ledger, &ws.store, id)?;
    let done = frob_evidence::DoneGuard::for_ticket(ledger, id, &ws.root)?;
    let design = frob_ledger::design::DesignBoundGuard::new(&ws.root);
    let defaults = default_close_guards();
    let mut guards: Vec<&dyn CloseGuard> = defaults.iter().map(|g| &**g).collect();
    guards.extend([&evidence as &dyn CloseGuard, &done, &design]);
    Ok(ledger.close(id, Some(Outcome::Done), Some(reason), &guards)?)
}

/// Leave one comment on `id` saying why the landed ticket stayed open, unless the same landing was already explained.
// frob:ticket 01MA2P3J5F357YRGMZ9638TWC6
fn explain_refusal(
    ledger: &Ledger,
    id: TicketId,
    commit: &str,
    why: &str,
) -> Result<(), LandError> {
    let marker = format!("host-land: landed at {commit} but not closed");
    let explained = ledger.events(id)?.iter().any(|e| match &e.body {
        EventBody::Comment(c) => c.body.starts_with(&marker),
        _ => false,
    });
    if !explained {
        ledger.comment(id, CommentSubtype::Note, &format!("{marker}: {why}"))?;
    }
    Ok(())
}

/// What [`record_one`] did with a ticket.
pub(crate) enum One {
    Closed(HostLand),
    Open(LeftOpen),
    Unseen,
}

// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
/// Write the ticket's `commit` record, then close it through the guards; a refusal (of the record or the close) leaves it open with one comment.
fn write_and_close(
    ledger: &Ledger,
    id: TicketId,
    handle: &str,
    commit: &str,
) -> Result<Result<(), String>, LandError> {
    let reason = format!("landed on the base (named by a commit, trailer or fragment) at {commit}");
    let clock: std::sync::Arc<dyn gob_time::Clock> = std::sync::Arc::new(gob_time::SystemClock);
    let ws = frob_evidence::Workspace::open_repo(ledger.repo().clone(), clock)?;
    if let Err(e) = frob_evidence::host_commit::write_for_land(&ws, id, handle) {
        tracing::info!(ticket = %id, error = %e, "host land could not write the commit record");
        return Ok(Err(format!(
            "no commit record: {e}; record one by hand with `frob ticket evidence add {handle} --provider commit --commit <sha on the base>`"
        )));
    }
    match guarded_close(ledger, id, reason) {
        Ok(_) => Ok(Ok(())),
        Err(LandError::Ledger(e @ LedgerError::GuardRefused { .. })) => {
            tracing::info!(ticket = %id, error = %e, "landed ticket left open by a close guard");
            Ok(Err(format!(
                "{e}; the change is landed, so record the stronger evidence with `frob ticket evidence add {handle} ...` (a `--no-evidence` waiver is not applied for you), then `frob ticket close {handle} --outcome done`"
            )))
        }
        Err(e) => Err(e),
    }
}

/// Record one open ticket as landed when a host merge commit names it, write its `commit` record, then close it through the guards.
// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
pub(crate) fn record_one(
    ledger: &Ledger,
    base: &str,
    base_ref: &str,
    by_ulid: &BTreeMap<String, String>,
    s: &frob_ledger::index::Summary,
) -> Result<One, LandError> {
    let handle = s.handle.clone();
    let commit = match by_ulid.get(&s.id.to_string()) {
        Some(c) => c.clone(),
        None => match patch_match(ledger.repo(), &handle, base_ref)? {
            Some(c) => {
                tracing::info!(handle = %handle, commit = %c, "matched a host merge by patch id");
                c
            }
            None => return Ok(One::Unseen),
        },
    };
    let commit = &commit;
    let already = ledger
        .events(s.id)?
        .iter()
        .any(|e| matches!(e.body, EventBody::Land(_)));
    if !already {
        append_land(
            ledger,
            s.id,
            &LandEvent {
                base_ref: &format!("refs/heads/{base}"),
                commit,
                branch: &format!("ticket/{}", handle.trim_start_matches('~')),
                pushed: true,
            },
        )?;
    }
    if let Err(why) = write_and_close(ledger, s.id, &handle, commit)? {
        explain_refusal(ledger, s.id, commit, &why)?;
        return Ok(One::Open(LeftOpen {
            handle,
            commit: commit.clone(),
            why,
        }));
    }
    tracing::info!(ticket = %s.id, handle = %handle, commit = %commit, "recorded a hosting-side land");
    Ok(One::Closed(HostLand {
        id: s.id,
        handle,
        commit: commit.clone(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests parse_trailer_log
    #[test]
    fn the_newest_commit_wins_and_blank_trailers_are_skipped() {
        let log = "aaa\u{1f}01ABC\nbbb\u{1f}\nccc\u{1f}01ABC,01DEF\n";
        let m = parse_trailer_log(log);
        assert_eq!(m.get("01ABC").map(String::as_str), Some("aaa"));
        assert_eq!(m.get("01DEF").map(String::as_str), Some("ccc"));
        assert_eq!(m.len(), 2);
    }

    // frob:tests patch_fingerprint
    #[test]
    fn a_fingerprint_ignores_hunk_positions_and_whitespace() {
        let a = "diff --git a/x b/x\nindex 1..2\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-old\n+new  line\n";
        let b = "--- a/x\n+++ b/x\n@@ -40 +41 @@\n-old\n+new line\n";
        assert_eq!(patch_fingerprint(a), patch_fingerprint(b));
        assert!(patch_fingerprint(a).is_some());
        assert_eq!(patch_fingerprint("diff --git a/x b/x\n"), None);
    }

    // frob:ticket 01M91ZM2Z4F4HRG3TNG10SP9D6
    // frob:tests trailer_commits
    #[test]
    fn the_trailer_scan_stops_at_the_limit() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (d, repo) = (tmp.path(), gob_git::Repo::init(tmp.path()).expect("init"));
        for kv in [["user.name", "T"], ["user.email", "t@example.com"]] {
            assert!(
                git(&repo, d, &["config", kv[0], kv[1]])
                    .expect("config")
                    .ok()
            );
        }
        for (i, id) in ["01AAA", "01BBB"].iter().enumerate() {
            let msg = format!("c{i}\n\nFrob-Ticket: {id}");
            let args = ["commit", "-q", "--allow-empty", "-m", msg.as_str()];
            assert!(git(&repo, d, &args).expect("commit").ok());
        }
        let all = trailer_commits_within(&repo, "HEAD", 10).expect("all");
        assert_eq!(all.len(), 2);
        let newest = trailer_commits_within(&repo, "HEAD", 1).expect("one");
        assert_eq!(newest.keys().collect::<Vec<_>>(), ["01BBB"]);
    }

    // frob:tests find_patch_match
    #[test]
    fn the_newest_equal_patch_is_found() {
        let diff = "--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+b\n";
        let other = "--- a/y\n+++ b/y\n@@ -1 +1 @@\n-a\n+b\n";
        let log = format!("\u{1e}n1\n{other}\u{1e}n2\n{diff}\u{1e}n3\n{diff}");
        let target = patch_fingerprint(diff).expect("fp");
        assert_eq!(find_patch_match(&log, target).as_deref(), Some("n2"));
        assert_eq!(find_patch_match("", target), None);
    }
}
