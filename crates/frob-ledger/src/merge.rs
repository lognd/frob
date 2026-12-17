//! The ledger merge driver: union the event files, re-fold the frontmatter.
//!
//! Git invokes `frob ledger merge-driver %O %A %B %P` for a conflicted `ticket.md`.
//! The driver never picks a side: events are append-only files, so the union
//! of every event file reachable for the ticket is the truth, and the
//! frontmatter is its fold (tickets.md section 2).
//!
//! Both layouts are served: the legacy `tickets/<ULID>/ticket.md` names its ticket in the path,
//! while a ticket-branch file at `<epic>/<slug>.md` never does, so [`locate`] reads the ULID
//! from the frontmatter of the versions git hands over (`tickets.md` section 2.1).

use gob_path::{RelPath, Shown};
use std::path::{Path, PathBuf};

use crate::doc;
use crate::error::{LedgerError, Result};
use crate::event::Event;
use crate::fold::fold;
use crate::id::{EventId, TicketId};
use crate::layout::{self, Layout};

/// What a merge resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeReport {
    /// The ticket.
    pub ticket: TicketId,
    /// Events folded (the union).
    pub events: usize,
    /// Events that came from `extra` and not from disk.
    pub from_extra: usize,
}

/// Parse the ticket id from a path like `tickets/<ulid>/ticket.md`.
///
/// # Errors
///
/// [`LedgerError::Invalid`] when the parent directory is not a ULID.
pub fn ticket_id_of_path(path: &str) -> Result<TicketId> {
    let dir = path.rsplit('/').nth(1).unwrap_or_default();
    dir.parse::<TicketId>().map_err(|_| {
        LedgerError::invalid(format!(
            "`{path}` is not a ticket.md inside a ULID directory"
        ))
    })
}

/// Which layout `path` (as git passes `%P`) belongs to and which ticket it holds.
///
/// A path inside a ULID directory is the legacy layout and names the ticket itself; any other
/// path is the ticket branch, where the id is the frontmatter ULID of the first of `versions`
/// (the texts of `%A`, `%O`, `%B`) that still shows one, conflict markers or not.
///
/// # Errors
///
/// [`LedgerError::Invalid`] when the path is not in a ULID directory and no version names a ticket.
pub fn locate(path: &str, versions: &[&str]) -> Result<(Layout, TicketId)> {
    if let Ok(id) = ticket_id_of_path(path) {
        return Ok((Layout::Dir, id));
    }
    versions
        .iter()
        .find_map(|t| layout::peek_ticket_id(t))
        .map(|id| (Layout::Branch, id))
        .ok_or_else(|| {
            LedgerError::invalid(format!(
                "`{path}` is neither in a ULID directory nor a document naming a ticket id"
            ))
        })
}

/// The directory of the event files of `id` under the work tree `root` in `layout`.
#[must_use]
pub fn events_dir_on_disk(root: &Path, path: &str, layout: Layout, id: TicketId) -> PathBuf {
    match layout {
        Layout::Dir => root
            .join(path)
            .parent()
            .map_or_else(|| root.to_path_buf(), Path::to_path_buf)
            .join("events"),
        Layout::Branch => root.join(layout::branch_events_dir(id)),
    }
}

/// Read every `events/*.toml` of the ticket directory `ticket_dir` on disk.
///
/// # Errors
///
/// [`LedgerError::Io`] on read failures and [`LedgerError::Malformed`] on a bad file.
pub fn read_events_on_disk(ticket_dir: &Path) -> Result<Vec<Event>> {
    read_events_dir(&ticket_dir.join("events"))
}

/// Read every `<ULID>.toml` event file directly inside `dir` on disk; a missing directory is empty.
///
/// # Errors
///
/// [`LedgerError::Io`] on read failures and [`LedgerError::Malformed`] on a bad file.
pub fn read_events_dir(dir: &Path) -> Result<Vec<Event>> {
    let mut events = Vec::new();
    let read = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(events),
        Err(e) => return Err(e.into()),
    };
    for entry in read {
        let entry = entry?;
        let path: PathBuf = entry.path();
        let Ok(rel) = RelPath::from_host(dir, &path) else {
            continue;
        };
        let Some((stem, "toml")) = rel.as_str().rsplit_once('.') else {
            continue;
        };
        let Ok(id) = stem.parse::<EventId>() else {
            tracing::warn!(path = %Shown::of(&path), "ignoring non-ULID file in events/");
            continue;
        };
        // A symlink (it could name any file the process may read) or a non-regular entry fails closed.
        if !entry.file_type()?.is_file() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("event file {} is not a regular file", Shown::of(&path)),
            )
            .into());
        }
        let text =
            gob_fs::read_regular_capped(&path, crate::ledger::MAX_BLOB_BYTES)?.unwrap_or_default();
        events.push(Event::parse(id, &text)?);
    }
    Ok(events)
}

