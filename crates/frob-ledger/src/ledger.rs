//! The [`Ledger`]: git access to the ledger ref, the synced index and the commit path.
//!
//! Reads come from the ledger ref's tree (never the worktree), writes go
//! through [`gob_git::Repo::commit_paths`] on that ref, so staged changes of a
//! user can never enter a ledger commit (decision D23).

use gob_path::Shown;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use gob_git::{ChangeKind, CommitOptions, Oid, RelPath, Repo, TreeRef};

use crate::doc;
use crate::error::{LedgerError, Result};
use crate::event::Event;
use crate::fold::fold;
use crate::id::{EventId, TicketId, compute_handles, display_handle};
use crate::index::Index;
use crate::layout::{self, Layout};
use crate::model::Ticket;
use crate::redact::{RedactError, RuleSet};

/// Event batches smaller than this are parsed on the calling thread; thread start-up would cost more.
const PARALLEL_MIN_EVENTS: usize = 256;
/// Upper bound on parser threads for a bulk event read.
const MAX_PARSE_THREADS: usize = 8;

/// Decode and parse one event file; `path` labels a UTF-8 failure.
fn parse_event_file(eid: EventId, path: &str, bytes: Vec<u8>) -> Result<Event> {
    let text =
        String::from_utf8(bytes).map_err(|_| LedgerError::malformed(path, "not valid UTF-8"))?;
    Event::parse(eid, &text)
}

type EventItem = (EventId, String, Vec<u8>);

/// Split `items` into at most `workers` consecutive chunks, keeping order.
fn chunked(items: Vec<EventItem>, workers: usize) -> Vec<Vec<EventItem>> {
    let chunk = items.len().div_ceil(workers);
    let mut rest = items;
    let mut parts = Vec::with_capacity(workers);
    while !rest.is_empty() {
        let tail = rest.split_off(chunk.min(rest.len()));
        parts.push(std::mem::replace(&mut rest, tail));
    }
    parts
}

/// Parse each chunk on its own scoped thread, returning the per-file results of each chunk in order.
fn parse_in_threads(parts: Vec<Vec<EventItem>>) -> Vec<Vec<Result<Event>>> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = parts
            .into_iter()
            .map(|part| {
                scope.spawn(move || {
                    part.into_iter()
                        .map(|(eid, path, bytes)| parse_event_file(eid, &path, bytes))
                        .collect::<Vec<Result<Event>>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
            .collect()
    })
}

// frob:ticket 01M92B47A6WAQYJRJ2V6R7TMMT
/// Parse `(id, path, bytes)` triples, one result per input in input order, spreading large batches over several threads.
fn parse_events_each(items: Vec<EventItem>) -> Vec<Result<Event>> {
    let workers = if items.len() < PARALLEL_MIN_EVENTS {
        1
    } else {
        std::thread::available_parallelism()
            .map_or(1, std::num::NonZero::get)
            .min(MAX_PARSE_THREADS)
    };
    if workers <= 1 {
        return items
            .into_iter()
            .map(|(eid, path, bytes)| parse_event_file(eid, &path, bytes))
            .collect();
    }
    let out: Vec<Result<Event>> = parse_in_threads(chunked(items, workers))
        .into_iter()
        .flatten()
        .collect();
    tracing::debug!(
        count = out.len(),
        workers,
        "events parsed in one parallel batch"
    );
    out
}

/// One event file that could not be read, with the path to report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadEvent {
    /// The ticket whose events directory holds the file.
    pub ticket: TicketId,
    /// The file's path in the ledger tree.
    pub path: String,
    /// Why it did not parse.
    pub message: String,
}

/// The events read for a set of tickets, plus the files that were skipped.
#[derive(Debug, Clone, Default)]
pub struct EventReads {
    /// Each wanted ticket's readable events, in fold order.
    pub events: BTreeMap<TicketId, Vec<Event>>,
    /// Event files that did not parse, in tree order; none of them is in `events`.
    pub bad: Vec<BadEvent>,
}

const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
pub(crate) const MAX_RECONCILE: u32 = 3;

/// Where ledger commits go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RefMode {
    /// The configured ref (default the trunk branch), whatever is checked out.
    #[default]
    Trunk,
    /// The currently checked-out branch, for protected-trunk and fork flows.
    Branch,
    /// The orphan ticket branch `[tickets] branch` in the ticket-branch layout; `ref` stays the code base branch.
    Orphan,
}

impl std::str::FromStr for RefMode {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "trunk" => Ok(Self::Trunk),
            "branch" => Ok(Self::Branch),
            "orphan" => Ok(Self::Orphan),
            other => Err(format!(
                "`{other}` is not a ref mode; expected trunk, branch or orphan"
            )),
        }
    }
}

/// Everything the ledger needs from `[tickets]` and `[git]` configuration.
#[derive(Debug, Clone)]
pub struct LedgerConfig {
    /// Ref holding the ledger in trunk mode (`refs/heads/main`).
    pub ref_name: String,
    /// Trunk or branch mode.
    pub mode: RefMode,
    /// Name of the orphan ticket branch (`[tickets] branch`), the ledger ref when `mode` is [`RefMode::Orphan`].
    pub branch: String,
    /// Directory of ticket directories, relative to the repo root.
    pub dir: String,
    /// Compare-and-swap retries (`[git] cas_retries`).
    pub cas_retries: u32,
    /// Minimum handle length (`[tickets] handle_min_len`).
    pub handle_min_len: usize,
    /// Actor override (`[tickets] actor`); git `user.name` when `None`.
    pub actor: Option<String>,
    /// The `[tour]` table: pins, code map and gates of the generated tour.
    pub tour: crate::r#gen::tour::TourSettings,
}

impl LedgerConfig {
    /// Whether `path` (repo-relative) lies under the ledger directory, i.e. is ledger bookkeeping.
    ///
    /// frob:ticket 01M419M06CMCGJ39Y4HYPACKXP
    #[must_use]
    pub fn is_ledger_path(&self, path: &str) -> bool {
        path.strip_prefix(self.dir.trim_end_matches('/'))
            .is_some_and(|rest| rest.starts_with('/'))
    }
}

impl Default for LedgerConfig {
    fn default() -> Self {
        Self {
            ref_name: "refs/heads/main".to_owned(),
            mode: RefMode::Trunk,
            branch: "frob-tickets".to_owned(),
            dir: "tickets".to_owned(),
            cas_retries: 5,
            handle_min_len: crate::id::DEFAULT_HANDLE_MIN_LEN,
            actor: None,
            tour: crate::r#gen::tour::TourSettings::default(),
        }
    }
}

/// Largest ledger blob (ticket file, event, generated file) read into memory, in bytes.
///
/// Real tickets are a few KiB; a blob over this is refused from its object header, before any of it
/// is inflated, with `E-GIT-BLOB-TOO-LARGE` naming the cap.
// frob:ticket 01M7XXCT68PZ5DA86TY2TYMRJR
pub const MAX_BLOB_BYTES: u64 = 8 * 1024 * 1024;

/// An open ledger: a repository plus its configuration.
#[derive(Debug)]
pub struct Ledger {
    pub(crate) repo: Repo,
    pub(crate) cfg: LedgerConfig,
    index_path: PathBuf,
    /// Local private-term rules, loaded on first use; a load failure is kept so writes fail closed.
    redact: std::sync::OnceLock<std::result::Result<RuleSet, RedactError>>,
    /// The command's clock: every event and date this ledger stamps comes from it.
    clock: std::sync::Arc<dyn gob_time::Clock>,
    /// Where tickets and events live in the ledger tree.
    layout: Layout,
    /// Ticket-branch scan of the last commit read, so id lookups cost one tree walk per commit.
    branch_scan: std::sync::Mutex<Option<(String, std::sync::Arc<BranchScan>)>>,
    /// Full index rebuilds this handle has performed (the incremental path does not count).
    rebuilds: std::sync::atomic::AtomicUsize,
    /// Git reads that resolve a revision (tree walks and path reads) this handle has made.
    // frob:ticket 01M4DPJG0W39SCKZE5N807V4XM
    git_reads: std::sync::atomic::AtomicUsize,
    ticket_parses: std::sync::atomic::AtomicUsize,
    /// Which point values a write may enter (`[pm] point_scale`); folding accepts any.
    // frob:ticket 01M4FDAKV07ZFX861ZHJKMRAQ6
    point_scale: crate::model::PointScale,
}

/// What one walk of a ticket-branch commit found: where each ticket file is, by frontmatter ULID.
#[derive(Debug, Default)]
pub(crate) struct BranchScan {
    /// Ticket file path by the ULID its frontmatter names (never by path).
    pub files: std::collections::BTreeMap<TicketId, String>,
    /// Tickets that have an `.events/<ULID>/` directory.
    pub with_events: std::collections::BTreeSet<TicketId>,
    /// Ticket ids claimed by two files: `(id, file kept first, file that also claims it)`.
    // frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
    pub duplicates: Vec<(TicketId, String, String)>,
    /// Markdown files in a ticket position that name no ticket id at all (unreadable as tickets).
    pub unreadable: Vec<String>,
    /// The parsed document of each kept ticket file that parsed, by path, so a bulk read does not parse it again.
    pub parsed: std::collections::BTreeMap<String, Ticket>,
}

/// Most blobs one ticket-branch scan walks before it refuses the branch.
const MAX_BRANCH_FILES: usize = 200_000;

/// Most ticket-file bytes one ticket-branch scan reads before it refuses the branch.
const MAX_BRANCH_BYTES: usize = 256 * 1024 * 1024;

/// Running totals of one branch scan against its caps.
// frob:ticket 01M91A7YPHB3G2393F4XHP8550
pub(crate) struct BranchBudget {
    max_files: usize,
    max_bytes: usize,
    bytes: usize,
}

impl BranchBudget {
    /// The caps of one whole-tree scan.
    pub(crate) const fn scan() -> Self {
        Self::new(MAX_BRANCH_FILES, MAX_BRANCH_BYTES)
    }

    const fn new(max_files: usize, max_bytes: usize) -> Self {
        Self {
            max_files,
            max_bytes,
            bytes: 0,
        }
    }

    /// Refuse a branch that lists more than the file cap.
    pub(crate) fn charge_files(&self, files: usize) -> Result<()> {
        if files > self.max_files {
            return Err(LedgerError::invalid(format!(
                "E-LEDGER-BRANCH-TOO-LARGE: the ticket branch lists {files} files, over the cap of {}",
                self.max_files
            )));
        }
        Ok(())
    }

