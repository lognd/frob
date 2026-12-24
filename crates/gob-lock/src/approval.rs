//! Independent approval (docs/design/grimble/independent-approval.md, slice A0): principals,
//! tiers, the `[[approval]]` row and the pure judge of whether a row is live.
//!
//! One invariant: the approver of a subject is never one of its authors. This module holds no
//! I/O. Callers compute [`Facts`] (the subject's current fingerprint, claim digest and authors)
//! from git and lease data, read a [`Policy`], and ask [`live`] about one row or [`standing`]
//! about a subject's whole row set. An approval only decides whether a declared escape is live;
//! deleting every approval removes no finding and makes nothing count (invariant 13).

// frob:ticket 01M9XEZ8TM4X1Z6YS5S2M48WSH

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::file::{ReviewEntry, ReviewVerdict};

/// The author wildcard: provenance was lost, so only a `human` principal is independent of it.
pub const WILDCARD_AGENT: &str = "agent:*";

/// How much approval a subject needs; `None < SelfAck < Review < Dual < Human`. The one tier enum of
/// the approval ledger and of the `[drift.<class>]` tables of frob.toml (`gob-config` re-exports it
/// as `DriftTier`).
// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    /// Nothing; the subject is only counted (a derived class: regeneration equality is the gate).
    None,
    /// Any principal that is not forbidden, with a reason: the actor's own ack meets it.
    #[serde(rename = "self")]
    SelfAck,
    /// One independent principal of any class.
    Review,
    /// One independent human, or two distinct independent reviewer/ci principals.
    Dual,
    /// One independent human.
    Human,
}

impl Tier {
    /// The lowercase spelling used in `[approval]` and in rows.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::SelfAck => "self",
            Self::Review => "review",
            Self::Dual => "dual",
            Self::Human => "human",
        }
    }

    /// Parses a tier spelling; `None` for anything else.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "none" => Some(Self::None),
            "self" => Some(Self::SelfAck),
            "review" => Some(Self::Review),
            "dual" => Some(Self::Dual),
            "human" => Some(Self::Human),
            _ => None,
        }
    }
}

/// What kind of party a principal is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PrincipalClass {
    /// A person.
    Human,
    /// A named reviewer agent.
    Reviewer,
    /// A workflow on the protected branch's CI.
    Ci,
}

impl PrincipalClass {
    /// The lowercase spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Reviewer => "reviewer",
            Self::Ci => "ci",
        }
    }

    /// Parses a class spelling; `None` for anything else.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "human" => Some(Self::Human),
            "reviewer" => Some(Self::Reviewer),
            "ci" => Some(Self::Ci),
            _ => None,
        }
    }
}

/// How an identity was established; `Claimed < Process < Key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Assurance {
    /// Git identity and presence say so; forgeable by anything that can run `git config`.
    Claimed,
    /// A frob runner the author session did not drive wrote the row; tamper-evident only.
    Process,
    /// The row verifies against a key read from the protected base ref.
    Key,
}

impl Assurance {
    /// Parses an assurance spelling; `None` for anything else.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "claimed" => Some(Self::Claimed),
            "process" => Some(Self::Process),
            "key" => Some(Self::Key),
            _ => None,
        }
    }
}

/// A listed approver (`[[approval.principal]]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Principal {
    /// The id rows name it by (`approved_by = "class:id"`).
    pub id: String,
    /// Human, reviewer or ci.
    pub class: PrincipalClass,
    /// The git email of a human principal, matched against commit authors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The model of record of a reviewer principal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

impl Principal {
    /// The `class:id` spelling a row's `approved_by` carries.
    pub fn key(&self) -> String {
        format!("{}:{}", self.class.as_str(), self.id)
    }
}

/// What makes two non-human approvers distinct for `dual`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Distinct {
    /// Different model ids (the default).
    #[default]
    Model,
    /// Different providers (the model id up to its first `/`).
    Provider,
    /// Different principal ids.
    Principal,
}

/// The `[approval]` policy a judge reads (from the base ref, never from the change under review).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    /// The tier of a class with no row in [`Policy::classes`].
    pub default: Tier,
    /// Per risk class tier overrides, merged over [`default_classes`].
    pub classes: BTreeMap<String, Tier>,
    /// What makes two reviewers distinct under `dual`.
    pub distinct: Distinct,
    /// The assurance floor of a non-human approver, per tier.
    pub floors: BTreeMap<Tier, Assurance>,
    /// The assurance floor of a human approver at any tier above `none`.
    pub human_floor: Assurance,
    /// The listed principals.
    pub principals: Vec<Principal>,
}

/// The default risk-class tiers. Owner ruling 2026-12-18 (l9-l12.md D5 to D7): every approval is
/// `review` (grants, accepts and widened flows) except the grant-high set ([`grant_class`]), which is
/// `dual`.
// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
pub fn default_classes() -> BTreeMap<String, Tier> {
    [
        ("symbol", Tier::Review),
        ("accept", Tier::Review),
        ("sorry", Tier::None),
        ("link", Tier::Review),
        ("double", Tier::Review),
        ("link-other", Tier::Dual),
        ("accept-critical", Tier::Dual),
        ("grant", Tier::Review),
        ("grant-high", Tier::Dual),
        ("flow", Tier::Review),
        ("adoption", Tier::SelfAck),
        ("adoption-waiver", Tier::Review),
        ("attestation", Tier::Human),
        ("release", Tier::Human),
        ("policy", Tier::Human),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v))
    .collect()
}

/// The atoms whose grant or accept is grant-high whatever node holds it (l9-l12.md D6), by their
/// canonical registry names: a name the registry does not know guards nothing.
pub const GRANT_HIGH_ATOMS: [&str; 2] = ["process.spawn", "code.eval"];

