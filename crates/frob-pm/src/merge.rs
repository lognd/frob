//! Merge of a conflicted object frontmatter: union the event files, re-fold.
//!
//! Two branches that edited one milestone each added event files and rewrote
//! the frontmatter; git conflicts only on the frontmatter. Events are
//! append-only files, so the union on disk is the truth and the frontmatter is
//! its fold. [`resolve`] is the pm counterpart of the ticket merge driver; the CLI
//! crate dispatches `frob ledger merge` to it. Git may run the driver before the
//! other side's event files are checked out, so [`resolve_with`] also takes events
//! read from the merged commits.

use gob_path::{RelPath, Shown};
use std::collections::BTreeSet;
use std::path::Path;

use frob_ledger::EventId;

use crate::error::{PmError, Result};
use crate::event::PmEvent;
use crate::fold::fold;
use crate::model::{ObjectId, ObjectKind};
use crate::store::PmStore;

/// What a merge resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeReport {
    /// The object.
    pub id: ObjectId,
    /// Events folded (the union).
    pub events: usize,
    /// Events that were not on disk and came from the extra (history) set.
    pub from_extra: usize,
}

/// Kind and id of a path like `tickets/_milestones/<ulid>/milestone.md`.
///
/// # Errors
///
/// [`PmError::Invalid`] when the path is not an object frontmatter file.
pub fn object_of_path(path: &str) -> Result<(ObjectKind, ObjectId)> {
    let mut parts = path.rsplit('/');
    let file = parts.next().unwrap_or_default();
    let dir = parts.next().unwrap_or_default();
    ObjectKind::ALL
        .into_iter()
        .find(|k| k.file() == file)
        .and_then(|k| dir.parse().ok().map(|id| (k, id)))
        .ok_or_else(|| {
            PmError::invalid(format!(
                "`{path}` is not a milestone or cycle file in a ULID directory"
            ))
        })
}

/// Read every `events/*.toml` of the object directory `dir` on disk.
///
/// # Errors
///
/// [`PmError::Malformed`] on a read failure or bad file.
pub fn read_events_on_disk(dir: &Path) -> Result<Vec<PmEvent>> {
    let events_dir = dir.join("events");
    let read = match std::fs::read_dir(&events_dir) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(PmError::malformed(
                Shown::of(&events_dir).to_string(),
                e.to_string(),
            ));
        }
    };
    let mut events = Vec::new();
    for entry in read {
        let path = entry
            .map_err(|e| PmError::malformed(Shown::of(&events_dir).to_string(), e.to_string()))?
            .path();
        let Ok(rel) = RelPath::from_host(&events_dir, &path) else {
            continue;
        };
        let Some((stem, "toml")) = rel.as_str().rsplit_once('.') else {
            continue;
        };
        let Ok(id) = stem.parse::<EventId>() else {
            continue;
        };
        let text = gob_fs::read_regular_capped(&path, gob_fs::MAX_CONFIG_BYTES)
            .map_err(|e| PmError::malformed(Shown::of(&path).to_string(), e.to_string()))?
            .ok_or_else(|| {
                PmError::malformed(Shown::of(&path).to_string(), "the event vanished")
            })?;
        events.push(PmEvent::parse(id, &text)?);
    }
    Ok(events)
}

/// Resolve a conflicted frontmatter from the events on disk: write the re-folded file to `ours`.
///
/// # Errors
///
/// As [`resolve_with`].
pub fn resolve(root: &Path, path: &str, ours: &Path) -> Result<MergeReport> {
    resolve_with(root, path, ours, Vec::new())
}

