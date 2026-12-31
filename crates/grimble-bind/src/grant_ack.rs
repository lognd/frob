//! CAP005: a new or widened `may` grant needs a human's acknowledgement.
//!
//! Approvals live in `grimble.grants.toml` (one `[[grant]]` per approved grant: the node, the atom
//! as written, its string arguments, the selector texts approved, the attester, the reason and
//! the time). A current grant is *pending* when no approval has its identity (it is `added`) or
//! when it covers a file the approved selectors do not match on the current walk (it is
//! `widened`). Narrowing a grant and removing one never need an ack: the files still covered are
//! a subset of the approved ones, and a gone grant has no subject.
//!
//! A CAP001/CAP002 exception (`accept CAP001 atom=ATOM until=DATE ...`) is approved the same way:
//! its ledger row carries the `rule` and the `until` date. A new exception is `added`; one whose
//! `until` is later than the approved date is `widened`. Grant identity is canonical: an alias
//! (`exec`) and its canonical atom (`process.spawn`) are one identity.
//!
//! The check is a snapshot against the ledger, not a diff against git, so it needs no history
//! and merge commits are judged on the merged result like any other commit. A node rename is a
//! new identity and needs a re-ack. An approval whose attester is no longer in frob.toml's
//! `[evidence] attesters` list counts as no approval. A repository with no ledger file opts out
//! (nothing is pending), like `grimble status` with no baseline; creating the ledger is the
//! first `grimble approve grants`. Deleting a ledger that git history shows existed is *not* an
//! opt-out: it is reported (CAP005) and every grant and exception is pending again.

// frob:ticket 01M4GYBNW01DT1MJ6NJN2GX6NN

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use gob_rules::Severity;
use gob_walk::{Selector, WalkResult};
use grimble_model::ast::EntityKind;

use crate::eval::{Cx, Output};
use crate::grants::files_of;
use crate::model::{CapException, Entity, Grant, Model, canonical_atom};
use crate::types::Role;

/// `(node, rule, canonical atom, args)`: the identity of a grant (empty rule) or an exception.
type Identity = (String, String, String, Vec<String>);

/// The approvals ledger, repo-relative.
pub const LEDGER_FILE: &str = "grimble.grants.toml";

/// One approved grant.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Approval {
    /// The node anchor.
    pub node: String,
    /// The atom (canonical for new rows; old rows may hold the written alias).
    pub atom: String,
    /// The string arguments of the grant.
    pub args: Vec<String>,
    /// The excepted rule for an exception row (`CAP001`/`CAP002`); empty for a grant.
    pub rule: String,
    /// The approved `until` date (grant or exception row); empty when the approval is unbounded.
    pub until: String,
    /// The approved `profile=` names; empty when the approval holds under every profile.
    pub profiles: Vec<String>,
    /// The selector texts approved: the `at` text, or the node's `owns` texts for a whole-node grant;
    /// empty for an exception that is not restricted by `at=`.
    pub selectors: Vec<String>,
    /// The attester identity (an email of `[evidence] attesters`); empty for a reviewer agent's row.
    pub attester: String,
    /// Why the grant was approved.
    pub reason: String,
    /// When it was approved (RFC 3339, as the caller supplies).
    pub at: String,
    // frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
    /// The reviewer agent principal (`agent:NAME`); empty for a person's row.
    pub reviewer: String,
    /// The subject digest the reviewer reviewed (the one schema's `reviewed`); empty for a person's row.
    pub reviewed: String,
    /// The digest of the stored verdict document (`frob.reviews/<digest>.json`) that approved this row; empty for a person's row and a legacy digest-only review.
    pub verdict: String,
    // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
    /// The reviewer's model of record when the row was written (from the base ref's
    /// `[[approval.principal]]`), kept for the audit; `dual` reads the base ref's, never this one. Empty for a person.
    pub model: String,
}

/// The attester prefix of a reviewer agent's row (`agent:NAME`).
pub use gob_lock::AGENT_PREFIX;

/// The fingerprint an approval of these selectors, `until` and profiles covers.
fn fingerprint_of(selectors: &[String], until: &str, profiles: &[String]) -> String {
    format!(
        "selectors={};until={};profile={}",
        selectors.join("|"),
        until,
        profiles.join("|")
    )
}

/// What one ledger row votes on: the grant identity and the fingerprint it approved.
type Ballot = (Identity, String);

impl Approval {
    /// The canonical subject of this grant or exception as an `[[approval]]` subject:
    /// `grant:NODE:RULE:ATOM(ARGS)`, the same identity `Self::key` sorts by.
    #[must_use]
    pub fn subject(&self) -> String {
        format!(
            "grant:{}:{}:{}({})",
            self.node,
            self.rule,
            canonical_atom(&self.atom),
            self.args.join(",")
        )
    }