/// Fold the union of `disk` and `extra` events of `id` into the text of `ticket.md`.
///
/// # Errors
///
/// [`LedgerError::Fold`] when the union has no valid history.
pub fn merged_document(
    id: TicketId,
    disk: Vec<Event>,
    extra: Vec<Event>,
) -> Result<(String, MergeReport)> {
    let mut events = disk;
    let mut from_extra = 0;
    // frob:ticket 01M915H6S7V0YZ9C9Y0ASNFYG9
    let mut known: std::collections::BTreeSet<crate::id::EventId> =
        events.iter().map(|x| x.id).collect();
    for e in extra {
        if known.insert(e.id) {
            events.push(e);
            from_extra += 1;
        }
    }
    let folded = fold(id, &events)?;
    let text = doc::render(&folded.ticket)?;
    Ok((
        text,
        MergeReport {
            ticket: id,
            events: events.len(),
            from_extra,
        },
    ))
}

/// Resolve a conflicted ticket document: write the re-folded document to `ours`.
///
/// `root` is the work tree root (git runs drivers there), `path` the
/// repo-relative path git passes as `%P`, `extra` events known from outside the
/// work tree (the other side's commit, when the caller can read it). The ticket id
/// comes from the path (legacy layout) or from the document in `ours` (ticket branch).
///
/// # Errors
///
/// [`LedgerError::Fold`] / [`LedgerError::Malformed`] when no valid history
/// exists, [`LedgerError::Io`] on filesystem failures.
pub fn resolve(root: &Path, path: &str, ours: &Path, extra: Vec<Event>) -> Result<MergeReport> {
    // Only a missing file reads as empty; any other failure must not be mistaken for an empty document.
    let text =
        gob_fs::read_regular_capped(ours, crate::ledger::MAX_BLOB_BYTES)?.unwrap_or_default();
    let (layout, id) = locate(path, &[&text])?;
    resolve_at(root, path, layout, id, ours, extra)
}

/// [`resolve`] for a ticket whose layout and id the caller already [`locate`]d.
///
/// # Errors
///
/// As [`resolve`].
pub fn resolve_at(
    root: &Path,
    path: &str,
    layout: Layout,
    id: TicketId,
    ours: &Path,
    extra: Vec<Event>,
) -> Result<MergeReport> {
    let disk = read_events_dir(&events_dir_on_disk(root, path, layout, id))?;
    let (text, report) = merged_document(id, disk, extra)?;
    // Atomic: git reads `ours` after the driver exits, so a torn write would be committed as the merge.
    gob_fs::write_atomic(ours, text.as_bytes())?;
    tracing::info!(ticket = %id, ?layout, events = report.events, from_extra = report.from_extra, "ticket document re-folded by merge driver");
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-ledger/src/merge.rs::resolve
    // frob:ticket 01M7X35VPCNR2WS06MG6J290GY
    #[test]
    fn an_unreadable_ours_file_is_an_io_error_not_an_empty_document() {
        let dir = tempfile::tempdir().expect("tempdir");
        let id = TicketId::mint();
        let ours = dir.path().join("ours.md");
        // Not UTF-8: reading it as text fails with something other than NotFound.
        std::fs::write(&ours, [0xff, 0xfe, 0x00]).expect("seed");
        let err = resolve(
            dir.path(),
            &format!("tickets/{id}/ticket.md"),
            &ours,
            Vec::new(),
        )
        .expect_err("unreadable ours");
        assert!(matches!(err, LedgerError::Io(_)), "{err}");
        assert_eq!(
            std::fs::read(&ours).expect("still there"),
            vec![0xff, 0xfe, 0x00],
            "the unreadable file is left untouched"
        );
    }

    // frob:tests crates/frob-ledger/src/merge.rs::read_events_dir
    #[test]
    fn a_non_regular_event_entry_fails_closed() {
        let dir = tempfile::tempdir().expect("tempdir");
        let id = TicketId::mint();
        std::fs::create_dir(dir.path().join(format!("{id}.toml"))).expect("mkdir");
        let err = read_events_dir(dir.path()).expect_err("a directory is not an event file");
        assert!(matches!(err, LedgerError::Io(_)), "{err}");
    }

    // frob:tests crates/frob-ledger/src/merge.rs::read_events_dir
    #[test]
    fn an_oversized_event_file_is_refused() {
        let dir = tempfile::tempdir().expect("tempdir");
        let id = TicketId::mint();
        let big = std::fs::File::create(dir.path().join(format!("{id}.toml"))).expect("create");
        big.set_len(crate::ledger::MAX_BLOB_BYTES + 1)
            .expect("sparse");
        let err = read_events_dir(dir.path()).expect_err("over the cap");
        assert!(matches!(err, LedgerError::Io(_)), "{err}");
    }
}
