//! Adoption dismissals, waivers and the footer's seen-state (`docs/design/shared/adoption.md` section 5, slice AD6).
//!
//! Two kinds of `[[approval]]` row in `frob.lock` answer an adoption gap or requirement, and this module
//! is their one judge, so `frob ack`, `frob approve`, `frob check`, `frob next`, `frob status` and `frob stale`
//! cannot disagree:
//!
//! - a **dismissal** (class `adoption`, subject `adopt:ADOPT003`, tier `self`) says "this gap does not apply
//!   here". It pins the fingerprint of the detector's input bucket ([`crate::adoption::bucket_fingerprint`]) and
//!   is live until that bucket changes or its `until` day passes;
//! - a **waiver** (class `adoption-waiver`, subject `adopt:skip:CAP`, tier `review`) says "we choose to skip a
//!   requirement we opted into". It takes effect only when `[adoption] skip` in `frob.toml` lists the capability
//!   with a reason and a ticket **and** an independent principal approved exactly those terms; anything less
//!   fails closed and the requirement stands.
//!
//! The seen-state (`.frob/seen.json`, local and git-ignored) is the noise rule of section 8: the `check` footer
//! shows each gap once per change of its bucket, while `frob next` always shows everything.

// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use gob_lock::{
    AdoptionNote, ApprovalEntry, ApprovalVerdict, Assurance, CommitFact, Facts as LockFacts,
    Policy, Principal, PrincipalClass, Standing, Tier,
};
use gob_time::Day;

use crate::adoption::{Facts, Gap};

/// The class of a dismissal row.
pub const DISMISS_CLASS: &str = "adoption";

/// The class of a waiver row.
pub const WAIVER_CLASS: &str = "adoption-waiver";

/// The subject prefix both kinds of row share.
const PREFIX: &str = "adopt:";

/// The capability that waives a deliberate lowering or removal of `[adoption] level`.
pub const LEVEL_CAPABILITY: &str = "level";

/// The seen-state file, relative to the repository root.
pub const SEEN_FILE: &str = ".frob/seen.json";

/// The subject of the dismissal of gap `rule` (`adopt:ADOPT003`).
#[must_use]
pub fn dismiss_subject(rule: &str) -> String {
    format!("{PREFIX}{rule}")
}

/// The subject of the waiver of `capability` (`adopt:skip:crunk`).
#[must_use]
pub fn waiver_subject(capability: &str) -> String {
    format!("{PREFIX}skip:{capability}")
}

/// The gap rule a dismissal subject names; `None` for a waiver subject or anything else.
#[must_use]
pub fn dismissed_rule(subject: &str) -> Option<&str> {
    let rest = subject.strip_prefix(PREFIX)?;
    (rest.starts_with("ADOPT") && !rest.contains(':')).then_some(rest)
}

/// The capability a waiver subject names; `None` for anything else.
#[must_use]
pub fn waived_capability(subject: &str) -> Option<&str> {
    let cap = subject.strip_prefix(PREFIX)?.strip_prefix("skip:")?;
    (!cap.is_empty()).then_some(cap)
}

/// The claim digest of an adoption subject: the subject text itself is the claim.
#[must_use]
pub fn claim_of(subject: &str) -> String {
    blake3::hash(subject.as_bytes()).to_hex().to_string()
}

/// The fingerprint a waiver approves: the exact terms (`capability`, `reason`, `ticket`), so changing any
/// of them voids the approval and asks for a new one.
#[must_use]
pub fn waiver_fingerprint(capability: &str, reason: &str, ticket: &str) -> String {
    blake3::hash(format!("{capability}\0{reason}\0{ticket}").as_bytes())
        .to_hex()
        .to_string()
}

/// The fingerprint a waiver of the level lowering approves: what was declared at the base ref and what is now.
#[must_use]
pub fn level_fingerprint(reason: &str, ticket: &str, was: u8, now: Option<u8>) -> String {
    let now = now.map_or_else(|| "removed".to_owned(), |n| n.to_string());
    waiver_fingerprint(&format!("{LEVEL_CAPABILITY} {was}->{now}"), reason, ticket)
}