    /// Add `len` bytes read; refuse once the total passes the byte cap.
    pub(crate) fn charge_bytes(&mut self, len: usize) -> Result<()> {
        self.bytes = self.bytes.saturating_add(len);
        if self.bytes > self.max_bytes {
            return Err(LedgerError::invalid(format!(
                "E-LEDGER-BRANCH-TOO-LARGE: the ticket files read so far pass the cap of {} bytes",
                self.max_bytes
            )));
        }
        Ok(())
    }
}

/// Whether `path` is where a ticket with this id and title is filed: its file name (the directory
/// name for `EPIC.md`) is the title slug, with or without the `-<handle>` suffix.
// frob:ticket 01M91A7YPHB3G2393F4XHP8550
fn is_canonical_path(path: &str, id: TicketId, title: &str) -> bool {
    let short = id.random_part()[..7].to_owned();
    let slug = layout::title_slug(title, &short);
    let name = filed_stem(path);
    name == slug || name == format!("{slug}-{short}")
}

// frob:ticket 01M93KJFD7VSH94YRXAGQPNVZH
/// Whether a read error is about the one file read (not UTF-8, or over the blob cap) and not the repository.
fn is_file_fault(e: &LedgerError) -> bool {
    matches!(
        e,
        LedgerError::Malformed { .. } | LedgerError::Git(gob_git::GitError::BlobTooLarge { .. })
    )
}

// frob:ticket 01M93KJFD7VSH94YRXAGQPNVZH
/// `read` with a fault of the one file turned into `None` and a warning, so a single bad file cannot stop a scan of the rest.
fn skip_bad_file(path: &str, read: Result<Option<String>>) -> Result<Option<String>> {
    match read {
        Err(e) if is_file_fault(&e) => {
            tracing::warn!(%path, error = %e, "skipping an unreadable ticket file");
            Ok(None)
        }
        other => other,
    }
}

/// The name a ticket file is filed under: its file stem, or the directory name for `EPIC.md`.
// frob:ticket 01M91A7YPHB3G2393F4XHP8550
fn filed_stem(path: &str) -> &str {
    let mut parts = path.rsplit('/');
    let file = parts.next().unwrap_or_default();
    if file == layout::EPIC_FILE {
        parts.next().unwrap_or_default()
    } else {
        file.strip_suffix(".md").unwrap_or(file)
    }
}

/// Choose the file that stands for a ticket among `claims` (`(canonical, path)`): the canonical
/// path first, then the smallest path, never input order. Returns it and the others, sorted.
// frob:ticket 01M91A7YPHB3G2393F4XHP8550
fn pick_claimant(claims: &mut [(bool, String)]) -> (String, Vec<String>) {
    claims.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut it = claims.iter().map(|c| c.1.clone());
    let kept = it.next().unwrap_or_default();
    (kept, it.collect())
}

/// How many times [`Ledger::synced`] starts over because another writer moved the index.
const MAX_SYNC_ATTEMPTS: usize = 32;

/// Run `attempt` until it yields a value, at most `limit` times; `None` means "start over".
// frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
fn retry_bounded<T>(limit: usize, mut attempt: impl FnMut() -> Result<Option<T>>) -> Result<T> {
    for n in 0..limit {
        if let Some(done) = attempt()? {
            return Ok(done);
        }
        // Starting over at once re-reads the tree while the writer that moved the index is still
        // writing it; a growing jittered pause lets it finish and de-synchronises the others.
        std::thread::sleep(tip_backoff(u32::try_from(n).unwrap_or(u32::MAX)));
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::WouldBlock,
        format!("the ticket index kept moving under {limit} sync attempts"),
    )
    .into())
}

/// The index synced to one ledger tip, with the facts a writer needs.
pub(crate) struct Synced {
    pub index: Index,
    pub ref_name: String,
    pub tip: Option<Oid>,
    pub tree: Option<Oid>,
    pub key: String,
}

impl Synced {
    /// Whether the shared index still reflects exactly the tip this was synced to.
    ///
    /// A plan is only sound if everything it read came from that tip's contents; it is checked
    /// after planning, so a plan that read through a concurrent index move is replanned.
    pub(crate) fn still_at_tip(&self) -> Result<bool> {
        Ok(self.index.key()?.as_deref() == Some(self.key.as_str()))
    }
}

/// A committed change to one ticket.
#[derive(Debug, Clone)]
pub struct Applied {
    /// The ticket after the change.
    pub ticket: Ticket,
    /// Its handle with `~`.
    pub handle: String,
    /// Ids of the events written (empty when `already`).
    pub events: Vec<EventId>,
    /// True when the request already held and nothing was written.
    pub already: bool,
    /// The ledger commit, when one was made.
    pub commit: Option<Oid>,
    /// Notes the caller must surface, e.g. checkouts the commit could not sync.
    pub warnings: Vec<String>,
}

/// One envelope warning per checkout the ledger commit could not sync, naming its paths and the remedy.
pub(crate) fn unsynced_warnings(unsynced: &[gob_git::UnsyncedCheckout]) -> Vec<String> {
    unsynced
        .iter()
        .map(|u| {
            let paths = u.paths_with_local_edits.join(", ");
            tracing::warn!(checkout = %Shown::of(&u.path), %paths, "checkout left stale by ledger commit");
            format!(
                "checkout {dir} was not synced to the ledger commit: local edits to {paths}; \
                 run `git -C {dir} diff -- {paths}`, then commit it or `git restore --source=HEAD --staged --worktree -- {paths}`",
                dir = Shown::of(&u.path),
            )
        })
        .collect()
}

fn full_ref(name: &str) -> String {
    if name.starts_with("refs/") {
        name.to_owned()
    } else {
        format!("refs/heads/{name}")
    }
}

fn is_rev_error(e: &gob_git::GitError) -> bool {
    matches!(e, gob_git::GitError::Rev { .. })
}

/// How many times a missing ref is re-read before it is believed absent.
const REF_READ_ATTEMPTS: u32 = 6;

/// The growing pause between re-reads of a missing ref; none after the last attempt.
fn pause_after_ref_miss(name: &str, attempt: u32) {
    if attempt + 1 < REF_READ_ATTEMPTS {
        tracing::debug!(ref_name = %name, attempt, "ref unreadable; re-reading in case pack-refs raced");
        std::thread::sleep(std::time::Duration::from_millis(10 << attempt));
    }
}

/// How many times a write re-plans over a moved ledger tip before giving up.
// frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
pub const TIP_RETRIES: u32 = 120;

/// First window of the re-plan pause; it doubles per lost race up to [`TIP_BACKOFF_CAP`].
const TIP_BACKOFF_BASE: std::time::Duration = std::time::Duration::from_millis(5);
/// Largest re-plan pause window, so the whole [`TIP_RETRIES`] budget stays bounded (about half a minute).
const TIP_BACKOFF_CAP: std::time::Duration = std::time::Duration::from_millis(320);

/// The window the pause before re-planning over a moved tip is drawn from: doubling per lost race.
///
/// A plan costs far more than a commit, so with N writers a fixed short pause leaves them
/// re-planning in lockstep and the unlucky one loses every round; a window that doubles spreads
/// them out until the winners drain, whatever N is.
// frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
pub fn tip_backoff_window(attempt: u32) -> std::time::Duration {
    gob_time::backoff_ceiling(TIP_BACKOFF_BASE, TIP_BACKOFF_CAP, attempt)
}

/// The pause before re-planning over a moved tip: half the window fixed plus jitter over the rest,
/// so racing writers do not retry in lockstep and the pause never collapses to zero.
// frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
// frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
pub fn tip_backoff(attempt: u32) -> std::time::Duration {
    gob_time::equal_jitter(tip_backoff_window(attempt), attempt, "tip")
}

/// The error for a write that lost the tip race on every attempt.
// frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
pub fn tip_exhausted(ref_name: String) -> LedgerError {
    LedgerError::Git(gob_git::GitError::CasExhausted {
        ref_name,
        attempts: TIP_RETRIES,
    })
}

impl Ledger {
    /// The local ticket index path; sibling local-only records live beside it.
    pub(crate) fn index_path(&self) -> &std::path::Path {
        &self.index_path
    }

    /// Open the ledger of `repo` under `cfg`, stamping every event from `clock`.
    pub fn open(repo: Repo, cfg: LedgerConfig, clock: std::sync::Arc<dyn gob_time::Clock>) -> Self {
        let index_path = repo.work_dir().map_or_else(
            || repo.git_dir().join("frob").join("tickets.sqlite"),
            |w| w.join(".frob").join("tickets.sqlite"),
        );
        let layout = if cfg.mode == RefMode::Orphan {
            Layout::Branch
        } else {
            Layout::Dir
        };
        tracing::debug!(index = %Shown::of(&index_path), ref_name = %cfg.ref_name, mode = ?cfg.mode, ?layout, "ledger opened");
        Self {
            repo,
            cfg,
            index_path,
            redact: std::sync::OnceLock::new(),
            clock,
            layout,
            branch_scan: std::sync::Mutex::new(None),
            rebuilds: std::sync::atomic::AtomicUsize::new(0),
            git_reads: std::sync::atomic::AtomicUsize::new(0),
            ticket_parses: std::sync::atomic::AtomicUsize::new(0),
            point_scale: crate::model::PointScale::Fibonacci,
        }
    }

    /// Enforce `scale` on the points that create and edit write.
    #[must_use]
    pub fn with_point_scale(self, scale: crate::model::PointScale) -> Self {
        tracing::debug!(%scale, "point scale selected");
        Self {
            point_scale: scale,
            ..self
        }
    }

    /// The point scale writes are checked against.
    pub fn point_scale(&self) -> crate::model::PointScale {
        self.point_scale
    }

    /// Read and write the ledger in `layout` (the ticket-branch layout needs a ref holding that branch).
    #[must_use]
    pub fn with_layout(self, layout: Layout) -> Self {
        tracing::debug!(?layout, "ledger layout selected");
        Self { layout, ..self }
    }

    /// The layout this ledger reads and writes.
    pub fn layout(&self) -> Layout {
        self.layout
    }

