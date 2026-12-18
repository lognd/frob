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

use gob_lock::{CurrentSymbol, LockEntry, Packet, ReviewCheck, ReviewRefusal};

use crate::ack::AckOptions;
use crate::error::AckError;
use crate::tier::{Policy, class_of};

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
// frob:ticket 01MA5JVHJQ807ZJ4Y8KKPKAMBM
pub fn authorize(
    root: &Path,
    policy: &Policy,
    name: &str,
    quoted: Option<&str>,
    expected: &str,
    reason: Option<&str>,
    files: &BTreeSet<String>,
) -> Result<String, AckError> {
    let check = ReviewCheck {
        name,
        reason,
        listed: &policy.reviewer_agents,
        base_ref: policy.base_ref.as_deref(),
        quoted,
        expected,
        noun: "review packet",
        extra_stock: &[],
    };
    gob_lock::authorize(&check, || gob_review::authors_of(root, files)).map_err(refused)
}

fn refused(r: ReviewRefusal) -> AckError {
    AckError::Tier {
        code: r.code,
        message: r.message,
        remedy: r.remedy,
    }
}

/// The reviewer name to record for `opts`: `--reviewer`, else the base ref's `[review] reviewer`.
#[must_use]
pub fn reviewer_name(policy: &Policy, opts: &AckOptions) -> Option<String> {
    opts.reviewer
        .clone()
        .or_else(|| policy.review.reviewer.clone())
}

/// Judge `packets` (keyed by anchor) through the one review path of [`gob_review`] and recheck that
/// no subject moved meanwhile (`fresh` recomputes every subject digest now). Nothing is written;
/// the caller records the returned marks and documents.
///
/// # Errors
///
/// The `E-REVIEW-*` refusals of [`gob_review::review_packets`] and `E-REVIEW-STALE`.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
pub fn run_reviews(
    root: &Path,
    policy: &Policy,
    opts: &AckOptions,
    packets: &BTreeMap<String, Packet>,
    files: &BTreeSet<String>,
    reason: Option<&str>,
    fresh: &dyn Fn() -> Result<BTreeMap<String, String>, AckError>,
) -> Result<gob_review::Reviewed, AckError> {
    if opts.reviewer_agent.is_some() || opts.reviewed_digest.is_some() {
        return Err(refused(ReviewRefusal::new(
            "E-REVIEW-DIGEST",
            "--review/--verdict do not combine with --reviewer-agent/--reviewed-digest",
            "use one review path",
        )));
    }
    let req = gob_review::Request {
        root,
        cfg: &policy.review,
        name: reviewer_name(policy, opts),
        listed: &policy.reviewer_agents,
        base_ref: policy.base_ref.as_deref(),
        review: opts.review,
        verdict_file: opts.verdict_file.as_deref(),
        reason,
        files,
        extra_stock: &[],
    };
    let done = gob_review::review_packets(&req, packets).map_err(refused)?;
    gob_review::recheck(packets, &fresh()?).map_err(refused)?;
    Ok(done)
}
