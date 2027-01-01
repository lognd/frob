//! The `commit` provider (evidence class `landed`): a commit that names the ticket is on the base.
//!
//! `ticket evidence add T --provider commit [--commit SHA]` runs five checks and writes the
//! record (`docs/design/frob/evidence-classes.md` 3.2, `landed`):
//!
//! - **L1 on the base**: the commit is an ancestor of the base tip. A commit off the base (a
//!   cherry-pick, a rebase) is replaced by the base commit that names the ticket and has the
//!   same patch fingerprint; both ids are stored.
//! - **L2 names the ticket**: the commit message, an added `changelog.d` fragment or the ticket's
//!   `land` event names it.
//!
//! - **L3 to L5** (scope, substance, survival, revert): see the private `checks` module.

use std::path::Path;

use frob_ledger::TicketId;
use frob_ledger::event::EventBody;
use gob_git::Repo;

use crate::error::{EvidenceError, Result};
use crate::naming::{fragment_id, ids_in_message};
use crate::record::{CommitBlock, EvidenceRecord, NonPassingCounts, Provider, Status};
use crate::workspace::Workspace;

pub mod audit;
mod bind;
mod changes;
mod checks;
pub mod prove;
pub mod regression;
mod revert;
pub mod tie;

pub use bind::{Request as SummaryRequest, summary_record};
pub mod defer;
pub mod stale;
mod suggest;

pub use suggest::{Suggestion, suggest, suggest_configured};

pub(crate) use changes::{Changes, of_ticket};

/// Most base commits read when looking for the commits that name a ticket.
const HISTORY_LIMIT: &str = "--max-count=20000";

/// Record separator between commits in `git log` output.
const RECORD_SEP: char = '\u{1e}';

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// A whitespace- and position-insensitive fingerprint of a unified diff (`git patch-id` in spirit); `None` for an empty change.
#[must_use]
pub fn patch_fingerprint(diff: &str) -> Option<blake3::Hash> {
    let mut hasher = blake3::Hasher::new();
    let mut any = false;
    for line in diff.lines() {
        if !(line.starts_with('+') || line.starts_with('-')) {
            continue;
        }
        let squeezed: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        hasher.update(squeezed.as_bytes());
        hasher.update(b"\n");
        any = true;
    }
    any.then(|| hasher.finalize())
}

/// How a commit names the ticket, as the `[commit]` block's `named_by` spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NamedBy {
    /// A `Frob-Ticket:` trailer.
    Trailer,
    /// `ticket <ULID>` or `~<ULID>` elsewhere in the message.
    Message,
    /// An added `changelog.d/<ULID>.<kind>.md` fragment.
    Fragment,
    /// The commit of the ticket's `land` event.
    LandEvent,
}

impl NamedBy {
    /// The spelling stored in the record.
    const fn as_str(self) -> &'static str {
        match self {
            Self::Trailer => "trailer",
            Self::Message => "message",
            Self::Fragment => "fragment",
            Self::LandEvent => "land-event",
        }
    }
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// Stdout of `git <args>` in `cwd` through `runner`, which (unlike a [`Repo`]) can be shared across threads.
fn git_out(runner: &gob_exec::Runner, cwd: &Path, args: &[&str]) -> Result<String> {
    let opts = gob_git::GitOpts::with_timeout(std::time::Duration::from_secs(60));
    let run = gob_git::run_git(runner, cwd, args, &opts)?;
    if run.ok() {
        Ok(run.stdout)
    } else {
        Err(EvidenceError::BadReference(format!(
            "git {} failed: {}",
            args.join(" "),
            run.text.trim()
        )))
    }
}

/// `git` reads against one repository.
struct Probe<'a> {
    repo: &'a Repo,
    cwd: &'a Path,
}

