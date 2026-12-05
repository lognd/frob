//! The `TICK004` and `TICK005` repair: scrub absolute home paths and private terms out of committed ledger files in one forward commit.
//!
//! History is never rewritten. Every file below the tickets directory that holds an absolute
//! home path is rewritten in place through a caller-supplied text rewrite (the evidence crate's
//! `PathScrub`; this crate cannot depend on it). The rewrite is applied to the raw file text,
//! which is valid for TOML and Markdown alike because placeholders hold no quote or escape.
//!
//! Integrity rules, so a scrubbed ledger folds exactly as before:
//!
//! - An `evidence` event whose `digest` covered its inline text (or an attestation statement)
//!   gets the digest, and `size`, recomputed over the scrubbed text. A record whose digest did
//!   not match its text before is left alone: the repair never masks existing damage. A record
//!   with a `dir:` URI keeps its digest, because the artifact outside the ledger is untouched.
//! - Each affected ticket gets one audit-only `scrub` event naming the files and digests changed.
//!   The fold ignores it, including for `updated`.
//! - `ticket.md` is checked against the fold of the scrubbed events and re-rendered from the
//!   fold if the text rewrite alone left them apart.
//! - A file the rewrite cannot clear (a foreign home path it does not know) is reported, never guessed.

use std::collections::BTreeMap;

use gob_git::{CommitOptions, RelPath};

use crate::doc;
use crate::error::{LedgerError, Result};
use crate::event::{DigestChange, Event, EventBody, ScrubData};
use crate::fold::fold;
use crate::id::TicketId;
use crate::layout::{self, Layout};
use crate::ledger::Ledger;
use crate::redact::{Hit, RuleSet};

// frob:ticket 01M41RHBJ03PGD6JY0J6JTAH9Q

/// Why the audit event says files were rewritten.
pub const SCRUB_REASON: &str =
    "TICK004: absolute home paths replaced by placeholders (forward commit, history untouched)";

/// Why the audit event says private terms were replaced (the rules are named after it, by label and pattern hash).
pub const REDACT_REASON: &str =
    "TICK005: private terms replaced by their rule labels (forward commit, history untouched)";

/// The two text functions a scrub needs from the layers above this crate.
#[derive(Clone, Copy)]
pub struct ScrubTools<'a> {
    /// Rewrite absolute paths in a text (the built-in home-path rule); identity when there is nothing to do.
    pub rewrite: &'a dyn Fn(&str) -> String,
    /// Hex digest of bytes, the same function evidence records use.
    pub digest: &'a dyn Fn(&[u8]) -> String,
}

/// What [`Ledger::scrub`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScrubReport {
    /// Repo-relative paths of the files rewritten.
    pub files: Vec<String>,
    /// Tickets that received a `scrub` audit event.
    pub tickets: Vec<TicketId>,
    /// Evidence digests recomputed.
    pub digests: usize,
    /// Files that still hold a home path after the rewrite (not guessed at).
    pub unresolved: Vec<String>,
    /// The commit made, or `None` when nothing changed.
    pub commit: Option<String>,
}

/// Per-ticket bookkeeping while the scan runs.
#[derive(Default)]
struct Touched {
    files: Vec<RelPath>,
    digests: Vec<DigestChange>,
    /// Rules that fired in this ticket's files (labels and hashes, never terms).
    rules: std::collections::BTreeSet<Hit>,
    /// New text by repository path.
    new_text: BTreeMap<String, String>,
}

impl Ledger {
    /// Scrub every ledger file at the tip that holds an absolute home path or a local private term, in one commit.
    ///
    /// One engine: detection and the audit come from the local [`RuleSet`] plus the built-in home-path
    /// rule; the home-path rewrite is `tools.rewrite`, private terms become their rule labels.
    /// Idempotent: a clean ledger yields an empty report and no commit.
    ///
    /// # Errors
    ///
    /// Git read or commit failures, or a ticket whose scrubbed events no longer fold.
    // frob:ticket 01M91AAH7FTKCRJCEXS4ZW20G1
    pub fn scrub(&self, tools: &ScrubTools<'_>) -> Result<ScrubReport> {
        self.scrub_traced(tools, &mut || {})
    }

