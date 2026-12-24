//! `TICK008`: only a reindex commit may rename or delete a ticket file or touch an existing event file.
// frob:ticket 01M3ZX86W1P62F80ZNR17Q0SQ9

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use gob_git::Oid;
use gob_rules::{Finding, Severity};

use crate::error::Result;
use crate::layout::Layout;
use crate::ledger::Ledger;
use crate::legacy::{Tick008, id_of};
use crate::reindex::GENERATED_MARKER_PREFIX;
use crate::replay::reindex_trailer;

/// How many of the newest first-parent commits one check inspects.
const SCAN_LIMIT: usize = 100;
/// Trailer key that lets one ledger commit move or edit files outside a reindex; its value is the reason.
const ALLOW_TRAILER: &str = "Frob-Allow-Move:";
/// Subjects of commits that rewrite or relocate ledger files by design.
const EXEMPT_SUBJECTS: &[&str] = &[
    "tickets(scrub)",
    "tickets(migrate)",
    "tickets(init)",
    "tickets(reconcile)",
    // frob:ticket 01M4P1YV1XW7SSAX0RGESD8FAR
    crate::archive::ARCHIVE_SUBJECT,
];

/// Whether a commit message carries a non-empty `Frob-Allow-Move:` trailer.
fn allow_trailer(message: &str) -> bool {
    message
        .lines()
        .rev()
        .find_map(|l| l.strip_prefix(ALLOW_TRAILER))
        .is_some_and(|v| !v.trim().is_empty())
}

/// The blob listing of each commit tree read so far, shared by the scan and its revert check.
type Listing = BTreeMap<String, Oid>;
type Listings = HashMap<Oid, Arc<Listing>>;

