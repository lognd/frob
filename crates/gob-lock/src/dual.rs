//! Tier `dual` (docs/design/grimble/independent-approval.md section 4; l9-l12.md slice L9b): one
//! independent `human`, or two independent reviewer/ci principals that are distinct from each other
//! under `[approval] distinct` (`model` by default: two sessions of one model are one opinion).
//!
//! Pure, like the rest of this crate. A product turns its rows into [`Vote`]s (the model of record
//! is read from the base ref's `[[approval.principal]]`, never from the row) and asks
//! [`dual_standing`]. An approval recorded at a lower tier (`under-tier`) is one vote of the two; a
//! rejection next to an approval is a disagreement, which only a human resolves. Every reviewer row
//! a local runner writes is `process` assurance, so the default `key` floor of `dual` keeps two
//! reviewers short of the tier until the owner lowers the floor on the base branch (open decision 3)
//! or signatures exist.

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72

use crate::approval::{Assurance, Distinct, Policy, PrincipalClass, Tier};
use crate::review::{AGENT_PREFIX, ReviewRefusal};

/// One recorded verdict on a `dual` subject, as the tier judge reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vote {
    /// Who: `agent:NAME` for a reviewer agent, `human:ID` for a person.
    pub principal: String,
    /// Human, reviewer or ci.
    pub class: PrincipalClass,
    /// The model of record (from the base ref's principal list); `None` when unknown.
    pub model: Option<String>,
    /// How the voter's identity was established.
    pub assurance: Assurance,
    /// True for an approval, false for a rejection or an escalation.
    pub approves: bool,
}

impl Vote {
    /// A reviewer agent's vote: its model of record comes from `policy`, its assurance is `process`
    /// (a frob runner judged the verdict; no row carries a verified signature yet).
    #[must_use]
    pub fn reviewer(name: &str, policy: &Policy, approves: bool) -> Self {
        Self {
            principal: format!("{AGENT_PREFIX}{name}"),
            class: PrincipalClass::Reviewer,
            model: model_of(policy, name),
            assurance: Assurance::Process,
            approves,
        }
    }

    /// A listed human's approving vote (`claimed`: git identity and presence say so).
    #[must_use]
    pub fn human(id: &str) -> Self {
        Self {
            principal: format!("human:{id}"),
            class: PrincipalClass::Human,
            model: None,
            assurance: Assurance::Claimed,
            approves: true,
        }
    }
}

/// Where a `dual` subject stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DualStanding {
    /// A human approved, or two distinct reviewers did.
    Satisfied,
    /// Some approval exists and the tier needs more; the reason names what is missing.
    UnderTier(String),
    /// No approval.
    Pending,
    /// An approval and a rejection disagree (or a reviewer rejected): only a human resolves it.
    Escalated,
}

/// The model of record of the reviewer or ci principal `name` in `policy`; `None` when unlisted.
#[must_use]
pub fn model_of(policy: &Policy, name: &str) -> Option<String> {
    policy
        .principals
        .iter()
        .find(|p| p.id == name && p.class != PrincipalClass::Human)
        .and_then(|p| p.model.clone())
}

/// True when models `a` and `b` are two opinions under `distinct`. An unknown model is never
/// distinct (fail closed) except under `principal`.
#[must_use]
pub fn models_distinct(a: Option<&str>, b: Option<&str>, distinct: Distinct) -> bool {
    let provider = |m: &str| m.split('/').next().unwrap_or(m).to_owned();
    match (distinct, a, b) {
        (Distinct::Principal, _, _) => true,
        (Distinct::Model, Some(x), Some(y)) => x != y,
        (Distinct::Provider, Some(x), Some(y)) => provider(x) != provider(y),
        _ => false,
    }
}

/// True when two votes are two opinions: different principals with distinct models.
#[must_use]
pub fn votes_distinct(a: &Vote, b: &Vote, distinct: Distinct) -> bool {
    a.principal != b.principal && models_distinct(a.model.as_deref(), b.model.as_deref(), distinct)
}

/// True when `v` approves at the assurance floor its class needs for `dual`.
fn counts(v: &Vote, policy: &Policy) -> bool {
    v.approves && v.assurance >= policy.floor_for(v.class, Tier::Dual)
}