    /// [`Self::scrub`] with `after_plan()` invoked once per attempt after the rewrite is planned and
    /// before it is committed; tests use it to land a concurrent writer deterministically.
    ///
    /// The commit lands only on the tip the plan was read from; when another writer moved the ref
    /// the whole scan is redone over the new tip, so a concurrent edit is never overwritten with a
    /// stale rewrite.
    ///
    /// # Errors
    ///
    /// As [`Self::scrub`], and a tip-race error when every attempt lost the race.
    // frob:ticket 01M91AAH7FTKCRJCEXS4ZW20G1
    // frob:ticket 01M92B483BDM4JKCKBEDFHEGZM
    pub fn scrub_traced(
        &self,
        tools: &ScrubTools<'_>,
        after_plan: &mut dyn FnMut(),
    ) -> Result<ScrubReport> {
        for attempt in 0..crate::ledger::TIP_RETRIES {
            match self.scrub_once(tools, after_plan) {
                Err(LedgerError::Git(gob_git::GitError::TipMoved { .. })) => {
                    tracing::debug!(attempt, "ledger tip moved during a scrub; scanning again");
                    std::thread::sleep(crate::ledger::tip_backoff(attempt));
                }
                other => return other,
            }
        }
        let ref_name = self.ledger_write_ref().unwrap_or_default();
        // frob:ticket 01M92B483BDM4JKCKBEDFHEGZM
        tracing::error!(
            %ref_name,
            attempts = crate::ledger::TIP_RETRIES,
            "scrub gave up: the ledger tip moved under every attempt; nothing was rewritten, run it again"
        );
        Err(crate::ledger::tip_exhausted(ref_name))
    }

    /// One scan-and-commit pass of [`Self::scrub_traced`] over the tip it reads.
    fn scrub_once(
        &self,
        tools: &ScrubTools<'_>,
        after_plan: &mut dyn FnMut(),
    ) -> Result<ScrubReport> {
        let rules = self.redaction()?.clone().with_home_path();
        let mut report = ScrubReport::default();
        let ref_name = self.ledger_write_ref()?;
        let Some(tip) = self.tip_of(&ref_name)? else {
            return Ok(report);
        };
        let hex = tip.to_string();
        let spec = self.tree_spec(&hex);
        let prefix = self.tree_prefix();
        let owners = self.owners_at(&hex)?;
        let mut changes: Vec<(RelPath, Option<Vec<u8>>)> = Vec::new();
        let mut touched: BTreeMap<TicketId, Touched> = BTreeMap::new();
        let mut others: Vec<String> = Vec::new();
        let mut budget = crate::ledger::BranchBudget::scan();
        let blobs = self.list_blobs(&spec)?;
        budget.charge_files(blobs.len())?;
        for (rel, oid) in blobs {
            let path = format!("{prefix}{rel}");
            let bytes = self.blob_bytes(&oid)?;
            budget.charge_bytes(bytes.len())?;
            let fired = rules.hits(&bytes);
            if fired.is_empty() {
                continue;
            }
            let Ok(old) = String::from_utf8(bytes) else {
                tracing::warn!(
                    path,
                    "ledger file with a redaction hit is not UTF-8; left alone"
                );
                report.unresolved.push(path);
                continue;
            };
            let rel_path = RelPath::new(path.clone())?;
            let Some((new, digests)) = rewrite_file(&rel_path, &old, tools, &rules) else {
                tracing::warn!(
                    path,
                    "a redaction hit survives the rewrite; reported, not guessed"
                );
                report.unresolved.push(path);
                continue;
            };
            report.digests += digests.len();
            match owners.owner(&rel) {
                Some(id) => {
                    let t = touched.entry(id).or_default();
                    t.files.push(rel_path.clone());
                    t.digests.extend(digests);
                    t.rules.extend(fired);
                    t.new_text.insert(path.clone(), new.clone());
                }
                None => others.push(path.clone()),
            }
            changes.push((rel_path, Some(new.into_bytes())));
            report.files.push(path);
        }
        if changes.is_empty() {
            tracing::info!(
                unresolved = report.unresolved.len(),
                "ledger scrub: nothing to change"
            );
            return Ok(report);
        }
        self.audit_touched(&hex, &touched, &mut changes, &mut report)?;
        let message = format!(
            "tickets(scrub): home paths and private terms removed from {} files ({} tickets, {} digests recomputed)",
            report.files.len(),
            report.tickets.len(),
            report.digests
        );
        let opts = CommitOptions {
            cas_retries: self.config().cas_retries,
            author: None,
        };
        after_plan();
        let out =
            self.repo()
                .commit_paths_expecting(&ref_name, Some(tip), &changes, &message, &opts)?;
        tracing::info!(
            commit = %out.oid,
            files = report.files.len(),
            tickets = report.tickets.len(),
            digests = report.digests,
            others = others.len(),
            unresolved = report.unresolved.len(),
            "ledger scrubbed in one commit"
        );
        report.commit = Some(out.oid.to_string());
        Ok(report)
    }