/// One `[adoption] skip` entry of `frob.toml`: a requirement the repository chose to waive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skip {
    /// The capability: a ladder predicate (`ci.runs_check`), a predicate family (`model`) or `level`.
    pub capability: String,
    /// Why the requirement is waived.
    pub reason: String,
    /// The ticket the waiver answers to.
    pub ticket: String,
}

impl Skip {
    /// True when reason and ticket are both written: a skip without either takes no effect.
    #[must_use]
    pub fn complete(&self) -> bool {
        !self.capability.trim().is_empty()
            && !self.reason.trim().is_empty()
            && !self.ticket.trim().is_empty()
    }

    /// The fingerprint an approval of this skip must carry.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        waiver_fingerprint(&self.capability, &self.reason, &self.ticket)
    }

    /// The `[adoption] skip` line that declares this skip, for the reader to paste.
    #[must_use]
    pub fn toml_line(&self) -> String {
        format!(
            "{{ capability = {:?}, reason = {:?}, ticket = {:?} }}",
            self.capability, self.reason, self.ticket
        )
    }
}

/// The `[adoption] skip` entries of a `frob.toml` text, read raw so a malformed entry is dropped (it then takes no effect).
#[must_use]
pub fn skips_in(text: &str) -> Vec<Skip> {
    let Ok(table) = text.parse::<toml::Table>() else {
        return Vec::new();
    };
    let Some(list) = table
        .get("adoption")
        .and_then(|a| a.get("skip"))
        .and_then(toml::Value::as_array)
    else {
        return Vec::new();
    };
    let field = |v: &toml::Value, k: &str| {
        v.get(k)
            .and_then(toml::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    list.iter()
        .map(|v| Skip {
            capability: field(v, "capability"),
            reason: field(v, "reason"),
            ticket: field(v, "ticket"),
        })
        .collect()
}

/// False when `frob.toml` says `[adoption] hints = false`: the `check` footer is silent.
#[must_use]
pub fn hints_in(text: &str) -> bool {
    text.parse::<toml::Table>()
        .ok()
        .and_then(|t| {
            t.get("adoption")
                .and_then(|a| a.get("hints"))
                .and_then(toml::Value::as_bool)
        })
        .unwrap_or(true)
}

/// True when a waiver of `capability` covers ladder predicate `predicate`: the same name, or `capability` is
/// the family before a `.` (`model` covers `model.parses`).
#[must_use]
pub fn covers(capability: &str, predicate: &str) -> bool {
    predicate == capability
        || predicate
            .strip_prefix(capability)
            .is_some_and(|rest| rest.starts_with('.'))
}

/// The dismissal row `actor` writes for gap `rule` whose detector input bucket is `fingerprint`.
#[must_use]
pub fn dismissal_row(
    rule: &str,
    fingerprint: String,
    reason: &str,
    until: Option<Day>,
    actor: &str,
    at: &str,
) -> ApprovalEntry {
    let subject = dismiss_subject(rule);
    ApprovalEntry {
        claim: claim_of(&subject),
        subject,
        class: DISMISS_CLASS.to_owned(),
        fingerprint,
        reviewed: None,
        decision: ApprovalVerdict::Approved,
        tier: Tier::SelfAck,
        authors: Vec::new(),
        approved_by: actor.to_owned(),
        model: None,
        session: None,
        assurance: Assurance::Claimed,
        verdict: None,
        attempts: 1,
        at: at.to_owned(),
        sig: None,
        self_override: None,
        adoption: Some(AdoptionNote {
            reason: reason.to_owned(),
            until: until.map(|d| d.to_string()),
            ticket: None,
        }),
    }
}

/// Why a dismissal row does or does not count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DismissalState {
    /// It counts: the bucket is unchanged and `until` has not passed.
    Live,
    /// The detector's input bucket moved since the row was written: the gap speaks again.
    BucketMoved,
    /// The row's `until` day is past.
    Lapsed,
    /// The row has no reason, or is not an approved row of the `adoption` class.
    Invalid,
}

/// True when `row` is an approved `adoption` row with a reason, whose claim matches its subject.
// frob:ticket 01MAHAT23FWEHQSAM27D8BPH8R
fn is_valid_dismissal(row: &ApprovalEntry) -> bool {
    let reason_ok = row
        .adoption
        .as_ref()
        .is_some_and(|n| !n.reason.trim().is_empty());
    dismissed_rule(&row.subject).is_some()
        && row.class == DISMISS_CLASS
        && row.decision == ApprovalVerdict::Approved
        && row.claim == claim_of(&row.subject)
        && reason_ok
}

/// True when the row's `until` day is before `today`.
// frob:ticket 01MAHAT23FWEHQSAM27D8BPH8R
fn has_lapsed(row: &ApprovalEntry, today: Day) -> bool {
    row.adoption
        .as_ref()
        .and_then(|n| n.until.as_deref())
        .and_then(|u| u.parse::<Day>().ok())
        .is_some_and(|until| today > until)
}

/// Judges one dismissal `row` for gap `rule` against the current `facts` on `today`.
// frob:ticket 01MAHAT23FWEHQSAM27D8BPH8R
#[must_use]
pub fn judge_dismissal(row: &ApprovalEntry, facts: &Facts, today: Day) -> DismissalState {
    let Some(rule) = dismissed_rule(&row.subject).filter(|_| is_valid_dismissal(row)) else {
        return DismissalState::Invalid;
    };
    if has_lapsed(row, today) {
        return DismissalState::Lapsed;
    }
    if row.fingerprint == crate::adoption::bucket_fingerprint(rule, facts) {
        DismissalState::Live
    } else {
        DismissalState::BucketMoved
    }
}

/// The gap rules a live dismissal in `rows` silences, with the row that does it.
#[must_use]
pub fn live_dismissals<'a>(
    rows: &'a [ApprovalEntry],
    facts: &Facts,
    today: Day,
) -> BTreeMap<String, &'a ApprovalEntry> {
    let mut out = BTreeMap::new();
    for row in rows {
        if let Some(rule) = dismissed_rule(&row.subject)
            && judge_dismissal(row, facts, today) == DismissalState::Live
        {
            out.insert(rule.to_owned(), row);
        }
    }
    out
}