    /// The fingerprint the approval covers: the approved selectors, `until` and profiles.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        fingerprint_of(&self.selectors, &self.until, &self.profiles)
    }

    /// This ledger row read as an `[[approval]]` row (migration, design section 10): a human
    /// attester at the `human` tier, claimed assurance, the reason kept as the claim text.
    #[must_use]
    pub fn to_approval_entry(&self) -> gob_lock::ApprovalEntry {
        gob_lock::ApprovalEntry {
            subject: self.subject(),
            class: "grant".to_owned(),
            fingerprint: self.fingerprint(),
            claim: self.reason.clone(),
            reviewed: (!self.reviewed.is_empty()).then(|| self.reviewed.clone()),
            decision: gob_lock::ApprovalVerdict::Approved,
            tier: gob_lock::Tier::Human,
            authors: Vec::new(),
            approved_by: match self.reviewer_agent() {
                Some(name) => format!("reviewer:{name}"),
                None => format!("human:{}", self.attester),
            },
            model: None,
            session: None,
            assurance: gob_lock::Assurance::Claimed,
            verdict: (!self.verdict.is_empty()).then(|| self.verdict.clone()),
            attempts: 1,
            at: self.at.clone(),
            sig: None,
            self_override: None,
            adoption: None,
        }
    }

    /// The reviewer agent's name when a reviewer agent approved this row.
    #[must_use]
    pub fn reviewer_agent(&self) -> Option<&str> {
        self.reviewer.strip_prefix(AGENT_PREFIX)
    }

    fn key(&self) -> Identity {
        (
            self.node.clone(),
            self.rule.clone(),
            canonical_atom(&self.atom),
            self.args.clone(),
        )
    }
}

/// The ledger and the attesters it is judged against.
#[derive(Clone, Debug, Default)]
pub struct Ledger {
    /// The approvals on file.
    pub approvals: Vec<Approval>,
    /// `[evidence] attesters` of frob.toml.
    pub attesters: Vec<String>,
    /// `[evidence] reviewer_agents` of frob.toml as committed: the names an approval by a reviewer agent may carry.
    pub reviewer_agents: Vec<String>,
    /// `[review] require_verdict` at the base ref: a reviewer row without a stored verdict then counts for nothing.
    pub require_verdict: bool,
    /// The repository root, where a reviewer row's stored verdict is read from.
    pub root: std::path::PathBuf,
    // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
    /// `[approval]` at the base ref: `distinct`, the assurance floors and each reviewer's model of record, for tier `dual`.
    pub approval: gob_lock::Policy,
    /// The ledger file is gone though git history shows it existed.
    pub removed: bool,
    /// The ledger is unreadable, or required by `[grimble] require_ledger` yet absent: the reason, reported by CAP005.
    pub problem: Option<String>,
}

/// Why the ledger cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum LedgerError {
    /// The file exists and cannot be read.
    #[error("cannot read {}: {source}", gob_path::Shown::of(path))]
    Io {
        /// The ledger path.
        path: PathBuf,
        /// The io error.
        source: std::io::Error,
    },
    /// The file is not a valid approvals ledger.
    #[error("{} is not a valid grant ledger: {message}", gob_path::Shown::of(path))]
    Parse {
        /// The ledger path.
        path: PathBuf,
        /// What is wrong.
        message: String,
    },
}

fn str_list(v: Option<&toml::Value>) -> Option<Vec<String>> {
    v.and_then(toml::Value::as_array)?
        .iter()
        .map(|x| x.as_str().map(str::to_owned))
        .collect()
}

// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
fn parse_approval(t: &toml::Table) -> Option<Approval> {
    let text = |k: &str| t.get(k)?.as_str().map(str::to_owned);
    // The legacy spelling: `attester = "agent:N"` and `reviewed_digest` are the reviewer's `reviewer`
    // and `reviewed`. Such a row has no `verdict` and is rewritten in the one schema on the next approval.
    let old = text("attester").unwrap_or_default();
    let (attester, reviewer) = match text("reviewer") {
        Some(r) => (old, r),
        None if old.starts_with(AGENT_PREFIX) => (String::new(), old),
        None => (old, String::new()),
    };
    if attester.is_empty() && reviewer.is_empty() {
        return None;
    }
    Some(Approval {
        node: text("node")?,
        atom: text("atom")?,
        args: str_list(t.get("args"))?,
        rule: text("rule").unwrap_or_default(),
        until: text("until").unwrap_or_default(),
        profiles: str_list(t.get("profile")).unwrap_or_default(),
        selectors: str_list(t.get("selectors"))?,
        attester,
        reviewer,
        reason: text("reason")?,
        at: text("at")?,
        reviewed: text("reviewed")
            .or_else(|| text("reviewed_digest"))
            .unwrap_or_default(),
        verdict: text("verdict").unwrap_or_default(),
        model: text("model").unwrap_or_default(),
    })
}

