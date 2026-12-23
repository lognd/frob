//! `grimble approve flows`: record a class `flow` approval of every new or widened flow
//! (language-v2 L9, l9-l12.md D5 and D21) on the one review path.
//!
//! A person who is an `[evidence]` attester, or a listed reviewer whose verdict is judged
//! (`--review`, `--reviewer NAME --verdict FILE`), writes one `[[approval]]` row per pending flow
//! subject into `grimble.lock`: class `flow`, the subject `flow:A:VERB:B`, the facets fingerprint,
//! and for a reviewer the subject digest (`reviewed`) and the stored verdict (`verdict`). The
//! verdicts go through the same [`gob_review::review_packets`] and [`gob_review::recheck`] as
//! `approve grants`; no other path writes a flow approval.

// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_cli::{CliError, Presence, Refusal, RefusalClass};
use gob_git::Repo;
use gob_lock::{ApprovalEntry, ApprovalVerdict, Assurance, LockFile, ReviewRefusal, Tier};
use grimble_bind::flow_approval::{self, Pending};

use crate::ack::{AckData, Judged, bind_root, write_lock};
use crate::presence::authorize;

fn refuse(r: ReviewRefusal) -> CliError {
    CliError::from(
        Refusal::new(
            r.code,
            RefusalClass::GuardNeedsAction,
            format!("{}: {}", r.code, r.message),
        )
        .with_remedy(r.remedy),
    )
}

/// The packets of the pending flows, keyed by subject.
#[must_use]
pub fn packets(pending: &[Pending]) -> BTreeMap<String, gob_lock::Packet> {
    pending
        .iter()
        .map(|p| {
            (
                p.subject.clone(),
                flow_approval::packet(&p.subject, &p.fingerprint, flow_approval::diff_line(p)),
            )
        })
        .collect()
}

/// Who approves and what each row records: `(approved_by, per-subject (reviewed, verdict), docs)`.
type Approver = (
    String,
    BTreeMap<String, (String, String)>,
    BTreeMap<String, String>,
);

/// Judge the pending flows through the one review path and recheck nothing moved meanwhile.
fn judged(
    root: &Path,
    j: &Judged,
    reason: &str,
    pending: &[Pending],
) -> Result<Approver, CliError> {
    let cfg = gob_review::review_at_base(root);
    let reviewers = gob_review::reviewers_at_base(root);
    let files: BTreeSet<String> = pending.iter().map(|p| p.site.0.clone()).collect();
    let shown = packets(pending);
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
        extra_stock: &["flow", "flows"],
        keep_rejected: false,
    };
    let done = gob_review::review_packets(&req, &shown).map_err(refuse)?;
    let now: BTreeMap<String, String> = packets(&bind_root(root)?.flows)
        .into_iter()
        .map(|(k, p)| (k, p.subject_digest()))
        .collect();
    gob_review::recheck(&shown, &now).map_err(refuse)?;
    Ok((done.principal, done.marks, done.docs))
}

/// The authors a row records: everyone who touched the `.grmb` files of the pending flows (empty
/// when that cannot be told; the reviewer path refused such a change already).
fn authors(root: &Path, pending: &[Pending]) -> Vec<String> {
    let files: BTreeSet<String> = pending.iter().map(|p| p.site.0.clone()).collect();
    gob_review::authors_of(root, &files)
        .map(|s| s.into_iter().collect())
        .unwrap_or_default()
}

/// One `[[approval]]` row of `p`.
fn row(
    p: &Pending,
    by: &str,
    mark: Option<&(String, String)>,
    authors: &[String],
    at: &str,
) -> ApprovalEntry {
    let reviewer = mark.is_some();
    ApprovalEntry {
        subject: p.subject.clone(),
        class: flow_approval::CLASS.to_owned(),
        fingerprint: p.fingerprint.clone(),
        claim: String::new(),
        reviewed: mark.map(|m| m.0.clone()),
        decision: ApprovalVerdict::Approved,
        tier: Tier::Review,
        authors: authors.to_vec(),
        approved_by: by.to_owned(),
        model: None,
        session: None,
        assurance: if reviewer {
            Assurance::Process
        } else {
            Assurance::Claimed
        },
        verdict: mark.map(|m| m.1.clone()),
        attempts: 1,
        at: at.to_owned(),
        sig: None,
        self_override: None,
        adoption: None,
    }
}

