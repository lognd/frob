//! The archive of v1-imported done-report comments: cold history moved out of the live ledger tree.
//!
//! The v1 importer wrote each finished ticket's done-report as a `decision` comment headed
//! `# v1 done-report` by the `import` actor. They can be tens of megabytes of text that no hot path
//! reads: `list`, `check` and the index never open a comment. [`Ledger::archive_import_reports`] moves them, per ticket, out of
//! `.events/<ULID>/` into one gzip file `.archive/<ULID>.events.gz`, in one forward commit
//! (`tickets(archive): ...`, exempt from `TICK008` by subject). History is never rewritten.
//!
//! Safety rules, so an archived ledger folds exactly as before:
//!
//! - Only a `comment` event whose actor is the import actor and whose body starts with the done-report
//!   heading is archived ([`is_import_done_report`]); a hand-written comment never is.
//! - A ticket whose fold would change without those events (a done-report that is the newest event
//!   would move `updated`) is skipped and reported, never archived.
//! - Archiving is idempotent and merges: a later import's reports join the ticket's existing archive.
//!   The archive is read back by [`Ledger::read_archived_events_at`] and `ticket show --events`.
//!
//! File format (before gzip): the line `frob-archive 1`, then per event the line
//! `event <ULID> <byte length>`, the event file's exact TOML bytes and a newline, then the line
//! `end <count> <blake3 hex of every byte before this line>`. A damaged file is refused, never half read.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use gob_git::{CommitOptions, RelPath};

use crate::error::{LedgerError, Result};
use crate::event::{Event, EventBody};
use crate::fold::fold;
use crate::id::{EventId, TicketId};

/// A done-report comment: event id, repository path and exact file text.
type Report = (EventId, String, String);
use crate::ledger::Ledger;

/// Directory (below the ledger tree) holding the archive files.
pub const ARCHIVE_DIR: &str = ".archive";
/// Suffix of one ticket's archive file.
pub const ARCHIVE_SUFFIX: &str = ".events.gz";
/// The actor the v1 importer writes its events as.
pub const IMPORT_ACTOR: &str = "import";
/// First line of the body of an imported done-report comment.
pub const DONE_REPORT_HEADING: &str = "# v1 done-report";
/// Subject prefix of the archive commit; `TICK008` exempts it.
pub const ARCHIVE_SUBJECT: &str = "tickets(archive)";
/// First line of an archive file, naming its format version.
const MAGIC: &str = "frob-archive 1";
/// Largest inflated archive read back, in bytes, so a gzip bomb cannot exhaust memory.
const MAX_INFLATED: u64 = 256 * 1024 * 1024;

/// Whether `event` is a v1-imported done-report comment, the only kind the archive takes.
// frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
#[must_use]
pub fn is_import_done_report(event: &Event) -> bool {
    event.actor == IMPORT_ACTOR
        && matches!(&event.body, EventBody::Comment(c) if c.body.starts_with(DONE_REPORT_HEADING))
}

/// One event of an archive: its id and exact file text.
type Record = (EventId, String);

/// Encode `records` (sorted by event id on the way in) as one archive file.
///
/// # Errors
///
/// Compression failures, which cannot happen on an in-memory buffer but are surfaced anyway.
// frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
pub fn encode(records: &[Record]) -> Result<Vec<u8>> {
    let mut sorted: Vec<&Record> = records.iter().collect();
    sorted.sort_by_key(|(id, _)| *id);
    let mut raw: Vec<u8> = format!("{MAGIC}\n").into_bytes();
    for (id, text) in &sorted {
        raw.extend_from_slice(format!("event {id} {}\n", text.len()).as_bytes());
        raw.extend_from_slice(text.as_bytes());
        raw.push(b'\n');
    }
    let digest = blake3::hash(&raw).to_hex();
    raw.extend_from_slice(format!("end {} {digest}\n", sorted.len()).as_bytes());
    let mut gz = GzEncoder::new(Vec::new(), Compression::best());
    let io = |e: std::io::Error| LedgerError::malformed("archive", e.to_string());
    gz.write_all(&raw).map_err(io)?;
    gz.finish().map_err(io)
}