/// Read `<root>/grimble.grants.toml`; `None` when the repository keeps no ledger.
///
/// # Errors
///
/// [`LedgerError`] for an unreadable or malformed file.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
pub fn load(root: &Path) -> Result<Option<Vec<Approval>>, LedgerError> {
    let path = root.join(LEDGER_FILE);
    let text = match gob_symbols::read_manifest(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(LedgerError::Io { path, source }),
    };
    let approvals = parse_ledger(&path, &text)?;
    tracing::debug!(count = approvals.len(), "grant ledger loaded");
    Ok(Some(approvals))
}

/// The approvals of the ledger `text` read from `path`.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn parse_ledger(path: &Path, text: &str) -> Result<Vec<Approval>, LedgerError> {
    let bad = |message: &str| LedgerError::Parse {
        path: path.to_path_buf(),
        message: message.to_owned(),
    };
    let table = text
        .parse::<toml::Table>()
        .map_err(|e| bad(&e.to_string()))?;
    let rows = match table.get("grant") {
        None => &[][..],
        Some(v) => v.as_array().ok_or_else(|| bad("`grant` is not an array"))?,
    };
    rows.iter()
        .map(|r| {
            r.as_table()
                .and_then(parse_approval)
                .ok_or_else(|| bad("a [[grant]] lacks a field or has a mistyped one"))
        })
        .collect()
}

/// The ledger file text for `approvals`, sorted so the bytes are stable.
pub fn render(approvals: &[Approval]) -> String {
    let mut sorted: Vec<&Approval> = approvals.iter().collect();
    sorted.sort_by_key(|a| a.key());
    let strs =
        |v: &[String]| toml::Value::Array(v.iter().cloned().map(toml::Value::String).collect());
    let rows: Vec<toml::Value> = sorted
        .into_iter()
        .map(|a| {
            let mut t = toml::Table::new();
            t.insert("node".into(), a.node.clone().into());
            t.insert("atom".into(), a.atom.clone().into());
            t.insert("args".into(), strs(&a.args));
            if !a.rule.is_empty() {
                t.insert("rule".into(), a.rule.clone().into());
            }
            if !a.until.is_empty() || !a.rule.is_empty() {
                t.insert("until".into(), a.until.clone().into());
            }
            if !a.profiles.is_empty() {
                t.insert("profile".into(), strs(&a.profiles));
            }
            t.insert("selectors".into(), strs(&a.selectors));
            if !a.attester.is_empty() {
                t.insert("attester".into(), a.attester.clone().into());
            }
            if !a.reviewer.is_empty() {
                t.insert("reviewer".into(), a.reviewer.clone().into());
            }
            t.insert("reason".into(), a.reason.clone().into());
            t.insert("at".into(), a.at.clone().into());
            if !a.reviewed.is_empty() {
                t.insert("reviewed".into(), a.reviewed.clone().into());
            }
            if !a.verdict.is_empty() {
                t.insert("verdict".into(), a.verdict.clone().into());
            }
            if !a.model.is_empty() {
                t.insert("model".into(), a.model.clone().into());
            }
            toml::Value::Table(t)
        })
        .collect();
    let mut root = toml::Table::new();
    root.insert("grant".into(), toml::Value::Array(rows));
    let body = toml::to_string(&root).unwrap_or_default();
    format!(
        "# Approvals of capability grants (a person, or a reviewer agent marked `agent:NAME`); written by `grimble approve grants`.\n{body}"
    )
}

/// `[evidence] attesters` of `<root>/frob.toml` (empty when absent: nobody may attest).
pub fn attesters(root: &Path) -> Vec<String> {
    gob_symbols::read_manifest(&root.join("frob.toml"))
        .ok()
        .and_then(|t| t.parse::<toml::Table>().ok())
        .and_then(|t| str_list(t.get("evidence")?.get("attesters")))
        .unwrap_or_default()
}

// frob:ticket 01MA5JVHJQ807ZJ4Y8KKPKAMBM
/// `[evidence] reviewer_agents` of the `frob.toml` committed at the **base ref** (`[check] base`,
/// default `main`) of the repository at `root`: the reviewer agent names the owner has listed. Read
/// from the base, not the working tree or `HEAD`, so a branch cannot list its own reviewer; empty
/// (nobody may approve as an agent) when `root` is not a repository, no base resolves or no such key.
pub fn reviewer_agents(root: &Path) -> Vec<String> {
    gob_review::reviewers_at_base(root).names
}

// frob:ticket 01M8MRTD3NZ9QTVDC2GESFQA1G
/// `[grimble] require_ledger` of `<root>/grimble.toml`: a persistent marker that the ledger must exist.
/// An absent file or key is `Ok(false)`; a file that cannot be read or parsed, or a non-boolean
/// value, is an error (the marker cannot be switched off by breaking the file).
///
/// # Errors
///
/// The reason the host config cannot be trusted.
pub fn require_ledger(root: &Path) -> Result<bool, String> {
    let file = gob_config::config_path(root, "grimble");
    let name = gob_config::config_file_name(root, "grimble");
    let text = match gob_symbols::read_manifest(&file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(format!("cannot read {name}: {e}")),
    };
    let table = text
        .parse::<toml::Table>()
        .map_err(|e| format!("{name} is not valid TOML: {e}"))?;
    match table.get("grimble").and_then(|g| g.get("require_ledger")) {
        None => Ok(false),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| "`[grimble] require_ledger` is not a boolean".to_owned()),
    }
}