    /// Settle each touched ticket and add its audit-only `scrub` event to `changes`.
    fn audit_touched(
        &self,
        hex: &str,
        touched: &BTreeMap<TicketId, Touched>,
        changes: &mut Vec<(RelPath, Option<Vec<u8>>)>,
        report: &mut ScrubReport,
    ) -> Result<()> {
        let actor = self.actor()?;
        for (id, t) in touched {
            self.settle_ticket(hex, *id, t, changes)?;
            let ev = Event::new(
                self.now(),
                &actor,
                EventBody::Scrub(ScrubData {
                    reason: reason_of(&t.rules),
                    files: t.files.clone(),
                    digests: t.digests.clone(),
                }),
            );
            changes.push((
                RelPath::new(format!("{}/{}", self.events_dir_of(*id), ev.file_name()))?,
                Some(ev.to_toml()?.into_bytes()),
            ));
            report.tickets.push(*id);
        }
        Ok(())
    }

    /// Make `ticket.md` of `id` agree with the fold of its scrubbed events, when it agreed with the unscrubbed fold.
    fn settle_ticket(
        &self,
        hex: &str,
        id: TicketId,
        touched: &Touched,
        changes: &mut Vec<(RelPath, Option<Vec<u8>>)>,
    ) -> Result<()> {
        let old_events = self.read_events_at(hex, id)?;
        let was_clean =
            self.read_ticket_at(hex, id)?.as_ref() == Some(&fold(id, &old_events)?.ticket);
        let events_dir = self.events_dir_of(id);
        let mut events = Vec::with_capacity(old_events.len());
        for ev in old_events {
            let rel = format!("{events_dir}/{}", ev.file_name());
            events.push(match touched.new_text.get(&rel) {
                Some(text) => Event::parse(ev.id, text)?,
                None => ev,
            });
        }
        let folded = fold(id, &events)?.ticket;
        let Some(label) = self.ticket_file_at(hex, id, None)? else {
            return Ok(());
        };
        let text = match touched.new_text.get(&label) {
            Some(t) => t.clone(),
            None => match self.text(hex, &label)? {
                Some(t) => t,
                None => return Ok(()),
            },
        };
        let agrees = doc::parse(&label, &text).is_ok_and(|t| t == folded);
        if was_clean && !agrees {
            tracing::info!(ticket = %id, "scrubbed ticket.md re-rendered from the fold of its scrubbed events");
            changes.retain(|(p, _)| p.as_str() != label);
            changes.push((
                RelPath::new(label)?,
                Some(doc::render(&folded)?.into_bytes()),
            ));
        }
        Ok(())
    }
}

/// The audit reason for a ticket: the home-path text, the private-term text, and the rules by label and hash.
fn reason_of(rules: &std::collections::BTreeSet<Hit>) -> String {
    let home = rules.iter().any(|h| h.builtin);
    let private: Vec<String> = rules
        .iter()
        .filter(|h| !h.builtin)
        .map(Hit::to_string)
        .collect();
    match (home, private.is_empty()) {
        (_, true) => SCRUB_REASON.to_owned(),
        (false, false) => format!("{REDACT_REASON}: {}", private.join(", ")),
        (true, false) => format!("{SCRUB_REASON}; {REDACT_REASON}: {}", private.join(", ")),
    }
}

/// Which ticket each file of a ledger tree belongs to, in either layout.
struct Owners {
    layout: Layout,
    /// Branch layout only: ticket file path (branch relative) to its ticket.
    files: BTreeMap<String, TicketId>,
}

impl Owners {
    /// The ticket owning `rel` (relative to the ledger tree), if any.
    fn owner(&self, rel: &str) -> Option<TicketId> {
        let mut parts = rel.split('/');
        match self.layout {
            Layout::Dir => parts.next()?.parse().ok(),
            Layout::Branch => match parts.next()? {
                layout::EVENTS_DIR => parts.next()?.parse().ok(),
                _ => self.files.get(rel).copied(),
            },
        }
    }
}

impl Ledger {
    /// The file-to-ticket map of the tree at `hex`.
    fn owners_at(&self, hex: &str) -> Result<Owners> {
        let files = match self.layout() {
            Layout::Dir => BTreeMap::new(),
            Layout::Branch => self
                .branch_scan_at(hex)?
                .files
                .iter()
                .map(|(id, p)| (p.clone(), *id))
                .collect(),
        };
        Ok(Owners {
            layout: self.layout(),
            files,
        })
    }

