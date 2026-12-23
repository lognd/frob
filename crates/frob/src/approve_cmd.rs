//! `frob approve SUBJECT`: the human path onto the independent `[[approval]]` row
//! (docs/design/grimble/independent-approval.md, slice A1).
//!
//! One invariant: the approver of a subject is never one of its authors. An agent session is
//! refused (`E-APPROVE-SELF`, or `E-ATTEST-NOT-HUMAN` where the subject's tier is `human`); a
//! human who authored the subject is refused too, and where the principal list holds one human
//! and nothing else the only way through is the named override (`--override-self`), which writes
//! a marked row. The subject of an `accept` is the one the retired `accept-review` named (`accept:PATH:RULE`), so
//! the two verbs share one subject spelling and one lock file.

// frob:ticket 01M9XEZ8TM4X1Z6YS5S2M48WSH

use std::collections::BTreeSet;

use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload, Presence, Refusal, RefusalClass};
use gob_git::{CommitOptions, RelPath};
use gob_lock::{
    ApprovalEntry, ApprovalVerdict, Assurance, CommitFact, Facts, LockFile, Policy, Principal,
    PrincipalClass, Tier, authors, independent, override_count,
};
use schemars::JsonSchema;
use serde::Serialize;

use crate::pretty::PrettyExt;
use crate::workspace::Located;

/// The risk class of `subject`: the text before its first colon (`accept:a.rs:DOC001` is `accept`).
#[must_use]
pub fn class_of(subject: &str) -> &str {
    subject.split(':').next().unwrap_or(subject)
}

/// Splits an `accept:PATH:RULE` subject into its path and rule; `None` for any other subject.
#[must_use]
pub fn split_accept(subject: &str) -> Option<(&str, &str)> {
    let rest = subject.strip_prefix("accept:")?;
    let (path, rule) = rest.rsplit_once(':')?;
    (!path.is_empty() && !rule.is_empty()).then_some((path, rule))
}

/// The refusal for a session that is not a person at a terminal: `E-ATTEST-NOT-HUMAN` where the
/// subject's tier is `human`, otherwise `E-APPROVE-SELF` with the remedy of requesting a review.
///
/// # Errors
///
/// The refusal, when `presence` is not a person at an interactive terminal.
pub fn gate_session(presence: &Presence, required: Tier) -> Result<(), Refusal> {
    gate_session_with(presence, required, HUMAN_ONLY_SESSIONS)
}

/// Owner decision: the `human` tier is satisfiable by an independent reviewer principal, which
/// may be an AI, so a non-human session is not refused for being non-human; the independence
/// rule ([`check_independent`]) is the only hard refusal. This is the one switch a slice that
/// wants the human-only session check back flips.
pub const HUMAN_ONLY_SESSIONS: bool = false;

/// [`gate_session`] with the human-only check explicitly on or off.
///
/// # Errors
///
/// The refusal, when `enforce` and `presence` is not a person at an interactive terminal.
// frob:ticket 01M9YX770JA68B5KM3V35T2W6F
pub fn gate_session_with(
    presence: &Presence,
    required: Tier,
    enforce: bool,
) -> Result<(), Refusal> {
    let reasons = presence.reasons();
    if !enforce || reasons.is_empty() {
        return Ok(());
    }
    if required == Tier::Human {
        return Err(Refusal::new(
            "E-ATTEST-NOT-HUMAN",
            RefusalClass::GuardNeedsAction,
            format!(
                "E-ATTEST-NOT-HUMAN: this subject needs a `human` approval, a person's statement; refused because {}",
                reasons.join("; ")
            ),
        )
        .with_remedy("stop and tell the user which subject needs their approval; an agent never runs `frob approve` on a `human` tier")
        .requiring_human());
    }
    Err(Refusal::new(
        "E-APPROVE-SELF",
        RefusalClass::GuardNeedsAction,
        format!(
            "E-APPROVE-SELF: an agent session cannot approve a subject; refused because {}",
            reasons.join("; ")
        ),
    )
    .with_remedy("ask a different principal to review and approve it"))
}