/// Splits `gaps` into those still open and one line per gap a live dismissal silences.
///
/// The lines read `ADOPT003: dismissed (reason)` and feed `frob next`'s `dismissed` list.
// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
#[must_use]
pub fn without_dismissed(root: &Path, gaps: Vec<Gap>, today: Day) -> (Vec<Gap>, Vec<String>) {
    let rows = gob_lock::LockFile::load(&root.join(gob_lock::file_name("frob")))
        .map(|l| l.approvals)
        .unwrap_or_default();
    if !rows.iter().any(|r| dismissed_rule(&r.subject).is_some()) {
        return (gaps, Vec::new());
    }
    let facts = Facts::collect(root);
    let live = live_dismissals(&rows, &facts, today);
    let mut lines = Vec::new();
    let open = gaps
        .into_iter()
        .filter(|g| match live.get(g.rule.as_str()) {
            Some(row) => {
                let why = row.adoption.as_ref().map_or("", |a| a.reason.as_str());
                lines.push(format!("{}: dismissed ({why})", g.rule));
                false
            }
            None => true,
        })
        .collect();
    (open, lines)
}

/// One line per declared skip that takes effect now, for `frob next`'s `waived` list.
// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
#[must_use]
pub fn waiver_lines(root: &Path) -> Vec<String> {
    Judge::load(root)
        .waivers()
        .into_iter()
        .filter(|w| w.live)
        .map(|w| {
            format!(
                "{}: waived ({}; ticket {})",
                w.skip.capability, w.skip.reason, w.skip.ticket
            )
        })
        .collect()
}

/// The gaps the check footer should print now: those not yet shown for their current bucket.
///
/// Marks what it returns as seen and saves `.frob/seen.json`; `[adoption] hints = false` returns none.
// frob:ticket 01MAHEQABBWTM486XE73VNX4FP
#[must_use]
pub fn unseen(root: &Path, gaps: Vec<Gap>) -> Vec<Gap> {
    if !hints_enabled(root) || gaps.is_empty() {
        return Vec::new();
    }
    show_and_save(root, gaps)
}