/// The approving principal and what each row records: a judged reviewer, else the attester here.
fn approver(
    root: &Path,
    presence: &Presence,
    judged_by: Option<&Judged>,
    reason: &str,
    pending: &[Pending],
) -> Result<Approver, CliError> {
    if let Some(j) = judged_by {
        return judged(root, j, reason, pending);
    }
    let identity = Repo::discover(root)
        .ok()
        .and_then(|r| r.config_user())
        .map(|(_, email)| email);
    let who = authorize(
        presence,
        identity.as_deref(),
        &grimble_bind::grant_ack::attesters(root),
    )?;
    Ok((format!("human:{who}"), BTreeMap::new(), BTreeMap::new()))
}

/// The lock with one fresh `flow` row per pending subject, replacing earlier rows of those subjects.
fn with_rows(
    root: &Path,
    lock_name: &str,
    pending: &[Pending],
    (by, marks): (&str, &BTreeMap<String, (String, String)>),
    authors: &[String],
    at: &str,
) -> Result<LockFile, CliError> {
    let path = root.join(lock_name);
    let mut lock = if path.exists() {
        LockFile::load(&path).map_err(CliError::internal)?
    } else {
        LockFile::default()
    };
    let done: BTreeSet<&str> = pending.iter().map(|p| p.subject.as_str()).collect();
    lock.approvals
        .retain(|r| r.class != flow_approval::CLASS || !done.contains(r.subject.as_str()));
    let judged = !by.starts_with("human:");
    for p in pending {
        let mark = marks.get(&p.subject);
        if judged && mark.is_none() {
            return Err(CliError::internal("a reviewed flow has no review mark"));
        }
        lock.approvals.push(row(p, by, mark, authors, at));
    }
    lock.approvals
        .sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    Ok(lock)
}

/// Approve every pending flow under `root`: as the git user when `presence` is a listed attester,
/// or as a reviewer agent when `judged` is given. A dry run writes nothing and prints the packets.
///
/// # Errors
///
/// `E-ATTEST-*` when nobody here may approve, an `E-REVIEW-*` refusal for a reviewer, or a usage
/// or internal error when the repository cannot be bound or the lock written.
pub fn approve_flows(
    root: &Path,
    presence: &Presence,
    judged_by: Option<&Judged>,
    reason: &str,
    at: &str,
    dry_run: bool,
) -> Result<AckData, CliError> {
    let pending = bind_root(root)?.flows;
    let subjects: Vec<String> = pending.iter().map(flow_approval::diff_line).collect();
    let lock_name = gob_lock::file_name(grimble_bind::PRODUCT);
    let mut data = AckData {
        acked: subjects,
        renamed: Vec::new(),
        reattested: Vec::new(),
        dropped: Vec::new(),
        commit: None,
        branch: None,
        grants: Vec::new(),
        lock_file: lock_name.clone(),
        dry_run,
        digest: String::new(),
        reviewer_agent: None,
        review_packet: (dry_run && !pending.is_empty()).then(|| {
            packets(&pending)
                .values()
                .map(gob_lock::Packet::render)
                .collect::<Vec<_>>()
                .join("\n")
        }),
    };
    if dry_run || pending.is_empty() {
        return Ok(data);
    }
    let (by, marks, docs) = approver(root, presence, judged_by, reason, &pending)?;
    if judged_by.is_some() {
        data.reviewer_agent = Some(by.trim_start_matches(gob_lock::AGENT_PREFIX).to_owned());
    }
    let authors = authors(root, &pending);
    if let Some(email) = by.strip_prefix("human:")
        && authors.iter().any(|a| a.eq_ignore_ascii_case(email))
    {
        return Err(Refusal::new(
            "E-APPROVE-SELF",
            RefusalClass::GuardNeedsAction,
            format!("E-APPROVE-SELF: {email} is one of the authors of the flows under approval; a different principal must approve them"),
        )
        .into());
    }
    let lock = with_rows(root, &lock_name, &pending, (&by, &marks), &authors, at)?;
    let extra: Vec<(String, Vec<u8>)> = docs
        .iter()
        .map(|(d, doc)| (gob_review::verdict_path(d), doc.clone().into_bytes()))
        .collect();
    let bytes = lock.to_toml().map_err(CliError::internal)?.into_bytes();
    let message = format!("approve: {} flow(s) as {by}\n\n{reason}", pending.len());
    let (commit, branch) = write_lock(root, &lock_name, bytes, &extra, &message)?;
    data.commit = commit;
    data.branch = branch;
    tracing::info!(%by, approved = pending.len(), "flows approved");
    Ok(data)
}