fn email_matches(p: &Principal, email: &str) -> bool {
    p.class == PrincipalClass::Human
        && p.email
            .as_deref()
            .is_some_and(|e| e.trim().eq_ignore_ascii_case(email.trim()))
}

/// The policy with each `[evidence] attesters` email not already listed added as a `human`
/// principal, so an existing attester can approve without a second list.
#[must_use]
pub fn with_attesters(mut policy: Policy, attesters: &[String]) -> Policy {
    for email in attesters {
        if !policy.principals.iter().any(|p| email_matches(p, email)) {
            policy.principals.push(Principal {
                id: email.trim().to_owned(),
                class: PrincipalClass::Human,
                email: Some(email.trim().to_owned()),
                model: None,
            });
        }
    }
    policy
}

/// The listed human principal whose email is `email`, ignoring case.
#[must_use]
pub fn human_principal<'a>(policy: &'a Policy, email: &str) -> Option<&'a Principal> {
    policy.principals.iter().find(|p| email_matches(p, email))
}

/// Refuses a self-approval: the approver is one of the subject's `authors`. With
/// `override_reason` and a single-member policy the self-approval is allowed and the reason is
/// returned to mark the row with; a second principal listed closes the override.
///
/// # Errors
///
/// `E-APPROVE-SELF` when the approver authored the subject and no override was asked for;
/// `E-APPROVE-OVERRIDE-UNAVAILABLE` when an override is asked for where it does not apply
/// (the approval is independent, or a second principal is listed).
// frob:ticket 01M9YX770JA68B5KM3V35T2W6F
pub fn check_independent(
    principal: &Principal,
    authors: &BTreeSet<String>,
    policy: &Policy,
    override_reason: Option<&str>,
) -> Result<Option<String>, Refusal> {
    let unavailable = |why: &str| {
        Refusal::new(
            "E-APPROVE-OVERRIDE-UNAVAILABLE",
            RefusalClass::GuardNeedsAction,
            format!("E-APPROVE-OVERRIDE-UNAVAILABLE: {why}"),
        )
    };
    match (independent(principal, authors), override_reason) {
        (true, None) => Ok(None),
        (true, Some(_)) => Err(unavailable(
            "this approval is independent, so drop --override-self",
        )),
        (false, None) => Err(Refusal::new(
            "E-APPROVE-SELF",
            RefusalClass::GuardNeedsAction,
            format!(
                "E-APPROVE-SELF: {} is one of this subject's authors; a different principal must approve it",
                principal.key()
            ),
        )
        .with_remedy(if policy.single_member() {
            "ask a different principal to review and approve it; with one human and no second principal, `frob approve --override-self REASON` records a marked self-approval"
        } else {
            "ask another listed principal to review and approve it"
        })),
        (false, Some(reason)) => {
            if policy.single_member() {
                Ok(Some(reason.to_owned()))
            } else {
                Err(unavailable(
                    "the override exists only while the principal list holds one human and nothing else",
                ))
            }
        }
    }
}

/// What a recorded approval is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    /// The canonical subject identity.
    pub subject: String,
    /// Its risk class.
    pub class: String,
    /// The fingerprint approved.
    pub fingerprint: String,
    /// The claim digest approved.
    pub claim: String,
    /// The authors computed now.
    pub authors: BTreeSet<String>,
}

/// Builds the `approved` row a human `principal` writes for `subject`.
#[must_use]
pub fn build_row(
    subject: &Subject,
    principal: &Principal,
    tier: Tier,
    at: &str,
    override_reason: Option<String>,
) -> ApprovalEntry {
    ApprovalEntry {
        subject: subject.subject.clone(),
        class: subject.class.clone(),
        fingerprint: subject.fingerprint.clone(),
        claim: subject.claim.clone(),
        reviewed: None,
        decision: ApprovalVerdict::Approved,
        tier,
        authors: subject.authors.iter().cloned().collect(),
        approved_by: principal.key(),
        model: None,
        session: None,
        assurance: Assurance::Claimed,
        verdict: None,
        attempts: 1,
        at: at.to_owned(),
        sig: None,
        self_override: override_reason,
        adoption: None,
    }
}