/// Whether `root`'s `frob.toml` leaves the adoption footer hints on.
// frob:ticket 01MAHEQABBWTM486XE73VNX4FP
#[allow(
    clippy::disallowed_methods,
    reason = "frob.toml is one small config file read directly"
)]
fn hints_enabled(root: &Path) -> bool {
    hints_in(&std::fs::read_to_string(root.join("frob.toml")).unwrap_or_default())
}

/// The `gaps` not yet shown, marked as shown and persisted to `.frob/seen.json`.
// frob:ticket 01MAHEQABBWTM486XE73VNX4FP
fn show_and_save(root: &Path, gaps: Vec<Gap>) -> Vec<Gap> {
    let facts = Facts::collect(root);
    let mut seen = Seen::load(root);
    let out = take_unseen(gaps, &facts, &mut seen);
    seen.save(root);
    out
}

/// The `gaps` not yet shown for their current bucket under `facts`, marked as shown in `seen`.
// frob:ticket 01MAHAT23FWEHQSAM27D8BPH8R
fn take_unseen(gaps: Vec<Gap>, facts: &Facts, seen: &mut Seen) -> Vec<Gap> {
    let mut out = Vec::new();
    for gap in gaps {
        let bucket = crate::adoption::bucket_fingerprint(&gap.rule, facts);
        if !seen.shown(&gap.rule, &bucket) {
            seen.mark(&gap.rule, &bucket);
            out.push(gap);
        }
    }
    out
}

/// Commit authorship of `path` as [`CommitFact`]s (each carries no lease, so the wildcard agent applies).
#[must_use]
pub fn commit_facts(root: &Path, path: &str) -> Vec<CommitFact> {
    let spec = gob_git::git_spec(
        root,
        ["log", "--format=%ae|%ce", "--", path],
        Duration::from_secs(30),
    );
    let Ok(out) = gob_exec::Runner::new(gob_exec::Limits { jobs: 1 }).run(&spec) else {
        return Vec::new();
    };
    if !matches!(out.status, gob_exec::Outcome::Exited(0)) {
        return Vec::new();
    }
    out.stdout_raw
        .lines()
        .filter_map(|l| l.split_once('|'))
        .map(|(a, c)| CommitFact {
            author: a.trim().to_owned(),
            committer: c.trim().to_owned(),
            lease: None,
        })
        .collect()
}