/// Judge the votes of one `dual` subject.
#[must_use]
pub fn dual_standing(votes: &[Vote], policy: &Policy) -> DualStanding {
    let live: Vec<&Vote> = votes.iter().filter(|v| counts(v, policy)).collect();
    if live.iter().any(|v| v.class == PrincipalClass::Human) {
        return DualStanding::Satisfied;
    }
    if votes.iter().any(|v| !v.approves) {
        return DualStanding::Escalated;
    }
    let paired = live.iter().enumerate().any(|(i, a)| {
        live.iter()
            .skip(i + 1)
            .any(|b| votes_distinct(a, b, policy.distinct))
    });
    if paired {
        DualStanding::Satisfied
    } else if votes.iter().any(|v| v.approves) {
        DualStanding::UnderTier(under_tier_reason(votes, policy))
    } else {
        DualStanding::Pending
    }
}

/// Why approving `votes` fall short of `dual`, for a message.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn under_tier_reason(votes: &[Vote], policy: &Policy) -> String {
    below_floor(votes, policy).unwrap_or_else(|| one_opinion(votes))
}

/// The first approving vote under the `dual` assurance floor, as a message.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn below_floor(votes: &[Vote], policy: &Policy) -> Option<String> {
    let floor = policy.floor_for(PrincipalClass::Reviewer, Tier::Dual);
    let v = votes.iter().find(|v| v.approves && !counts(v, policy))?;
    Some(format!(
        "{} is `{}` assurance, under the `dual` floor `{}` of `[approval] assurance` at the base ref",
        v.principal,
        assurance_word(v.assurance),
        assurance_word(floor)
    ))
}

/// Why the approvals of `votes` count as one opinion under `[approval] distinct`, for a message.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn one_opinion(votes: &[Vote]) -> String {
    let names: Vec<String> = votes
        .iter()
        .map(|v| match &v.model {
            Some(m) => format!("{} ({m})", v.principal),
            None => format!("{} (no model of record)", v.principal),
        })
        .collect();
    if names.len() == 1 {
        format!(
            "one approval ({}); a second listed reviewer with a different model, or a human, must approve",
            names[0]
        )
    } else {
        format!(
            "the approvals ({}) are one opinion under `[approval] distinct`: two sessions of one model, or an unknown model, do not make two",
            names.join(", ")
        )
    }
}

/// The lowercase spelling of an assurance level.
#[must_use]
pub const fn assurance_word(a: Assurance) -> &'static str {
    match a {
        Assurance::Claimed => "claimed",
        Assurance::Process => "process",
        Assurance::Key => "key",
    }
}

/// `E-REVIEW-DUAL-UNREACHABLE` unless two reviewers among `listed` could ever meet `dual` under
/// `policy`: the floor must be at most `process` and two listed names must have distinct models of
/// record.
///
/// # Errors
///
/// The refusal naming what the owner must change on the base branch.
pub fn dual_reachable(policy: &Policy, listed: &[String]) -> Result<(), ReviewRefusal> {
    floor_reachable(policy).and_then(|()| pair_reachable(policy, listed))
}

/// `E-REVIEW-DUAL-UNREACHABLE` when the `dual` floor of a reviewer is above `process`, the
/// assurance of a local review row.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn floor_reachable(policy: &Policy) -> Result<(), ReviewRefusal> {
    let floor = policy.floor_for(PrincipalClass::Reviewer, Tier::Dual);
    if floor <= Assurance::Process {
        return Ok(());
    }
    Err(ReviewRefusal::new(
        "E-REVIEW-DUAL-UNREACHABLE",
        format!(
            "tier `dual` needs `{}` assurance from a reviewer (`[approval] assurance` at the base ref), and a local review row is `process`; no pair of reviewers can meet it, so the subject stays unresolved",
            assurance_word(floor)
        ),
        "a human attester approves it, or the owner sets `[approval] assurance = { dual = \"process\" }` in frob.toml on the base branch (independent-approval.md open decision 3)",
    ))
}

/// `E-REVIEW-DUAL-UNREACHABLE` unless two of the `listed` reviewers are distinct under `policy`.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn pair_reachable(policy: &Policy, listed: &[String]) -> Result<(), ReviewRefusal> {
    let votes: Vec<Vote> = listed
        .iter()
        .map(|n| Vote::reviewer(n, policy, true))
        .collect();
    if dual_standing(&votes, policy) == DualStanding::Satisfied {
        return Ok(());
    }
    Err(ReviewRefusal::new(
        "E-REVIEW-DUAL-UNREACHABLE",
        format!(
            "tier `dual` needs two listed reviewers that are distinct under `[approval] distinct`, and `[evidence] reviewer_agents` at the base ref lists {} with models of record {}",
            if listed.is_empty() {
                "nobody".to_owned()
            } else {
                listed.join(", ")
            },
            models_listed(policy, listed)
        ),
        "a human attester approves it, or the owner lists a second reviewer and gives each one `[[approval.principal]] id = \"NAME\" class = \"reviewer\" model = \"MODEL\"` in frob.toml on the base branch",
    ))
}