/// Records `row`, replacing an earlier row of the same subject, fingerprint, claim and approver;
/// rows stay in their on-disk sort order.
pub fn record(lock: &mut LockFile, row: ApprovalEntry) {
    lock.approvals.retain(|r| {
        !(r.subject == row.subject
            && r.fingerprint == row.fingerprint
            && r.claim == row.claim
            && r.approved_by == row.approved_by)
    });
    lock.approvals.push(row);
    lock.approvals
        .sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
}

/// Commit authorship of `path` as [`CommitFact`]s. No lease data is read here, so each commit
/// carries the wildcard agent, which only ever removes non-human principals.
// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
fn commit_facts(root: &std::path::Path, path: &str) -> Vec<CommitFact> {
    gob_check::adoption_state::commit_facts(root, path)
}

/// Reads the `[approval]` policy and `[evidence] attesters` of a `frob.toml` text, raw so that a
/// table the strict config does not yet know still loads.
///
/// # Errors
///
/// A message naming the malformed part.
pub fn parse_policy(text: &str) -> Result<Policy, String> {
    let table: toml::Table = text.parse().map_err(|e| format!("frob.toml: {e}"))?;
    let policy = match table.get("approval").and_then(toml::Value::as_table) {
        Some(t) => Policy::from_table(t).map_err(|e| format!("frob.toml [approval]: {e}"))?,
        None => Policy::default(),
    };
    let attesters: Vec<String> = table
        .get("evidence")
        .and_then(|e| e.get("attesters"))
        .and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    Ok(with_attesters(policy, &attesters))
}

/// One line per live single-member self-approval override recorded in `frob.lock`, for the
/// release report; empty when the lock, the policy or the subject files cannot be read. Judged
/// by [`override_count`], so a stale, revoked or no-longer-single-member override is not listed.
#[must_use]
pub fn live_override_lines(root: &std::path::Path) -> Vec<String> {
    let text = std::fs::read_to_string(root.join("frob.toml")).unwrap_or_default();
    let Ok(policy) = parse_policy(&text) else {
        return Vec::new();
    };
    let Ok(lock) = LockFile::load(&root.join(gob_lock::file_name("frob"))) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for row in lock.approvals.iter().filter(|r| r.self_override.is_some()) {
        let Some((path, rule)) = split_accept(&row.subject) else {
            continue;
        };
        let Ok(bytes) = std::fs::read(root.join(path)) else {
            continue;
        };
        let facts = Facts {
            class: row.class.clone(),
            fingerprint: blake3::hash(&bytes).to_hex().to_string(),
            claim: blake3::hash(rule.as_bytes()).to_hex().to_string(),
            authors: BTreeSet::new(),
        };
        let same: Vec<ApprovalEntry> = lock
            .approvals
            .iter()
            .filter(|r| r.subject == row.subject)
            .cloned()
            .collect();
        if override_count(&same, &facts, &policy) > 0 {
            out.push(format!(
                "{} by {} ({})",
                row.subject,
                row.approved_by,
                row.self_override.as_deref().unwrap_or_default()
            ));
        }
    }
    out
}

/// Output of `frob approve`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ApproveData {
    /// The subject approved.
    pub subject: String,
    /// The approving principal, `class:id`.
    pub approved_by: String,
    /// The reason, when this was a single-member self-approval override.
    pub self_override: Option<String>,
    /// The commit that recorded the approval.
    pub commit: Option<String>,
}