/// True when a grant of `atom` covers `other`: the same atom, or one below it (`code` covers
/// `code.eval`).
fn covers(atom: &str, other: &str) -> bool {
    other
        .strip_prefix(atom)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

/// The approval class of a grant or CAP accept of the canonical `atom` with `args` on a node of
/// `trust`: `grant-high` (tier `dual`) for `process.spawn`, `code.eval`, an open-host `net.connect`
/// (no host or `"*"`), a parent that covers one of them and any atom on a `trusted` node;
/// otherwise `grant`. Keyed on the atom and the node trust, never on `at=` or breadth (D7).
// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
#[must_use]
pub fn grant_class(atom: &str, args: &[String], trust: Option<&str>) -> &'static str {
    let listed = GRANT_HIGH_ATOMS.iter().any(|high| covers(atom, high));
    let open_host =
        covers(atom, "net.connect") && (args.is_empty() || args.iter().any(|a| a == "*"));
    if listed || open_host || trust == Some("trusted") {
        "grant-high"
    } else {
        "grant"
    }
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            default: Tier::Review,
            classes: default_classes(),
            distinct: Distinct::Model,
            floors: BTreeMap::from([
                (Tier::None, Assurance::Claimed),
                (Tier::Review, Assurance::Process),
                (Tier::Dual, Assurance::Key),
                (Tier::Human, Assurance::Claimed),
            ]),
            human_floor: Assurance::Claimed,
            principals: Vec::new(),
        }
    }
}

impl Policy {
    /// The tier policy names for `class` (the class row, else the default).
    pub fn tier_for(&self, class: &str) -> Tier {
        self.classes.get(class).copied().unwrap_or(self.default)
    }

    /// The tier actually required: a `dual` that fewer than two listed non-human principals
    /// could ever satisfy falls back to `human` (design decision 3A).
    pub fn required_tier(&self, class: &str) -> Tier {
        let tier = self.tier_for(class);
        let non_human = self
            .principals
            .iter()
            .filter(|p| p.class != PrincipalClass::Human)
            .count();
        if tier == Tier::Dual && non_human < 2 {
            Tier::Human
        } else {
            tier
        }
    }

    /// The listed principal named by a row's `class:id` key.
    pub fn principal(&self, key: &str) -> Option<&Principal> {
        self.principals.iter().find(|p| p.key() == key)
    }

    /// True when the principal list holds exactly one human and nothing else: the only case
    /// where the single-member override exists (design decision 2).
    pub fn single_member(&self) -> bool {
        matches!(self.principals.as_slice(), [p] if p.class == PrincipalClass::Human)
    }

    /// The assurance `approver` must reach to satisfy `tier`.
    pub fn floor_for(&self, approver: PrincipalClass, tier: Tier) -> Assurance {
        if tier == Tier::None {
            return Assurance::Claimed;
        }
        if approver == PrincipalClass::Human {
            return self.human_floor;
        }
        self.floors
            .get(&tier)
            .copied()
            .unwrap_or(Assurance::Claimed)
    }

    /// Reads the `[approval]` table of frob.toml (or crunk.toml / grimble.toml): `default`,
    /// `distinct`, `assurance`, `[approval.class]` and `[[approval.principal]]`. Anything absent
    /// keeps its default; a malformed value is an error naming it.
    ///
    /// # Errors
    ///
    /// A message naming the key whose value is not understood.
    pub fn from_table(table: &toml::Table) -> Result<Self, String> {
        let mut p = Self::default();
        if let Some(v) = table.get("default") {
            let s = v.as_str().ok_or("approval.default is not a string")?;
            p.default =
                Tier::parse(s).ok_or_else(|| format!("approval.default `{s}` is not a tier"))?;
        }
        if let Some(v) = table.get("distinct") {
            p.distinct = match v.as_str() {
                Some("model") => Distinct::Model,
                Some("provider") => Distinct::Provider,
                Some("principal") => Distinct::Principal,
                _ => {
                    return Err("approval.distinct must be model, provider or principal".to_owned());
                }
            };
        }
        if let Some(v) = table.get("assurance") {
            let t = v.as_table().ok_or("approval.assurance is not a table")?;
            for (k, v) in t {
                let tier = Tier::parse(k)
                    .ok_or_else(|| format!("approval.assurance.{k} is not a tier"))?;
                let a = v.as_str().and_then(Assurance::parse).ok_or_else(|| {
                    format!("approval.assurance.{k} is not claimed, process or key")
                })?;
                if tier == Tier::Human {
                    p.human_floor = a;
                }
                p.floors.insert(tier, a);
            }
        }
        if let Some(v) = table.get("class") {
            let t = v.as_table().ok_or("approval.class is not a table")?;
            for (k, v) in t {
                let tier = v
                    .as_str()
                    .and_then(Tier::parse)
                    .ok_or_else(|| format!("approval.class.{k} is not a tier"))?;
                p.classes.insert(k.clone(), tier);
            }
        }
        if let Some(v) = table.get("principal") {
            let rows = v.as_array().ok_or("approval.principal is not an array")?;
            for r in rows {
                let t = r.as_table().ok_or("an approval.principal is not a table")?;
                let text = |k: &str| t.get(k).and_then(toml::Value::as_str).map(str::to_owned);
                let id = text("id").ok_or("an approval.principal lacks `id`")?;
                let class = text("class")
                    .as_deref()
                    .and_then(PrincipalClass::parse)
                    .ok_or_else(|| {
                        format!("approval.principal `{id}` has no class human, reviewer or ci")
                    })?;
                p.principals.push(Principal {
                    id,
                    class,
                    email: text("email"),
                    model: text("model"),
                });
            }
        }
        Ok(p)
    }
}

