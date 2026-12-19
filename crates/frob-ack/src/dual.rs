//! Tier `dual` on `frob ack` (l9-l12.md slice L9b; independent-approval.md section 4): a `[[symbol]]`
//! row of a class at tier `dual` is met by two independent reviewer verdicts on the facets it holds,
//! from reviewers distinct under the base ref's `[approval] distinct`. The first verdict is written as
//! the row's `reviewer` (it meets `review`; the row reads under-tier for `dual`); the second is
//! recorded on top of it as `second_review` when both saw the same state. A second verdict from the
//! same principal or the same model is refused before the runner is spent.

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_config::DriftTier;
use gob_lock::{CurrentSymbol, LockEntry, LockFile, Plan, ReviewRefusal, SecondReview, Vote};

use crate::ack::AckOptions;
use crate::error::AckError;
use crate::review;
use crate::tier::{self, Policy};

fn refused(r: ReviewRefusal) -> AckError {
    AckError::Tier {
        code: r.code,
        message: r.message,
        remedy: r.remedy,
    }
}

/// True when `row` was written for exactly the state `cur` holds (facets and bound doc sections).
#[must_use]
pub fn same_state(row: &LockEntry, cur: &CurrentSymbol) -> bool {
    let f = &cur.facets;
    let mut targets = cur.targets.clone();
    targets.sort_by(|a, b| a.target.cmp(&b.target));
    targets.dedup_by(|a, b| a.target == b.target);
    row.sig == f.sig
        && row.body == f.body
        && row.doc == f.doc
        && row.attr == f.attr
        && row.contract == f.contract
        && row.targets == targets
}

/// The votes `row` already holds for the state `cur`: none when the row is of another state.
fn prior_votes(policy: &Policy, root: &Path, row: &LockEntry, cur: &CurrentSymbol) -> Vec<Vote> {
    if !same_state(row, cur) {
        return Vec::new();
    }
    let read = tier::reader(root);
    let meets = |who: Option<&str>, reviewed: Option<&str>, verdict: Option<&str>| {
        gob_review::row_meets_review(
            who,
            reviewed,
            verdict,
            &policy.reviewer_agents,
            policy.review.require_verdict,
            &read,
        )
    };
    tier::row_votes(
        row,
        &policy.reviewer_agents,
        &policy.approval,
        &meets,
        &read,
    )
}

/// The keys of `work` that an enforced, judged ack writes as a vote on a `dual` row, refusing a
/// reviewer that cannot add one; returned are the keys whose row already holds a first approval
/// (the verdict is recorded on top of it).
///
/// # Errors
///
/// `E-REVIEW-DUAL-UNREACHABLE`, `E-REVIEW-ESCALATED` (a rejection stands: a person decides) and
/// the not-a-second-opinion refusals of [`gob_lock::check_second`].
pub fn gate(
    policy: &Policy,
    opts: &AckOptions,
    work: &BTreeSet<String>,
    lock: &LockFile,
    current: &BTreeMap<String, CurrentSymbol>,
    root: &Path,
) -> Result<BTreeSet<String>, AckError> {
    let keys: Vec<&String> = work
        .iter()
        .filter(|k| policy.tier(tier::class_of(k)) == DriftTier::Dual)
        .collect();
    if keys.is_empty() || !opts.enforce || !(opts.review || opts.verdict_file.is_some()) {
        return Ok(BTreeSet::new());
    }
    gob_lock::dual_reachable(&policy.approval, &policy.reviewer_agents).map_err(refused)?;
    let next =
        review::reviewer_name(policy, opts).map(|n| Vote::reviewer(&n, &policy.approval, true));
    let mut seconds = BTreeSet::new();
    for k in keys {
        let (Some(row), Some(cur)) = (lock.entries.get(k), current.get(k)) else {
            continue;
        };
        let votes = prior_votes(policy, root, row, cur);
        if gob_lock::dual_standing(&votes, &policy.approval) == gob_lock::DualStanding::Escalated {
            return Err(refused(ReviewRefusal::new(
                "E-REVIEW-ESCALATED",
                format!(
                    "`{k}` holds a reviewer's rejection of this state next to its approval; under tier `dual` a disagreement goes to a person"
                ),
                "stop and tell the user which row needs a person's decision; another reviewer cannot outvote a rejection, and a changed subject is a new review",
            )));
        }
        if let Some(next) = &next {
            gob_lock::check_second(&votes, next, &policy.approval).map_err(refused)?;
        }
        if votes.iter().any(|v| v.approves) {
            seconds.insert(k.clone());
        }
    }
    Ok(seconds)
}

/// Record the new verdict of each of `seconds` on top of the first: the row keeps the first
/// reviewer's mark and carries the new one as `second_review`.
pub fn stack(plan: &mut Plan, old: &LockFile, seconds: &BTreeSet<String>) {
    for k in seconds {
        let (Some(first), Some(row)) = (old.entries.get(k), plan.lock.entries.get_mut(k)) else {
            continue;
        };
        let (Some(who), Some(subject), Some(digest)) = (
            row.reviewer.clone(),
            row.reviewed.clone(),
            row.verdict.clone(),
        ) else {
            continue;
        };
        row.second_review = Some(SecondReview {
            reviewer: who,
            reviewed: subject,
            verdict: digest,
        });
        row.reviewer.clone_from(&first.reviewer);
        row.reviewed.clone_from(&first.reviewed);
        row.verdict.clone_from(&first.verdict);
    }
}

/// A rejection of a row that already holds a first approval is a disagreement: `E-REVIEW-DISAGREE`.
#[must_use]
pub fn disagree(e: AckError, seconds: &BTreeSet<String>) -> AckError {
    match e {
        AckError::Tier { code, message, .. }
            if code == "E-REVIEW-REJECTED" && !seconds.is_empty() =>
        {
            AckError::Tier {
                code: "E-REVIEW-DISAGREE",
                message: format!(
                    "{message}; it disagrees with the first approval of {}, so under tier `dual` a person decides",
                    seconds.iter().cloned().collect::<Vec<_>>().join(", ")
                ),
                remedy: "stop and tell the user which rows the reviewers disagree on; another reviewer cannot outvote a rejection".to_owned(),
            }
        }
        other => other,
    }
}