/// The flags of `approve`.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ApproveArgs {
    #[arg(
        required = true,
        value_name = "SUBJECT",
        help = "Subject to approve: `accept:PATH:RULE`, or `adopt:skip:CAPABILITY` to waive an adoption requirement (needs --reason and --ticket)"
    )]
    subject: String,
    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    #[arg(
        long,
        value_name = "TEXT",
        help = "For `adopt:skip:CAP`: why the requirement is waived"
    )]
    reason: Option<String>,
    #[arg(
        long,
        value_name = "TICKET",
        help = "For `adopt:skip:CAP`: the ticket the waiver answers to"
    )]
    ticket: Option<String>,
    #[arg(
        long = "override-self",
        value_name = "REASON",
        help = "DANGEROUS: approve your own work as the only human of a single-member group; recorded, counted and listed at release"
    )]
    override_self: Option<String>,
}

/// Record a human's independent approval of a subject on the `[[approval]]` row.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "approve",
    next = "check",
    topic = "ratchet",
    example = "approve <subject>",
    product = "frob",
    exits(ok, refused, usage, internal)
)]
pub struct Approve {
    subject: String,
    override_self: Option<String>,
    reason: Option<String>,
    ticket: Option<String>,
}

impl Command for Approve {
    type Data = ApproveData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<ApproveArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<ApproveArgs>(m)?;
        Ok(Self {
            subject: a.subject,
            override_self: a.override_self,
            reason: a.reason,
            ticket: a.ticket,
        })
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    fn run(&self, ctx: &Context) -> Outcome<ApproveData> {
        let (repo, root) = Located::discover(&ctx.cwd).into_repo()?;
        if let Some(cap) = gob_check::adoption_state::waived_capability(&self.subject) {
            return self.run_waiver(ctx, &repo, &root, cap);
        }
        if self.reason.is_some() || self.ticket.is_some() {
            return Err(CliError::Usage(
                "`--reason` and `--ticket` apply to `adopt:skip:CAPABILITY` only".to_owned(),
            ));
        }
        let text = std::fs::read_to_string(root.join("frob.toml")).unwrap_or_default();
        let policy = parse_policy(&text).map_err(CliError::Usage)?;
        let class = class_of(&self.subject);
        let tier = policy.required_tier(class);
        gate_session(&Presence::detect(), tier).map_err(CliError::from)?;
        let (path, rule) = split_accept(&self.subject).ok_or_else(|| {
            CliError::Usage(format!(
                "`{}` is not a subject this verb can approve yet; use `accept:PATH:RULE`",
                self.subject
            ))
        })?;
        let (_, email) = repo
            .config_user()
            .ok_or_else(|| CliError::from(frob_ledger::LedgerError::identity_refusal()))?;
        let principal = human_principal(&policy, &email).ok_or_else(|| {
            CliError::from(Refusal::new(
                "E-APPROVE-NOT-PRINCIPAL",
                RefusalClass::GuardNeedsAction,
                format!(
                    "E-APPROVE-NOT-PRINCIPAL: `{email}` is not a listed human principal or [evidence] attester"
                ),
            ))
        })?;
        let bytes = std::fs::read(root.join(path))
            .map_err(|e| CliError::Usage(format!("cannot read `{path}`: {e}")))?;
        let subject = Subject {
            subject: self.subject.clone(),
            class: class.to_owned(),
            fingerprint: blake3::hash(&bytes).to_hex().to_string(),
            claim: blake3::hash(rule.as_bytes()).to_hex().to_string(),
            authors: authors(&commit_facts(&root, path)),
        };
        let mark = check_independent(
            principal,
            &subject.authors,
            &policy,
            self.override_self.as_deref(),
        )
        .map_err(CliError::from)?;
        let row = build_row(
            &subject,
            principal,
            tier,
            &ctx.clock.now().to_string(),
            mark.clone(),
        );
        let lock_name = gob_lock::file_name("frob");
        let lock_path = root.join(&lock_name);
        let mut lock = if lock_path.exists() {
            LockFile::load(&lock_path).map_err(CliError::internal)?
        } else {
            LockFile::default()
        };
        let who = row.approved_by.clone();
        record(&mut lock, row);
        let branch = repo
            .current_branch()
            .map_err(CliError::internal)?
            .ok_or_else(|| CliError::Usage("HEAD is detached; check out a branch".to_owned()))?;
        let toml = lock.to_toml().map_err(CliError::internal)?;
        let done = repo
            .commit_paths(
                &branch,
                &[(
                    RelPath::new(lock_name).map_err(CliError::internal)?,
                    Some(toml.into_bytes()),
                )],
                &format!("approve: {}", self.subject),
                &CommitOptions::default(),
            )
            .map_err(CliError::internal)?;
        let line = match &mark {
            Some(r) => format!("OVERRIDE: {who} approved their own {} ({r})", self.subject),
            None => format!("approved {} as {who}", self.subject),
        };
        Ok(Payload::new(ApproveData {
            subject: self.subject.clone(),
            approved_by: who,
            self_override: mark,
            commit: Some(done.oid.to_string()),
        })
        .with_pretty(vec![line]))
    }
}

