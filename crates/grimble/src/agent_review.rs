//! A reviewer agent as the approver of capability grants (owner rule 2026-12-17; design:
//! docs/design/grimble/independent-approval.md).
//!
//! An agent may record `grimble approve grants` only as a *separate* reviewer: it names itself with
//! `--reviewer-agent NAME`, the owner has listed NAME under `[evidence] reviewer_agents` in the
//! committed `frob.toml`, it quotes the digest of exactly what it reviewed, NAME is none of the
//! authors of the pending grants' source files, and it gives a reason that says something. Every
//! doubt refuses; with no flag the human-only path in [`crate::presence`] is unchanged.

// frob:ticket 01MA0G55T476Y9B63SQ63D9BSC

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use gob_cli::{CliError, Refusal, RefusalClass};
use gob_exec::Outcome as ExecOutcome;
use gob_git::{Repo, git_spec};
use grimble_bind::grant_ack::{self, Pending};

/// The reviewer agent an approval is recorded for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentReview {
    /// The name the reviewer gave itself (`--reviewer-agent`).
    pub name: String,
    /// The digest of the pending grants it reviewed (`--reviewed-digest`).
    pub digest: Option<String>,
}

/// Words that carry no review: a reason made only of these (or with fewer than three others) is a stock phrase.
const STOCK_WORDS: &[&str] = &[
    "lgtm",
    "ok",
    "okay",
    "approved",
    "approve",
    "approving",
    "reviewed",
    "review",
    "ack",
    "acknowledged",
    "looks",
    "good",
    "great",
    "fine",
    "to",
    "me",
    "verified",
    "checked",
    "done",
    "and",
    "it",
    "i",
    "the",
    "a",
    "this",
    "all",
    "grant",
    "grants",
    "no",
    "issues",
    "concerns",
    "test",
    "yes",
    "please",
    "thanks",
    "ship",
    "is",
    "are",
    "was",
    "have",
    "has",
    "as",
];

fn refuse(code: &'static str, mut why: String, remedy: &str) -> CliError {
    why.insert_str(0, &format!("{code}: "));
    Refusal::new(code, RefusalClass::GuardNeedsAction, why)
        .with_remedy(remedy)
        .into()
}

/// Whether `reason` is a real review statement: long enough and not made of stock phrases.
///
/// # Errors
///
/// `E-REVIEW-REASON` for an empty, short or stock reason.
pub fn check_reason(reason: &str) -> Result<(), CliError> {
    let words: Vec<String> = reason
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let substantive = words
        .iter()
        .filter(|w| !STOCK_WORDS.contains(&w.as_str()))
        .count();
    if reason.trim().chars().count() < 20 || substantive < 3 {
        return Err(refuse(
            "E-REVIEW-REASON",
            "a reviewer agent's reason must say what it checked (at least 20 characters and three words that are not stock phrases such as \"lgtm\" or \"reviewed and approved\")".to_owned(),
            "rerun with --reason naming the grants, the use sites and the narrowest selector you checked",
        ));
    }
    Ok(())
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

/// The lowercase identifiers a git identity answers to: its name, its address and the part
/// before the `@`.
fn identity_tokens(name: &str, email: &str, out: &mut BTreeSet<String>) {
    for t in [name, email, email.split('@').next().unwrap_or_default()] {
        let t = t.trim().to_lowercase();
        if !t.is_empty() {
            out.insert(t);
        }
    }
}

/// Trailer keys that name a party that produced the change.
const AUTHOR_TRAILERS: &[&str] = &[
    "co-authored-by",
    "authored-by",
    "author",
    "agent",
    "builder",
    "generated-by",
    "signed-off-by",
];

fn trailer_tokens(body: &str, out: &mut BTreeSet<String>) {
    for line in body.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        if !AUTHOR_TRAILERS.contains(&key.trim().to_lowercase().as_str()) {
            continue;
        }
        let (name, email) = value
            .split_once('<')
            .map_or((value, ""), |(n, e)| (n, e.trim_end_matches('>')));
        identity_tokens(name, email, out);
        let whole = value.trim().to_lowercase();
        if !whole.is_empty() {
            out.insert(whole);
        }
    }
}

fn git_out(repo: &Repo, root: &Path, args: &[&str]) -> Result<String, CliError> {
    let spec = git_spec(root, args.iter().copied(), Duration::from_secs(30));
    let out = repo.runner().run(&spec).map_err(CliError::internal)?;
    if matches!(out.status, ExecOutcome::Exited(0)) {
        Ok(out.stdout_raw)
    } else {
        Err(CliError::internal(format!("git {args:?} failed")))
    }
}