/// Decode an archive file; `path` names it in errors.
///
/// # Errors
///
/// [`LedgerError::Malformed`] for bad gzip, a wrong magic line, a truncated record, a count or digest
/// that does not match, or an inflated size over the cap.
// frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
pub fn decode(path: &str, bytes: &[u8]) -> Result<Vec<Record>> {
    let bad = |why: &str| LedgerError::malformed(path, format!("damaged archive: {why}"));
    let mut raw = Vec::new();
    GzDecoder::new(bytes)
        .take(MAX_INFLATED + 1)
        .read_to_end(&mut raw)
        .map_err(|e| bad(&e.to_string()))?;
    if raw.len() as u64 > MAX_INFLATED {
        return Err(bad("inflates past the size cap"));
    }
    let header = format!("{MAGIC}\n");
    let mut at = header.len();
    if !raw.starts_with(header.as_bytes()) {
        return Err(bad("missing `frob-archive 1` header"));
    }
    let mut out: Vec<Record> = Vec::new();
    loop {
        let line_end = raw[at..]
            .iter()
            .position(|b| *b == b'\n')
            .ok_or_else(|| bad("truncated before the end line"))?;
        let line =
            std::str::from_utf8(&raw[at..at + line_end]).map_err(|_| bad("non-UTF-8 line"))?;
        if let Some(rest) = line.strip_prefix("end ") {
            let (count, digest) = rest
                .split_once(' ')
                .ok_or_else(|| bad("malformed end line"))?;
            let want = blake3::hash(&raw[..at]).to_hex();
            if count != out.len().to_string() || digest != want.as_str() {
                return Err(bad("count or digest does not match"));
            }
            if at + line_end + 1 != raw.len() {
                return Err(bad("bytes after the end line"));
            }
            return Ok(out);
        }
        let rest = line
            .strip_prefix("event ")
            .ok_or_else(|| bad("unknown line"))?;
        let (id, len) = rest
            .split_once(' ')
            .ok_or_else(|| bad("malformed event line"))?;
        let id: EventId = id.parse().map_err(|_| bad("event id is not a ULID"))?;
        let len: usize = len
            .parse()
            .map_err(|_| bad("event length is not a number"))?;
        let start = at + line_end + 1;
        let end = start
            .checked_add(len)
            .ok_or_else(|| bad("length overflow"))?;
        if raw.get(end) != Some(&b'\n') {
            return Err(bad("event text is cut short"));
        }
        let text =
            String::from_utf8(raw[start..end].to_vec()).map_err(|_| bad("non-UTF-8 event"))?;
        out.push((id, text));
        at = end + 1;
    }
}

/// What [`Ledger::archive_import_reports`] did or, for a dry run, would do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArchiveReport {
    /// Whether nothing was written.
    pub dry_run: bool,
    /// Tickets whose done-reports moved.
    pub tickets: Vec<TicketId>,
    /// Event files moved out of the live tree.
    pub events: usize,
    /// Raw bytes of those event files: what the live tree sheds.
    pub raw_bytes: usize,
    /// Bytes of the archive files written (all tickets), compressed.
    pub archive_bytes: usize,
    /// Tickets left alone, each with the reason (a fold that would change).
    pub skipped: Vec<(TicketId, String)>,
    /// The commit made, or `None` for a dry run or when nothing matched.
    pub commit: Option<String>,
}

impl Ledger {
    /// Repository path of the archive file of `id`.
    fn archive_path(&self, id: TicketId) -> String {
        format!("{}{ARCHIVE_DIR}/{id}{ARCHIVE_SUFFIX}", self.tree_prefix())
    }

    /// The events archived for `id` at commit `tip`, in fold order; empty when the ticket has no archive.
    ///
    /// # Errors
    ///
    /// Git read failures, a damaged archive file, or an archived event that does not parse.
    // frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
    pub fn read_archived_events_at(&self, tip: &str, id: TicketId) -> Result<Vec<Event>> {
        let path = self.archive_path(id);
        self.count_git_read();
        let Some(bytes) =
            self.repo()
                .read_blob_at_capped(tip, &path, crate::ledger::MAX_BLOB_BYTES)?
        else {
            return Ok(Vec::new());
        };
        let mut events = Vec::new();
        for (eid, text) in decode(&path, &bytes)? {
            events.push(Event::parse(eid, &text)?);
        }
        crate::event::sort_events(&mut events);
        Ok(events)
    }

    /// The archived events of `id` at the ledger tip, for `ticket show --events`.
    ///
    /// # Errors
    ///
    /// As [`Self::read_archived_events_at`], plus a ref that cannot be resolved.
    // frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
    pub fn archived_events(&self, id: TicketId) -> Result<Vec<Event>> {
        let ref_name = self.ledger_ref()?;
        match self.tip_of(&ref_name)? {
            Some(tip) => self.read_archived_events_at(&tip.to_string(), id),
            None => Ok(Vec::new()),
        }
    }

    /// Move every v1-imported done-report comment out of the live tree into per-ticket archives, in one commit.
    ///
    /// With `dry_run` nothing is written and the report says what would move. Idempotent: a second run
    /// finds nothing. The commit lands only on the tip the plan was read from, and is retried over a
    /// moved tip like a scrub.
    ///
    /// # Errors
    ///
    /// Git read or commit failures, a damaged existing archive, or a tip race lost on every attempt.
    // frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
    pub fn archive_import_reports(&self, dry_run: bool) -> Result<ArchiveReport> {
        for attempt in 0..crate::ledger::TIP_RETRIES {
            match self.archive_once(dry_run) {
                Err(LedgerError::Git(gob_git::GitError::TipMoved { .. })) => {
                    tracing::debug!(
                        attempt,
                        "ledger tip moved during an archive; planning again"
                    );
                    std::thread::sleep(crate::ledger::tip_backoff(attempt));
                }
                other => return other,
            }
        }
        let ref_name = self.ledger_write_ref().unwrap_or_default();
        tracing::error!(%ref_name, "archive gave up: the ledger tip moved under every attempt; run it again");
        Err(crate::ledger::tip_exhausted(ref_name))
    }