/// How a pending grant differs from what was approved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// No approval has this grant.
    Added,
    /// It covers files its approval does not.
    Widened,
}

/// A grant that needs an ack.
#[derive(Clone, Debug)]
pub struct Pending {
    /// The node anchor.
    pub node: String,
    /// The grant as written, with its `at`.
    pub name: String,
    /// New or widened.
    pub kind: Kind,
    /// The approval record an ack would write.
    pub approval_scope: Vec<String>,
    /// The canonical atom.
    pub atom: String,
    /// The string arguments.
    pub args: Vec<String>,
    /// The excepted rule for a CAP exception; empty for a grant.
    pub rule: String,
    /// The `until` date as written; empty when none.
    pub until: String,
    /// The `profile=` names as written; empty for every profile.
    pub profiles: Vec<String>,
    /// The `.grmb` file and span of the grant.
    pub site: (String, (usize, usize)),
    /// The approval class ([`gob_lock::grant_class`]): `grant` (tier `review`) or `grant-high`
    /// (tier `dual`, which no reviewer agent alone meets until dual review is built).
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    pub class: &'static str,
    // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
    /// For a `grant-high` item, where its `dual` approval stands (under-tier after one reviewer,
    /// escalated on disagreement); `None` for a `review` item.
    pub dual: Option<gob_lock::DualStanding>,
    /// For a `grant-high` item, the votes already recorded on its current ballot (the first of
    /// the two a `dual` needs, or a rejection); empty for a `review` item.
    pub votes: Vec<gob_lock::Vote>,
}

impl Pending {
    /// True when the class is `grant-high` (tier `dual`).
    #[must_use]
    pub fn high(&self) -> bool {
        self.class == "grant-high"
    }

    /// The identity this item would be approved under.
    #[must_use]
    pub fn identity(&self) -> (String, String, String, Vec<String>) {
        (
            self.node.clone(),
            self.rule.clone(),
            self.atom.clone(),
            self.args.clone(),
        )
    }

    /// The fingerprint an approval of this item records.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        fingerprint_of(&self.approval_scope, &self.until, &self.profiles)
    }
}

/// True when an approval of `approved` args covers a grant of `atom` by narrowing: an approved
/// open host `net.connect("*")` covers any host the same files name (narrowing needs no approval,
/// l9-l12.md D5).
// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
fn narrows_open_host(atom: &str, approved: &[String]) -> bool {
    atom == "net.connect" && approved.iter().any(|a| a == "*")
}

/// The vote `row` casts on its ballot, if any: a listed attester's row approves as a human; a
/// reviewer agent's row that counts approves; a listed reviewer's row whose stored verdict rejects
/// or escalates is a vote against (a disagreement under `dual`).
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
fn vote_of(ledger: &Ledger, row: &Approval) -> Option<gob_lock::Vote> {
    let Some(name) = row.reviewer_agent() else {
        return (row.reviewer.is_empty() && ledger.attesters.contains(&row.attester))
            .then(|| gob_lock::Vote::human(&row.attester));
    };
    if counts(ledger, row) {
        return Some(gob_lock::Vote::reviewer(name, &ledger.approval, true));
    }
    votes_against(ledger, row, name)
        .then(|| gob_lock::Vote::reviewer(name, &ledger.approval, false))
}

// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
/// Whether a listed reviewer's stored verdict on `row` rejects or escalates.
fn votes_against(ledger: &Ledger, row: &Approval, name: &str) -> bool {
    let read = |rel: &str| std::fs::read_to_string(ledger.root.join(rel)).ok();
    let listed = ledger.reviewer_agents.iter().any(|n| n == name) && !row.reviewed.is_empty();
    listed
        && some(&row.verdict)
            .and_then(|v| gob_review::stored_decision(v, &read))
            .is_some_and(|d| d != gob_lock::Decision::Approved)
}

/// The votes of the ledger, by ballot.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
fn ballots(ledger: &Ledger) -> HashMap<Ballot, Vec<gob_lock::Vote>> {
    let mut votes: HashMap<Ballot, Vec<gob_lock::Vote>> = HashMap::new();
    for a in &ledger.approvals {
        if let Some(v) = vote_of(ledger, a) {
            votes.entry((a.key(), a.fingerprint())).or_default().push(v);
        }
    }
    votes
}

fn scope_texts(e: &Entity, g: &Grant) -> Vec<String> {
    match &g.at_text {
        Some(t) => vec![t.clone()],
        None => e
            .clauses_of(Role::Owns)
            .filter_map(|c| c.selector_text.clone())
            .collect(),
    }
}

