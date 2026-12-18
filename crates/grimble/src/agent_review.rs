//! A reviewer agent as the approver of capability grants (owner rule 2026-12-17; design:
//! docs/design/grimble/independent-approval.md).
//!
//! An agent may record `grimble approve grants` only as a *separate* reviewer: it names itself with
//! `--reviewer-agent NAME`, the owner has listed NAME under `[evidence] reviewer_agents` in the
//! `frob.toml` at the base ref (the shared core is `gob-review`), it quotes the digest of exactly
//! what it reviewed, NAME is none of the
//! authors of the pending grants' source files, and it gives a reason that says something. Every
//! doubt refuses; with no flag the human-only path in [`crate::presence`] is unchanged.

// frob:ticket 01MA0G55T476Y9B63SQ63D9BSC

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use gob_cli::{CliError, Refusal, RefusalClass};
use gob_lock::{AGENT_PREFIX, Packet, ReviewCheck, ReviewRefusal};
use grimble_bind::grant_ack::Pending;

/// The reviewer agent an approval is recorded for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentReview {
    /// The name the reviewer gave itself (`--reviewer-agent`).
    pub name: String,
    /// The digest of the pending grants it reviewed (`--reviewed-digest`).
    pub digest: Option<String>,
}

/// The digest of exactly what a reviewer is asked to approve: each pending grant and the bytes of
/// the source file it is stated in.
///
/// # Errors
///
/// An internal error when a source file cannot be read.
pub fn target_digest(root: &Path, pending: &[Pending]) -> Result<String, CliError> {
    let mut rows: Vec<String> = pending
        .iter()
        .map(|p| format!("{}\0{}\0{:?}\0{}", p.node, p.name, p.kind, p.site.0))
        .collect();
    rows.sort();
    let files: BTreeSet<&str> = pending.iter().map(|p| p.site.0.as_str()).collect();
    let mut hasher = blake3::Hasher::new();
    for r in &rows {
        hasher.update(r.as_bytes());
        hasher.update(b"\n");
    }
    for f in files {
        let bytes = std::fs::read(root.join(f)).map_err(CliError::internal)?;
        hasher.update(f.as_bytes());
        hasher.update(b"\0");
        hasher.update(&bytes);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

/// The approver identity recorded for a reviewer agent, or the refusal that says why it may not approve.
///
/// A dry run never reaches here. `pending` empty means nothing is approved, so only the name and
/// the reason are checked.
///
/// # Errors
///
/// `E-REVIEW-REASON`, `E-REVIEW-NOT-LISTED`, `E-REVIEW-DIGEST`, `E-REVIEW-AUTHOR-UNKNOWN` or
/// `E-REVIEW-SELF`, each a refusal.
// frob:ticket 01MA5JVHJQ807ZJ4Y8KKPKAMBM
pub fn authorize_agent(
    root: &Path,
    agent: &AgentReview,
    reason: &str,
    pending: &[Pending],
    digest: &str,
) -> Result<String, CliError> {
    let reviewers = gob_review::reviewers_at_base(root);
    let check = ReviewCheck {
        name: &agent.name,
        reason: Some(reason),
        listed: &reviewers.names,
        base_ref: reviewers.base_ref.as_deref(),
        quoted: agent.digest.as_deref(),
        expected: digest,
        noun: "pending grants",
        extra_stock: &["grant", "grants"],
    };
    let refuse = |r: ReviewRefusal| {
        tracing::warn!(code = r.code, "reviewer agent refused");
        CliError::from(
            Refusal::new(
                r.code,
                RefusalClass::GuardNeedsAction,
                format!("{}: {}", r.code, r.message),
            )
            .with_remedy(r.remedy),
        )
    };
    if pending.is_empty() {
        gob_lock::check_reason(check.reason, check.extra_stock).map_err(refuse)?;
        gob_lock::check_listed(&check).map_err(refuse)?;
        return Ok(format!("{AGENT_PREFIX}{}", check.name.trim()));
    }
    let files: BTreeSet<String> = pending.iter().map(|p| p.site.0.clone()).collect();
    gob_lock::authorize(&check, || gob_review::authors_of(root, &files)).map_err(refuse)
}

/// `--review`, `--reviewer` and `--verdict` of `grimble approve grants`: the runner-judged path.
#[derive(Debug, Clone, Default)]
pub struct Judged {
    /// Launch the base ref's `[review] runner`.
    pub review: bool,
    /// The listed reviewer the verdict is from (default `[review] reviewer`).
    pub reviewer: Option<String>,
    /// A verdict document from an external reviewer.
    pub verdict_file: Option<PathBuf>,
}

/// What a judged approval records on each grant row.
#[derive(Debug, Clone)]
pub struct Granted {
    /// The principal (`agent:NAME`).
    pub who: String,
    /// The subject digest (`reviewed`).
    pub reviewed: String,
    /// The stored verdict's digest.
    pub verdict: String,
    /// The verdict documents to commit, by digest.
    pub docs: BTreeMap<String, String>,
}

const KEY: &str = "grants";

/// The packet of the pending grants: one packet, class `grant`, fingerprinted by the target digest.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
#[must_use]
pub fn grant_packet(pending: &[Pending], digest: &str, reason: &str) -> Packet {
    let mut diff: Vec<String> = pending
        .iter()
        .map(|p| format!("{:?} {}: {} in {}", p.kind, p.node, p.name, p.site.0))
        .collect();
    diff.sort();
    Packet {
        class: "grant".to_owned(),
        subject: "pending grants".to_owned(),
        fingerprint: digest.to_owned(),
        claim: BTreeMap::from([("reason".to_owned(), reason.to_owned())]),
        derived: BTreeMap::from([("count".to_owned(), pending.len().to_string())]),
        diff: diff.join("\n"),
        history: Vec::new(),
        probes: Vec::new(),
    }
}

/// Judge the pending grants through the one review path of [`gob_review`], then recheck (`fresh`
/// re-binds and returns the current pending grants) that nothing moved while it was under review.
///
/// # Errors
///
/// An `E-REVIEW-*` refusal; nothing is written.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
pub fn judge_grants(
    root: &Path,
    j: &Judged,
    reason: &str,
    pending: &[Pending],
    digest: &str,
    fresh: &dyn Fn() -> Result<(Vec<Pending>, String), CliError>,
) -> Result<Granted, CliError> {
    let refuse = |r: ReviewRefusal| {
        CliError::from(
            Refusal::new(
                r.code,
                RefusalClass::GuardNeedsAction,
                format!("{}: {}", r.code, r.message),
            )
            .with_remedy(r.remedy),
        )
    };
    let cfg = gob_review::review_at_base(root);
    let reviewers = gob_review::reviewers_at_base(root);
    let files: BTreeSet<String> = pending.iter().map(|p| p.site.0.clone()).collect();
    let packets = BTreeMap::from([(KEY.to_owned(), grant_packet(pending, digest, reason))]);
    let req = gob_review::Request {
        root,
        name: j.reviewer.clone().or_else(|| cfg.reviewer.clone()),
        cfg: &cfg,
        listed: &reviewers.names,
        base_ref: reviewers.base_ref.as_deref(),
        review: j.review,
        verdict_file: j.verdict_file.as_deref(),
        reason: Some(reason),
        files: &files,
        extra_stock: &["grant", "grants"],
    };
    let done = gob_review::review_packets(&req, &packets).map_err(refuse)?;
    let (now_pending, now_digest) = fresh()?;
    let now = BTreeMap::from([(
        KEY.to_owned(),
        grant_packet(&now_pending, &now_digest, reason).subject_digest(),
    )]);
    gob_review::recheck(&packets, &now).map_err(refuse)?;
    let (reviewed, verdict) = done.marks.get(KEY).cloned().unwrap_or_default();
    Ok(Granted {
        who: done.principal,
        reviewed,
        verdict,
        docs: done.docs,
    })
}
