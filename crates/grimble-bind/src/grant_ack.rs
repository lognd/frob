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
    /// The attester identity (an email of `[evidence] attesters`).
    pub attester: String,
    /// Why the grant was approved.
    pub reason: String,
    /// When it was approved (RFC 3339, as the caller supplies).
    pub at: String,
    /// The digest of the pending grants and their sources a reviewer agent reviewed; empty for a
    /// person's row. A row whose attester is `agent:NAME` is valid only with a digest.
    pub reviewed_digest: String,
    // frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
    /// The digest of the stored verdict document (`frob.reviews/<digest>.json`) that approved this row; empty for a person's row and a legacy digest-only review.
    pub verdict: String,
}

/// The attester prefix of a reviewer agent's row (`agent:NAME`).
pub use gob_lock::AGENT_PREFIX;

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
        format!(
            "selectors={};until={};profile={}",
            self.selectors.join("|"),
            self.until,
            self.profiles.join("|")
        )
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
            packet: None,
            verdict: gob_lock::ApprovalVerdict::Approved,
            tier: gob_lock::Tier::Human,
            authors: Vec::new(),
            approved_by: match self.reviewer_agent() {
                Some(name) => format!("reviewer:{name}"),
                None => format!("human:{}", self.attester),
            },
            model: None,
            session: None,
            assurance: gob_lock::Assurance::Claimed,
            document: (!self.reviewed_digest.is_empty()).then(|| self.reviewed_digest.clone()),
            attempts: 1,
            at: self.at.clone(),
            sig: None,
            self_override: None,
        }
    }

    /// The reviewer agent's name when a reviewer agent approved this row.
    #[must_use]
    pub fn reviewer_agent(&self) -> Option<&str> {
        self.attester.strip_prefix(AGENT_PREFIX)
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

fn parse_approval(t: &toml::Table) -> Option<Approval> {
    let text = |k: &str| t.get(k)?.as_str().map(str::to_owned);
    Some(Approval {
        node: text("node")?,
        atom: text("atom")?,
        args: str_list(t.get("args"))?,
        rule: text("rule").unwrap_or_default(),
        until: text("until").unwrap_or_default(),
        profiles: str_list(t.get("profile")).unwrap_or_default(),
        selectors: str_list(t.get("selectors"))?,
        attester: text("attester")?,
        reason: text("reason")?,
        at: text("at")?,
        reviewed_digest: text("reviewed_digest").unwrap_or_default(),
        verdict: text("verdict").unwrap_or_default(),
    })
}

/// Read `<root>/grimble.grants.toml`; `None` when the repository keeps no ledger.
///
/// # Errors
///
/// [`LedgerError`] for an unreadable or malformed file.
pub fn load(root: &Path) -> Result<Option<Vec<Approval>>, LedgerError> {
    let path = root.join(LEDGER_FILE);
    let text = match gob_symbols::read_manifest(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(LedgerError::Io { path, source }),
    };
    let bad = |message: &str| LedgerError::Parse {
        path: path.clone(),
        message: message.to_owned(),
    };
    let table = text
        .parse::<toml::Table>()
        .map_err(|e| bad(&e.to_string()))?;
    let rows = match table.get("grant") {
        None => &[][..],
        Some(v) => v.as_array().ok_or_else(|| bad("`grant` is not an array"))?,
    };
    let approvals = rows
        .iter()
        .map(|r| {
            r.as_table()
                .and_then(parse_approval)
                .ok_or_else(|| bad("a [[grant]] lacks a field or has a mistyped one"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    tracing::debug!(count = approvals.len(), "grant ledger loaded");
    Ok(Some(approvals))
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
            t.insert("attester".into(), a.attester.clone().into());
            t.insert("reason".into(), a.reason.clone().into());
            t.insert("at".into(), a.at.clone().into());
            if !a.reviewed_digest.is_empty() {
                t.insert("reviewed_digest".into(), a.reviewed_digest.clone().into());
            }
            if !a.verdict.is_empty() {
                t.insert("verdict".into(), a.verdict.clone().into());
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
}

/// True when `row` approves anything: a person's row needs its attester listed; a reviewer agent's
/// row needs its name listed under `reviewer_agents` and the digest it reviewed. An `agent:` row
/// never counts through the attesters list.
fn counts(ledger: &Ledger, row: &Approval) -> bool {
    match row.reviewer_agent() {
        Some(name) => {
            !row.reviewed_digest.is_empty() && ledger.reviewer_agents.iter().any(|n| n == name)
        }
        None => ledger.attesters.contains(&row.attester),
    }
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
        }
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
            let candidates = approvals.of_node(&e.anchor, |a| {
                a.rule.is_empty() && canonical_atom(&a.atom) == written && a.args == g.args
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
            });
        }
        pending_exceptions(e, &approvals, walk, &mut out);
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
fn pending_exceptions(
    e: &Entity,
    approvals: &Approvals<'_>,
    walk: &WalkResult,
    out: &mut Vec<Pending>,
) {
    for x in &e.cap_exceptions {
        let until = x.until.clone().unwrap_or_default();
        let candidates = approvals.of_node(&e.anchor, |a| {
            a.rule == x.rule && canonical_atom(&a.atom) == x.atom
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

/// The ledger after `attester` approves every pending grant, and drops approvals of gone grants.
pub fn approve(
    state: &GrantState,
    ledger: &[Approval],
    attester: &str,
    reviewed_digest: &str,
    reason: &str,
    at: &str,
) -> Vec<Approval> {
    approve_with(state, ledger, attester, (reviewed_digest, ""), reason, at)
}

/// [`approve`] recording a stored verdict too: `reviewed` is `(reviewed digest, verdict digest)`.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
pub fn approve_with(
    state: &GrantState,
    ledger: &[Approval],
    attester: &str,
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
    let mut out: Vec<Approval> = ledger
        .iter()
        .filter(|a| live.contains_key(&a.key()))
        .filter(|a| {
            redone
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
            attester: attester.to_owned(),
            reason: reason.to_owned(),
            at: at.to_owned(),
            reviewed_digest: reviewed.0.to_owned(),
            verdict: reviewed.1.to_owned(),
        };
        if have.insert(row.clone()) {
            out.push(row);
        }
    }
    out
}

/// The rows of `approvals` a reviewer agent recorded and that still count (its name is listed and
/// it quotes a digest), as `node: atom by agent:NAME (digest D)`, for `grimble status`.
pub fn agent_approved(approvals: &[Approval], reviewer_agents: &[String]) -> Vec<String> {
    let ledger = Ledger {
        reviewer_agents: reviewer_agents.to_vec(),
        ..Ledger::default()
    };
    approvals
        .iter()
        .filter(|a| a.reviewer_agent().is_some() && counts(&ledger, a))
        .map(|a| {
            format!(
                "{}: {} by {} (digest {})",
                a.node, a.atom, a.attester, a.reviewed_digest
            )
        })
        .collect()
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
        out.fire(
            "CAP005",
            Severity::Error,
            format!(
                "`{}` {word} `{}` {what}; a human, or an independent reviewer agent, must run `grimble approve grants --reason \"...\"`",
                p.node, p.name
            ),
            &anchor,
            Some((p.site.0.as_str(), p.site.1)),
        );
    }
    tracing::info!(pending = pending.len(), "CAP005 evaluated");
}