fn covered(selectors: &[String], walk: &WalkResult) -> BTreeSet<String> {
    let parsed: Vec<Selector> = selectors
        .iter()
        .filter_map(|t| grimble_model::check::parse_exception_at(t))
        .collect();
    files_of(&parsed.iter().collect::<Vec<_>>(), walk)
}

fn grant_name(g: &Grant) -> String {
    let mut out = g.written.clone();
    if !g.args.is_empty() {
        let args: Vec<String> = g.args.iter().map(|a| format!("{a:?}")).collect();
        write!(out, "({})", args.join(", ")).ok();
    }
    if let Some(at) = &g.at_text {
        out.push_str(" at ");
        out.push_str(at);
    }
    if let Some(u) = &g.until {
        write!(out, " until={u}").ok();
    }
    if !g.profiles.is_empty() {
        write!(out, " profile=[{}]", g.profiles.join(", ")).ok();
    }
    out
}

/// True when an approval valid until `approved` (empty: unbounded) holds for a grant ending `until` (empty: unbounded).
fn until_within(until: &str, approved: &str) -> bool {
    approved.is_empty() || (!until.is_empty() && until <= approved)
}

/// True when an approval for `approved` profiles (empty: every profile) holds for a grant scoped to `profiles`.
fn profiles_within(profiles: &[String], approved: &[String]) -> bool {
    approved.is_empty() || (!profiles.is_empty() && profiles.iter().all(|p| approved.contains(p)))
}

/// The approvals of a ledger grouped by node, each with the files its selectors cover computed
/// once, so a grant looks up only its own node's approvals and never re-walks their selectors.
struct Approvals<'a> {
    walk: &'a WalkResult,
    by_node: HashMap<&'a str, Vec<usize>>,
    all: &'a [Approval],
    files: Vec<OnceCell<BTreeSet<String>>>,
    votes: HashMap<Ballot, Vec<gob_lock::Vote>>,
    policy: &'a gob_lock::Policy,
}

/// `s` unless it is empty (a row's unset text field).
fn some(s: &str) -> Option<&str> {
    (!s.is_empty()).then_some(s)
}

/// True when `row` approves anything: a person's row needs its attester listed; a reviewer agent's
/// row is judged by the one shared check ([`gob_review::row_meets_review`]): listed, the subject it
/// reviewed and, when the base ref requires one, a stored approving verdict. A reviewer row never
/// counts through the attesters list.
// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
fn counts(ledger: &Ledger, row: &Approval) -> bool {
    if row.reviewer_agent().is_none() {
        return row.reviewer.is_empty() && ledger.attesters.contains(&row.attester);
    }
    gob_review::row_meets_review(
        some(&row.reviewer),
        some(&row.reviewed),
        some(&row.verdict),
        &ledger.reviewer_agents,
        ledger.require_verdict,
        &|rel| std::fs::read_to_string(ledger.root.join(rel)).ok(),
    )
    .is_ok()
}

impl<'a> Approvals<'a> {
    fn new(ledger: &'a Ledger, walk: &'a WalkResult) -> Self {
        let mut by_node: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, a) in ledger.approvals.iter().enumerate() {
            if counts(ledger, a) {
                by_node.entry(a.node.as_str()).or_default().push(i);
            }
        }
        Self {
            walk,
            by_node,
            all: &ledger.approvals,
            files: ledger.approvals.iter().map(|_| OnceCell::new()).collect(),
            votes: ballots(ledger),
            policy: &ledger.approval,
        }
    }

    /// The votes recorded on `ballot`.
    fn votes_on(&self, ballot: &Ballot) -> &[gob_lock::Vote] {
        self.votes.get(ballot).map_or(&[], Vec::as_slice)
    }

    /// Where the ballot `(identity, fingerprint)` stands under `dual` (`Pending` with no vote).
    // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
    fn standing(&self, ballot: &Ballot) -> gob_lock::DualStanding {
        gob_lock::dual_standing(self.votes_on(ballot), self.policy)
    }

    /// True when `row` can meet the tier of `class`: any counting row meets `review`; a
    /// `grant-high` (tier `dual`) item is met only by a row whose ballot is satisfied (a human, or
    /// two distinct reviewers at the floor, with no disagreement).
    // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
    fn meets_tier(&self, class: &str, row: &Approval) -> bool {
        class != "grant-high"
            || self.standing(&(row.key(), row.fingerprint())) == gob_lock::DualStanding::Satisfied
    }

    /// The attested approvals of `node` passing `keep`, as indices into the ledger.
    fn of_node(&self, node: &str, keep: impl Fn(&Approval) -> bool) -> Vec<usize> {
        self.by_node
            .get(node)
            .into_iter()
            .flatten()
            .copied()
            .filter(|&i| keep(&self.all[i]))
            .collect()
    }

    /// The files the selectors of approval `i` cover on the walk.
    fn covered(&self, i: usize) -> &BTreeSet<String> {
        self.files[i].get_or_init(|| covered(&self.all[i].selectors, self.walk))
    }

    /// The union of the files of the approvals in `which`.
    fn union(&self, which: &[usize]) -> BTreeSet<String> {
        which
            .iter()
            .flat_map(|&i| self.covered(i).iter().cloned())
            .collect()
    }
}