    /// Prefix that turns a path relative to the ledger tree into a repository path.
    pub fn tree_prefix(&self) -> String {
        match self.layout {
            Layout::Dir => format!("{}/", self.cfg.dir),
            Layout::Branch => String::new(),
        }
    }

    /// The clock this ledger stamps with; the one a command reads its dates from.
    pub fn clock(&self) -> &std::sync::Arc<dyn gob_time::Clock> {
        &self.clock
    }

    /// The current instant of the ledger's clock.
    pub(crate) fn now(&self) -> gob_time::Stamp {
        self.clock.now()
    }

    /// Replace the local private-term rules (tests and callers that load rules themselves).
    #[must_use]
    pub fn with_redaction(self, rules: RuleSet) -> Self {
        let cell = std::sync::OnceLock::new();
        cell.set(Ok(rules)).ok();
        Self {
            redact: cell,
            ..self
        }
    }

    /// The local private-term rules (user file plus git-common-dir file), loaded once.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Invalid`] when a local privacy file is unreadable or malformed: writes refuse
    /// rather than run unprotected.
    pub fn redaction(&self) -> Result<&RuleSet> {
        self.redact
            .get_or_init(|| RuleSet::load_local(self.repo.common_dir()))
            .as_ref()
            .map_err(|e| LedgerError::invalid(e.to_string()))
    }

    /// Refuse `text` that matches a private-term rule, naming the rule label and a pattern hash, never the term.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Redacted`], or [`LedgerError::Invalid`] when the local rules cannot be loaded.
    pub fn refuse_private(&self, text: &str) -> Result<()> {
        let rules = self.redaction()?;
        if let Some(hit) = rules.first_private_hit(text) {
            tracing::warn!(rule = %hit, "write refused: text matches a private-term rule");
            return Err(LedgerError::Redacted {
                label: hit.label,
                hash: hit.hash,
            });
        }
        Ok(())
    }

    /// The underlying repository.
    pub fn repo(&self) -> &Repo {
        &self.repo
    }

    /// The configuration in force.
    pub fn config(&self) -> &LedgerConfig {
        &self.cfg
    }

    /// The actor recorded on events: `[tickets] actor`, else git `user.name`.
    ///
    /// # Errors
    ///
    /// [`gob_git::GitError::NoIdentity`] when neither is set.
    pub fn actor(&self) -> Result<String> {
        if let Some(a) = self.cfg.actor.as_ref().filter(|a| !a.is_empty()) {
            return Ok(a.clone());
        }
        self.repo
            .config_user()
            .map(|(name, _)| name)
            .ok_or_else(|| gob_git::GitError::NoIdentity.into())
    }

    /// The full name of the ref ledger commits advance.
    ///
    /// In a repository with no commits yet the checked-out branch is used
    /// when the configured ref does not exist, so a fresh `git init` works.
    ///
    /// # Errors
    ///
    /// [`LedgerError::RefMissing`] or a git error. A detached HEAD in branch mode reads the configured
    /// ticket ref; only writes ([`Ledger::ledger_write_ref`]) refuse it.
    pub fn ledger_ref(&self) -> Result<String> {
        // frob:ticket 01M4GSTXC34Q811RXW8SH36RMT
        match self.ledger_write_ref() {
            Err(LedgerError::Detached) => self.detached_read_ref(),
            other => other,
        }
    }

    /// The `origin` remote-tracking twin of the configured ticket ref, when that ref exists.
    // frob:ticket 01M7AV6DFBVMPWMR9KED4YR4SJ
    pub(crate) fn remote_ledger_ref(&self) -> Option<String> {
        // The ledger's own ref: orphan mode keeps it on `tickets.branch`, not on `tickets.ref`.
        let name = self.ledger_ref().ok()?;
        let short = name.strip_prefix("refs/heads/").unwrap_or(&name);
        let remote = format!("refs/remotes/origin/{short}");
        self.repo.rev_parse(&remote).is_ok().then_some(remote)
    }

    /// Whether `name` resolves, re-reading a few times so a concurrent `git pack-refs` cannot fake a miss.
    ///
    /// `pack-refs` writes `packed-refs` then deletes the loose ref; a reader that saw the loose ref
    /// gone but a stale packed snapshot sees the ref absent for an instant.
    // frob:ticket 01M7C1S13G3QCMFRW8V7HZCE06
    fn ref_resolves(&self, name: &str) -> bool {
        for attempt in 0..REF_READ_ATTEMPTS {
            if self.repo.rev_parse(name).is_ok() {
                return true;
            }
            pause_after_ref_miss(name, attempt);
        }
        false
    }

    // frob:ticket 01M4GSTXC34Q811RXW8SH36RMT
    /// The configured ticket ref (or its `origin` remote-tracking twin) a detached HEAD reads from.
    fn detached_read_ref(&self) -> Result<String> {
        let name = full_ref(&self.cfg.ref_name);
        let short = name.strip_prefix("refs/heads/").unwrap_or(&name);
        let remote = format!("refs/remotes/origin/{short}");
        for candidate in [name.clone(), remote] {
            if self.ref_resolves(&candidate) {
                tracing::info!(ledger_ref = %candidate, "detached HEAD: reading the ledger from the configured ref");
                return Ok(candidate);
            }
        }
        Err(LedgerError::RefMissing { ref_name: name })
    }

    // frob:ticket 01M4GSTXC34Q811RXW8SH36RMT
    /// The ref a ledger write advances; unlike [`Ledger::ledger_ref`] it refuses a detached HEAD in branch mode.
    ///
    /// # Errors
    ///
    /// As [`Ledger::ledger_ref`], with [`LedgerError::Detached`] for a detached HEAD in `branch` mode.
    pub fn ledger_write_ref(&self) -> Result<String> {
        match self.cfg.mode {
            RefMode::Branch => {
                let branch = self.repo.current_branch()?.ok_or(LedgerError::Detached)?;
                Ok(format!("refs/heads/{branch}"))
            }
            RefMode::Orphan => {
                let name = full_ref(&self.cfg.branch);
                if self.ref_resolves(&name) {
                    return Ok(name);
                }
                Err(LedgerError::RefMissing { ref_name: name })
            }
            RefMode::Trunk => {
                let name = full_ref(&self.cfg.ref_name);
                if self.ref_resolves(&name) {
                    return Ok(name);
                }
                let head = self.repo.head()?;
                match (head.oid, head.branch) {
                    (None, Some(branch)) => {
                        tracing::info!(configured = %name, using = %branch, "ledger ref missing in an empty repository; using the checked-out branch");
                        Ok(format!("refs/heads/{branch}"))
                    }
                    _ => Err(LedgerError::RefMissing { ref_name: name }),
                }
            }
        }
    }

    /// The commit `ref_name` points at, or `None` once it has stayed unreadable for every re-read.
    ///
    /// A miss is re-read a few times: a concurrent `git pack-refs` writes `packed-refs` then deletes
    /// the loose ref, so a reader can see an existing ref absent for an instant, and believing that
    /// miss makes the whole ledger look empty (every ticket "not found").
    // frob:ticket 01M8ZTJFPYAPBMT6536SGR8MGJ
    pub(crate) fn tip_of(&self, ref_name: &str) -> Result<Option<Oid>> {
        for attempt in 0..REF_READ_ATTEMPTS {
            match self.repo.rev_parse(ref_name) {
                Ok(oid) => return Ok(Some(oid)),
                Err(e) if is_rev_error(&e) => pause_after_ref_miss(ref_name, attempt),
                Err(e) => return Err(e.into()),
            }
        }
        Ok(None)
    }