    /// The revision spec of the ledger tree at `hex`.
    pub(crate) fn tree_spec(&self, hex: &str) -> String {
        match self.layout() {
            Layout::Dir => format!("{hex}:{}", self.config().dir),
            Layout::Branch => hex.to_owned(),
        }
    }

    /// Repository path of the directory holding the event files of `id`.
    fn events_dir_of(&self, id: TicketId) -> String {
        match self.layout() {
            Layout::Dir => format!("{}/{id}/events", self.config().dir),
            Layout::Branch => layout::branch_events_dir(id),
        }
    }
}

/// Whether the repository path is an event file of either layout.
fn is_event_path(path: &str) -> bool {
    path.contains("/events/") || path.starts_with(".events/")
}

/// The rewritten text of one file and the digests recomputed in it; `None` when a home path survives.
fn rewrite_file(
    path: &RelPath,
    old: &str,
    tools: &ScrubTools<'_>,
    rules: &RuleSet,
) -> Option<(String, Vec<DigestChange>)> {
    let mut new = rules.apply_private(&(tools.rewrite)(old));
    if new == old || !rules.hits(new.as_bytes()).is_empty() {
        return None;
    }
    let mut digests = Vec::new();
    if is_event_path(path.as_str())
        && let Some(change) = recompute_digest(path, old, &mut new, tools)
    {
        digests.push(change);
    }
    Some((new, digests))
}

/// For an evidence event whose digest covered its text, edit `new` so the digest and size cover the scrubbed text.
fn recompute_digest(
    path: &RelPath,
    old: &str,
    new: &mut String,
    tools: &ScrubTools<'_>,
) -> Option<DigestChange> {
    let before: toml::Table = old.parse().ok()?;
    let after: toml::Table = new.parse().ok()?;
    if before.get("kind")?.as_str()? != "evidence" {
        return None;
    }
    let old_digest = before.get("digest")?.as_str()?.to_owned();
    let (was, now) = covered_text(&before, &after)?;
    if (tools.digest)(was.as_bytes()) != old_digest || was == now {
        return None;
    }
    let new_digest = (tools.digest)(now.as_bytes());
    let size_was = i64::try_from(was.len()).ok()?;
    let resize = before.get("size").and_then(toml::Value::as_integer) == Some(size_was);
    let edited = edit_top_level(
        new,
        &old_digest,
        &new_digest,
        resize.then_some((was.len(), now.len())),
    );
    let check: toml::Table = edited.parse().ok()?;
    let sized = !resize
        || check.get("size").and_then(toml::Value::as_integer) == i64::try_from(now.len()).ok();
    if check.get("digest")?.as_str()? != new_digest || !sized {
        tracing::warn!(path = %path, "digest edit did not verify; digest left as it was");
        return None;
    }
    *new = edited;
    tracing::info!(path = %path, old = %old_digest, new = %new_digest, "evidence digest recomputed over scrubbed text");
    Some(DigestChange {
        file: path.clone(),
        old: old_digest,
        new: new_digest,
    })
}

/// The text a record's digest covers, before and after: the inline transcript or the attestation statement.
fn covered_text(before: &toml::Table, after: &toml::Table) -> Option<(String, String)> {
    let get = |t: &toml::Table| -> Option<String> {
        if let Some(s) = t.get("inline").and_then(toml::Value::as_str) {
            return Some(s.to_owned());
        }
        t.get("attestation")?
            .get("statement")?
            .as_str()
            .map(str::to_owned)
    };
    Some((get(before)?, get(after)?))
}

/// Replace the top-level `digest = "<old>"` line (and `size = N` when asked), skipping multi-line string bodies.
fn edit_top_level(
    text: &str,
    old_digest: &str,
    new_digest: &str,
    size: Option<(usize, usize)>,
) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    for line in text.split_inclusive('\n') {
        let quotes = line.matches("\"\"\"").count();
        let mut line_out = line.to_owned();
        if !in_string {
            if line.trim_end() == format!("digest = \"{old_digest}\"") {
                line_out = format!("digest = \"{new_digest}\"\n");
            } else if let Some((was, now)) = size
                && line.trim_end() == format!("size = {was}")
            {
                line_out = format!("size = {now}\n");
            }
        }
        if quotes % 2 == 1 {
            in_string = !in_string;
        }
        out.push_str(&line_out);
    }
    out
}