impl Approve {
    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    /// `adopt:skip:CAP`: an independent reviewer's approval of the exact terms (capability, reason, ticket) of an `[adoption] skip`.
    ///
    /// The approver must be a listed principal of the **base ref's** policy and must not have authored `frob.toml`;
    /// the tier is `review` at least. A waiver without reason or ticket is refused here and ignored by the judge.
    fn run_waiver(
        &self,
        ctx: &Context,
        repo: &gob_git::Repo,
        root: &std::path::Path,
        cap: &str,
    ) -> Outcome<ApproveData> {
        use gob_check::adoption_state::{
            Skip, WAIVER_CLASS, base_policy, claim_of, commit_facts as toml_commits,
        };
        let need = |v: &Option<String>, flag: &str| {
            v.as_deref()
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| {
                    CliError::Usage(format!(
                        "waiving `{cap}` needs `{flag}`: frob approve adopt:skip:{cap} --reason \"why\" --ticket <TICKET>; without a reason and a ticket the waiver takes no effect"
                    ))
                })
        };
        let skip = Skip {
            capability: cap.to_owned(),
            reason: need(&self.reason, "--reason")?,
            ticket: need(&self.ticket, "--ticket")?,
        };
        let policy = base_policy(root);
        let tier = policy.required_tier(WAIVER_CLASS).max(Tier::Review);
        gate_session(&Presence::detect(), tier).map_err(CliError::from)?;
        let (_, email) = repo
            .config_user()
            .ok_or_else(|| CliError::from(frob_ledger::LedgerError::identity_refusal()))?;
        let principal = human_principal(&policy, &email).ok_or_else(|| {
            CliError::from(
                Refusal::new(
                    "E-APPROVE-NOT-PRINCIPAL",
                    RefusalClass::GuardNeedsAction,
                    format!(
                        "E-APPROVE-NOT-PRINCIPAL: `{email}` is not a listed human principal or [evidence] attester at the base ref"
                    ),
                )
                .with_remedy("a waiver is judged under the base ref's policy: list the reviewer under `[approval]` or `[evidence] attesters` in frob.toml on the base branch first"),
            )
        })?;
        let authors = authors(&toml_commits(root, "frob.toml"));
        check_independent(principal, &authors, &policy, None).map_err(CliError::from)?;
        let subject = Subject {
            subject: self.subject.clone(),
            class: WAIVER_CLASS.to_owned(),
            fingerprint: skip.fingerprint(),
            claim: claim_of(&self.subject),
            authors,
        };
        let mut row = build_row(
            &subject,
            principal,
            tier,
            &ctx.clock.now().to_string(),
            None,
        );
        row.adoption = Some(gob_lock::AdoptionNote {
            reason: skip.reason.clone(),
            until: None,
            ticket: Some(skip.ticket.clone()),
        });
        let lock_name = gob_lock::file_name("frob");
        let lock_path = root.join(&lock_name);
        let mut lock = if lock_path.exists() {
            LockFile::load(&lock_path).map_err(CliError::internal)?
        } else {
            LockFile::default()
        };
        let who = row.approved_by.clone();
        lock.approvals
            .retain(|r| !(r.subject == row.subject && r.approved_by == row.approved_by));
        record(&mut lock, row);
        let branch = repo
            .current_branch()
            .map_err(CliError::internal)?
            .ok_or_else(|| CliError::Usage("HEAD is detached; check out a branch".to_owned()))?;
        let done = repo
            .commit_paths(
                &branch,
                &[(
                    RelPath::new(lock_name).map_err(CliError::internal)?,
                    Some(lock.to_toml().map_err(CliError::internal)?.into_bytes()),
                )],
                &format!("approve: {} ({})", self.subject, skip.ticket),
                &CommitOptions::default(),
            )
            .map_err(CliError::internal)?;
        let lines = vec![
            format!("approved {} as {who}", self.subject),
            format!(
                "now declare it in frob.toml so it takes effect: [adoption] skip = [{}]",
                skip.toml_line()
            ),
            "the waiver is live only when frob.toml carries exactly those terms and the approver is listed at the base ref; `frob status` lists it".to_owned(),
        ];
        Ok(Payload::new(ApproveData {
            subject: self.subject.clone(),
            approved_by: who,
            self_override: None,
            commit: Some(done.oid.to_string()),
        })
        .with_pretty(lines))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn human(id: &str, email: &str) -> Principal {
        Principal {
            id: id.into(),
            class: PrincipalClass::Human,
            email: Some(email.into()),
            model: None,
        }
    }