/// The grants of `model` that `ledger` does not cover on `walk`.
// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
pub fn pending(model: &Model, walk: &WalkResult, ledger: &Ledger) -> Vec<Pending> {
    let mut out = Vec::new();
    let approvals = Approvals::new(ledger, walk);
    for e in model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
    {
        let owned = covered(
            &e.clauses_of(Role::Owns)
                .filter_map(|c| c.selector_text.clone())
                .collect::<Vec<_>>(),
            walk,
        );
        for g in &e.grants {
            let files = match &g.at {
                Some(sel) => files_of(&[sel], walk),
                None => owned.clone(),
            };
            let until = g.until.clone().unwrap_or_default();
            let written = canonical_atom(&g.written);
            // The class follows the atom the grant covers, not its spelling (`own::code.eval`).
            let covered_atom = canonical_atom(&g.atom);
            let class = gob_lock::grant_class(&covered_atom, &g.args, e.trust.as_deref());
            let candidates = approvals.of_node(&e.anchor, |a| {
                a.rule.is_empty()
                    && canonical_atom(&a.atom) == written
                    && (a.args == g.args || narrows_open_host(&written, &a.args))
                    && approvals.meets_tier(class, a)
            });
            // An approval counts only when it holds for at least the grant's window and profiles.
            let covering: Vec<usize> = candidates
                .iter()
                .copied()
                .filter(|&i| {
                    let a = &approvals.all[i];
                    until_within(&until, &a.until) && profiles_within(&g.profiles, &a.profiles)
                })
                .collect();
            let approved = approvals.union(&covering);
            let kind = if candidates.is_empty() {
                Kind::Added
            } else if covering.is_empty() || !files.is_subset(&approved) {
                Kind::Widened
            } else {
                continue;
            };
            out.push(Pending {
                node: e.anchor.clone(),
                name: grant_name(g),
                kind,
                approval_scope: scope_texts(e, g),
                atom: canonical_atom(&g.written),
                args: g.args.clone(),
                rule: String::new(),
                until,
                profiles: g.profiles.clone(),
                site: (g.file.clone(), (g.span.start, g.span.end)),
                class,
                dual: None,
                votes: Vec::new(),
            });
        }
        pending_exceptions(e, &approvals, walk, &mut out);
    }
    for p in out.iter_mut().filter(|p| p.high()) {
        let ballot = (p.identity(), p.fingerprint());
        p.dual = Some(approvals.standing(&ballot));
        p.votes = approvals.votes_on(&ballot).to_vec();
    }
    tracing::debug!(pending = out.len(), "pending grant approvals computed");
    out
}

fn exception_name(x: &CapException) -> String {
    format!(
        "{} {} atom={} until={}",
        x.kind,
        x.rule,
        x.written,
        x.until.as_deref().unwrap_or("?")
    ) + &x
        .at_text
        .as_deref()
        .map_or_else(String::new, |t| format!(" at {t}"))
}

/// The CAP exceptions of `e` that `ledger` does not cover: new, with a later `until`, or with a wider `at=`.
// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
fn pending_exceptions(
    e: &Entity,
    approvals: &Approvals<'_>,
    walk: &WalkResult,
    out: &mut Vec<Pending>,
) {
    for x in &e.cap_exceptions {
        let until = x.until.clone().unwrap_or_default();
        let class = gob_lock::grant_class(&x.atom, &[], e.trust.as_deref());
        let candidates = approvals.of_node(&e.anchor, |a| {
            a.rule == x.rule && canonical_atom(&a.atom) == x.atom && approvals.meets_tier(class, a)
        });
        let covering: Vec<usize> = candidates
            .iter()
            .copied()
            .filter(|&i| until_within(&until, &approvals.all[i].until))
            .collect();
        let unrestricted = covering
            .iter()
            .any(|&i| approvals.all[i].selectors.is_empty());
        // An exception without `at=` is unrestricted: only an unrestricted approval covers it.
        let scoped = match &x.at {
            None => unrestricted,
            Some(sel) => {
                unrestricted || files_of(&[sel], walk).is_subset(&approvals.union(&covering))
            }
        };
        let kind = if candidates.is_empty() {
            Kind::Added
        } else if covering.is_empty() || !scoped {
            Kind::Widened
        } else {
            continue;
        };
        out.push(Pending {
            node: e.anchor.clone(),
            name: exception_name(x),
            kind,
            approval_scope: x.at_text.iter().cloned().collect(),
            atom: x.atom.clone(),
            args: Vec::new(),
            rule: x.rule.clone(),
            until,
            profiles: Vec::new(),
            site: (x.file.clone(), (x.span.start, x.span.end)),
            class,
            dual: None,
            votes: Vec::new(),
        });
    }
}