    /// The tree of the tickets directory at `tip`, if it exists.
    pub(crate) fn tickets_tree(&self, tip: Option<Oid>) -> Result<Option<Oid>> {
        let Some(tip) = tip else { return Ok(None) };
        let spec = match self.layout {
            Layout::Dir => format!("{tip}:{}", self.cfg.dir),
            Layout::Branch => format!("{tip}^{{tree}}"),
        };
        match self.repo.rev_parse(&spec) {
            Ok(oid) => Ok(Some(oid)),
            Err(e) if is_rev_error(&e) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn key_of(&self, tree: Option<Oid>) -> String {
        format!(
            "{}|{}",
            tree.map_or_else(|| "empty".to_owned(), |t| t.to_string()),
            self.cfg.handle_min_len
        )
    }

    /// Blobs below the tree named by `spec` (`<oid>`, `<oid>:<path>`) as `(path relative to it, blob id)`, from one tree walk.
    pub(crate) fn list_blobs(&self, spec: &str) -> Result<Vec<(String, Oid)>> {
        self.count_git_read();
        match self.repo.blobs_at(spec) {
            Ok(blobs) => Ok(blobs),
            Err(e) if is_rev_error(&e) => Ok(Vec::new()),
            Err(e) => Err(e.into()),
        }
    }

    /// Paths below the tree named by `spec` (`<oid>`, `<oid>:<path>`), relative to it.
    pub(crate) fn list_files(&self, spec: &str) -> Result<Vec<String>> {
        Ok(self
            .list_blobs(spec)?
            .into_iter()
            .map(|(path, _)| path)
            .collect())
    }

    /// The bytes of the blob `oid`, refused when over [`MAX_BLOB_BYTES`].
    pub(crate) fn blob_bytes(&self, oid: &Oid) -> Result<Vec<u8>> {
        Ok(self.repo.read_blob_capped(oid, MAX_BLOB_BYTES)?)
    }

    /// UTF-8 text of the blob `oid`, which was listed as `path` (named in the error only).
    pub(crate) fn text_of(&self, path: &str, oid: &Oid) -> Result<String> {
        String::from_utf8(
            self.repo
                .read_blob_capped(oid, crate::ledger::MAX_BLOB_BYTES)?,
        )
        .map_err(|_| LedgerError::malformed(path, "not valid UTF-8"))
    }

    fn blob(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>> {
        self.count_git_read();
        Ok(self
            .repo
            .read_blob_at_capped(rev, path, crate::ledger::MAX_BLOB_BYTES)?)
    }

    pub(crate) fn text(&self, rev: &str, path: &str) -> Result<Option<String>> {
        self.blob(rev, path)?
            .map(|b| {
                String::from_utf8(b).map_err(|_| LedgerError::malformed(path, "not valid UTF-8"))
            })
            .transpose()
    }

    /// Read ticket `id` at commit `tip` (the document, not the fold).
    ///
    /// # Errors
    ///
    /// Git read failures or a malformed document.
    pub fn read_ticket_at(&self, tip: &str, id: TicketId) -> Result<Option<Ticket>> {
        let Some(path) = self.ticket_file_at(tip, id, None)? else {
            return Ok(None);
        };
        self.text(tip, &path)?
            .map(|t| doc::parse(&path, &t))
            .transpose()
    }

    /// Repository path of the file of ticket `id` at `tip`, if it exists there.
    ///
    /// The legacy layout derives it from the id. The ticket-branch layout never trusts a path
    /// as identity: it tries `hint` (the computed path) and falls back to the ULID in each
    /// candidate file's frontmatter.
    pub(crate) fn ticket_file_at(
        &self,
        tip: &str,
        id: TicketId,
        hint: Option<&str>,
    ) -> Result<Option<String>> {
        if self.layout == Layout::Dir {
            return Ok(Some(format!("{}/{id}/ticket.md", self.cfg.dir)));
        }
        if let Some(h) = hint
            && self
                .text(tip, h)?
                .is_some_and(|t| layout::peek_ticket_id(&t) == Some(id))
        {
            return Ok(Some(h.to_owned()));
        }
        let path = self.branch_scan_at(tip)?.files.get(&id).cloned();
        if let Some(p) = &path {
            tracing::debug!(ticket = %id, path = %p, "ticket file located by frontmatter id");
        }
        Ok(path)
    }

    /// Walk the ticket-branch commit `tip` once: every ticket file by its frontmatter ULID and every
    /// `.events/<ULID>/` directory (cached for the last full-hash commit, which cannot change).
    // frob:ticket 01M93KJFD7VSH94YRXAGQPNVZH
    // frob:ticket 01M9QH9NG67GDG7N47D8X8ABV2
    pub(crate) fn branch_scan_at(&self, tip: &str) -> Result<std::sync::Arc<BranchScan>> {
        let cacheable = tip.len() == 40 && tip.bytes().all(|b| b.is_ascii_hexdigit());
        if cacheable
            && let Ok(guard) = self.branch_scan.lock()
            && let Some((at, scan)) = guard.as_ref()
            && at == tip
        {
            return Ok(scan.clone());
        }
        let mut scan = BranchScan::default();
        let mut budget = BranchBudget::new(MAX_BRANCH_FILES, MAX_BRANCH_BYTES);
        let mut claims: std::collections::BTreeMap<TicketId, Vec<(bool, String)>> =
            std::collections::BTreeMap::new();
        let blobs = self.list_blobs(tip)?;
        budget.charge_files(blobs.len())?;
        for (path, oid) in blobs {
            if let Some(rest) = path.strip_prefix(&format!("{}/", layout::EVENTS_DIR)) {
                if let Some(id) = rest.split('/').next().and_then(|s| s.parse().ok()) {
                    scan.with_events.insert(id);
                }
                continue;
            }
            if !layout::is_branch_ticket_candidate(&path) {
                continue;
            }
            let Some(text) = skip_bad_file(&path, self.text_of(&path, &oid).map(Some))? else {
                scan.unreadable.push(path);
                continue;
            };
            budget.charge_bytes(text.len())?;
            self.count_ticket_parse();
            let parsed = doc::parse(&path, &text).ok();
            let canonical = parsed
                .as_ref()
                .is_some_and(|t| is_canonical_path(&path, t.front.id, &t.front.title));
            let Some(id) = parsed
                .as_ref()
                .map(|t| t.front.id)
                .or_else(|| layout::peek_ticket_id(&text))
            else {
                tracing::debug!(%path, "markdown file without a ticket id ignored");
                scan.unreadable.push(path);
                continue;
            };
            if let Some(t) = parsed {
                scan.parsed.insert(path.clone(), t);
            }
            claims.entry(id).or_default().push((canonical, path));
        }
        for (id, mut paths) in claims {
            let (kept, others) = pick_claimant(&mut paths);
            for other in others {
                tracing::warn!(ticket = %id, kept = %kept, other = %other, "two files claim one ticket id");
                scan.duplicates.push((id, kept.clone(), other));
            }
            scan.files.insert(id, kept);
        }
        // Only the kept claimant of each id is ever read back as that ticket.
        let kept: std::collections::BTreeSet<&String> = scan.files.values().collect();
        scan.parsed.retain(|path, _| kept.contains(path));
        let scan = std::sync::Arc::new(scan);
        if cacheable && let Ok(mut guard) = self.branch_scan.lock() {
            *guard = Some((tip.to_owned(), scan.clone()));
        }
        Ok(scan)
    }

    /// Path of the file and of the events directory a write for `ticket` touches.
    ///
    /// A new ticket on the ticket branch goes to its computed path (`-<handle>` appended when
    /// another ticket already holds it); an existing one is rewritten where it is, because
    /// files move only in reindex commits (`tickets.md` 11.2).
    pub(crate) fn write_paths(
        &self,
        index: &Index,
        tip: Option<Oid>,
        ticket: &Ticket,
        creating: bool,
    ) -> Result<(String, String)> {
        let id = ticket.front.id;
        if self.layout == Layout::Dir {
            let dir = &self.cfg.dir;
            return Ok((
                format!("{dir}/{id}/ticket.md"),
                format!("{dir}/{id}/events"),
            ));
        }
        let events_dir = layout::branch_events_dir(id);
        let tip_hex = tip.map(|t| t.to_string());
        let short = id.random_part()[..7].to_owned();
        let top = Self::top_epic_slug(index, ticket.front.parent)?;
        let slug = layout::title_slug(&ticket.front.title, &short);
        let mut path = layout::branch_ticket_path(ticket.front.ty, &slug, top.as_deref());
        if let Some(hex) = &tip_hex {
            if !creating && let Some(at) = self.ticket_file_at(hex, id, Some(&path))? {
                return Ok((at, events_dir));
            }
            if self.text(hex, &path)?.is_some() {
                tracing::warn!(ticket = %id, %path, "slug taken in this directory; appending the handle");
                path = layout::branch_ticket_path(
                    ticket.front.ty,
                    &format!("{slug}-{short}"),
                    top.as_deref(),
                );
            }
        }
        Ok((path, events_dir))
    }

    /// Directory slug of the outermost epic among the ancestors starting at `parent`.
    fn top_epic_slug(index: &Index, parent: Option<TicketId>) -> Result<Option<String>> {
        let mut top: Option<Ticket> = None;
        let mut cur = parent;
        for _ in 0..64 {
            let Some(id) = cur else { break };
            let Some(t) = index.get(id)? else { break };
            cur = t.front.parent;
            if t.front.ty == crate::model::TicketType::Epic {
                top = Some(t);
            }
        }
        Ok(top.map(|t| {
            let short = t.front.id.random_part()[..7].to_owned();
            layout::title_slug(&t.front.title, &short)
        }))
    }

    /// Read every event of ticket `id` at commit `tip`, in fold order.
    ///
    /// # Errors
    ///
    /// Git read failures or a malformed event file.
    pub fn read_events_at(&self, tip: &str, id: TicketId) -> Result<Vec<Event>> {
        let dir = match self.layout {
            Layout::Dir => format!("{}/{id}/events", self.cfg.dir),
            Layout::Branch => layout::branch_events_dir(id),
        };
        let mut events = Vec::new();
        for (name, oid) in self.list_blobs(&format!("{tip}:{dir}"))? {
            let Some(stem) = name.strip_suffix(".toml") else {
                continue;
            };
            let Ok(eid) = stem.parse::<EventId>() else {
                tracing::warn!(ticket = %id, file = %name, "ignoring non-ULID file in events/");
                continue;
            };
            let text = self.text_of(&format!("{dir}/{name}"), &oid)?;
            events.push(Event::parse(eid, &text)?);
        }
        crate::event::sort_events(&mut events);
        Ok(events)
    }

    /// Read the events of every ticket in `ids` at commit `tip` with one walk of the tree.
    ///
    /// Tickets without event files map to an empty list; events are in fold order. An event file
    /// that does not parse is skipped with a warning naming its path, so one bad file does not
    /// hide the events of any ticket; [`Self::read_events_report_at`] returns those files too.
    ///
    /// # Errors
    ///
    /// Git read failures.
    // frob:ticket 01M4BH8WMBDTAT4R0ST9VT321D
    // frob:ticket 01M92B47A6WAQYJRJ2V6R7TMMT
    pub fn read_events_many_at(
        &self,
        tip: &str,
        ids: &BTreeSet<TicketId>,
    ) -> Result<BTreeMap<TicketId, Vec<Event>>> {
        Ok(self.read_events_report_at(tip, ids)?.events)
    }

    /// [`Self::read_events_many_at`] that also returns the event files it skipped, with their paths.
    ///
    /// # Errors
    ///
    /// Git read failures of the walk or of the blobs themselves, not of one file's contents.
    // frob:ticket 01M92B47A6WAQYJRJ2V6R7TMMT
    // frob:ticket 01M92MKR9T0YTRV2V82BJ1A4H0
    pub fn read_events_report_at(&self, tip: &str, ids: &BTreeSet<TicketId>) -> Result<EventReads> {
        let spec = match self.layout {
            Layout::Dir => format!("{tip}:{}", self.cfg.dir),
            Layout::Branch => format!("{tip}^{{tree}}"),
        };
        let mut out = EventReads {
            events: ids.iter().map(|id| (*id, Vec::new())).collect(),
            bad: Vec::new(),
        };
        // Select the wanted event files from the one walk, then inflate them in one batch.
        let mut picked: Vec<(TicketId, EventId, String, Oid)> = Vec::new();
        for (path, oid) in self.list_blobs(&spec)? {
            let Some((id, name)) = self.event_path_parts(&path) else {
                continue;
            };
            if !out.events.contains_key(&id) {
                continue;
            }
            let Some(stem) = name.strip_suffix(".toml") else {
                continue;
            };
            let Ok(eid) = stem.parse::<EventId>() else {
                tracing::warn!(ticket = %id, file = %name, "ignoring non-ULID file in events/");
                continue;
            };
            picked.push((id, eid, path, oid));
        }
        let oids: Vec<Oid> = picked.iter().map(|(_, _, _, oid)| *oid).collect();
        let files = picked.len();
        let blobs = self.read_event_blobs(&oids)?;
        Self::fold_event_blobs(&mut out, picked, blobs);
        for events in out.events.values_mut() {
            crate::event::sort_events(events);
        }
        tracing::debug!(
            tickets = ids.len(),
            files,
            bad = out.bad.len(),
            "events walked once"
        );
        Ok(out)
    }

    /// Every blob of `oids` in order; one over [`MAX_BLOB_BYTES`] is `Err` with the reason while the
    /// rest still load, so a single oversized event file cannot fail the whole batch.
    ///
    /// # Errors
    ///
    /// Git read failures other than a single blob being over the per-blob cap.
    // frob:ticket 01M92MKR9T0YTRV2V82BJ1A4H0
    pub(crate) fn read_event_blobs(
        &self,
        oids: &[Oid],
    ) -> Result<Vec<std::result::Result<Vec<u8>, String>>> {
        let mut skipped: BTreeMap<String, String> = BTreeMap::new();
        loop {
            let live: Vec<Oid> = oids
                .iter()
                .filter(|oid| !skipped.contains_key(&oid.to_string()))
                .copied()
                .collect();
            match self.repo.read_blobs_capped(&live, MAX_BLOB_BYTES) {
                Ok(blobs) => {
                    let mut loaded = blobs.into_iter();
                    return Ok(oids
                        .iter()
                        .map(|oid| match skipped.get(&oid.to_string()) {
                            Some(why) => Err(why.clone()),
                            None => Ok(loaded.next().unwrap_or_default()),
                        })
                        .collect());
                }
                Err(e @ gob_git::GitError::BlobTooLarge { cap, .. }) if cap == MAX_BLOB_BYTES => {
                    let gob_git::GitError::BlobTooLarge { oid, .. } = &e else {
                        return Err(e.into());
                    };
                    if skipped.insert(oid.clone(), e.to_string()).is_some() {
                        return Err(e.into());
                    }
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Parse the loaded `blobs` of `picked` into `out`, recording an oversized or malformed file as bad.
    // frob:ticket 01M92MKR9T0YTRV2V82BJ1A4H0
    fn fold_event_blobs(
        out: &mut EventReads,
        picked: Vec<(TicketId, EventId, String, Oid)>,
        blobs: Vec<std::result::Result<Vec<u8>, String>>,
    ) {
        let mut owners: Vec<(TicketId, String, Option<String>)> = Vec::new();
        let mut items = Vec::new();
        for ((ticket, eid, path, _), blob) in picked.into_iter().zip(blobs) {
            match blob {
                Ok(bytes) => {
                    items.push((eid, path.clone(), bytes));
                    owners.push((ticket, path, None));
                }
                Err(why) => owners.push((ticket, path, Some(why))),
            }
        }
        let mut parsed = parse_events_each(items).into_iter();
        for (ticket, path, refused) in owners {
            let result = match refused {
                Some(why) => Err(why),
                None => match parsed.next() {
                    Some(done) => done.map_err(|e| e.to_string()),
                    None => Err("event file was not parsed".to_owned()),
                },
            };
            match result {
                Ok(event) => {
                    if let Some(events) = out.events.get_mut(&ticket) {
                        events.push(event);
                    }
                }
                Err(message) => {
                    tracing::warn!(%ticket, %path, error = %message, "skipping an unreadable event file");
                    out.bad.push(BadEvent {
                        ticket,
                        path,
                        message,
                    });
                }
            }
        }
    }

    /// Read the ticket document of every ticket in `ids` at commit `tip` with one walk of the tree.
    ///
    /// A ticket without a file maps to `None`; a document that does not parse maps to its error,
    /// so one bad card does not hide the rest.
    ///
    /// # Errors
    ///
    /// Git read failures of the walk itself.
    // frob:ticket 01M4DPJG0W39SCKZE5N807V4XM
    // frob:ticket 01M9QH9NG67GDG7N47D8X8ABV2
    pub fn read_tickets_many_at(
        &self,
        tip: &str,
        ids: &[TicketId],
    ) -> Result<BTreeMap<TicketId, Result<Option<Ticket>>>> {
        let (spec, mut wanted): (String, BTreeMap<String, TicketId>) = match self.layout {
            Layout::Dir => (
                format!("{tip}:{}", self.cfg.dir),
                ids.iter()
                    .map(|id| (format!("{id}/ticket.md"), *id))
                    .collect(),
            ),
            Layout::Branch => {
                let scan = self.branch_scan_at(tip)?;
                (
                    format!("{tip}^{{tree}}"),
                    ids.iter()
                        .filter_map(|id| scan.files.get(id).map(|p| (p.clone(), *id)))
                        .collect(),
                )
            }
        };
        let mut out: BTreeMap<TicketId, Result<Option<Ticket>>> =
            ids.iter().map(|id| (*id, Ok(None))).collect();
        // The branch scan already parsed every readable card; reuse it instead of parsing again.
        if self.layout == Layout::Branch {
            let scan = self.branch_scan_at(tip)?;
            wanted.retain(|path, id| {
                let Some(t) = scan.parsed.get(path) else {
                    return true;
                };
                out.insert(*id, Ok(Some(t.clone())));
                false
            });
            if wanted.is_empty() {
                tracing::debug!(tickets = ids.len(), "ticket documents taken from the scan");
                return Ok(out);
            }
        }
        for (path, oid) in self.list_blobs(&spec)? {
            let Some(id) = wanted.remove(&path) else {
                continue;
            };
            self.count_ticket_parse();
            let parsed = self
                .text_of(&path, &oid)
                .and_then(|t| doc::parse(&path, &t))
                .map(Some);
            out.insert(id, parsed);
        }
        tracing::debug!(tickets = ids.len(), "ticket documents walked once");
        Ok(out)
    }

    /// Split a path listed under the ticket root into (ticket, event file name), if it is an event file.
    pub(crate) fn event_path_parts<'a>(&self, path: &'a str) -> Option<(TicketId, &'a str)> {
        let mut parts = path.split('/');
        match self.layout {
            Layout::Dir => {
                let id = parts.next()?.parse().ok()?;
                (parts.next()? == "events").then_some(())?;
                let name = parts.next()?;
                parts.next().is_none().then_some((id, name))
            }
            Layout::Branch => {
                (parts.next()? == layout::EVENTS_DIR).then_some(())?;
                let id = parts.next()?.parse().ok()?;
                let name = parts.next()?;
                parts.next().is_none().then_some((id, name))
            }
        }
    }

    /// Ids of every ticket at commit `tip`: ticket directories in the legacy layout, ticket files
    /// named by their frontmatter ULID (wherever they sit) on the ticket branch.
    ///
    /// # Errors
    ///
    /// Git read failures.
    pub fn ticket_ids_at(&self, tip: &str) -> Result<Vec<TicketId>> {
        if self.layout == Layout::Branch {
            // BTreeMap keys are already sorted ULIDs.
            return Ok(self.branch_scan_at(tip)?.files.keys().copied().collect());
        }
        let mut ids: Vec<TicketId> = self
            .list_files(&format!("{tip}:{}", self.cfg.dir))?
            .iter()
            .filter_map(|p| p.strip_suffix("/ticket.md"))
            .filter_map(|p| p.parse().ok())
            .collect();
        ids.sort();
        Ok(ids)
    }

    /// Whether the file of ticket `id` exists on `rev` (a ref or commit), found by id in either layout.
    ///
    /// # Errors
    ///
    /// Git failures other than an unresolvable `rev` (which reads as absent).
    pub fn ticket_exists_at(&self, rev: &str, id: &str) -> Result<bool> {
        if self.layout == Layout::Branch {
            let Ok(id) = id.parse::<TicketId>() else {
                return Ok(false);
            };
            let tip = match self.repo.rev_parse(rev) {
                Ok(oid) => oid.to_string(),
                Err(e) if is_rev_error(&e) => return Ok(false),
                Err(e) => return Err(e.into()),
            };
            return Ok(self.ticket_file_at(&tip, id, None)?.is_some());
        }
        let path = format!("{}/{id}/ticket.md", self.cfg.dir);
        match self
            .repo
            .read_blob_at_capped(rev, &path, crate::ledger::MAX_BLOB_BYTES)
        {
            Ok(b) => Ok(b.is_some()),
            Err(e) if is_rev_error(&e) => Ok(false),
            Err(e) => Err(e.into()),
        }
    }

    /// Open the index and bring it up to date with the ledger ref.
    ///
    /// A stale key is first repaired incrementally from the tree diff between the tree the index
    /// reflects and the current one; only an unusable key falls back to a full rebuild.
    pub(crate) fn synced(&self) -> Result<Synced> {
        // frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
        // The index file is shared by every handle: a repair that finds the index moved under it
        // (another writer advanced it) starts over instead of overwriting the newer contents, but
        // only a bounded number of times: endless writers surface as an error, not a spin.
        retry_bounded(MAX_SYNC_ATTEMPTS, || self.synced_once())
    }

    /// One attempt of [`Self::synced`]; `None` when the index moved under the rebuild and the caller should start over.
    fn synced_once(&self) -> Result<Option<Synced>> {
        let ref_name = self.ledger_ref()?;
        let tip = self.tip_of(&ref_name)?;
        let tree = self.tickets_tree(tip)?;
        let key = self.key_of(tree);
        let mut index = Index::open(&self.index_path)?;
        let stored = index.key()?;
        if stored.as_deref() != Some(key.as_str())
            && !self.sync_incrementally(&mut index, stored.as_deref(), tree, &key)?
        {
            // The key is read BEFORE the slow tree read, so a writer that advances the index
            // meanwhile makes the rebuild below refuse rather than regress it.
            let seen = index.key()?;
            let tickets = match tree {
                Some(t) => self.read_all_tickets(&t.to_string())?,
                None => Vec::new(),
            };
            self.rebuilds
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let rebuilt = index.rebuild_if(
                Some(seen.as_deref()),
                &key,
                &tickets,
                self.cfg.handle_min_len,
            )?;
            if !rebuilt {
                return Ok(None);
            }
        }
        Ok(Some(Synced {
            index,
            ref_name,
            tip,
            tree,
            key,
        }))
    }

    /// Count one ticket document parse by a scan or bulk read.
    fn count_ticket_parse(&self) {
        self.ticket_parses
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// How many ticket documents the branch scan and bulk reads of this handle have parsed (tests and diagnostics).
    // frob:ticket 01M9QH9NG67GDG7N47D8X8ABV2
    pub fn ticket_parses(&self) -> usize {
        self.ticket_parses
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Count one git read that resolves a revision.
    pub(crate) fn count_git_read(&self) {
        self.git_reads
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// How many revision-resolving git reads (tree walks, path reads) this handle has made (tests and diagnostics).
    pub fn git_reads(&self) -> usize {
        self.git_reads.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// How many full index rebuilds this handle has done (tests and diagnostics).
    pub fn index_rebuilds(&self) -> usize {
        self.rebuilds.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// The tree id and handle length a stored index key names, or `None` when it is not one of ours.
    fn parse_key(stored: &str) -> Option<(Oid, usize)> {
        let (tree, min_len) = stored.split_once('|')?;
        let tree = if tree == "empty" { EMPTY_TREE } else { tree };
        Some((tree.parse().ok()?, min_len.parse().ok()?))
    }

    /// Whether `path` (relative to the tickets tree) is a file the index reads as a ticket.
    fn is_ticket_path(&self, path: &str) -> bool {
        match self.layout {
            Layout::Dir => path
                .strip_suffix("/ticket.md")
                .is_some_and(|id| id.parse::<TicketId>().is_ok()),
            Layout::Branch => layout::is_branch_ticket_candidate(path),
        }
    }

    /// Bring `index` from the tree its key names to `tree` by upserting and deleting only the
    /// tickets whose files changed; `false` means the caller must rebuild in full.
    ///
    /// The result equals a full rebuild: a changed file first drops the ticket its old blob
    /// indexed, then the new blob (if it parses) is upserted, and a file that would make two
    /// files claim one id is refused so the rebuild decides.
    // frob:ticket 01M93KJFD7VSH94YRXAGQPNVZH
    fn sync_incrementally(
        &self,
        index: &mut Index,
        stored: Option<&str>,
        tree: Option<Oid>,
        key: &str,
    ) -> Result<bool> {
        let Some(stored) = stored else {
            return Ok(false);
        };
        let Some((old, min_len)) = Self::parse_key(stored) else {
            tracing::debug!(stored, "index key unreadable; full rebuild");
            return Ok(false);
        };
        if min_len != self.cfg.handle_min_len {
            tracing::debug!(min_len, "handle length changed; full rebuild");
            return Ok(false);
        }
        let empty: Oid = EMPTY_TREE
            .parse()
            .unwrap_or_else(|e| unreachable!("constant is a valid object id: {e}"));
        let new = tree.unwrap_or(empty);
        let changes = match self.repo.diff_names(&TreeRef::Oid(old), &TreeRef::Oid(new)) {
            Ok(c) => c,
            Err(e) => {
                tracing::info!(error = %e, "previous index tree unreadable; full rebuild");
                return Ok(false);
            }
        };
        let (old_hex, new_hex) = (old.to_string(), new.to_string());
        let mut removed: Vec<TicketId> = Vec::new();
        let mut upserts: Vec<Ticket> = Vec::new();
        for change in changes.iter().filter(|c| self.is_ticket_path(&c.path)) {
            if change.kind != ChangeKind::Added
                && let Some(text) = skip_bad_file(&change.path, self.text(&old_hex, &change.path))?
                && let Ok(t) = doc::parse(&change.path, &text)
            {
                removed.push(t.front.id);
            }
            if change.kind != ChangeKind::Deleted
                && let Some(text) = skip_bad_file(&change.path, self.text(&new_hex, &change.path))?
            {
                match doc::parse(&change.path, &text) {
                    Ok(t) => upserts.push(t),
                    Err(e) => {
                        tracing::warn!(error = %e, "skipping unreadable ticket while indexing");
                    }
                }
            }
        }
        let done = index.patch(stored, key, &removed, &upserts, self.cfg.handle_min_len)?;
        tracing::debug!(
            changed = changes.len(),
            removed = removed.len(),
            upserted = upserts.len(),
            done,
            "index synced by tree diff"
        );
        Ok(done)
    }

    // frob:ticket 01M93KJFD7VSH94YRXAGQPNVZH
    fn read_all_tickets(&self, tree: &str) -> Result<Vec<Ticket>> {
        let mut out = Vec::new();
        for (path, oid) in self.list_blobs(tree)? {
            if !self.is_ticket_path(&path) {
                continue;
            }
            let Some(text) = skip_bad_file(&path, self.text_of(&path, &oid).map(Some))? else {
                continue;
            };
            match doc::parse(&path, &text) {
                Ok(t) => out.push(t),
                Err(e) => tracing::warn!(error = %e, "skipping unreadable ticket while indexing"),
            }
        }
        out.sort_by_key(|t| t.front.id);
        Ok(out)
    }

    /// Handle (with `~`) of `id` among the indexed tickets plus `id` itself.
    pub(crate) fn handle_among(&self, index: &Index, id: TicketId) -> Result<String> {
        let mut ids = index.all_ids()?;
        if !ids.contains(&id) {
            ids.push(id);
        }
        let handles = compute_handles(&ids, self.cfg.handle_min_len);
        let pos = ids.iter().position(|i| *i == id).unwrap_or(0);
        Ok(display_handle(&handles[pos]))
    }

    /// Append `new` events to ticket `id` and commit the result on the ledger ref.
    ///
    /// The frontmatter is re-folded from every event (existing plus new), so
    /// the commit always satisfies `fold == frontmatter`.
    ///
    /// The commit only lands on the tip the fold was built from: when another writer moved the
    /// ref meanwhile, the events are re-folded over the new tip and tried again, so a concurrent
    /// writer's events and the rendered ticket file are never overwritten with a stale fold.
    // frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
    pub(crate) fn commit_events(&self, verb: &str, id: TicketId, new: &[Event]) -> Result<Applied> {
        // frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
        let _gate = crate::write_gate::WriteGate::enter(self.index_path());
        for attempt in 0..TIP_RETRIES {
            match self.commit_events_at(verb, id, new, None) {
                Err(LedgerError::Git(gob_git::GitError::TipMoved { .. })) => {
                    tracing::debug!(ticket = %id, attempt, "ledger tip moved; re-folding");
                    std::thread::sleep(tip_backoff(attempt));
                }
                other => return other,
            }
        }
        Err(tip_exhausted(self.ledger_ref().unwrap_or_default()))
    }

    /// [`Self::commit_events`] against one tip: `planned_on` is the tip (`Some(None)` = no commits yet) the
    /// caller planned `new` from, or `None` to plan on whatever tip is read here.
    ///
    /// # Errors
    /// [`gob_git::GitError::TipMoved`] when the ref is not at `planned_on` (or moved before the commit).
    // frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
    #[expect(
        clippy::option_option,
        reason = "`planned_on` is None (no check), Some(None) (the ref was absent) or Some(Some(tip))"
    )]
    pub(crate) fn commit_events_at(
        &self,
        verb: &str,
        id: TicketId,
        new: &[Event],
        planned_on: Option<Option<Oid>>,
    ) -> Result<Applied> {
        // frob:ticket 01M4GSTXC34Q811RXW8SH36RMT
        self.ledger_write_ref()?;
        for ev in new {
            self.refuse_private(&ev.to_toml()?)?;
        }
        let Synced {
            mut index,
            ref_name,
            tip,
            tree,
            key,
        } = self.synced()?;
        if let Some(want) = planned_on
            && want != tip
        {
            return Err(LedgerError::Git(gob_git::GitError::TipMoved {
                ref_name: ref_name.clone(),
            }));
        }
        let creating = new
            .iter()
            .any(|e| matches!(e.body, crate::event::EventBody::Create(_)));
        let existing = match (creating, tip) {
            (false, Some(t)) => self.read_events_at(&t.to_string(), id)?,
            _ => Vec::new(),
        };
        let mut all = existing;
        all.extend(new.iter().cloned());
        let folded = fold(id, &all)?;
        let ticket = folded.ticket;
        let (file, events_dir) = self.write_paths(&index, tip, &ticket, creating)?;
        let mut changes = vec![(
            RelPath::new(&file)?,
            Some(doc::render(&ticket)?.into_bytes()),
        )];
        for ev in new {
            tracing::debug!(ticket = %id, event = %ev.id, kind = %ev.kind, "event written");
            changes.push((
                RelPath::new(format!("{events_dir}/{}", ev.file_name()))?,
                Some(ev.to_toml()?.into_bytes()),
            ));
        }
        let handle = self.handle_among(&index, id)?;
        let message = format!("tickets({verb}): {handle} {}", ticket.front.title);
        let opts = CommitOptions {
            cas_retries: self.cfg.cas_retries,
            author: None,
        };
        let out = self
            .repo
            .commit_paths_expecting(&ref_name, tip, &changes, &message, &opts)?;
        tracing::info!(verb, ticket = %id, commit = %out.oid, events = new.len(), retries = out.retries, "ledger commit");
        // frob:ticket 01M42MGNZZ1BY6YCG49BDHEZAT
        let mut warnings = unsynced_warnings(&out.unsynced);
        // The ref has moved: nothing after this point may fail the call, or a caller's retry would duplicate the events.
        if let Err(e) = self.after_commit(
            &mut index,
            tree,
            &key,
            &ref_name,
            out.oid,
            new,
            &ticket,
            (&file, &events_dir),
        ) {
            tracing::warn!(ticket = %id, commit = %out.oid, error = %e, "post-commit bookkeeping failed; the commit stands");
            warnings.push(format!(
                "the ledger commit {} was made, but updating the index afterwards failed ({e}); do not retry the verb, the next read rebuilds the index",
                out.oid
            ));
        }
        Ok(Applied {
            ticket,
            handle,
            events: new.iter().map(|e| e.id).collect(),
            already: false,
            commit: Some(out.oid),
            warnings,
        })
    }

    // frob:ticket 01M4Z1N93S11HX3DGGKBJF5WGP
    /// Append events to several existing tickets and commit them all as ONE ledger commit.
    ///
    /// Each ticket is re-folded from its events plus its new ones, exactly as
    /// [`Ledger::commit_events`] does; the index is left for the next read to
    /// sync (the tree key changed). Tickets must be distinct and already exist.
    pub(crate) fn commit_events_many(
        &self,
        verb: &str,
        batch: &[(TicketId, Vec<Event>)],
    ) -> Result<Vec<Applied>> {
        // frob:ticket 01M915H5Z02AKW0VCE80631WNR
        // The files are re-folded from one tip and commit only on it; a writer that got in between
        // sends us back to re-fold, so its events are never overwritten by a stale rendered file.
        for attempt in 0..TIP_RETRIES {
            match self.commit_events_many_once(verb, batch) {
                Err(LedgerError::Git(gob_git::GitError::TipMoved { .. })) => {
                    tracing::debug!(attempt, "ledger tip moved; re-folding the batch");
                    std::thread::sleep(tip_backoff(attempt));
                }
                other => return other,
            }
        }
        Err(tip_exhausted(self.ledger_ref().unwrap_or_default()))
    }

    /// One attempt of [`Self::commit_events_many`], on the tip read here.
    // frob:ticket 01M915H5Z02AKW0VCE80631WNR
    fn commit_events_many_once(
        &self,
        verb: &str,
        batch: &[(TicketId, Vec<Event>)],
    ) -> Result<Vec<Applied>> {
        self.ledger_write_ref()?;
        for ev in batch.iter().flat_map(|(_, evs)| evs) {
            self.refuse_private(&ev.to_toml()?)?;
        }
        let Synced {
            index,
            ref_name,
            tip,
            ..
        } = self.synced()?;
        let tip_hex = tip
            .ok_or_else(|| LedgerError::invalid("the ledger has no commits to extend"))?
            .to_string();
        let mut changes = Vec::new();
        let mut folded: Vec<(Ticket, String, Vec<Event>)> = Vec::new();
        let mut seen = BTreeSet::new();
        for (id, new) in batch {
            if !seen.insert(*id) {
                return Err(LedgerError::invalid(format!(
                    "ticket {id} listed twice in one batch commit"
                )));
            }
            let mut all = self.read_events_at(&tip_hex, *id)?;
            all.extend(new.iter().cloned());
            let ticket = fold(*id, &all)?.ticket;
            let (file, events_dir) = self.write_paths(&index, tip, &ticket, false)?;
            changes.push((
                RelPath::new(&file)?,
                Some(doc::render(&ticket)?.into_bytes()),
            ));
            for ev in new {
                tracing::debug!(ticket = %id, event = %ev.id, kind = %ev.kind, "event written");
                changes.push((
                    RelPath::new(format!("{events_dir}/{}", ev.file_name()))?,
                    Some(ev.to_toml()?.into_bytes()),
                ));
            }
            let handle = self.handle_among(&index, *id)?;
            folded.push((ticket, handle, new.clone()));
        }
        let handles: Vec<&str> = folded.iter().map(|(_, h, _)| h.as_str()).collect();
        let message = format!(
            "tickets({verb}): {} ticket(s) in one commit\n\n{}",
            folded.len(),
            handles.join(" ")
        );
        let opts = CommitOptions {
            cas_retries: self.cfg.cas_retries,
            author: None,
        };
        #[cfg(test)]
        tests::run_before_batch_commit(self);
        let out = self
            .repo
            .commit_paths_expecting(&ref_name, tip, &changes, &message, &opts)?;
        tracing::info!(verb, tickets = folded.len(), commit = %out.oid, retries = out.retries, "ledger batch commit");
        let warnings = unsynced_warnings(&out.unsynced);
        Ok(folded
            .into_iter()
            .map(|(ticket, handle, evs)| Applied {
                ticket,
                handle,
                events: evs.iter().map(|e| e.id).collect(),
                already: false,
                commit: Some(out.oid),
                warnings: warnings.clone(),
            })
            .collect())
    }

    /// Update the index after our commit, or repair a concurrent writer's frontmatter overwrite.
    #[allow(
        clippy::too_many_arguments,
        reason = "one call site; a struct would only rename the arguments"
    )]
    fn after_commit(
        &self,
        index: &mut Index,
        old_tree: Option<Oid>,
        old_key: &str,
        ref_name: &str,
        commit: Oid,
        ours: &[Event],
        ticket: &Ticket,
        (file, events_dir): (&str, &str),
    ) -> Result<()> {
        let id = ticket.front.id;
        #[cfg(test)]
        if tests::FAIL_AFTER_COMMIT.with(std::cell::Cell::get) {
            return Err(LedgerError::invalid("injected post-commit failure"));
        }
        let prefix = self.tree_prefix();
        let rel = |p: &str| p.strip_prefix(&prefix).unwrap_or(p).to_owned();
        let new_tree = self.tickets_tree(Some(commit))?;
        let new_key = self.key_of(new_tree);
        let mut expected: Vec<String> = vec![rel(file)];
        expected.extend(
            ours.iter()
                .map(|e| rel(&format!("{events_dir}/{}", e.file_name()))),
        );
        expected.sort();
        let empty: Oid = EMPTY_TREE
            .parse()
            .unwrap_or_else(|e| unreachable!("constant is a valid object id: {e}"));
        let from = old_tree.map_or(TreeRef::Oid(empty), TreeRef::Oid);
        let to = new_tree.map_or(TreeRef::Oid(empty), TreeRef::Oid);
        let mut changed: Vec<String> = self
            .repo
            .diff_names(&from, &to)?
            .into_iter()
            .map(|c| c.path)
            .collect();
        changed.sort();
        if changed == expected {
            // The ref moved by exactly our change: update the index in place.
            index.apply(
                old_key,
                &new_key,
                std::slice::from_ref(ticket),
                self.cfg.handle_min_len,
            )?;
            return Ok(());
        }
        let foreign_event = changed
            .iter()
            .any(|p| p.starts_with(&format!("{}/", rel(events_dir))) && !expected.contains(p));
        tracing::debug!(ticket = %id, foreign_event, changed = changed.len(), "ledger moved concurrently");
        if foreign_event {
            tracing::warn!(ticket = %id, "concurrent writer added events to this ticket; reconciling frontmatter");
            self.reconcile_with(ref_name, id, MAX_RECONCILE)?;
        }
        // The index is stale either way; the next read rebuilds it.
        Ok(())
    }

    /// Rewrite `ticket.md` of `id` from the fold of its events, if they differ.
    ///
    /// Returns the commit made, or `None` when the frontmatter already equals the fold.
    ///
    /// # Errors
    ///
    /// Git, parse or fold failures, and a `GitError::CasExhausted` when concurrent writers kept
    /// moving the ref for every attempt (the frontmatter may still be stale: retry).
    pub fn reconcile(&self, id: TicketId) -> Result<Option<Oid>> {
        let ref_name = self.ledger_write_ref()?;
        self.reconcile_with(&ref_name, id, MAX_RECONCILE)
    }

    pub(crate) fn reconcile_with(
        &self,
        ref_name: &str,
        id: TicketId,
        attempts: u32,
    ) -> Result<Option<Oid>> {
        for _ in 0..attempts {
            let Some(tip) = self.tip_of(ref_name)? else {
                return Ok(None);
            };
            let hex = tip.to_string();
            let events = self.read_events_at(&hex, id)?;
            let folded = fold(id, &events)?;
            let stored = self.read_ticket_at(&hex, id).unwrap_or_else(|e| {
                tracing::warn!(ticket = %id, error = %e, "ticket.md unreadable; re-rendering it from the events");
                None
            });
            let stored = if lose_races() { None } else { stored };
            if stored.as_ref() == Some(&folded.ticket) {
                return Ok(None);
            }
            let Some(file) = self.ticket_file_at(&hex, id, None)? else {
                return Err(LedgerError::NotFound {
                    input: id.to_string(),
                });
            };
            let path = RelPath::new(file)?;
            let message = format!(
                "tickets(reconcile): ~{} re-fold frontmatter",
                &id.random_part()[..7]
            );
            let opts = CommitOptions {
                cas_retries: self.cfg.cas_retries,
                author: None,
            };
            let out = self.repo.commit_paths(
                ref_name,
                &[(path, Some(doc::render(&folded.ticket)?.into_bytes()))],
                &message,
                &opts,
            )?;
            tracing::info!(ticket = %id, commit = %out.oid, "frontmatter reconciled");
            // Loop to confirm no further concurrent event landed meanwhile.
            if !lose_races() && self.tip_of(ref_name)? == Some(out.oid) {
                return Ok(Some(out.oid));
            }
        }
        Err(LedgerError::Git(gob_git::GitError::CasExhausted {
            ref_name: ref_name.to_owned(),
            attempts: attempts.max(1),
        }))
    }
}

/// Test seam: pretend a concurrent writer overtakes every reconcile attempt.
fn lose_races() -> bool {
    #[cfg(test)]
    {
        tests::LOSE_RACES.with(std::cell::Cell::get)
    }
    #[cfg(not(test))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M91A7YPHB3G2393F4XHP8550
    // frob:tests crates/frob-ledger/src/ledger.rs::pick_claimant
    #[test]
    fn the_canonical_claimant_wins_whatever_the_order() {
        let mut claims = vec![
            (false, "z/b.md".to_owned()),
            (true, "m/canon.md".to_owned()),
            (false, "a/a.md".to_owned()),
        ];
        let (kept, others) = pick_claimant(&mut claims);
        assert_eq!(kept, "m/canon.md");
        assert_eq!(others, ["a/a.md", "z/b.md"]);
    }

    // frob:ticket 01M91A7YPHB3G2393F4XHP8550
    // frob:tests crates/frob-ledger/src/ledger.rs::pick_claimant
    #[test]
    fn with_no_canonical_claimant_the_smallest_path_wins() {
        let mut claims = vec![(false, "z.md".to_owned()), (false, "a.md".to_owned())];
        assert_eq!(pick_claimant(&mut claims).0, "a.md");
    }

    // frob:ticket 01M91A7YPHB3G2393F4XHP8550
    // frob:tests crates/frob-ledger/src/ledger.rs::is_canonical_path
    #[test]
    fn a_path_is_canonical_when_its_name_is_the_title_slug() {
        let id = TicketId::from_ulid(ulid::Ulid::from_parts(1, 7));
        assert!(is_canonical_path("_unfiled/my-title.md", id, "My title"));
        assert!(!is_canonical_path("_unfiled/other.md", id, "My title"));
    }

    // frob:ticket 01M91A7YPHB3G2393F4XHP8550
    // frob:tests crates/frob-ledger/src/ledger.rs::BranchBudget.charge_files
    #[test]
    fn a_branch_over_the_file_cap_is_refused_cleanly() {
        let budget = BranchBudget::new(3, 10);
        assert!(budget.charge_files(3).is_ok());
        let err = budget.charge_files(4).expect_err("over the cap");
        assert!(err.to_string().contains("E-LEDGER-BRANCH-TOO-LARGE"));
    }

    // frob:ticket 01M91A7YPHB3G2393F4XHP8550
    // frob:tests crates/frob-ledger/src/ledger.rs::BranchBudget.charge_bytes
    #[test]
    fn a_branch_over_the_byte_cap_is_refused_cleanly() {
        let mut budget = BranchBudget::new(3, 10);
        assert!(budget.charge_bytes(6).is_ok());
        let err = budget.charge_bytes(6).expect_err("over the cap");
        assert!(err.to_string().contains("E-LEDGER-BRANCH-TOO-LARGE"));
    }

    // frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
    // frob:tests crates/frob-ledger/src/ledger.rs::tip_backoff
    #[test]
    fn tip_backoff_jitter_varies_within_one_process_and_stays_bounded() {
        let delays: std::collections::BTreeSet<_> =
            (0..64).map(|_| tip_backoff(5).as_millis()).collect();
        assert!(delays.len() > 1, "same-pid, same-attempt calls must differ");
        assert!(delays.iter().all(|d| (80..160).contains(d)), "{delays:?}");
    }

    // frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
    // frob:tests crates/frob-ledger/src/ledger.rs::tip_backoff_window
    #[test]
    fn the_replan_window_doubles_per_lost_race_up_to_its_cap() {
        let ms = |a| tip_backoff_window(a).as_millis();
        assert_eq!((ms(0), ms(1), ms(2), ms(3)), (5, 10, 20, 40));
        assert_eq!(ms(6), 320, "the window reaches the cap");
        assert_eq!(ms(u32::MAX), 320, "and stays there");
        let worst: u128 = (0..TIP_RETRIES).map(ms).sum();
        assert!(worst < 40_000, "the whole budget stays bounded: {worst} ms");
    }

    // frob:tests crates/frob-ledger/src/ledger.rs::retry_bounded
    #[test]
    fn a_sync_that_keeps_losing_the_race_gives_up_after_the_limit() {
        let mut calls = 0;
        let out: Result<u8> = retry_bounded(3, || {
            calls += 1;
            Ok(None)
        });
        assert!(out.is_err());
        assert_eq!(calls, 3);
    }

    // frob:tests crates/frob-ledger/src/ledger.rs::retry_bounded
    #[test]
    fn a_sync_that_wins_on_a_later_attempt_returns_its_value() {
        let mut calls = 0;
        let out = retry_bounded(3, || {
            calls += 1;
            Ok((calls == 2).then_some(7))
        });
        assert_eq!(out.expect("wins"), 7);
    }

    thread_local! {
        /// Makes [`Ledger::after_commit`] fail, to prove a post-commit error never fails the call.
        pub(super) static FAIL_AFTER_COMMIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        /// Makes every reconcile attempt look overtaken by a concurrent writer.
        pub(super) static LOSE_RACES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        /// Runs once just before a batch commit's compare-and-swap, to land a concurrent writer.
        pub(super) static BEFORE_BATCH_COMMIT: std::cell::Cell<Option<fn(&Ledger)>> = const { std::cell::Cell::new(None) };
    }

    /// Run (and clear) the [`BEFORE_BATCH_COMMIT`] hook of this thread.
    pub(super) fn run_before_batch_commit(ledger: &Ledger) {
        if let Some(hook) = BEFORE_BATCH_COMMIT.with(std::cell::Cell::take) {
            hook(ledger);
        }
    }

    /// A temporary repository on `main` with a root commit, an identity and an open ledger.
    fn fixture() -> (tempfile::TempDir, Ledger) {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        std::fs::write(
            repo.git_dir().join("HEAD"),
            "ref: refs/heads/main
",
        )
        .expect("head");
        let cfg = std::fs::read_to_string(repo.git_dir().join("config")).expect("config");
        std::fs::write(
            repo.git_dir().join("config"),
            format!(
                "{cfg}[user]
	name = Test User
	email = test@example.com
"
            ),
        )
        .expect("identity");
        drop(repo);
        let repo = Repo::discover(dir.path()).expect("discover");
        repo.commit_paths(
            "refs/heads/main",
            &[(
                RelPath::new("README.md").expect("path"),
                Some(
                    b"hi
"
                    .to_vec(),
                ),
            )],
            "root",
            &CommitOptions::default(),
        )
        .expect("root commit");
        let ledger = Ledger::open(
            repo,
            LedgerConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        );
        (dir, ledger)
    }

    // frob:tests crates/frob-ledger/src/ledger.rs::Ledger
    // frob:ticket 01M7X35VPCNR2WS06MG6J290GY
    #[test]
    fn a_post_commit_failure_is_a_warning_and_the_commit_stands() {
        let (_dir, ledger) = fixture();
        FAIL_AFTER_COMMIT.with(|c| c.set(true));
        let applied = ledger
            .new_ticket(crate::ops::NewTicket::new(
                "Survives",
                crate::model::TicketType::Task,
            ))
            .expect("the commit was made, so the call is not an error");
        FAIL_AFTER_COMMIT.with(|c| c.set(false));
        assert!(applied.commit.is_some());
        assert!(
            applied.warnings.iter().any(|w| w.contains("do not retry")),
            "{:?}",
            applied.warnings
        );
        let id = applied.ticket.front.id;
        assert!(
            ledger.show(id).is_ok(),
            "the ticket is committed exactly once"
        );
    }

    // frob:tests crates/frob-ledger/src/ledger.rs::Ledger
    // frob:ticket 01M7X35VPCNR2WS06MG6J290GY
    #[test]
    fn reconcile_that_loses_every_attempt_reports_contention_not_nothing_to_do() {
        let (_dir, ledger) = fixture();
        let id = ledger
            .new_ticket(crate::ops::NewTicket::new(
                "Raced",
                crate::model::TicketType::Task,
            ))
            .expect("new")
            .ticket
            .front
            .id;
        LOSE_RACES.with(|c| c.set(true));
        let got = ledger.reconcile(id);
        LOSE_RACES.with(|c| c.set(false));
        let err = got.expect_err("three overtaken attempts are not Ok(None)");
        assert!(
            matches!(
                err,
                LedgerError::Git(gob_git::GitError::CasExhausted { attempts: 3, .. })
            ),
            "{err}"
        );
    }

    /// The concurrent writer of the batch-commit test: aliases the first ticket.
    fn alias_the_first_ticket(ledger: &Ledger) {
        let first = *ledger.ticket_ids().expect("ids").first().expect("a ticket");
        ledger.add_alias(first, "RACE-1").expect("alias");
    }

    // frob:ticket 01M915H5Z02AKW0VCE80631WNR
    // frob:tests crates/frob-ledger/src/ledger.rs::Ledger
    #[test]
    fn a_batch_commit_that_loses_the_tip_refolds_instead_of_overwriting() {
        let (_dir, ledger) = fixture();
        let ids: Vec<TicketId> = (0..2)
            .map(|i| {
                ledger
                    .new_ticket(crate::ops::NewTicket::new(
                        format!("T{i}"),
                        crate::model::TicketType::Task,
                    ))
                    .expect("new")
                    .ticket
                    .front
                    .id
            })
            .collect();
        let items: Vec<crate::ops::BatchClose<'_>> = ids
            .iter()
            .map(|id| crate::ops::BatchClose {
                id: *id,
                before: Vec::new(),
                outcome: crate::model::Outcome::Done,
                reason: None,
                guards: Vec::new(),
            })
            .collect();
        BEFORE_BATCH_COMMIT.with(|c| c.set(Some(alias_the_first_ticket)));
        let closed = ledger.close_batch(&items).expect("closed");
        assert_eq!(closed.len(), 2);
        let raced = *ledger.ticket_ids().expect("ids").first().expect("a ticket");
        assert!(
            ledger.reconcile(raced).expect("reconcile").is_none(),
            "the rendered file already holds the concurrent alias"
        );
        let shown = ledger.show(raced).expect("show").ticket;
        assert!(shown.front.aliases.contains(&"RACE-1".to_owned()));
        assert_eq!(shown.front.category, crate::model::Category::Done);
    }

    fn items(n: usize) -> Vec<(EventId, String, Vec<u8>)> {
        (0..n)
            .map(|i| {
                let text = format!(
                    "kind = \"future-kind\"\nat = \"2026-10-02T14:03:11Z\"\nactor = \"a\"\nrev = {i}\n"
                );
                (EventId::mint(), format!("e{i}.toml"), text.into_bytes())
            })
            .collect()
    }

    // frob:tests parse_events_each
    #[test]
    fn a_parallel_batch_keeps_input_order() {
        let input = items(PARALLEL_MIN_EVENTS * 3 + 7);
        let ids: Vec<EventId> = input.iter().map(|(id, ..)| *id).collect();
        let got = parse_events_each(input)
            .into_iter()
            .collect::<Result<Vec<_>>>()
            .expect("parse");
        assert_eq!(got.iter().map(|e| e.id).collect::<Vec<_>>(), ids);
    }

    // frob:tests parse_events_each
    #[test]
    fn the_first_failure_in_input_order_is_reported() {
        let mut input = items(PARALLEL_MIN_EVENTS * 2);
        input[10].2 = b"kind = \"x\"\n".to_vec();
        input[PARALLEL_MIN_EVENTS + 5].2 = vec![0xff];
        let err = parse_events_each(input)
            .into_iter()
            .collect::<Result<Vec<_>>>()
            .expect_err("bad file");
        assert!(err.to_string().contains("events/"), "{err}");
    }

    // frob:tests parse_events_each
    #[test]
    fn a_small_batch_and_an_empty_batch_parse_serially() {
        assert_eq!(parse_events_each(items(3)).len(), 3);
        assert!(parse_events_each(Vec::new()).is_empty());
    }

    // frob:tests parse_events_each
    #[test]
    fn invalid_utf8_names_the_path() {
        let err = parse_events_each(vec![(EventId::mint(), "bad.toml".to_owned(), vec![0xff])])
            .remove(0)
            .expect_err("utf8");
        assert!(err.to_string().contains("bad.toml"), "{err}");
    }
}