    fn subject(authors: &[&str]) -> Subject {
        Subject {
            subject: "accept:a.rs:DOC001".into(),
            class: "accept".into(),
            fingerprint: "f".into(),
            claim: "c".into(),
            authors: authors.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    // frob:tests crates/frob/src/approve_cmd.rs::class_of
    #[test]
    fn class_is_the_subject_prefix() {
        assert_eq!(class_of("accept:a.rs:DOC001"), "accept");
        assert_eq!(class_of("bare"), "bare");
    }

    // frob:tests crates/frob/src/approve_cmd.rs::split_accept
    #[test]
    fn accept_subjects_split_and_others_do_not() {
        assert_eq!(
            split_accept("accept:a/b.rs:DOC001"),
            Some(("a/b.rs", "DOC001"))
        );
        assert_eq!(split_accept("link:x:y"), None);
        assert_eq!(split_accept("accept::R"), None);
    }

    // frob:tests crates/frob/src/approve_cmd.rs::gate_session_with
    #[test]
    fn the_session_check_is_one_switch() {
        let agent = Presence::from_parts(true, true, |n| (n == "CLAUDECODE").then(|| "1".into()));
        assert!(gate_session_with(&agent, Tier::Review, false).is_ok());
        assert_eq!(
            gate_session_with(&agent, Tier::Review, true)
                .unwrap_err()
                .code,
            "E-APPROVE-SELF"
        );
        assert_eq!(
            gate_session_with(&agent, Tier::Human, true)
                .unwrap_err()
                .code,
            "E-ATTEST-NOT-HUMAN"
        );
        assert!(gate_session_with(&Presence::interactive(), Tier::Human, true).is_ok());
        assert!(gate_session(&agent, Tier::Human).is_ok());
    }

    // frob:tests crates/frob/src/approve_cmd.rs::check_independent
    #[test]
    fn an_author_is_refused_and_the_override_needs_a_single_member() {
        let me = human("me", "me@x");
        let mut policy = Policy::default();
        policy.principals.push(me.clone());
        let authors: BTreeSet<String> = ["human:me@x".to_owned()].into();
        let none = BTreeSet::new();
        let code = |r: Result<Option<String>, Refusal>| r.unwrap_err().code;
        assert_eq!(
            code(check_independent(&me, &authors, &policy, None)),
            "E-APPROVE-SELF"
        );
        assert_eq!(
            check_independent(&me, &authors, &policy, Some("solo")).unwrap(),
            Some("solo".into())
        );
        assert_eq!(check_independent(&me, &none, &policy, None).unwrap(), None);
        assert_eq!(
            code(check_independent(&me, &none, &policy, Some("r"))),
            "E-APPROVE-OVERRIDE-UNAVAILABLE"
        );
        policy.principals.push(human("you", "you@x"));
        assert_eq!(
            code(check_independent(&me, &authors, &policy, Some("r"))),
            "E-APPROVE-OVERRIDE-UNAVAILABLE"
        );
    }

    // frob:tests crates/frob/src/approve_cmd.rs::with_attesters
    #[test]
    fn attesters_become_human_principals_once() {
        let p = with_attesters(Policy::default(), &["A@x".into(), "a@x".into()]);
        assert_eq!(p.principals.len(), 1);
        assert!(human_principal(&p, "a@X").is_some());
        assert!(human_principal(&p, "b@x").is_none());
    }

    // frob:tests crates/frob/src/approve_cmd.rs::parse_policy
    #[test]
    fn policy_reads_attesters_and_rejects_bad_toml() {
        let p = parse_policy("[evidence]\nattesters = [\"a@x\"]\n").unwrap();
        assert_eq!(p.principals.len(), 1);
        assert!(parse_policy("[[[").is_err());
    }

    // frob:tests crates/frob/src/approve_cmd.rs::build_row
    #[test]
    fn a_row_names_the_approver_and_marks_an_override() {
        let me = human("me", "me@x");
        let row = build_row(
            &subject(&["human:me@x"]),
            &me,
            Tier::Review,
            "t",
            Some("solo".into()),
        );
        assert_eq!(row.approved_by, "human:me");
        assert_eq!(row.decision, ApprovalVerdict::Approved);
        assert_eq!(row.self_override.as_deref(), Some("solo"));
        assert!(
            build_row(&subject(&[]), &me, Tier::Review, "t", None)
                .self_override
                .is_none()
        );
    }

    // frob:tests crates/frob/src/approve_cmd.rs::record
    #[test]
    fn recording_replaces_the_same_approver_and_stays_sorted() {
        let me = human("me", "me@x");
        let mut lock = LockFile::default();
        let mut b = subject(&[]);
        b.subject = "accept:b.rs:R".into();
        record(&mut lock, build_row(&b, &me, Tier::Review, "t1", None));
        record(
            &mut lock,
            build_row(&subject(&[]), &me, Tier::Review, "t1", None),
        );
        record(
            &mut lock,
            build_row(&subject(&[]), &me, Tier::Review, "t1", Some("x".into())),
        );
        assert_eq!(lock.approvals.len(), 2);
        assert_eq!(lock.approvals[0].subject, "accept:a.rs:DOC001");
        assert_eq!(lock.approvals[0].self_override.as_deref(), Some("x"));
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/frob/src/approve_cmd.rs::live_override_lines
    #[test]
    fn a_live_self_override_is_listed_until_its_subject_moves() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let toml = "[evidence]\nattesters = [\"me@x\"]\n";
        std::fs::write(root.join("frob.toml"), toml).unwrap();
        std::fs::write(root.join("a.rs"), "fn a() {}\n").unwrap();
        let me = parse_policy(toml).unwrap().principals[0].clone();
        let mut s = subject(&["human:me@x"]);
        s.fingerprint = blake3::hash(b"fn a() {}\n").to_hex().to_string();
        s.claim = blake3::hash(b"DOC001").to_hex().to_string();
        let mut lock = LockFile::default();
        record(
            &mut lock,
            build_row(&s, &me, Tier::Review, "t", Some("solo".into())),
        );
        lock.save(&root.join(gob_lock::file_name("frob"))).unwrap();
        assert_eq!(
            live_override_lines(root),
            ["accept:a.rs:DOC001 by human:me@x (solo)".to_owned()]
        );
        std::fs::write(root.join("a.rs"), "fn b() {}\n").unwrap();
        assert!(live_override_lines(root).is_empty());
    }
}