/// `name=model` for each listed reviewer, for a message.
fn models_listed(policy: &Policy, listed: &[String]) -> String {
    if listed.is_empty() {
        return "(none)".to_owned();
    }
    listed
        .iter()
        .map(|n| format!("{n}={}", model_of(policy, n).as_deref().unwrap_or("?")))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Whether `next` may record a verdict on a `dual` subject that already holds `prior` votes: it
/// must be a second opinion to at least one prior approval. Nothing prior means it is the first.
///
/// # Errors
///
/// `E-REVIEW-SAME-PRINCIPAL` (the same reviewer again), `E-REVIEW-SAME-MODEL` (the same model of
/// record, one opinion) or `E-REVIEW-MODEL-UNKNOWN` (a model of record is missing).
pub fn check_second(prior: &[Vote], next: &Vote, policy: &Policy) -> Result<(), ReviewRefusal> {
    let approving: Vec<&Vote> = prior
        .iter()
        .filter(|v| v.approves && v.class != PrincipalClass::Human)
        .collect();
    let Some(first) = approving.first() else {
        return Ok(());
    };
    if approving
        .iter()
        .any(|p| votes_distinct(p, next, policy.distinct))
    {
        return Ok(());
    }
    let remedy = "a different listed reviewer whose model of record differs runs the review (`--review --reviewer NAME`), or a human attester approves";
    if approving.iter().all(|p| p.principal == next.principal) {
        return Err(ReviewRefusal::new(
            "E-REVIEW-SAME-PRINCIPAL",
            format!(
                "{} already approved this `dual` subject; a second verdict from the same principal is not a second opinion",
                next.principal
            ),
            remedy,
        ));
    }
    if first.model.is_none() || next.model.is_none() {
        return Err(ReviewRefusal::new(
            "E-REVIEW-MODEL-UNKNOWN",
            format!(
                "{} or {} has no model of record, so the two cannot be shown to be distinct under `[approval] distinct`",
                first.principal, next.principal
            ),
            "the owner gives each reviewer `[[approval.principal]] id = \"NAME\" class = \"reviewer\" model = \"MODEL\"` in frob.toml on the base branch",
        ));
    }
    Err(ReviewRefusal::new(
        "E-REVIEW-SAME-MODEL",
        format!(
            "{} and {} share model `{}`: two sessions of one model are one opinion under `[approval] distinct`",
            first.principal,
            next.principal,
            next.model.as_deref().unwrap_or_default()
        ),
        remedy,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approval::Principal;

    fn reviewer(id: &str, model: &str) -> Principal {
        Principal {
            id: id.to_owned(),
            class: PrincipalClass::Reviewer,
            email: None,
            model: Some(model.to_owned()),
        }
    }

    /// Reviewers a, b (m1, m2), c (m1) and a process floor for `dual`.
    fn policy() -> Policy {
        let mut p = Policy {
            principals: vec![
                reviewer("a", "m1"),
                reviewer("b", "m2"),
                reviewer("c", "m1"),
            ],
            ..Policy::default()
        };
        p.floors.insert(Tier::Dual, Assurance::Process);
        p
    }

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    // frob:tests crates/gob-lock/src/dual.rs::dual_standing
    // frob:tests crates/gob-lock/src/dual.rs::votes_distinct
    // frob:tests crates/gob-lock/src/dual.rs::Vote.reviewer
    // frob:tests crates/gob-lock/src/dual.rs::model_of
    #[test]
    fn two_sessions_of_one_model_are_one_opinion_and_two_models_are_two() {
        let p = policy();
        let a = Vote::reviewer("a", &p, true);
        let b = Vote::reviewer("b", &p, true);
        let c = Vote::reviewer("c", &p, true);
        assert_eq!(dual_standing(&[], &p), DualStanding::Pending);
        assert!(matches!(
            dual_standing(std::slice::from_ref(&a), &p),
            DualStanding::UnderTier(_)
        ));
        let DualStanding::UnderTier(why) = dual_standing(&[a.clone(), c], &p) else {
            panic!("same model must stay under tier");
        };
        assert!(why.contains("one opinion"), "{why}");
        // the same principal twice is one opinion too
        assert!(matches!(
            dual_standing(&[a.clone(), a.clone()], &p),
            DualStanding::UnderTier(_)
        ));
        assert_eq!(dual_standing(&[a, b], &p), DualStanding::Satisfied);
    }

    // frob:tests crates/gob-lock/src/dual.rs::dual_standing
    // frob:tests crates/gob-lock/src/dual.rs::Vote.human
    #[test]
    fn a_human_satisfies_dual_alone_and_disagreement_escalates() {
        let p = policy();
        assert_eq!(
            dual_standing(&[Vote::human("lognd")], &p),
            DualStanding::Satisfied
        );
        let yes = Vote::reviewer("a", &p, true);
        let no = Vote::reviewer("b", &p, false);
        assert_eq!(
            dual_standing(&[yes.clone(), no.clone()], &p),
            DualStanding::Escalated
        );
        // a third approval does not outvote a rejection; a human does
        let third = Vote::reviewer("c", &p, true);
        assert_eq!(
            dual_standing(&[yes.clone(), no.clone(), third], &p),
            DualStanding::Escalated
        );
        assert_eq!(
            dual_standing(&[yes, no, Vote::human("lognd")], &p),
            DualStanding::Satisfied
        );
    }

    // frob:tests crates/gob-lock/src/dual.rs::dual_standing
    // frob:tests crates/gob-lock/src/dual.rs::assurance_word
    #[test]
    fn the_default_key_floor_keeps_two_process_reviewers_under_tier() {
        let mut p = policy();
        p.floors.insert(Tier::Dual, Assurance::Key);
        let votes = [Vote::reviewer("a", &p, true), Vote::reviewer("b", &p, true)];
        let DualStanding::UnderTier(why) = dual_standing(&votes, &p) else {
            panic!("process reviewers must not meet a key floor");
        };
        assert!(why.contains("`key`"), "{why}");
        assert_eq!(
            dual_standing(&[Vote::human("h")], &p),
            DualStanding::Satisfied
        );
    }

    // frob:tests crates/gob-lock/src/dual.rs::models_distinct
    #[test]
    fn unknown_models_are_never_distinct_except_by_principal() {
        assert!(models_distinct(Some("x/1"), Some("x/2"), Distinct::Model));
        assert!(!models_distinct(
            Some("x/1"),
            Some("x/2"),
            Distinct::Provider
        ));
        assert!(models_distinct(
            Some("x/1"),
            Some("y/1"),
            Distinct::Provider
        ));
        assert!(!models_distinct(None, Some("m"), Distinct::Model));
        assert!(!models_distinct(Some("m"), Some("m"), Distinct::Model));
        assert!(models_distinct(None, None, Distinct::Principal));
    }

    // frob:tests crates/gob-lock/src/dual.rs::check_second
    #[test]
    fn a_second_verdict_must_be_a_second_opinion() {
        let p = policy();
        let first = [Vote::reviewer("a", &p, true)];
        let code = |n: &Vote| check_second(&first, n, &p).unwrap_err().code;
        assert!(check_second(&[], &Vote::reviewer("a", &p, true), &p).is_ok());
        assert_eq!(
            code(&Vote::reviewer("a", &p, true)),
            "E-REVIEW-SAME-PRINCIPAL"
        );
        assert_eq!(code(&Vote::reviewer("c", &p, true)), "E-REVIEW-SAME-MODEL");
        assert_eq!(
            code(&Vote::reviewer("ghost", &p, true)),
            "E-REVIEW-MODEL-UNKNOWN"
        );
        assert!(check_second(&first, &Vote::reviewer("b", &p, true), &p).is_ok());
    }

    // frob:tests crates/gob-lock/src/dual.rs::dual_reachable
    #[test]
    fn dual_is_unreachable_under_a_key_floor_or_without_two_distinct_listed_reviewers() {
        let p = policy();
        assert!(dual_reachable(&p, &names(&["a", "b"])).is_ok());
        let e = dual_reachable(&p, &names(&["a", "c"])).unwrap_err();
        assert_eq!(e.code, "E-REVIEW-DUAL-UNREACHABLE");
        assert!(e.message.contains("a=m1, c=m1"), "{}", e.message);
        assert!(dual_reachable(&p, &names(&["a"])).is_err());
        let keyed = Policy {
            principals: p.principals.clone(),
            ..Policy::default()
        };
        let e = dual_reachable(&keyed, &names(&["a", "b"])).unwrap_err();
        assert!(e.message.contains("`key`"), "{}", e.message);
        assert!(e.remedy.contains("dual = \"process\""), "{}", e.remedy);
    }
}