/// Resolve a conflicted frontmatter: union the events on disk with `extra`, re-fold, write to `ours`.
///
/// `root` is the work tree root, `path` the repo-relative path git passes as `%P`;
/// `extra` holds events read from the merged commits (duplicates by id are dropped).
///
/// # Errors
///
/// [`PmError::Invalid`] for a foreign path, [`PmError::Fold`] / [`PmError::Malformed`]
/// when no valid history exists, [`PmError::Malformed`] when `ours` cannot be written.
pub fn resolve_with(
    root: &Path,
    path: &str,
    ours: &Path,
    extra: Vec<PmEvent>,
) -> Result<MergeReport> {
    let (kind, id) = object_of_path(path)?;
    let dir = root
        .join(path)
        .parent()
        .map_or_else(|| root.to_path_buf(), Path::to_path_buf);
    let mut events = read_events_on_disk(&dir)?;
    let on_disk = events.len();
    let mut seen: BTreeSet<EventId> = events.iter().map(|e| e.id).collect();
    for ev in extra {
        if seen.insert(ev.id) {
            events.push(ev);
        }
    }
    let from_extra = events.len() - on_disk;
    let folded = fold(kind, id, &events)?;
    std::fs::write(ours, folded.object.render()?)
        .map_err(|e| PmError::malformed(Shown::of(ours).to_string(), e.to_string()))?;
    tracing::info!(object = %id, events = events.len(), from_extra, "frontmatter re-folded by pm merge");
    Ok(MergeReport {
        id,
        events: events.len(),
        from_extra,
    })
}

/// Re-fold the pm document at `path` from the union of the events at the `ours` and `theirs` commits.
///
/// This is the [`frob_ledger::objects::integrate::ObjectRefold`] for `Ledger::integrate_with`; the
/// error is a human-readable reason.
///
/// # Errors
///
/// A foreign path, unreadable events, or a history that does not fold.
// frob:ticket 01M5D6XE16RBFB75V1RNQ94E3K
pub fn refold_at_commits(
    ledger: &frob_ledger::Ledger,
    path: &str,
    ours: &str,
    theirs: &str,
) -> std::result::Result<String, String> {
    let (kind, id) = object_of_path(path).map_err(|e| e.to_string())?;
    let store = PmStore::new(ledger);
    let mut events = store
        .read_events_at(ours, kind, id)
        .map_err(|e| e.to_string())?;
    let mut seen: BTreeSet<EventId> = events.iter().map(|e| e.id).collect();
    for ev in store
        .read_events_at(theirs, kind, id)
        .map_err(|e| e.to_string())?
    {
        if seen.insert(ev.id) {
            events.push(ev);
        }
    }
    let folded = fold(kind, id, &events).map_err(|e| e.to_string())?;
    tracing::debug!(object = %id, events = events.len(), "pm document refolded for integrate");
    folded.object.render().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MB8BXAPAME6BSFNSGRFVRAMW
    // frob:tests crates/frob-pm/src/merge.rs::object_of_path
    #[test]
    fn a_milestone_path_names_its_kind_and_id() {
        let id = ObjectId::mint();
        let (kind, got) = object_of_path(&format!("_milestones/{id}/milestone.md")).unwrap();
        assert_eq!(kind, ObjectKind::Milestone);
        assert_eq!(got, id);
    }

    // frob:ticket 01MB8BXAPAME6BSFNSGRFVRAMW
    // frob:tests crates/frob-pm/src/merge.rs::object_of_path
    #[test]
    fn a_cycle_path_names_its_kind() {
        let id = ObjectId::mint();
        let (kind, _) = object_of_path(&format!("_cycles/{id}/cycle.md")).unwrap();
        assert_eq!(kind, ObjectKind::Cycle);
    }

    // frob:ticket 01MB8BXAPAME6BSFNSGRFVRAMW
    // frob:tests crates/frob-pm/src/merge.rs::object_of_path
    #[test]
    fn a_path_with_a_bad_id_is_refused() {
        assert!(object_of_path("_cycles/not-a-ulid/cycle.md").is_err());
    }

    // frob:ticket 01MB8BXAPAME6BSFNSGRFVRAMW
    // frob:tests crates/frob-pm/src/merge.rs::object_of_path
    #[test]
    fn a_path_with_a_wrong_file_name_is_refused() {
        let id = ObjectId::mint();
        assert!(object_of_path(&format!("_cycles/{id}/notes.md")).is_err());
    }
}