/// What a subject is *now*: the facts every row is judged against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// The risk class (a key of [`Policy::classes`]).
    pub class: String,
    /// The subject's current fingerprint.
    pub fingerprint: String,
    /// The digest of the claim text as currently written.
    pub claim: String,
    /// The recomputed authors (see [`authors`]).
    pub authors: BTreeSet<String>,
}

/// A decision recorded in an approval row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ApprovalVerdict {
    /// The approver approved.
    Approved,
    /// The approver rejected; sticky for this fingerprint and claim.
    Rejected,
    /// The approver could not decide; goes to a human; sticky like a rejection.
    Escalate,
    /// A human or an audit overturn withdrew the subject's earlier approvals.
    Revoked,
}

const fn one() -> u32 {
    1
}

/// One `[[approval]]` row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalEntry {
    /// The canonical subject identity, for example `link:queue:...` or `accept:path:RULE`.
    pub subject: String,
    /// The risk class at record time.
    pub class: String,
    /// The subject fingerprint approved.
    pub fingerprint: String,
    /// The digest of the claim text approved.
    pub claim: String,
    /// What the approver was shown (the subject digest), when a packet existed (the one schema's `reviewed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed: Option<String>,
    /// The decision.
    pub decision: ApprovalVerdict,
    /// The tier policy required when this was recorded.
    pub tier: Tier,
    /// The authors computed at record time (`human:EMAIL`, `agent:ID`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    /// `class:id` of the approver.
    pub approved_by: String,
    /// The model id from the provider response; absent for a human.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The approver's session id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// How the approver's identity was established.
    pub assurance: Assurance,
    /// The structured verdict document digest (the one schema's `verdict`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<String>,
    /// How many tries this (subject, fingerprint, claim) has had.
    #[serde(default = "one")]
    pub attempts: u32,
    /// When (RFC 3339, UTC).
    pub at: String,
    /// A signature over the canonical row, where the floor is `key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sig: Option<String>,
    /// Set (to the reason) when the one human of a single-member group approved their own
    /// subject through the named override (design decision 2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub self_override: Option<String>,
    /// The readable terms of an adoption row (class `adoption` or `adoption-waiver`): why, until when, which ticket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adoption: Option<AdoptionNote>,
}

/// The terms of one adoption dismissal or waiver (adoption.md section 5), kept readable beside the digests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdoptionNote {
    /// Why the gap is dismissed or the capability waived.
    pub reason: String,
    /// The `YYYY-MM-DD` date a dismissal lapses on; absent when it does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// The ticket a waiver answers to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}

impl ApprovalEntry {
    /// The sort key that makes rows byte-stable on disk.
    pub fn sort_key(&self) -> (&str, &str, &str, &str, &str) {
        (
            &self.subject,
            &self.fingerprint,
            &self.claim,
            &self.approved_by,
            &self.at,
        )
    }
}

/// Why a row is not live.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotLive {
    /// The row's verdict is not `approved`.
    NotApproved(ApprovalVerdict),
    /// The subject's fingerprint or claim moved since the row was written.
    Stale,
    /// The approver is not a principal listed in the policy.
    NotPrincipal,
    /// The approver is one of the subject's authors (or the wildcard covers it).
    SelfApproval,
    /// The tier needs a class the approver is not (for example `human`).
    ClassBelowTier,
    /// The approver's assurance is under the floor for the tier.
    AssuranceBelowFloor,
    /// A self-override row where no single-member group exists, or by a non-human.
    OverrideUnavailable,
    /// A later `revoked` row voids it.
    Revoked,
}

/// True when `principal` is none of `authors`. A `human` principal matches `human:ID` and
/// `human:EMAIL`; an agent class matches `agent:ID` and its own `class:ID`; the wildcard
/// `agent:*` removes every non-human principal.
pub fn independent(principal: &Principal, authors: &BTreeSet<String>) -> bool {
    let hit = |k: String| authors.contains(&k);
    match principal.class {
        PrincipalClass::Human => {
            let by_email = principal
                .email
                .as_ref()
                .is_some_and(|e| hit(format!("human:{e}")));
            !(hit(format!("human:{}", principal.id)) || by_email)
        }
        class => {
            !(authors.contains(WILDCARD_AGENT)
                || hit(format!("agent:{}", principal.id))
                || hit(format!("{}:{}", class.as_str(), principal.id)))
        }
    }
}

/// The pure judge: is this one row live for `facts` under `policy`? Revocation by a later row
/// is [`standing`]'s concern, since it needs the other rows.
///
/// # Errors
///
/// The first reason the row does not count, as [`NotLive`].
pub fn live(row: &ApprovalEntry, facts: &Facts, policy: &Policy) -> Result<(), NotLive> {
    if row.decision != ApprovalVerdict::Approved {
        return Err(NotLive::NotApproved(row.decision));
    }
    if row.fingerprint != facts.fingerprint || row.claim != facts.claim {
        return Err(NotLive::Stale);
    }
    let principal = policy
        .principal(&row.approved_by)
        .ok_or(NotLive::NotPrincipal)?;
    let required = policy.required_tier(&facts.class);
    if row.self_override.is_some() {
        if principal.class != PrincipalClass::Human || !policy.single_member() {
            return Err(NotLive::OverrideUnavailable);
        }
        return Ok(());
    }
    if !independent(principal, &facts.authors) {
        return Err(NotLive::SelfApproval);
    }
    if required == Tier::Human && principal.class != PrincipalClass::Human {
        return Err(NotLive::ClassBelowTier);
    }
    if row.assurance < policy.floor_for(principal.class, required) {
        return Err(NotLive::AssuranceBelowFloor);
    }
    Ok(())
}

/// Whether a subject's approvals satisfy its tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// The tier is met.
    Satisfied,
    /// Some live approval exists but the tier needs more (the second reviewer of a `dual`).
    UnderTier,
    /// No live approval.
    Pending,
    /// A sticky rejection or escalation stands for this fingerprint and claim.
    Rejected,
    /// Under `dual`, an approval and a rejection disagree: not approved, a human decides.
    Escalated,
}