/// The `policy` with the waiver class held at tier `review` at least: a repository cannot lower the floor of a waiver.
fn floored(policy: &Policy) -> Policy {
    let mut p = policy.clone();
    if p.required_tier(WAIVER_CLASS) < Tier::Review {
        p.classes.insert(WAIVER_CLASS.to_owned(), Tier::Review);
    }
    p
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// True when a waiver with `fingerprint` for `capability` is approved by an independent principal of `policy`.
///
/// `rows` are all `[[approval]]` rows; `authors` are the principals that authored the terms (the commits of
/// `frob.toml`), none of whom may approve. The tier is `review` at least whatever the policy says.
#[must_use]
pub fn waiver_approved(
    rows: &[ApprovalEntry],
    capability: &str,
    fingerprint: &str,
    policy: &Policy,
    authors: &BTreeSet<String>,
) -> bool {
    let subject = waiver_subject(capability);
    let mine = waiver_rows(rows, &subject);
    let facts = waiver_facts(&subject, fingerprint, authors);
    gob_lock::standing(&mine, &facts, &floored(policy)) == Standing::Satisfied
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The waiver-class `rows` recorded for `subject`.
fn waiver_rows(rows: &[ApprovalEntry], subject: &str) -> Vec<ApprovalEntry> {
    rows.iter()
        .filter(|r| r.subject == subject && r.class == WAIVER_CLASS)
        .cloned()
        .collect()
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The facts a waiver of `subject` with `fingerprint` is judged against.
fn waiver_facts(subject: &str, fingerprint: &str, authors: &BTreeSet<String>) -> LockFacts {
    LockFacts {
        class: WAIVER_CLASS.to_owned(),
        fingerprint: fingerprint.to_owned(),
        claim: claim_of(subject),
        authors: authors.clone(),
    }
}

/// The state of one `[adoption] skip` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaiverView {
    /// The skip as `frob.toml` declares it.
    pub skip: Skip,
    /// True when it takes effect: complete and approved by an independent principal.
    pub live: bool,
    /// Why it does not take effect, when it does not.
    pub why_not: Option<&'static str>,
}

/// Judges every `[adoption] skip` of `frob.toml_text` against `rows` under `policy` and `authors`.
#[must_use]
pub fn waivers(
    frob_toml_text: &str,
    rows: &[ApprovalEntry],
    policy: &Policy,
    authors: &BTreeSet<String>,
) -> Vec<WaiverView> {
    skips_in(frob_toml_text)
        .into_iter()
        .map(|skip| {
            let (live, why_not) = if !skip.complete() {
                (
                    false,
                    Some("a skip needs a capability, a reason and a ticket"),
                )
            } else if waiver_approved(rows, &skip.capability, &skip.fingerprint(), policy, authors)
            {
                (true, None)
            } else {
                (
                    false,
                    Some("no independent approval of these exact terms; the requirement stands"),
                )
            };
            WaiverView {
                skip,
                live,
                why_not,
            }
        })
        .collect()
}

/// The lowering waiver of `level` (`was` at the base ref, `now` at the working tree), when one is declared and approved.
///
/// The skip entry for capability `level` must carry the reason and ticket, and the approval must pin
/// the exact change (`was` to `now`), so a waiver for lowering 3 to 2 does not also allow 3 to 0.
#[must_use]
pub fn level_waived(
    frob_toml_text: &str,
    rows: &[ApprovalEntry],
    policy: &Policy,
    authors: &BTreeSet<String>,
    was: u8,
    now: Option<u8>,
) -> bool {
    skips_in(frob_toml_text)
        .iter()
        .filter(|s| s.capability == LEVEL_CAPABILITY && s.complete())
        .any(|s| {
            waiver_approved(
                rows,
                LEVEL_CAPABILITY,
                &level_fingerprint(&s.reason, &s.ticket, was, now),
                policy,
                authors,
            )
        })
}

/// The `[approval]` policy of a `frob.toml` text plus each `[evidence] attesters` email as a human principal.
///
/// A malformed `[approval]` gives the default policy, which is the strict one.
#[must_use]
pub fn policy_in(text: &str) -> Policy {
    let mut policy = gob_review::approval_in(text);
    let attesters: Vec<String> = text
        .parse::<toml::Table>()
        .ok()
        .and_then(|t| {
            t.get("evidence")
                .and_then(|e| e.get("attesters"))
                .and_then(toml::Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
        })
        .unwrap_or_default();
    for email in attesters {
        let listed = policy.principals.iter().any(|p| {
            p.class == PrincipalClass::Human
                && p.email
                    .as_deref()
                    .is_some_and(|e| e.trim().eq_ignore_ascii_case(email.trim()))
        });
        if !listed {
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

/// The policy a waiver is judged under: `[approval]` and attesters of the base ref's `frob.toml`, never the working tree's,
/// so a branch cannot list its own approver. The default (strict) policy when no base resolves.
#[must_use]
pub fn base_policy(root: &Path) -> Policy {
    let base = gob_review::base_name(root, None);
    match gob_review::read_base(root, &base, false) {
        Ok(Some(file)) => file.text.as_deref().map(policy_in).unwrap_or_default(),
        _ => Policy::default(),
    }
}

/// Everything a waiver judgement reads, loaded once for a repository.
#[derive(Debug, Clone, Default)]
pub struct Judge {
    /// The working tree's `frob.toml` text (the skips are declared there).
    pub toml: String,
    /// Every `[[approval]]` row of `frob.lock`.
    pub rows: Vec<ApprovalEntry>,
    /// The base ref's policy.
    pub policy: Policy,
    /// The principals that authored `frob.toml`.
    pub authors: BTreeSet<String>,
}

impl Judge {
    /// Loads the judgement inputs of the repository at `root`; a missing or unreadable file reads as empty
    /// (no skips, no rows), so nothing is waived.
    #[must_use]
    #[allow(
        clippy::disallowed_methods,
        reason = "frob.toml is one small config file read directly"
    )]
    pub fn load(root: &Path) -> Self {
        let toml = std::fs::read_to_string(root.join("frob.toml")).unwrap_or_default();
        let rows = gob_lock::LockFile::load(&root.join(gob_lock::file_name("frob")))
            .map(|l| l.approvals)
            .unwrap_or_default();
        let authors = if toml.is_empty() {
            BTreeSet::new()
        } else {
            gob_lock::authors(&commit_facts(root, "frob.toml"))
        };
        Self {
            toml,
            rows,
            policy: base_policy(root),
            authors,
        }
    }

    /// The state of every declared skip.
    #[must_use]
    pub fn waivers(&self) -> Vec<WaiverView> {
        waivers(&self.toml, &self.rows, &self.policy, &self.authors)
    }

    /// True when a live waiver covers ladder predicate `predicate`.
    #[must_use]
    pub fn waives(&self, predicate: &str) -> bool {
        self.waivers()
            .iter()
            .any(|w| w.live && covers(&w.skip.capability, predicate))
    }

    /// True when the lowering of the level from `was` to `now` is waived.
    #[must_use]
    pub fn level_waived(&self, was: u8, now: Option<u8>) -> bool {
        level_waived(
            &self.toml,
            &self.rows,
            &self.policy,
            &self.authors,
            was,
            now,
        )
    }
}

/// What the `check` footer last showed: gap rule to the bucket fingerprint it showed it for.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Seen {
    /// Rule id to bucket fingerprint.
    #[serde(default)]
    pub seen: BTreeMap<String, String>,
}

impl Seen {
    /// Reads `.frob/seen.json` under `root`; empty when it is missing or unreadable (everything is then new).
    #[must_use]
    #[allow(
        clippy::disallowed_methods,
        reason = "the seen-state is a small local cache file read directly, not a walked source file"
    )]
    pub fn load(root: &Path) -> Self {
        std::fs::read_to_string(root.join(SEEN_FILE))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Writes the state to `.frob/seen.json`; a failure is logged and ignored (the footer is only noise control).
    // frob:ticket 01MAHAT23FWEHQSAM27D8BPH8R
    pub fn save(&self, root: &Path) {
        let path = root.join(SEEN_FILE);
        let Ok(text) = serde_json::to_string_pretty(self) else {
            return;
        };
        let done = gob_fs::ensure_parent(&path)
            .and_then(|()| gob_fs::write_atomic(&path, text.as_bytes()));
        if let Err(err) = done {
            tracing::debug!(%err, "seen-state not written");
        }
    }

    /// True when gap `rule` with bucket `fingerprint` was already shown.
    #[must_use]
    pub fn shown(&self, rule: &str, fingerprint: &str) -> bool {
        self.seen.get(rule).is_some_and(|f| f == fingerprint)
    }

    /// Records that gap `rule` was shown for bucket `fingerprint`.
    pub fn mark(&mut self, rule: &str, fingerprint: &str) {
        self.seen.insert(rule.to_owned(), fingerprint.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(n: usize) -> Facts {
        Facts {
            files: (0..n).map(|i| format!("src/m{i}.rs")).collect(),
            ..Facts::default()
        }
    }

    fn day(s: &str) -> Day {
        s.parse().expect("day")
    }

    fn row(until: Option<&str>, f: &Facts) -> ApprovalEntry {
        dismissal_row(
            "ADOPT001",
            crate::adoption::bucket_fingerprint("ADOPT001", f),
            "no models yet",
            until.map(day),
            "human:me@x",
            "t",
        )
    }

    // frob:tests crates/gob-check/src/adoption_state.rs::judge_dismissal
    #[test]
    fn a_dismissal_lives_until_the_bucket_moves_or_until_passes() {
        let f = facts(8);
        let r = row(Some("2030-01-02"), &f);
        assert_eq!(
            judge_dismissal(&r, &f, day("2030-01-02")),
            DismissalState::Live
        );
        assert_eq!(
            judge_dismissal(&r, &f, day("2030-01-03")),
            DismissalState::Lapsed
        );
        assert_eq!(
            judge_dismissal(&r, &facts(9), day("2030-01-01")),
            DismissalState::Live
        );
        assert_eq!(
            judge_dismissal(&r, &facts(16), day("2030-01-01")),
            DismissalState::BucketMoved
        );
    }

    // frob:tests crates/gob-check/src/adoption_state.rs::judge_dismissal
    #[test]
    fn a_dismissal_without_a_reason_or_with_a_forged_claim_is_invalid() {
        let f = facts(8);
        let mut r = row(None, &f);
        r.claim = "x".to_owned();
        assert_eq!(
            judge_dismissal(&r, &f, day("2030-01-01")),
            DismissalState::Invalid
        );
        let mut r = row(None, &f);
        r.adoption.as_mut().unwrap().reason = "  ".to_owned();
        assert_eq!(
            judge_dismissal(&r, &f, day("2030-01-01")),
            DismissalState::Invalid
        );
        assert!(live_dismissals(&[row(None, &f)], &f, day("2030-01-01")).contains_key("ADOPT001"));
    }

    // frob:tests crates/gob-check/src/adoption_state.rs::skips_in
    #[test]
    fn skips_and_hints_are_read_from_the_adoption_table() {
        let text = "[adoption]\nhints = false\nskip = [{ capability = \"crunk\", reason = \"no UI\", ticket = \"T1\" }, { capability = \"x\" }]\n";
        let s = skips_in(text);
        assert_eq!(s.len(), 2);
        assert!(s[0].complete());
        assert!(!s[1].complete());
        assert!(!hints_in(text));
        assert!(hints_in("[check]\nbase = \"main\"\n"));
        assert!(skips_in("not toml [").is_empty());
    }

    // frob:tests crates/gob-check/src/adoption_state.rs::covers
    #[test]
    fn a_capability_covers_its_predicate_and_its_family_only() {
        assert!(covers("model", "model.parses"));
        assert!(covers("ci.runs_check", "ci.runs_check"));
        assert!(!covers("mod", "model.parses"));
        assert!(!covers("model.parses", "model"));
    }

    // frob:ticket 01MAH8N7MV2FCJGSPVJRVWGQFA
    // frob:tests crates/gob-check/src/adoption_state.rs::dismissed_rule
    // frob:tests crates/gob-check/src/adoption_state.rs::waived_capability
    #[test]
    fn subjects_split_into_dismissals_and_waivers() {
        assert_eq!(dismissed_rule("adopt:ADOPT003"), Some("ADOPT003"));
        assert_eq!(dismissed_rule("adopt:skip:crunk"), None);
        assert_eq!(waived_capability("adopt:skip:crunk"), Some("crunk"));
        assert_eq!(waived_capability("adopt:ADOPT003"), None);
        assert_eq!(waived_capability("adopt:skip:"), None);
    }

    // frob:tests crates/gob-check/src/adoption_state.rs::Seen
    #[test]
    fn the_seen_state_round_trips_and_a_changed_bucket_is_new() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Seen::load(dir.path());
        assert!(!s.shown("ADOPT003", "a"));
        s.mark("ADOPT003", "a");
        s.save(dir.path());
        let back = Seen::load(dir.path());
        assert!(back.shown("ADOPT003", "a"));
        assert!(!back.shown("ADOPT003", "b"));
    }

    fn footer_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Cargo.lock"), "").unwrap();
        std::fs::write(dir.path().join("frob.toml"), "").unwrap();
        dir
    }

    fn footer_gaps(dir: &Path) -> Vec<Gap> {
        crate::adoption::detect(dir, &["frob.toml"])
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/gob-check/src/adoption_state.rs::unseen
    #[test]
    fn the_footer_shows_a_gap_once_per_bucket() {
        let dir = footer_repo();
        assert_eq!(unseen(dir.path(), footer_gaps(dir.path())).len(), 1);
        assert!(dir.path().join(SEEN_FILE).exists());
        assert!(
            unseen(dir.path(), footer_gaps(dir.path())).is_empty(),
            "second run is silent"
        );
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/gob-check/src/adoption_state.rs::unseen
    #[test]
    fn a_changed_bucket_shows_the_footer_gap_again() {
        let dir = footer_repo();
        assert_eq!(unseen(dir.path(), footer_gaps(dir.path())).len(), 1);
        std::fs::create_dir_all(dir.path().join(".github/workflows")).unwrap();
        std::fs::write(dir.path().join(".github/workflows/a.yml"), "run: x\n").unwrap();
        let again = unseen(dir.path(), footer_gaps(dir.path()));
        assert!(again.iter().any(|g| g.rule == "ADOPT004"), "{again:?}");
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/gob-check/src/adoption_state.rs::unseen
    #[test]
    fn hints_false_silences_the_footer_entirely() {
        let quiet = tempfile::tempdir().unwrap();
        std::fs::write(quiet.path().join("Cargo.lock"), "").unwrap();
        std::fs::write(
            quiet.path().join("frob.toml"),
            "[adoption]\nhints = false\n",
        )
        .unwrap();
        let q = crate::adoption::detect(quiet.path(), &["frob.toml"]);
        assert!(!q.is_empty());
        assert!(unseen(quiet.path(), q).is_empty());
    }

    fn waiver_fixture(approver: &str) -> (String, Vec<ApprovalEntry>, Policy) {
        let toml = "[adoption]\nskip = [{ capability = \"model\", reason = \"no models\", ticket = \"T1\" }]\n";
        let skip = &skips_in(toml)[0];
        let subject = waiver_subject("model");
        let mut row = dismissal_row("ADOPT001", skip.fingerprint(), "x", None, approver, "t");
        row.subject = subject.clone();
        row.claim = claim_of(&subject);
        row.class = WAIVER_CLASS.to_owned();
        row.tier = Tier::Review;
        row.adoption = Some(AdoptionNote {
            reason: "no models".to_owned(),
            until: None,
            ticket: Some("T1".to_owned()),
        });
        let policy = policy_in("[evidence]\nattesters = [\"rev@x\", \"auth@x\"]\n");
        (toml.to_owned(), vec![row], policy)
    }

    // frob:tests crates/gob-check/src/adoption_state.rs::waivers
    #[test]
    fn a_skip_takes_effect_with_an_independent_approval_of_its_exact_terms() {
        let (toml, rows, policy) = waiver_fixture("human:rev@x");
        let w = waivers(&toml, &rows, &policy, &waiver_authors());
        assert!(w[0].live, "{:?}", w[0].why_not);
    }

    // frob:tests crates/gob-check/src/adoption_state.rs::waivers
    #[test]
    fn a_skip_does_not_take_effect_on_a_non_independent_approver() {
        let authors = waiver_authors();
        // the author approving their own skip is not independent
        let (toml, rows, policy) = waiver_fixture("human:auth@x");
        assert!(!waivers(&toml, &rows, &policy, &authors)[0].live);
        // an unlisted approver is not a principal
        let (toml, rows, policy) = waiver_fixture("human:stranger@x");
        assert!(!waivers(&toml, &rows, &policy, &authors)[0].live);
    }

    // frob:tests crates/gob-check/src/adoption_state.rs::waivers
    #[test]
    fn a_skip_does_not_take_effect_on_changed_terms_or_no_approval() {
        let authors = waiver_authors();
        let (toml, rows, policy) = waiver_fixture("human:rev@x");
        let changed = toml.replace("no models", "other");
        assert!(!waivers(&changed, &rows, &policy, &authors)[0].live);
        assert!(!waivers(&toml, &[], &policy, &authors)[0].live);
        // a skip without a ticket never takes effect
        let bad = "[adoption]\nskip = [{ capability = \"model\", reason = \"r\" }]\n";
        assert!(!waivers(bad, &rows, &policy, &authors)[0].live);
    }

    fn waiver_authors() -> BTreeSet<String> {
        ["human:auth@x".to_owned()].into()
    }
}
