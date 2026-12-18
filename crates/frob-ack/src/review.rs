//! The reviewer path of `frob ack` (drift-lock-v2.md 3.4, 4.2 and slice DL4): the review packet of a
//! selection and the checks a named reviewer agent must pass before its name goes on a lock row.
//!
//! The packet is the one of [`gob_lock::review`] (class `symbol`); its digest is what
//! `--reviewed-digest` must equal, so an agent that did not see the packet cannot name it. The
//! checks mirror `grimble approve grants --reviewer-agent`: the name is well formed and listed at
//! the base ref, the digest is the current one, the reason says something, and the name is none of
//! the authors of the files under review. Every doubt refuses.

// frob:ticket 01MA5DE7VZ6XPRTG5Q2SYJ016Y

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use gob_git::{GitOpts, Repo, run_git};
use gob_lock::{CurrentSymbol, LockEntry, Packet};

use crate::error::AckError;
use crate::tier::{AGENT_PREFIX, Policy, class_of};

fn tier_err(code: &'static str, message: String, remedy: &str) -> AckError {
    AckError::Tier {
        code,
        message,
        remedy: remedy.to_owned(),
    }
}

/// The packet a reviewer reads for acking `key` at its current state.
#[must_use]
pub fn packet(
    key: &str,
    cur: &CurrentSymbol,
    old: Option<&LockEntry>,
    tier: &str,
    reason: Option<&str>,
) -> Packet {
    let f = &cur.facets;
    let mut targets = cur.targets.clone();
    targets.sort_by(|a, b| a.target.cmp(&b.target));
    let mut fingerprint = blake3::Hasher::new();
    let mut diff = String::new();
    let was = |pick: fn(&LockEntry) -> &String| old.map_or("(no row)", |o| pick(o).as_str());
    for (name, now, before) in [
        ("sig", &f.sig, was(|o| &o.sig)),
        ("body", &f.body, was(|o| &o.body)),
        ("doc", &f.doc, was(|o| &o.doc)),
        ("attr", &f.attr, was(|o| &o.attr)),
        ("contract", &f.contract, was(|o| &o.contract)),
    ] {
        fingerprint.update(format!("{name}={now}\n").as_bytes());
        let mark = if now == before { "same" } else { "CHANGED" };
        let _ = writeln!(diff, "{name} {mark}: {before} -> {now}");
    }
    for t in &targets {
        fingerprint.update(format!("target {}={}\n", t.target, t.digest).as_bytes());
        let before = old
            .and_then(|o| o.target_digest(&t.target))
            .unwrap_or("(no row)");
        let mark = if t.digest == before {
            "same"
        } else {
            "CHANGED"
        };
        let _ = writeln!(diff, "target {} {mark}: {before} -> {}", t.target, t.digest);
    }
    Packet {
        class: "symbol".to_owned(),
        subject: key.to_owned(),
        fingerprint: fingerprint.finalize().to_hex().to_string(),
        claim: BTreeMap::from([("reason".to_owned(), reason.unwrap_or_default().to_owned())]),
        derived: BTreeMap::from([
            ("drift_class".to_owned(), class_of(key).to_owned()),
            ("tier".to_owned(), tier.to_owned()),
        ]),
        diff,
        history: old
            .map(|o| format!("acked by {} at {}", o.acked_by, o.acked_at))
            .into_iter()
            .collect(),
        probes: Vec::new(),
    }
}

/// The digest `--reviewed-digest` must equal for `packets` (keyed by anchor): the packet's own digest
/// for one anchor, else a digest of the sorted `(anchor, packet digest)` list.
#[must_use]
pub fn selection_digest(packets: &BTreeMap<String, Packet>) -> String {
    if packets.len() == 1 {
        return packets
            .values()
            .next()
            .map(Packet::digest)
            .unwrap_or_default();
    }
    let mut h = blake3::Hasher::new();
    for (k, p) in packets {
        h.update(k.as_bytes());
        h.update(b"\0");
        h.update(p.digest().as_bytes());
        h.update(b"\n");
    }
    h.finalize().to_hex().to_string()
}