/// The rows of one subject that are live, with later `revoked` rows applied.
fn live_rows<'a>(
    rows: &'a [ApprovalEntry],
    facts: &Facts,
    policy: &Policy,
) -> Vec<&'a ApprovalEntry> {
    rows.iter()
        .filter(|r| {
            let revoked = rows.iter().any(|v| {
                v.decision == ApprovalVerdict::Revoked
                    && v.fingerprint == r.fingerprint
                    && v.claim == r.claim
                    && v.at >= r.at
            });
            !revoked && live(r, facts, policy).is_ok()
        })
        .collect()
}

/// Whether two non-human approvers count as two opinions under `distinct`.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
fn distinct_pair(a: &ApprovalEntry, b: &ApprovalEntry, policy: &Policy) -> bool {
    a.approved_by != b.approved_by
        && crate::dual::models_distinct(a.model.as_deref(), b.model.as_deref(), policy.distinct)
}

/// Judges a subject's whole row set against its tier. `rows` are the rows of one subject. An
/// approval recorded at a lower tier (`under-tier`) still counts as one of the two a `dual` needs;
/// under `dual`, a live approval next to a sticky rejection is [`Standing::Escalated`].
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
pub fn standing(rows: &[ApprovalEntry], facts: &Facts, policy: &Policy) -> Standing {
    let required = policy.required_tier(&facts.class);
    if required == Tier::None {
        return Standing::Satisfied;
    }
    let live = live_rows(rows, facts, policy);
    let is_human = |r: &&ApprovalEntry| {
        policy
            .principal(&r.approved_by)
            .is_some_and(|p| p.class == PrincipalClass::Human)
    };
    let human_live = live.iter().any(is_human);
    let sticky = rows.iter().any(|r| {
        matches!(
            r.decision,
            ApprovalVerdict::Rejected | ApprovalVerdict::Escalate
        ) && r.fingerprint == facts.fingerprint
            && r.claim == facts.claim
    });
    if sticky && !human_live {
        return if required == Tier::Dual && !live.is_empty() {
            Standing::Escalated
        } else {
            Standing::Rejected
        };
    }
    let satisfied = match required {
        Tier::None | Tier::SelfAck => true,
        Tier::Review => !live.is_empty(),
        Tier::Human => human_live,
        Tier::Dual => {
            human_live
                || live
                    .iter()
                    .enumerate()
                    .any(|(i, a)| live.iter().skip(i + 1).any(|b| distinct_pair(a, b, policy)))
        }
    };
    if satisfied {
        Standing::Satisfied
    } else if live.is_empty() {
        Standing::Pending
    } else {
        Standing::UnderTier
    }
}

/// How many rows of `rows` are live single-member overrides: the status line counts them apart
/// from independent approvals, and the release report lists them.
pub fn override_count(rows: &[ApprovalEntry], facts: &Facts, policy: &Policy) -> usize {
    live_rows(rows, facts, policy)
        .iter()
        .filter(|r| r.self_override.is_some())
        .count()
}

/// A crunk `[[review]]` row read as an approval (design section 10, migration): the review's
/// digest is the fingerprint, the reviewer a `human` approver at the `human` tier, and an
/// interactive review is `process` assurance where `--non-interactive` stays `claimed`.
/// `subject`, `class` and `claim` name what the review was about, which the row alone does not.
#[must_use]
pub fn approval_from_review(
    subject: &str,
    class: &str,
    claim: &str,
    review: &ReviewEntry,
) -> ApprovalEntry {
    ApprovalEntry {
        subject: subject.to_owned(),
        class: class.to_owned(),
        fingerprint: review.digest.clone(),
        claim: claim.to_owned(),
        reviewed: None,
        decision: match review.verdict {
            ReviewVerdict::Approved => ApprovalVerdict::Approved,
            ReviewVerdict::Rejected => ApprovalVerdict::Rejected,
        },
        tier: Tier::Human,
        authors: Vec::new(),
        approved_by: format!("human:{}", review.reviewer),
        model: None,
        session: None,
        assurance: if review.non_interactive {
            Assurance::Claimed
        } else {
            Assurance::Process
        },
        verdict: None,
        attempts: 1,
        at: review.at.clone(),
        sig: None,
        self_override: None,
        adoption: None,
    }
}

/// One commit's contribution to authorship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitFact {
    /// Git author email.
    pub author: String,
    /// Git committer email.
    pub committer: String,
    /// The lease the commit was made under, when frob recorded one.
    pub lease: Option<LeaseFact>,
}

/// The principal frob recorded for a lease.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseFact {
    /// The principal (session) id of the lease.
    pub principal: String,
    /// Principals of the sessions that spawned this one, nearest first: lineage is inherited.
    pub ancestors: Vec<String>,
}