    /// One plan-and-commit pass of [`Self::archive_import_reports`].
    fn archive_once(&self, dry_run: bool) -> Result<ArchiveReport> {
        let mut report = ArchiveReport {
            dry_run,
            ..ArchiveReport::default()
        };
        let ref_name = self.ledger_write_ref()?;
        let Some(tip) = self.tip_of(&ref_name)? else {
            return Ok(report);
        };
        let hex = tip.to_string();
        let moved = self.matching_reports(&hex)?;
        let mut changes: Vec<(RelPath, Option<Vec<u8>>)> = Vec::new();
        for (id, found) in moved {
            let all = self.read_events_at(&hex, id)?;
            let drop_ids: BTreeSet<EventId> = found.iter().map(|(e, _, _)| *e).collect();
            let kept: Vec<Event> = all
                .iter()
                .filter(|e| !drop_ids.contains(&e.id))
                .cloned()
                .collect();
            if fold(id, &kept)?.ticket != fold(id, &all)?.ticket {
                report.skipped.push((
                    id,
                    "its fold would change without the done-report".to_owned(),
                ));
                continue;
            }
            let mut records: BTreeMap<EventId, String> =
                self.archived_records_at(&hex, id)?.into_iter().collect();
            for (eid, _, text) in &found {
                records.insert(*eid, text.clone());
            }
            let records: Vec<Record> = records.into_iter().collect();
            let bytes = encode(&records)?;
            report.archive_bytes += bytes.len();
            report.events += found.len();
            report.raw_bytes += found.iter().map(|(_, _, t)| t.len()).sum::<usize>();
            report.tickets.push(id);
            changes.push((RelPath::new(self.archive_path(id))?, Some(bytes)));
            for (_, path, _) in &found {
                changes.push((RelPath::new(path.clone())?, None));
            }
        }
        if dry_run || changes.is_empty() {
            return Ok(report);
        }
        let message = format!(
            "{ARCHIVE_SUBJECT}: {} v1 done-reports of {} tickets moved to .archive/ ({} bytes raw, {} compressed)",
            report.events,
            report.tickets.len(),
            report.raw_bytes,
            report.archive_bytes
        );
        let opts = CommitOptions {
            cas_retries: self.config().cas_retries,
            author: None,
        };
        let out =
            self.repo()
                .commit_paths_expecting(&ref_name, Some(tip), &changes, &message, &opts)?;
        tracing::info!(
            commit = %out.oid,
            events = report.events,
            tickets = report.tickets.len(),
            raw_bytes = report.raw_bytes,
            archive_bytes = report.archive_bytes,
            "v1 done-reports archived in one commit"
        );
        report.commit = Some(out.oid.to_string());
        Ok(report)
    }

    /// The existing archive records of `id` (empty when it has none).
    fn archived_records_at(&self, hex: &str, id: TicketId) -> Result<Vec<Record>> {
        let path = self.archive_path(id);
        self.count_git_read();
        match self
            .repo()
            .read_blob_at_capped(hex, &path, crate::ledger::MAX_BLOB_BYTES)?
        {
            Some(bytes) => decode(&path, &bytes),
            None => Ok(Vec::new()),
        }
    }

    /// Every done-report comment at `hex`, by ticket: event id, repository path and exact file text.
    fn matching_reports(&self, hex: &str) -> Result<BTreeMap<TicketId, Vec<Report>>> {
        let prefix = self.tree_prefix();
        let mut picked: Vec<(TicketId, EventId, String, gob_git::Oid)> = Vec::new();
        for (rel, oid) in self.list_blobs(&self.tree_spec(hex))? {
            let Some((id, name)) = self.event_path_parts(&rel) else {
                continue;
            };
            let Some(eid) = name
                .strip_suffix(".toml")
                .and_then(|s| s.parse::<EventId>().ok())
            else {
                continue;
            };
            picked.push((id, eid, format!("{prefix}{rel}"), oid));
        }
        let oids: Vec<gob_git::Oid> = picked.iter().map(|p| p.3).collect();
        let blobs = self.read_event_blobs(&oids)?;
        let mut out: BTreeMap<TicketId, Vec<(EventId, String, String)>> = BTreeMap::new();
        for ((id, eid, path, _), blob) in picked.into_iter().zip(blobs) {
            let Ok(bytes) = blob else { continue };
            // Cheap text screen before a TOML parse of the (mostly non-comment) events.
            if !contains(&bytes, DONE_REPORT_HEADING.as_bytes()) {
                continue;
            }
            let Ok(text) = String::from_utf8(bytes) else {
                continue;
            };
            let Ok(event) = Event::parse(eid, &text) else {
                continue;
            };
            if is_import_done_report(&event) {
                out.entry(id).or_default().push((eid, path, text));
            }
        }
        Ok(out)
    }
}

/// Whether `hay` holds `needle`.
fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
    #[test]
    fn contains_finds_a_needle() {
        assert!(contains(b"abc # v1 done-report x", b"# v1 done-report"));
        assert!(!contains(b"abc", b"abcd"));
    }
}
