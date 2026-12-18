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

use std::collections::BTreeSet;
use std::path::Path;

use gob_cli::{CliError, Refusal, RefusalClass};
use gob_lock::{AGENT_PREFIX, ReviewCheck, ReviewRefusal};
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