/// What `grimble approve grants` works from: the pending grants and every live grant identity.
#[derive(Clone, Debug, Default)]
pub struct GrantState {
    /// Grants the ledger on file does not cover (all of them when there is no ledger).
    pub pending: Vec<Pending>,
    /// `(node, rule, canonical atom, args)` of every grant and CAP exception the model states, with
    /// how many state it (two grants of one atom at different selectors share an identity).
    pub live: BTreeMap<Identity, usize>,
}

/// The [`GrantState`] of `model` on `walk` against `ledger`.
pub fn state(model: &Model, walk: &WalkResult, ledger: &Ledger) -> GrantState {
    let mut live: BTreeMap<Identity, usize> = BTreeMap::new();
    for key in model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
        .flat_map(|e| {
            let grants = e.grants.iter().map(|g| {
                (
                    e.anchor.clone(),
                    String::new(),
                    canonical_atom(&g.written),
                    g.args.clone(),
                )
            });
            let excepts = e
                .cap_exceptions
                .iter()
                .map(|x| (e.anchor.clone(), x.rule.clone(), x.atom.clone(), Vec::new()));
            grants.chain(excepts).collect::<Vec<_>>()
        })
    {
        *live.entry(key).or_default() += 1;
    }
    GrantState {
        pending: pending(model, walk, ledger),
        live,
    }
}

/// The ledger after a person (`attester`) approves every pending grant, and drops approvals of gone grants.
pub fn approve(
    state: &GrantState,
    ledger: &[Approval],
    attester: &str,
    reason: &str,
    at: &str,
) -> Vec<Approval> {
    approve_with(state, ledger, (attester, "", ""), ("", ""), reason, at)
}

/// [`approve`] by a reviewer agent: `who` is `(attester, reviewer, model of record)` and
/// `reviewed` is `(reviewed subject digest, stored verdict digest)`. Another approver's row on the
/// same ballot of a `grant-high` item is kept: it is the first vote of the two a `dual` needs.
// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
pub fn approve_with(
    state: &GrantState,
    ledger: &[Approval],
    who: (&str, &str, &str),
    reviewed: (&str, &str),
    reason: &str,
    at: &str,
) -> Vec<Approval> {
    let (live, pending) = (&state.live, &state.pending);
    let mut redone: BTreeMap<Identity, usize> = BTreeMap::new();
    for p in pending {
        *redone
            .entry((
                p.node.clone(),
                p.rule.clone(),
                p.atom.clone(),
                p.args.clone(),
            ))
            .or_default() += 1;
    }
    // A row of a re-approved identity is replaced only when every grant of that identity is
    // pending; otherwise it still approves a sibling (same atom, another `at`) and stays.
    // An open-host row also stays while a narrower grant of the same atom on the node lives on it.
    let narrowed = |a: &Approval| {
        a.rule.is_empty()
            && narrows_open_host(&canonical_atom(&a.atom), &a.args)
            && live
                .keys()
                .any(|(n, r, atom, _)| n == &a.node && r.is_empty() && atom == "net.connect")
    };
    let votes: HashSet<Ballot> = pending
        .iter()
        .filter(|p| p.high())
        .map(|p| (p.identity(), p.fingerprint()))
        .collect();
    let other_vote = |a: &Approval| {
        (a.attester != who.0 || a.reviewer != who.1) && votes.contains(&(a.key(), a.fingerprint()))
    };
    let mut out: Vec<Approval> = ledger
        .iter()
        .filter(|a| live.contains_key(&a.key()) || narrowed(a))
        .filter(|a| {
            other_vote(a)
                || redone
                    .get(&a.key())
                    .is_none_or(|n| live.get(&a.key()) != Some(n))
        })
        .cloned()
        .collect();
    let mut have: HashSet<Approval> = out.iter().cloned().collect();
    for p in pending {
        let row = Approval {
            node: p.node.clone(),
            atom: p.atom.clone(),
            args: p.args.clone(),
            rule: p.rule.clone(),
            until: p.until.clone(),
            profiles: p.profiles.clone(),
            selectors: p.approval_scope.clone(),
            attester: who.0.to_owned(),
            reviewer: who.1.to_owned(),
            reason: reason.to_owned(),
            at: at.to_owned(),
            reviewed: reviewed.0.to_owned(),
            verdict: reviewed.1.to_owned(),
            model: who.2.to_owned(),
        };
        if have.insert(row.clone()) {
            out.push(row);
        }
    }
    out
}

/// The rows of `approvals` a reviewer agent recorded and that still count (its name is listed and
/// it stands), as `node: atom by agent:NAME (digest D)`, for `grimble status`.
pub fn agent_approved(root: &Path, approvals: &[Approval]) -> Vec<String> {
    let ledger = Ledger {
        reviewer_agents: reviewer_agents(root),
        require_verdict: gob_review::review_at_base(root).require_verdict,
        root: root.to_path_buf(),
        ..Ledger::default()
    };
    approvals
        .iter()
        .filter(|a| a.reviewer_agent().is_some() && counts(&ledger, a))
        .map(|a| {
            format!(
                "{}: {} by {} (reviewed {})",
                a.node, a.atom, a.reviewer, a.reviewed
            )
        })
        .collect()
}