impl Probe<'_> {
    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// Stdout of `git <args>`; a non-zero exit is an error carrying git's text.
    fn out(&self, args: &[&str]) -> Result<String> {
        git_out(self.repo.runner(), self.cwd, args)
    }

    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// The message of `sha`.
    fn message(&self, sha: &str) -> Result<String> {
        self.out(&["log", "-1", "--no-color", "--format=%B", sha])
    }

    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// The diff of `sha` against its first parent (a merge is read as its first-parent diff).
    fn patch(&self, sha: &str) -> Result<String> {
        self.out(&[
            "log",
            "-1",
            "-p",
            "-m",
            "--first-parent",
            "--no-color",
            "--no-ext-diff",
            "--no-renames",
            "--format=",
            sha,
        ])
    }

    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// The paths `sha` touches, against its first parent.
    fn paths(&self, sha: &str) -> Result<Vec<String>> {
        let text = self.out(&[
            "log",
            "-1",
            "-m",
            "--first-parent",
            "--no-renames",
            "--name-only",
            "--format=",
            sha,
        ])?;
        Ok(text.lines().map(str::to_owned).collect())
    }
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// Whether `message` names `ulid` by a `Frob-Ticket:` trailer, by a message mention, or not at all.
fn named_in_message(message: &str, ulid: &str) -> Option<NamedBy> {
    // Ids are whole-word substrings of the message, so a message without the ULID names nothing: skip the word scan.
    if !message.contains(ulid) || !ids_in_message(message).iter().any(|id| id == ulid) {
        return None;
    }
    let trailer = message.lines().any(|l| {
        let l = l.trim();
        l.get(.."frob-ticket:".len())
            .is_some_and(|k| k.eq_ignore_ascii_case("frob-ticket:"))
            && l.contains(ulid)
    });
    Some(if trailer {
        NamedBy::Trailer
    } else {
        NamedBy::Message
    })
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// Whether `sha` adds the `changelog.d` fragment of `ulid`.
fn adds_fragment(probe: &Probe<'_>, sha: &str, ulid: &str) -> Result<bool> {
    let added = probe.out(&[
        "log",
        "-1",
        "-m",
        "--first-parent",
        "--diff-filter=A",
        "--name-only",
        "--format=",
        sha,
        "--",
        "changelog.d",
    ])?;
    Ok(added.lines().filter_map(fragment_id).any(|id| id == ulid))
}

/// Everything the checks know about the ticket and the base.
struct Ctx<'a> {
    probe: Probe<'a>,
    ulid: String,
    base: String,
    /// The commits of the ticket's `land` events, oldest first.
    land: Vec<String>,
}