/// The authors of a subject from the commits that touched its inputs and the commit that wrote
/// its claim. Git author and committer become `human:EMAIL`; a lease principal and each of its
/// ancestors become `agent:ID`; a commit with no lease adds the wildcard [`WILDCARD_AGENT`].
pub fn authors(commits: &[CommitFact]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for c in commits {
        out.insert(format!("human:{}", c.author));
        out.insert(format!("human:{}", c.committer));
        match &c.lease {
            Some(l) => {
                out.insert(format!("agent:{}", l.principal));
                for a in &l.ancestors {
                    out.insert(format!("agent:{a}"));
                }
            }
            None => {
                out.insert(WILDCARD_AGENT.to_owned());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-lock/src/approval.rs::approval_from_review
    #[test]
    fn a_review_row_reads_as_a_human_tier_approval() {
        let mut r = ReviewEntry {
            digest: "d".into(),
            verdict: ReviewVerdict::Approved,
            reviewer: "ann@x".into(),
            at: "t".into(),
            note: None,
            render: None,
            non_interactive: false,
            inputs: BTreeMap::new(),
        };
        let a = approval_from_review("screen:home", "attestation", "c", &r);
        assert_eq!(a.fingerprint, "d");
        assert_eq!(a.approved_by, "human:ann@x");
        assert_eq!(a.tier, Tier::Human);
        assert_eq!(a.assurance, Assurance::Process);
        assert_eq!(a.decision, ApprovalVerdict::Approved);
        r.verdict = ReviewVerdict::Rejected;
        r.non_interactive = true;
        let a = approval_from_review("screen:home", "attestation", "c", &r);
        assert_eq!(a.decision, ApprovalVerdict::Rejected);
        assert_eq!(a.assurance, Assurance::Claimed);
    }

    fn human(id: &str, email: &str) -> Principal {
        Principal {
            id: id.to_owned(),
            class: PrincipalClass::Human,
            email: Some(email.to_owned()),
            model: None,
        }
    }

    fn reviewer(id: &str, model: &str) -> Principal {
        Principal {
            id: id.to_owned(),
            class: PrincipalClass::Reviewer,
            email: None,
            model: Some(model.to_owned()),
        }
    }

    fn row(by: &str, assurance: Assurance, model: Option<&str>) -> ApprovalEntry {
        ApprovalEntry {
            subject: "link:a".to_owned(),
            class: "link".to_owned(),
            fingerprint: "f1".to_owned(),
            claim: "c1".to_owned(),
            reviewed: None,
            decision: ApprovalVerdict::Approved,
            tier: Tier::Review,
            authors: Vec::new(),
            approved_by: by.to_owned(),
            model: model.map(str::to_owned),
            session: None,
            assurance,
            verdict: None,
            attempts: 1,
            at: "2026-12-15T10:00:00Z".to_owned(),
            sig: None,
            self_override: None,
            adoption: None,
        }
    }

    fn facts(class: &str, authors: &[&str]) -> Facts {
        Facts {
            class: class.to_owned(),
            fingerprint: "f1".to_owned(),
            claim: "c1".to_owned(),
            authors: authors.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    fn policy(principals: Vec<Principal>) -> Policy {
        Policy {
            principals,
            ..Policy::default()
        }
    }

    // frob:tests crates/gob-lock/src/approval.rs::Tier.parse
    #[test]
    fn tiers_are_ordered_and_round_trip_their_spelling() {
        assert!(Tier::None < Tier::Review && Tier::Review < Tier::Dual && Tier::Dual < Tier::Human);
        for t in [Tier::None, Tier::Review, Tier::Dual, Tier::Human] {
            assert_eq!(Tier::parse(t.as_str()), Some(t));
        }
        assert_eq!(Tier::parse("HUMAN"), None);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-lock/src/approval.rs::Tier.as_str
    #[test]
    fn each_tier_spells_its_lowercase_name() {
        assert_eq!(Tier::as_str(Tier::None), "none");
        assert_eq!(Tier::as_str(Tier::Review), "review");
        assert_eq!(Tier::as_str(Tier::Dual), "dual");
        assert_eq!(Tier::as_str(Tier::Human), "human");
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-lock/src/approval.rs::default_classes
    #[test]
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    fn default_classes_put_grants_and_flows_at_review_and_grant_high_at_dual() {
        let classes = default_classes();
        assert_eq!(classes.len(), 15);
        assert_eq!(classes.get("adoption"), Some(&Tier::SelfAck));
        assert_eq!(classes.get("adoption-waiver"), Some(&Tier::Review));
        assert_eq!(classes.get("sorry"), Some(&Tier::None));
        assert_eq!(classes.get("link"), Some(&Tier::Review));
        assert_eq!(classes.get("grant"), Some(&Tier::Review));
        assert_eq!(classes.get("flow"), Some(&Tier::Review));
        assert_eq!(classes.get("accept"), Some(&Tier::Review));
        assert_eq!(classes.get("grant-high"), Some(&Tier::Dual));
        assert_eq!(classes.get("release"), Some(&Tier::Human));
        assert_eq!(classes.get("unknown"), None);
    }

    // frob:tests crates/gob-lock/src/approval.rs::Policy.tier_for
    #[test]
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    fn default_policy_is_review_for_grants_and_dual_for_grant_high() {
        let p = Policy::default();
        assert_eq!(p.tier_for("grant"), Tier::Review);
        assert_eq!(p.tier_for("grant-high"), Tier::Dual);
        assert_eq!(p.tier_for("link"), Tier::Review);
        assert_eq!(p.tier_for("never-heard-of-it"), Tier::Review);
        assert_eq!(p.tier_for("sorry"), Tier::None);
    }

    // frob:tests crates/gob-lock/src/approval.rs::Policy.required_tier
    #[test]
    fn dual_falls_back_to_human_until_two_non_human_principals_exist() {
        let mut p = policy(vec![human("h", "h@x")]);
        assert_eq!(p.required_tier("grant-high"), Tier::Human);
        p.principals.push(reviewer("a", "m1"));
        assert_eq!(p.required_tier("grant-high"), Tier::Human);
        p.principals.push(reviewer("b", "m2"));
        assert_eq!(p.required_tier("grant-high"), Tier::Dual);
        assert_eq!(p.required_tier("link"), Tier::Review);
    }

    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    // frob:tests crates/gob-lock/src/approval.rs::grant_class
    #[test]
    fn grant_high_is_spawn_eval_or_a_trusted_node() {
        let none: [String; 0] = [];
        assert_eq!(grant_class("process.spawn", &none, None), "grant-high");
        for trust in [None, Some("foreign"), Some("authenticated")] {
            assert_eq!(grant_class("code.eval", &none, trust), "grant-high");
        }
        assert_eq!(grant_class("fs.read", &none, Some("trusted")), "grant-high");
        assert_eq!(
            grant_class("fs.read", &none, Some("authenticated")),
            "grant"
        );
    }

    // frob:tests crates/gob-lock/src/approval.rs::grant_class
    #[test]
    fn a_parent_is_classed_like_the_atom_it_covers() {
        let none: [String; 0] = [];
        for parent in ["process", "code", "net"] {
            assert_eq!(grant_class(parent, &none, None), "grant-high", "{parent}");
        }
        for other in ["", "proc", "code.evaluate", "fs"] {
            assert_eq!(grant_class(other, &none, None), "grant", "{other}");
        }
    }

    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    // frob:tests crates/gob-lock/src/approval.rs::grant_class
    #[test]
    fn a_connect_to_any_host_is_grant_high() {
        let any = ["*".to_owned()];
        assert_eq!(grant_class("net.connect", &any, None), "grant-high");
    }

    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    // frob:tests crates/gob-lock/src/approval.rs::grant_class
    #[test]
    fn a_connect_with_no_host_named_is_grant_high() {
        let none: [String; 0] = [];
        assert_eq!(grant_class("net.connect", &none, None), "grant-high");
    }

    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    // frob:tests crates/gob-lock/src/approval.rs::grant_class
    #[test]
    fn a_connect_to_named_hosts_is_a_plain_grant() {
        let host = ["api.github.com".to_owned()];
        assert_eq!(grant_class("net.connect", &host, None), "grant");
    }

    // frob:tests crates/gob-lock/src/approval.rs::Policy.single_member
    #[test]
    fn single_member_means_exactly_one_human_and_nothing_else() {
        assert!(policy(vec![human("h", "h@x")]).single_member());
        assert!(!policy(vec![]).single_member());
        assert!(!policy(vec![human("h", "h@x"), human("g", "g@x")]).single_member());
        assert!(!policy(vec![reviewer("a", "m")]).single_member());
    }

    // frob:tests crates/gob-lock/src/approval.rs::Policy.floor_for
    #[test]
    fn a_human_is_judged_at_the_human_floor_and_agents_at_the_tier_floor() {
        let p = Policy::default();
        assert_eq!(
            p.floor_for(PrincipalClass::Human, Tier::Dual),
            Assurance::Claimed
        );
        assert_eq!(
            p.floor_for(PrincipalClass::Reviewer, Tier::Review),
            Assurance::Process
        );
        assert_eq!(p.floor_for(PrincipalClass::Ci, Tier::Dual), Assurance::Key);
        assert_eq!(
            p.floor_for(PrincipalClass::Ci, Tier::None),
            Assurance::Claimed
        );
    }

    // frob:tests crates/gob-lock/src/approval.rs::Policy.from_table
    #[test]
    fn the_approval_table_is_read_over_the_defaults() {
        let t: toml::Table = toml::from_str(
            r#"
default = "dual"
distinct = "provider"
assurance = { human = "key" }
[class]
link = "human"
[[principal]]
id = "lognd"
class = "human"
email = "l@x"
[[principal]]
id = "rev-a"
class = "reviewer"
model = "m1"
"#,
        )
        .unwrap();
        let p = Policy::from_table(&t).unwrap();
        assert_eq!(p.default, Tier::Dual);
        assert_eq!(p.distinct, Distinct::Provider);
        assert_eq!(p.human_floor, Assurance::Key);
        assert_eq!(p.tier_for("link"), Tier::Human);
        assert_eq!(p.tier_for("grant"), Tier::Review);
        assert_eq!(p.principals.len(), 2);
        assert_eq!(
            p.principal("reviewer:rev-a").unwrap().model.as_deref(),
            Some("m1")
        );
        let bad: toml::Table = toml::from_str("default = \"loud\"").unwrap();
        assert!(
            Policy::from_table(&bad)
                .unwrap_err()
                .contains("approval.default")
        );
        let bad: toml::Table =
            toml::from_str("[[principal]]\nid = \"x\"\nclass = \"bot\"").unwrap();
        assert!(Policy::from_table(&bad).is_err());
    }

    // frob:tests crates/gob-lock/src/approval.rs::independent
    #[test]
    fn independence_matches_ids_and_emails_and_the_wildcard_blocks_agents_only() {
        let h = human("h", "h@x");
        let r = reviewer("rev", "m");
        let set = |v: &[&str]| -> BTreeSet<String> { v.iter().map(|s| (*s).to_owned()).collect() };
        assert!(independent(&h, &set(&[])));
        assert!(!independent(&h, &set(&["human:h@x"])));
        assert!(!independent(&h, &set(&["human:h"])));
        assert!(independent(&h, &set(&["human:g@x", "agent:*"])));
        assert!(!independent(&r, &set(&["agent:rev"])));
        assert!(!independent(&r, &set(&["agent:*"])));
        assert!(independent(&r, &set(&["human:h@x", "agent:other"])));
    }

    // frob:tests crates/gob-lock/src/approval.rs::live
    #[test]
    fn an_approver_among_the_authors_is_never_live() {
        // exhaustive over every subset of three author tags and every approver
        let tags = [
            "human:h@x",
            "human:g@x",
            "agent:rev",
            "agent:*",
            "agent:other",
        ];
        let pol = policy(vec![
            human("h", "h@x"),
            human("g", "g@x"),
            reviewer("rev", "m"),
        ]);
        for mask in 0u32..(1 << tags.len()) {
            let authors: Vec<&str> = tags
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, t)| *t)
                .collect();
            let f = facts("link", &authors);
            for by in ["human:h", "human:g", "reviewer:rev"] {
                let verdict = live(&row(by, Assurance::Key, Some("m")), &f, &pol);
                let p = pol.principal(by).unwrap();
                if independent(p, &f.authors) {
                    assert_eq!(verdict, Ok(()), "{by} among {authors:?}");
                } else {
                    assert_eq!(
                        verdict,
                        Err(NotLive::SelfApproval),
                        "{by} among {authors:?}"
                    );
                }
            }
        }
    }

    // frob:tests crates/gob-lock/src/approval.rs::live
    #[test]
    fn live_refuses_unapproved_stale_unlisted_and_underassured_rows() {
        let pol = policy(vec![reviewer("rev", "m")]);
        let f = facts("link", &[]);
        let mut r = row("reviewer:rev", Assurance::Process, Some("m"));
        assert_eq!(live(&r, &f, &pol), Ok(()));
        r.decision = ApprovalVerdict::Rejected;
        assert_eq!(
            live(&r, &f, &pol),
            Err(NotLive::NotApproved(ApprovalVerdict::Rejected))
        );
        let mut r = row("reviewer:rev", Assurance::Process, Some("m"));
        r.fingerprint = "f0".to_owned();
        assert_eq!(live(&r, &f, &pol), Err(NotLive::Stale));
        let mut r = row("reviewer:rev", Assurance::Process, Some("m"));
        r.claim = "c0".to_owned();
        assert_eq!(live(&r, &f, &pol), Err(NotLive::Stale));
        assert_eq!(
            live(&row("reviewer:ghost", Assurance::Key, None), &f, &pol),
            Err(NotLive::NotPrincipal)
        );
        assert_eq!(
            live(
                &row("reviewer:rev", Assurance::Claimed, Some("m")),
                &f,
                &pol
            ),
            Err(NotLive::AssuranceBelowFloor)
        );
    }

    // frob:tests crates/gob-lock/src/approval.rs::live
    #[test]
    fn a_human_tier_needs_a_human_and_the_wildcard_leaves_only_a_human_independent() {
        let pol = policy(vec![human("h", "h@x"), reviewer("rev", "m")]);
        let f = facts("grant-high", &[]);
        assert_eq!(
            live(&row("reviewer:rev", Assurance::Key, Some("m")), &f, &pol),
            Err(NotLive::ClassBelowTier)
        );
        assert_eq!(
            live(&row("human:h", Assurance::Claimed, None), &f, &pol),
            Ok(())
        );
        let f = facts("link", &["agent:*"]);
        assert_eq!(
            live(&row("reviewer:rev", Assurance::Key, Some("m")), &f, &pol),
            Err(NotLive::SelfApproval)
        );
        assert_eq!(
            live(&row("human:h", Assurance::Claimed, None), &f, &pol),
            Ok(())
        );
    }

    // frob:tests crates/gob-lock/src/approval.rs::live
    #[test]
    fn raising_a_tier_never_makes_a_row_live() {
        let tiers = [Tier::None, Tier::Review, Tier::Dual, Tier::Human];
        let pol0 = policy(vec![
            human("h", "h@x"),
            reviewer("a", "m1"),
            reviewer("b", "m2"),
        ]);
        for by in ["human:h", "reviewer:a"] {
            for assurance in [Assurance::Claimed, Assurance::Process, Assurance::Key] {
                let r = row(by, assurance, Some("m1"));
                let mut was_live = true;
                for t in tiers {
                    let mut pol = pol0.clone();
                    pol.classes.insert("link".to_owned(), t);
                    let ok = live(&r, &facts("link", &[]), &pol).is_ok();
                    assert!(was_live || !ok, "{by} {assurance:?} became live at {t:?}");
                    was_live = ok;
                }
            }
        }
    }

    // frob:tests crates/gob-lock/src/approval.rs::standing
    #[test]
    fn review_needs_one_live_row_and_none_needs_nothing() {
        let pol = policy(vec![reviewer("rev", "m")]);
        let f = facts("link", &[]);
        assert_eq!(standing(&[], &f, &pol), Standing::Pending);
        let r = row("reviewer:rev", Assurance::Process, Some("m"));
        assert_eq!(standing(&[r], &f, &pol), Standing::Satisfied);
        assert_eq!(
            standing(&[], &facts("sorry", &[]), &pol),
            Standing::Satisfied
        );
    }

    // frob:tests crates/gob-lock/src/approval.rs::standing
    #[test]
    fn dual_needs_a_human_or_two_distinct_reviewers_and_one_reviewer_is_under_tier() {
        let pol = policy(vec![
            human("h", "h@x"),
            reviewer("a", "m1"),
            reviewer("b", "m2"),
            reviewer("c", "m1"),
        ]);
        let fx = facts("grant-high", &[]);
        let first = row("reviewer:a", Assurance::Key, Some("m1"));
        let other_model = row("reviewer:b", Assurance::Key, Some("m2"));
        let same_model = row("reviewer:c", Assurance::Key, Some("m1"));
        let person = row("human:h", Assurance::Claimed, None);
        assert_eq!(
            standing(std::slice::from_ref(&first), &fx, &pol),
            Standing::UnderTier
        );
        assert_eq!(
            standing(&[first.clone(), other_model], &fx, &pol),
            Standing::Satisfied
        );
        // two sessions of one model are one opinion
        assert_eq!(
            standing(&[first, same_model], &fx, &pol),
            Standing::UnderTier
        );
        assert_eq!(standing(&[person], &fx, &pol), Standing::Satisfied);
    }

    // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
    // frob:tests crates/gob-lock/src/approval.rs::standing
    #[test]
    fn an_under_tier_approval_is_one_of_two_and_disagreement_under_dual_escalates() {
        let pol = policy(vec![
            human("h", "h@x"),
            reviewer("a", "m1"),
            reviewer("b", "m2"),
        ]);
        let fx = facts("grant-high", &[]);
        // recorded when the subject was only `review`: it reads under-tier now
        let first = row("reviewer:a", Assurance::Key, Some("m1"));
        assert_eq!(first.tier, Tier::Review);
        assert_eq!(
            standing(std::slice::from_ref(&first), &fx, &pol),
            Standing::UnderTier
        );
        let second = row("reviewer:b", Assurance::Key, Some("m2"));
        assert_eq!(
            standing(&[first.clone(), second.clone()], &fx, &pol),
            Standing::Satisfied
        );
        let mut no = second;
        no.decision = ApprovalVerdict::Rejected;
        assert_eq!(
            standing(&[first.clone(), no.clone()], &fx, &pol),
            Standing::Escalated
        );
        let person = row("human:h", Assurance::Claimed, None);
        assert_eq!(
            standing(&[first, no, person], &fx, &pol),
            Standing::Satisfied
        );
    }

    // frob:tests crates/gob-lock/src/approval.rs::standing
    #[test]
    fn a_rejection_is_sticky_until_a_human_approves_and_a_revocation_voids_earlier_rows() {
        let pol = policy(vec![
            human("h", "h@x"),
            reviewer("a", "m1"),
            reviewer("b", "m2"),
        ]);
        let f = facts("link", &[]);
        let ok = row("reviewer:a", Assurance::Process, Some("m1"));
        let mut no = row("reviewer:b", Assurance::Process, Some("m2"));
        no.decision = ApprovalVerdict::Rejected;
        assert_eq!(
            standing(&[no.clone(), ok.clone()], &f, &pol),
            Standing::Rejected
        );
        let h = row("human:h", Assurance::Claimed, None);
        assert_eq!(
            standing(&[no, ok.clone(), h], &f, &pol),
            Standing::Satisfied
        );
        let mut rev = row("human:h", Assurance::Claimed, None);
        rev.decision = ApprovalVerdict::Revoked;
        rev.at = "2026-12-15T11:00:00Z".to_owned();
        assert_eq!(
            standing(&[ok.clone(), rev.clone()], &f, &pol),
            Standing::Pending
        );
        // a re-approval after the revocation counts again
        let mut again = ok;
        again.at = "2026-12-15T12:00:00Z".to_owned();
        assert_eq!(standing(&[again, rev], &f, &pol), Standing::Satisfied);
    }

    // frob:tests crates/gob-lock/src/approval.rs::live
    #[test]
    fn the_override_exists_only_for_the_one_human_of_a_single_member_group() {
        let mut ov = row("human:h", Assurance::Claimed, None);
        ov.self_override = Some("sole owner".to_owned());
        let f = facts("grant-high", &["human:h@x", "agent:*"]);
        let solo = policy(vec![human("h", "h@x")]);
        assert_eq!(live(&ov, &f, &solo), Ok(()));
        assert_eq!(standing(&[ov.clone()], &f, &solo), Standing::Satisfied);
        assert_eq!(override_count(&[ov.clone()], &f, &solo), 1);
        // the same row is a plain self-approval once a second principal is listed
        let two = policy(vec![human("h", "h@x"), reviewer("a", "m")]);
        assert_eq!(live(&ov, &f, &two), Err(NotLive::OverrideUnavailable));
        assert_eq!(override_count(&[ov], &f, &two), 0);
        // without the override the author is refused
        assert_eq!(
            live(&row("human:h", Assurance::Claimed, None), &f, &solo),
            Err(NotLive::SelfApproval)
        );
        // a reviewer can never carry an override
        let mut rv = row("reviewer:a", Assurance::Key, Some("m"));
        rv.self_override = Some("x".to_owned());
        assert_eq!(
            live(&rv, &f, &policy(vec![reviewer("a", "m")])),
            Err(NotLive::OverrideUnavailable)
        );
    }

    // frob:tests crates/gob-lock/src/approval.rs::override_count
    #[test]
    fn independent_approvals_are_not_counted_as_overrides() {
        let pol = policy(vec![human("h", "h@x"), human("g", "g@x")]);
        let f = facts("link", &["human:h@x"]);
        let r = row("human:g", Assurance::Claimed, None);
        assert_eq!(override_count(&[r], &f, &pol), 0);
    }

    // frob:tests crates/gob-lock/src/approval.rs::authors
    #[test]
    fn authors_union_git_identities_leases_and_lineage() {
        let c = |a: &str, cm: &str, lease: Option<LeaseFact>| CommitFact {
            author: a.to_owned(),
            committer: cm.to_owned(),
            lease,
        };
        let a = authors(&[c(
            "h@x",
            "bot@x",
            Some(LeaseFact {
                principal: "s2".to_owned(),
                ancestors: vec!["s1".to_owned()],
            }),
        )]);
        let want: BTreeSet<String> = ["human:h@x", "human:bot@x", "agent:s2", "agent:s1"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        assert_eq!(a, want);
        assert!(authors(&[]).is_empty());
    }

    // frob:tests crates/gob-lock/src/approval.rs::authors
    #[test]
    fn a_commit_without_a_lease_yields_the_agent_wildcard() {
        let a = authors(&[CommitFact {
            author: "h@x".to_owned(),
            committer: "h@x".to_owned(),
            lease: None,
        }]);
        assert!(a.contains(WILDCARD_AGENT));
        assert!(a.contains("human:h@x"));
    }

    // frob:tests crates/gob-lock/src/approval.rs::ApprovalEntry.sort_key
    #[test]
    fn rows_sort_by_subject_before_approver() {
        let a = row_of_subject("human:b", "a");
        let b = row_of_subject("human:a", "z");
        assert!(a.sort_key() < b.sort_key());
    }

    fn row_of_subject(by: &str, subject: &str) -> ApprovalEntry {
        ApprovalEntry {
            subject: subject.to_owned(),
            ..row(by, Assurance::Claimed, None)
        }
    }
}