/// What a `grant-high` (tier `dual`) item needs next, from where its approval stands.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
fn dual_next(standing: &gob_lock::DualStanding) -> String {
    let human = "a human attester runs `grimble approve grants --reason \"...\"`";
    match standing {
        gob_lock::DualStanding::UnderTier(why) => format!(
            "class grant-high, tier dual, under-tier: {why}; next: a second listed reviewer with a different model runs `grimble approve grants --review --reviewer NAME --reason \"...\"`, or {human}"
        ),
        gob_lock::DualStanding::Escalated => format!(
            "class grant-high, tier dual, escalated: the reviewers disagree (an approval and a rejection), so only a person decides: {human}"
        ),
        gob_lock::DualStanding::Pending | gob_lock::DualStanding::Satisfied => format!(
            "class grant-high, tier dual: {human}, or two listed reviewers with different models each run `grimble approve grants --review --reviewer NAME --reason \"...\"` (see `grimble explain CAP005`)"
        ),
    }
}

/// Count one CAP005 subject per grant and capability exception of every node.
fn count_subjects(cx: &Cx<'_>, out: &mut Output) {
    let total: usize = cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
        .map(|e| e.grants.len() + e.cap_exceptions.len())
        .sum();
    out.count("CAP005", total);
}

/// Fire CAP005 for each pending grant (no ledger, no subject).
// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
pub fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    let Some(ledger) = cx.grant_ledger else {
        tracing::debug!("no grant ledger; CAP005 has no subject");
        return;
    };
    let pending = pending(cx.model, &cx.code.walk, ledger);
    count_subjects(cx, out);
    if ledger.removed {
        out.fire(
            "CAP005",
            Severity::Error,
            format!(
                "`{LEDGER_FILE}` existed in git history but is gone; restore it or re-approve every grant with `grimble approve grants --reason \"...\"`"
            ),
            "cap/ledger",
            None,
        );
    }
    if let Some(problem) = &ledger.problem {
        out.fire(
            "CAP005",
            Severity::Error,
            problem.clone(),
            "cap/ledger",
            None,
        );
    }
    for p in &pending {
        let what = match p.kind {
            Kind::Added => "is new",
            Kind::Widened => "is wider than its approval",
        };
        let (word, anchor) = if p.rule.is_empty() {
            ("grant", format!("cap/{}/grant/{}", p.node, p.atom))
        } else {
            (
                "exception",
                format!("cap/{}/exception/{}/{}", p.node, p.rule, p.atom),
            )
        };
        let who = p.dual.as_ref().map_or_else(
            || "class grant, tier review: a human, or an independent reviewer agent, must run `grimble approve grants --reason \"...\"`".to_owned(),
            dual_next,
        );
        out.fire(
            "CAP005",
            Severity::Error,
            format!("`{}` {word} `{}` {what}; {who}", p.node, p.name),
            &anchor,
            Some((p.site.0.as_str(), p.site.1)),
        );
    }
    tracing::info!(pending = pending.len(), "CAP005 evaluated");
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = r#"{"packet":"p","restated":"r","decision":"approved","answers":[]}"#;

    fn row(reviewer: &str, verdict: &str) -> Approval {
        Approval {
            node: "n".into(),
            atom: "fs.read".into(),
            args: Vec::new(),
            rule: String::new(),
            until: String::new(),
            profiles: Vec::new(),
            selectors: Vec::new(),
            attester: String::new(),
            reviewer: reviewer.into(),
            reason: "r".into(),
            at: "t".into(),
            reviewed: "subject".into(),
            verdict: verdict.into(),
            model: String::new(),
        }
    }

    // frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
    // frob:tests crates/grimble-bind/src/grant_ack.rs::counts
    #[test]
    fn a_legacy_reviewer_row_stops_counting_once_a_verdict_is_required() {
        let dir = tempfile::tempdir().unwrap();
        let v = gob_review::verdict_digest(DOC);
        let path = dir.path().join(gob_review::verdict_path(&v));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, DOC).unwrap();
        let ledger = |require_verdict| Ledger {
            reviewer_agents: vec!["rev".to_owned()],
            require_verdict,
            root: dir.path().to_path_buf(),
            ..Ledger::default()
        };
        let (legacy, judged) = (row("agent:rev", ""), row("agent:rev", &v));
        assert!(counts(&ledger(false), &legacy));
        assert!(!counts(&ledger(true), &legacy));
        assert!(counts(&ledger(true), &judged));
        assert!(!counts(&ledger(true), &row("agent:other", &v)));
        assert!(!counts(&ledger(true), &row("agent:rev", "0000")));
    }
}