impl Ctx<'_> {
    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// L2: how `sha` names the ticket, `None` when it does not.
    fn named_by(&self, sha: &str) -> Result<Option<NamedBy>> {
        if self.land.iter().any(|l| l == sha) {
            return Ok(Some(NamedBy::LandEvent));
        }
        if let Some(by) = named_in_message(&self.probe.message(sha)?, &self.ulid) {
            return Ok(Some(by));
        }
        Ok(adds_fragment(&self.probe, sha, &self.ulid)?.then_some(NamedBy::Fragment))
    }

    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// Whether `sha` is an ancestor of the base tip.
    fn on_base(&self, sha: &str) -> bool {
        let repo = self.probe.repo;
        let Ok(oid) = repo.rev_parse(sha) else {
            return false;
        };
        repo.merge_base(sha, &self.base).ok().flatten() == Some(oid)
    }

    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    // frob:ticket 01MB73H8MHV7X514ZFS0AFV3R8
    /// The base commits naming the ticket, newest first, each with how it names it: two bulk logs run side by side, never one git call per commit.
    fn named_on_base(&self) -> Result<Vec<(String, NamedBy)>> {
        let (runner, cwd, base) = (self.probe.repo.runner(), self.probe.cwd, self.base.as_str());
        let (messages, added) = std::thread::scope(|scope| {
            let fragments = scope.spawn(|| {
                git_out(
                    runner,
                    cwd,
                    &[
                        "log",
                        "--no-color",
                        HISTORY_LIMIT,
                        "--no-renames",
                        "--diff-filter=A",
                        "--name-only",
                        "--format=%x1e%H",
                        base,
                        "--",
                        "changelog.d",
                    ],
                )
            });
            let messages = self.probe.out(&[
                "log",
                "--no-color",
                HISTORY_LIMIT,
                "--format=%x1e%H%n%B",
                &self.base,
            ]);
            // A panic in the fragment log is a bug, not an answer: fail closed instead of reading it as "none".
            let added = fragments.join().unwrap_or_else(|_| {
                Err(EvidenceError::BadReference(
                    "the changelog.d history read panicked".to_owned(),
                ))
            });
            (messages, added)
        });
        let (messages, added) = (messages?, added?);
        let mut by_sha = std::collections::BTreeMap::new();
        // The same records, newest first, are the order the result is returned in: no third `git log`.
        let mut order: Vec<String> = Vec::new();
        for record in messages.split(RECORD_SEP) {
            if let Some((sha, body)) = record.split_once('\n') {
                order.push(sha.trim().to_owned());
                if let Some(by) = named_in_message(body, &self.ulid) {
                    by_sha.insert(sha.trim().to_owned(), by);
                }
            }
        }
        for record in added.split(RECORD_SEP) {
            let mut lines = record.lines();
            let Some(sha) = lines.next().map(str::trim).filter(|s| !s.is_empty()) else {
                continue;
            };
            // A fragment path names the ticket only by its whole ULID, so a line without it cannot.
            if lines
                .filter(|l| l.contains(self.ulid.as_str()))
                .filter_map(fragment_id)
                .any(|id| id == self.ulid)
            {
                by_sha.entry(sha.to_owned()).or_insert(NamedBy::Fragment);
            }
        }
        Ok(order
            .into_iter()
            .filter_map(|sha| by_sha.get(&sha).map(|by| (sha, *by)))
            .collect())
    }

    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// L1 for a commit off the base: the base commit that names the ticket and has `sha`'s patch fingerprint.
    fn patch_equal_on_base(&self, sha: &str) -> Result<Option<(String, NamedBy)>> {
        let Some(want) = patch_fingerprint(&self.probe.patch(sha)?) else {
            return Ok(None);
        };
        for (cand, by) in self.named_on_base()? {
            if patch_fingerprint(&self.probe.patch(&cand)?) == Some(want) {
                return Ok(Some((cand, by)));
            }
        }
        Ok(None)
    }

    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// The newest commit the ticket's `land` event or its base history names, when `--commit` was not given.
    fn default_commit(&self, handle: &str) -> Result<String> {
        if let Some(sha) = self.land.iter().rev().find(|s| self.on_base(s)) {
            return Ok(sha.clone());
        }
        match self.named_on_base()?.into_iter().next() {
            Some((sha, _)) => Ok(sha),
            None => Err(EvidenceError::BadReference(format!(
                "no commit on {} names {handle} and it has no land event; name one with --commit SHA (the commit message needs `ticket <ULID>` or a `Frob-Ticket:` trailer)",
                self.base
            ))),
        }
    }
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// The commits of the `land` events of ticket `id`, oldest first.
fn land_commits(ledger: &frob_ledger::Ledger, id: TicketId) -> Result<Vec<String>> {
    Ok(ledger
        .events(id)?
        .into_iter()
        .filter_map(|e| match e.body {
            EventBody::Land(l) => Some(l.commit),
            _ => None,
        })
        .collect())
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// The full commit id `reference` names, or a refusal saying it is no commit here.
fn resolve(repo: &Repo, reference: &str) -> Result<String> {
    repo.rev_parse(&format!("{reference}^{{commit}}"))
        .map(|o| o.to_string())
        .map_err(|_| {
            EvidenceError::BadReference(format!(
                "`{reference}` is not a commit in this repository; find one with `git log --oneline` (fetch first when it was made on another clone)"
            ))
        })
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// The ticket and base facts the checks read, for ticket `id`.
fn context(ws: &Workspace, id: TicketId) -> Result<Ctx<'_>> {
    context_of(&ws.ledger, id)
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
/// [`context`] from a bare ledger, for the close guards that hold no workspace.
fn context_of(ledger: &frob_ledger::Ledger, id: TicketId) -> Result<Ctx<'_>> {
    let repo = ledger.repo();
    let cwd = repo.work_dir().unwrap_or_else(|| repo.common_dir());
    let base = ledger.config().ref_name.clone();
    repo.rev_parse(&base).map_err(|_| {
        EvidenceError::BadReference(format!(
            "the base ref {base} does not exist in this clone, so no commit can be on it; fetch it with `git fetch origin`"
        ))
    })?;
    Ok(Ctx {
        probe: Probe { repo, cwd },
        ulid: id.to_string(),
        base,
        land: land_commits(ledger, id)?,
    })
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// L1 and L2 for `sha`: the base commit to record, how it names the ticket, and the cited commit when L1 substituted.
fn admit(ctx: &Ctx<'_>, sha: &str) -> Result<(String, NamedBy, Option<String>)> {
    if ctx.on_base(sha) {
        let Some(by) = ctx.named_by(sha)? else {
            return Err(EvidenceError::CommitUnnamed {
                commit: sha.to_owned(),
                ticket: ctx.ulid.clone(),
            });
        };
        return Ok((sha.to_owned(), by, None));
    }
    match ctx.patch_equal_on_base(sha)? {
        Some((base_sha, by)) => Ok((base_sha, by, Some(sha.to_owned()))),
        None => Err(EvidenceError::CommitNotOnBase {
            commit: sha.to_owned(),
            base: ctx.base.clone(),
        }),
    }
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// The `commit` record for ticket `id`: `reference` is the commit (empty for the ticket's `land` commit or newest naming commit), after checks L1 to L5.
///
/// # Errors
///
/// [`EvidenceError::CommitNotOnBase`] (L1), [`EvidenceError::CommitUnnamed`] (L2),
/// [`EvidenceError::CommitOffScope`] (L3), [`EvidenceError::CommitGone`] (L4),
/// [`EvidenceError::CommitReverted`] (L5),
/// [`EvidenceError::BadReference`] for an unknown commit or none to default to, git failures.
pub fn record(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
    reference: &str,
    accepts: &[usize],
) -> Result<EvidenceRecord> {
    let ctx = context(ws, id)?;
    let sha = if reference.trim().is_empty() {
        ctx.default_commit(handle)?
    } else {
        resolve(ws.ledger.repo(), reference.trim())?
    };
    let (commit, by, cited) = admit(&ctx, &sha)?;
    let front = ws.ledger.show(id)?.ticket.front;
    let quoted = checks::quoted_paths(&ctx, &criteria_texts(&front.acceptance, accepts));
    let verdict = checks::run(&ctx, &commit, &front.scope, &quoted)?;
    tracing::info!(commit = %commit, named_by = by.as_str(), substituted = cited.is_some(), "commit evidence admitted");
    let fingerprint = patch_fingerprint(&ctx.probe.patch(&commit)?);
    let digest = fingerprint.map_or_else(
        || blake3::hash(commit.as_bytes()).to_hex().to_string(),
        |h| h.to_hex().to_string(),
    );
    Ok(commit_record(
        ws,
        &commit,
        digest,
        accepts,
        CommitBlock {
            named_by: by.as_str().to_owned(),
            cited,
            paths: ctx.probe.paths(&commit)?,
            scope_lines: Some(verdict.scope_lines),
            surviving: Some(verdict.surviving),
            unscoped: verdict.unscoped,
        },
    ))
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// The text of the acceptance criteria `accepts` (1-based) names.
fn criteria_texts(acceptance: &[frob_ledger::model::Acceptance], accepts: &[usize]) -> Vec<String> {
    accepts
        .iter()
        .filter_map(|n| acceptance.get(n.checked_sub(1)?))
        .map(|a| a.text.clone())
        .collect()
}

// frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
/// L3 to L5 again for the `commit` records that still decide a criterion of ticket `id`: the first that no longer holds, as a close guard failure.
///
/// A commit can be reverted, rewritten away or lose its scope after `evidence add` admitted it; close and land call this so the record stops counting.
///
/// # Errors
///
/// Ledger and git failures reading the ticket.
pub fn close_failure(
    ledger: &frob_ledger::Ledger,
    id: TicketId,
) -> Result<Option<frob_ledger::guards::GuardFailure>> {
    let front = ledger.show(id)?.ticket.front;
    let Ok(ctx) = context_of(ledger, id) else {
        tracing::debug!("base ref absent; commit re-check skipped");
        return Ok(None);
    };
    for (record, criteria) in tie::newest_records(ledger, id)? {
        if record.provider != Provider::Commit {
            continue;
        }
        let texts = criteria_texts(&front.acceptance, &criteria);
        let quoted = checks::quoted_paths(&ctx, &texts);
        if let Err(e) = checks::run(&ctx, &record.reference, &front.scope, &quoted) {
            return match e.guard_failure() {
                Some(failure) => Ok(Some(failure)),
                None => Err(e),
            };
        }
    }
    Ok(None)
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// The record of an admitted commit.
fn commit_record(
    ws: &Workspace,
    commit: &str,
    digest: String,
    accepts: &[usize],
    block: CommitBlock,
) -> EvidenceRecord {
    EvidenceRecord {
        provider: Provider::Commit,
        reference: commit.to_owned(),
        digest,
        uri: None,
        status: Status::Measured,
        captured_at: ws.ledger.clock().now().seconds(),
        accepts: crate::provider::dedup_accepts(accepts),
        passed: Some(true),
        exit_code: None,
        tests: Vec::new(),
        test_count: None,
        tests_digest: None,
        failed_tests: Vec::new(),
        non_passing: NonPassingCounts::default(),
        inline: None,
        size: 0,
        attestation: None,
        head: crate::guard::head_of(ws.ledger.repo()),
        dirty: false,
        coverage: None,
        design: Vec::new(),
        commit: Some(block),
        summary: None,
        regression: None,
        deferred: false,
    }
}