/// Paths whose blob differs between two trees (added, removed or changed).
fn changed_paths(before: &BTreeMap<String, Oid>, after: &BTreeMap<String, Oid>) -> Vec<String> {
    before
        .keys()
        .chain(after.keys())
        .filter(|p| before.get(*p) != after.get(*p))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

impl Ledger {
    /// Whether `after` (a commit's tree) restores, on every path it changed, the state before an earlier commit.
    fn reverts_earlier(
        &self,
        before: &BTreeMap<String, Oid>,
        after: &BTreeMap<String, Oid>,
        older: &[gob_git::CommitInfo],
        listings: &mut Listings,
    ) -> Result<bool> {
        let mine = changed_paths(before, after);
        if mine.is_empty() {
            return Ok(false);
        }
        for r in older {
            let [rp] = r.parents.as_slice() else {
                continue;
            };
            let (r_before, r_after) = (
                self.blob_ids_cached(listings, rp)?,
                self.blob_ids_cached(listings, &r.id)?,
            );
            let theirs = changed_paths(&r_before, &r_after);
            if mine
                .iter()
                .all(|p| theirs.contains(p) && after.get(p) == r_before.get(p))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn blob_ids_at(&self, commit: &Oid) -> Result<BTreeMap<String, Oid>> {
        Ok(self
            .list_blobs(&format!("{commit}^{{tree}}"))?
            .into_iter()
            .collect())
    }

    /// [`Self::blob_ids_at`], reading each commit's tree once however many scans ask for it.
    fn blob_ids_cached(
        &self,
        listings: &mut Listings,
        commit: &Oid,
    ) -> Result<Arc<BTreeMap<String, Oid>>> {
        if let Some(hit) = listings.get(commit) {
            return Ok(hit.clone());
        }
        let ids = Arc::new(self.blob_ids_at(commit)?);
        listings.insert(*commit, ids.clone());
        Ok(ids)
    }

    // frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
    /// Read the trees of `commits` side by side, each on its own clone of the repository, into `listings`.
    ///
    /// A listing that fails is left out, so the scan meets (and reports) the same error when it asks for it.
    fn prefetch_listings(&self, commits: &[Oid], listings: &mut Listings) {
        let mut want: Vec<Oid> = Vec::new();
        for c in commits {
            if !listings.contains_key(c) && !want.contains(c) {
                want.push(*c);
            }
        }
        let workers = std::thread::available_parallelism()
            .map_or(1, std::num::NonZero::get)
            .clamp(1, 8)
            .min(want.len());
        if workers <= 1 {
            return;
        }
        let chunk = want.len().div_ceil(workers);
        let parts: Vec<Vec<(Oid, Arc<Listing>)>> = std::thread::scope(|scope| {
            let handles: Vec<_> = want
                .chunks(chunk)
                .map(|part| {
                    let repo = self.repo().clone();
                    scope.spawn(move || {
                        part.iter()
                            .filter_map(|c| {
                                let blobs = repo.blobs_at(&format!("{c}^{{tree}}")).ok()?;
                                Some((*c, Arc::new(blobs.into_iter().collect())))
                            })
                            .collect()
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
                .collect()
        });
        for (c, ids) in parts.into_iter().flatten() {
            self.count_git_read();
            listings.insert(c, ids);
        }
    }

    /// Whether the scan diffs `c` against its single parent (not a merge, root, reindex, allowed or exempt commit).
    fn is_scanned(c: &gob_git::CommitInfo) -> bool {
        let subject = c.message.lines().next().unwrap_or_default();
        c.parents.len() == 1
            && reindex_trailer(&c.message).is_none()
            && !allow_trailer(&c.message)
            && !EXEMPT_SUBJECTS.iter().any(|s| subject.starts_with(s))
    }

    // frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
    /// `TICK008` findings for the newest non-reindex commits of the ledger branch; none outside the branch layout.
    ///
    /// # Errors
    ///
    /// Git read failures.
    pub fn move_outside_reindex_findings(&self) -> Result<Vec<Finding>> {
        // frob:ticket 01M3ZX86W1P62F80ZNR17Q0SQ9
        if self.layout() != Layout::Branch {
            return Ok(Vec::new());
        }
        let ref_name = self.ledger_ref()?;
        let Some(tip) = self.tip_of(&ref_name)? else {
            return Ok(Vec::new());
        };
        let commits = self
            .repo()
            .first_parent_commits(&tip.to_string(), SCAN_LIMIT)?;
        let mut out = Vec::new();
        let mut listings = Listings::new();
        let scanned: Vec<Oid> = commits
            .iter()
            .filter(|c| Self::is_scanned(c))
            .flat_map(|c| [c.parents[0], c.id])
            .collect();
        self.prefetch_listings(&scanned, &mut listings);
        for (i, c) in commits.iter().enumerate() {
            let subject = c.message.lines().next().unwrap_or_default();
            // A merge or root commit has no single parent to diff against.
            let [parent] = c.parents.as_slice() else {
                continue;
            };
            if reindex_trailer(&c.message).is_some()
                || allow_trailer(&c.message)
                || EXEMPT_SUBJECTS.iter().any(|s| subject.starts_with(s))
            {
                continue;
            }
            let (before, after) = (
                self.blob_ids_cached(&mut listings, parent)?,
                self.blob_ids_cached(&mut listings, &c.id)?,
            );
            let mut bad: Vec<String> = Vec::new();
            for (path, oid) in before.iter() {
                let kept = after.get(path);
                if path.starts_with(".events/") {
                    if kept != Some(oid) {
                        bad.push(format!("changed event {path}"));
                    }
                } else if kept.is_none()
                    && std::path::Path::new(path)
                        .extension()
                        .is_some_and(|e| e == "md")
                    && !self
                        .repo()
                        .read_blob_capped(oid, crate::ledger::MAX_BLOB_BYTES)?
                        .starts_with(GENERATED_MARKER_PREFIX.as_bytes())
                {
                    bad.push(format!("moved or deleted {path}"));
                }
            }
            if bad.is_empty() {
                continue;
            }
            if self.reverts_earlier(&before, &after, &commits[i + 1..], &mut listings)? {
                tracing::info!(commit = %c.id, "ledger revert of an earlier commit tolerated");
                continue;
            }
            let at = format!("ledger commit {}", c.id.to_hex_with_len(12));
            let msg = format!(
                "{at} (`{subject}`) is not a reindex commit but {} ({} in all); \
                 ticket files move only in a `Frob-Reindex` commit and events are append-only",
                bad[..bad.len().min(3)].join(", "),
                bad.len()
            );
            out.push(Finding::new(
                id_of(&Tick008),
                Severity::Error,
                None,
                msg,
                &at,
            ));
        }
        tracing::info!(findings = out.len(), "move-outside-reindex scan finished");
        Ok(out)
    }
}