/// Everyone who authored or committed the files, as lowercase identifiers.
///
/// # Errors
///
/// `E-REVIEW-AUTHOR-UNKNOWN` when a file is uncommitted, has unstaged or staged changes, or has no
/// history: the author cannot be determined, so nobody may approve it as an agent.
pub fn authors_of(root: &Path, files: &BTreeSet<&str>) -> Result<BTreeSet<String>, CliError> {
    let unknown = |why: String| {
        refuse(
            "E-REVIEW-AUTHOR-UNKNOWN",
            why,
            "commit the grant source files, then rerun; an author that git cannot show is treated as the reviewer",
        )
    };
    let repo = Repo::discover(root).map_err(|_| {
        unknown(
            "the repository is not a git checkout, so the author of the grants is unknown"
                .to_owned(),
        )
    })?;
    let mut out = BTreeSet::new();
    for f in files {
        let dirty = git_out(&repo, root, &["status", "--porcelain", "--", f])?;
        if !dirty.trim().is_empty() {
            return Err(unknown(format!(
                "`{f}` has uncommitted changes, so its author is not yet recorded"
            )));
        }
        let log = git_out(
            &repo,
            root,
            &[
                "log",
                "--format=%an%x1f%ae%x1f%cn%x1f%ce%x1f%B%x1e",
                "--",
                f,
            ],
        )?;
        let mut any = false;
        for rec in log.split('\u{1e}').filter(|r| !r.trim().is_empty()) {
            any = true;
            let mut parts = rec.splitn(5, '\u{1f}');
            let (an, ae, cn, ce) = (
                parts.next().unwrap_or_default(),
                parts.next().unwrap_or_default(),
                parts.next().unwrap_or_default(),
                parts.next().unwrap_or_default(),
            );
            identity_tokens(an, ae, &mut out);
            identity_tokens(cn, ce, &mut out);
            trailer_tokens(parts.next().unwrap_or_default(), &mut out);
        }
        if !any {
            return Err(unknown(format!(
                "`{f}` has no commit, so its author is unknown"
            )));
        }
    }
    if let Some((n, e)) = repo.config_user() {
        identity_tokens(&n, &e, &mut out);
    }
    Ok(out)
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
pub fn authorize_agent(
    root: &Path,
    agent: &AgentReview,
    reason: &str,
    pending: &[Pending],
    digest: &str,
) -> Result<String, CliError> {
    check_reason(reason)?;
    let name = agent.name.trim();
    require_listed(root, name)?;
    if pending.is_empty() {
        return Ok(format!("{}{name}", grant_ack::AGENT_PREFIX));
    }
    require_digest(agent, digest)?;
    require_not_author(root, name, pending)?;
    Ok(format!("{}{name}", grant_ack::AGENT_PREFIX))
}

/// `E-REVIEW-NOT-LISTED` unless `name` is a well-formed name the committed `reviewer_agents` list holds.
// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
fn require_listed(root: &Path, name: &str) -> Result<(), CliError> {
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    let listed = grant_ack::reviewer_agents(root);
    if valid && listed.iter().any(|n| n == name) {
        return Ok(());
    }
    tracing::warn!(%name, "reviewer agent not listed");
    Err(refuse(
        "E-REVIEW-NOT-LISTED",
        format!(
            "`{name}` is not a listed reviewer agent; the committed frob.toml `[evidence] reviewer_agents` lists {}",
            if listed.is_empty() {
                "nobody".to_owned()
            } else {
                listed.join(", ")
            }
        ),
        "the repository owner must commit the reviewer's name under [evidence] reviewer_agents in frob.toml; an agent must not edit that list",
    ))
}

/// `E-REVIEW-DIGEST` unless the reviewed digest of `agent` is the pending grants' `digest`.
// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
fn require_digest(agent: &AgentReview, digest: &str) -> Result<(), CliError> {
    if agent.digest.as_deref() == Some(digest) {
        return Ok(());
    }
    Err(refuse(
        "E-REVIEW-DIGEST",
        format!(
            "--reviewed-digest {} does not match the pending grants (digest {digest})",
            agent.digest.as_deref().unwrap_or("(none)")
        ),
        "review the pending grants with `grimble approve grants --dry-run`, then pass the digest it prints as --reviewed-digest",
    ))
}

/// `E-REVIEW-SELF` when `name` authored or committed the files of the `pending` grants.
// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
fn require_not_author(root: &Path, name: &str, pending: &[Pending]) -> Result<(), CliError> {
    let files: BTreeSet<&str> = pending.iter().map(|p| p.site.0.as_str()).collect();
    let authors = authors_of(root, &files)?;
    if !authors.contains(&name.to_lowercase()) {
        return Ok(());
    }
    tracing::warn!(%name, "reviewer agent is an author");
    Err(refuse(
        "E-REVIEW-SELF",
        format!(
            "`{name}` authored or committed these grants, or is the identity running this command; an author cannot approve its own change"
        ),
        "ask a different reviewer agent, one that did not write the change, to review and approve it",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble/src/agent_review.rs::check_reason
    #[test]
    fn stock_and_short_reasons_are_refused() {
        for r in [
            "",
            "lgtm",
            "looks good to me",
            "reviewed and approved",
            "ok ok ok ok ok ok ok",
            "approved the grants",
        ] {
            assert!(check_reason(r).is_err(), "{r}");
        }
        assert!(
            check_reason(
                "fs.read at src/lib.rs is used by the loader in parse.rs; selector is narrowest"
            )
            .is_ok()
        );
    }

    // frob:tests crates/grimble/src/agent_review.rs::trailer_tokens
    #[test]
    fn a_co_author_trailer_names_an_author() {
        let mut out = BTreeSet::new();
        trailer_tokens(
            "subject\n\nCo-Authored-By: Builder-7 <b7@x.io>\nReviewed-by: Rev <r@x>",
            &mut out,
        );
        assert!(out.contains("builder-7") && out.contains("b7"));
        assert!(!out.contains("rev"));
    }
}