/// What the reviewer reads: every packet, anchors in order.
#[must_use]
pub fn render_all(packets: &BTreeMap<String, Packet>) -> String {
    packets
        .values()
        .map(Packet::render)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Words that carry no review (a reason made only of these is a stock phrase).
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

fn check_reason(reason: Option<&str>) -> Result<(), AckError> {
    let text = reason.unwrap_or_default();
    let substantive = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .filter(|w| !STOCK_WORDS.contains(&w.as_str()))
        .count();
    if text.trim().chars().count() < 20 || substantive < 3 {
        return Err(tier_err(
            "E-REVIEW-REASON",
            "a reviewed ack needs a reason that says what was checked (at least 20 characters and three words that are not stock phrases such as \"lgtm\")".to_owned(),
            "rerun with --reason naming what you read and why the new text is right",
        ));
    }
    Ok(())
}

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

fn unknown(why: String) -> AckError {
    tier_err(
        "E-REVIEW-AUTHOR-UNKNOWN",
        why,
        "commit the files under review, then rerun; an author that git cannot show is treated as the reviewer",
    )
}

fn git(repo: &Repo, root: &Path, args: &[&str]) -> Result<String, AckError> {
    let out = run_git(repo.runner(), root, args, &GitOpts::default())?;
    if out.ok() {
        Ok(out.stdout)
    } else {
        Err(unknown(format!("git {} failed", args.join(" "))))
    }
}

/// Everyone who authored or committed `files`, and whoever runs the ack, as lowercase identifiers.
fn authors_of(root: &Path, files: &BTreeSet<String>) -> Result<BTreeSet<String>, AckError> {
    let repo = Repo::discover(root).map_err(|_| {
        unknown(
            "the repository is not a git checkout, so the author of the change is unknown"
                .to_owned(),
        )
    })?;
    let mut out = BTreeSet::new();
    for f in files {
        if !git(&repo, root, &["status", "--porcelain", "--", f])?
            .trim()
            .is_empty()
        {
            return Err(unknown(format!(
                "`{f}` has uncommitted changes, so its author is not yet recorded"
            )));
        }
        let log = git(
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
            let mut next = || parts.next().unwrap_or_default();
            let (an, ae, cn, ce) = (next(), next(), next(), next());
            identity_tokens(an, ae, &mut out);
            identity_tokens(cn, ce, &mut out);
            trailer_tokens(next(), &mut out);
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

/// The files whose authors a reviewer must not be: each key's own file and the doc files it is bound to.
#[must_use]
pub fn files_under_review(
    keys: &BTreeSet<String>,
    cur: &BTreeMap<String, CurrentSymbol>,
) -> BTreeSet<String> {
    let mut files = BTreeSet::new();
    for k in keys {
        files.insert(k.split_once("::").map_or(k.as_str(), |(p, _)| p).to_owned());
        for t in cur.get(k).map(|c| &c.targets).into_iter().flatten() {
            files.insert(
                t.target
                    .split_once('#')
                    .map_or(t.target.as_str(), |(p, _)| p)
                    .to_owned(),
            );
        }
    }
    files
}

/// The principal (`agent:NAME`) to record for `name`, or the refusal that says why `name` may not review.
///
/// # Errors
///
/// `E-REVIEW-REASON`, `E-REVIEW-NOT-LISTED` (the list is the base ref's), `E-REVIEW-DIGEST`,
/// `E-REVIEW-AUTHOR-UNKNOWN` or `E-REVIEW-SELF`.
pub fn authorize(
    root: &Path,
    policy: &Policy,
    name: &str,
    quoted: Option<&str>,
    expected: &str,
    reason: Option<&str>,
    files: &BTreeSet<String>,
) -> Result<String, AckError> {
    check_reason(reason)?;
    let name = name.trim();
    let well_formed = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if !well_formed || !policy.reviewer_agents.iter().any(|n| n == name) {
        return Err(tier_err(
            "E-REVIEW-NOT-LISTED",
            format!(
                "`{name}` is not a listed reviewer agent; `[evidence] reviewer_agents` of frob.toml at {} lists {}",
                policy
                    .base_ref
                    .as_deref()
                    .unwrap_or("(no base ref resolved)"),
                if policy.reviewer_agents.is_empty() {
                    "nobody".to_owned()
                } else {
                    policy.reviewer_agents.join(", ")
                }
            ),
            "the owner must land the reviewer's name under [evidence] reviewer_agents in frob.toml on the base branch; a branch cannot list its own reviewer",
        ));
    }
    if quoted != Some(expected) {
        return Err(tier_err(
            "E-REVIEW-DIGEST",
            format!(
                "--reviewed-digest {} does not match the review packet (digest {expected})",
                quoted.unwrap_or("(none)")
            ),
            "read the packet from `frob ack ... --dry-run --json` (data.review_packet), then pass the digest it prints as --reviewed-digest",
        ));
    }
    if authors_of(root, files)?.contains(&name.to_lowercase()) {
        return Err(tier_err(
            "E-REVIEW-SELF",
            format!("`{name}` authored or committed the files under review and cannot review them"),
            "ask a reviewer agent that did not write this change",
        ));
    }
    Ok(format!("{AGENT_PREFIX}{name}"))
}
