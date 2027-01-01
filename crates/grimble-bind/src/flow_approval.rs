//! Class `flow` approval (language-v2 L9; docs/design/grimble/l9-l12.md D1 to D5, D21).
//!
//! A flow is a permission: the subject's code may name the object's. Adding one, changing its verb
//! or widening its seam (`only` operands, else the object's `surface`) or its `sends`/`returns`
//! labels widens what the design allows, so the change needs a live approval of class `flow`, tier
//! `review`. Removing or narrowing anything is free.
//!
//! The baseline is the flow facets at the **base ref** (`[check] base`, its merge-base with
//! `HEAD`), read from the same `.grmb` paths as committed there. Facets are compared textually (D3:
//! no glob subsumption). A flow without an approval is judged as if the edit were absent (D4): a
//! new flow does not exist (SYS013 `unapproved`), a widened one keeps its base facets (SYS014 sees
//! the old `only`).
//!
//! Approvals are `[[approval]]` rows of `grimble.lock` with class `flow`, the subject
//! `flow:SUBJECT:VERB:OBJECT` and the fingerprint `verb=V;surface=A|B;labels=X|Y`. A row is live on
//! the one review path ([`gob_review::row_meets_review`]): a listed reviewer agent's row whose
//! `reviewed` is the subject digest recomputed now and whose `verdict` is a stored approving
//! document, or a person's row whose email is an `[evidence]` attester. A row whose approver is one
//! of its recorded authors never counts.
//!
//! With no git repository there is no change to price and the gate is off (logged). A repository
//! whose base does not resolve fails closed: every flow is new.

// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use grimble_model::ModelFiles;
use grimble_model::ast::EntityKind;

use crate::model::{Entity, Model};

/// The approval class of a flow.
pub const CLASS: &str = "flow";

/// The facets one flow subject is approved for (D2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facets {
    /// The verb (`calls`, `reads`, `writes`).
    pub verb: String,
    /// The `only` operands, else the object's `surface` operands, as written.
    pub surface: BTreeSet<String>,
    /// The labels of `sends` and `returns`.
    pub labels: BTreeSet<String>,
}

impl Facets {
    /// `verb=V;surface=A|B;labels=X|Y`, sorted so operand order never matters.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        let join = |s: &BTreeSet<String>| s.iter().cloned().collect::<Vec<_>>().join("|");
        format!(
            "verb={};surface={};labels={}",
            self.verb,
            join(&self.surface),
            join(&self.labels)
        )
    }

    /// True when `self` allows something `base` does not: another verb, or an operand or label
    /// that is not textually in the base set (D3).
    #[must_use]
    pub fn widens(&self, base: &Self) -> bool {
        self.verb != base.verb
            || !self.surface.is_subset(&base.surface)
            || !self.labels.is_subset(&base.labels)
    }
}

/// How a pending flow differs from its base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// No flow of this subject exists at the base ref.
    Added,
    /// The flow allows more than at the base ref.
    Widened,
}

/// A flow subject whose edit needs a `flow` approval and has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    /// `flow:SUBJECT:VERB:OBJECT`.
    pub subject: String,
    /// The fingerprint of the facets now.
    pub fingerprint: String,
    /// The fingerprint at the base ref, when the subject existed there.
    pub base: Option<String>,
    /// New or widened.
    pub kind: Kind,
    /// The flow anchors of the subject now.
    pub flows: Vec<String>,
    /// The `.grmb` file and span of the first flow.
    pub site: (String, (usize, usize)),
}

/// The base-ref model the delta is priced against.
#[derive(Debug)]
pub enum Base {
    /// No git repository: no change exists to price, the gate is off.
    NoRepo,
    /// A repository whose base did not resolve (the reason): fail closed, every flow is new.
    Unresolved(String),
    /// The model as committed at the merge-base of the base ref and `HEAD`.
    Model(Box<Model>),
}

fn node_name(anchor: &str) -> &str {
    anchor.strip_prefix("node/").unwrap_or(anchor)
}

/// The subject of a flow with resolved distinct ends: `flow:A:VERB:B`.
#[must_use]
pub fn subject_of(e: &Entity) -> Option<String> {
    if e.kind != EntityKind::Flow {
        return None;
    }
    let (Some(a), Some(b)) = e.ends.as_ref()? else {
        return None;
    };
    let verb = e.verb?.keyword();
    Some(format!("flow:{}:{verb}:{}", node_name(a), node_name(b)))
}

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
fn facets_of(model: &Model, e: &Entity) -> Facets {
    let surface: BTreeSet<String> = if e.seam_text.only.is_empty() && e.only_slots.is_empty() {
        e.ends
            .as_ref()
            .and_then(|(_, b)| b.as_ref())
            .and_then(|b| model.entities.get(b))
            .map(|n| {
                n.seam_text
                    .surface
                    .iter()
                    .map(|t| t.trim().to_owned())
                    .collect()
            })
            .unwrap_or_default()
    } else {
        e.seam_text
            .only
            .iter()
            .chain(&e.only_slots)
            .map(|t| t.trim().to_owned())
            .collect()
    };
    Facets {
        verb: e.verb.map(|v| v.keyword().to_owned()).unwrap_or_default(),
        surface,
        labels: e.labels.iter().map(|l| l.trim().to_owned()).collect(),
    }
}

/// The facets of every flow subject of `model`; two flows of one subject are one union.
#[must_use]
pub fn facets(model: &Model) -> BTreeMap<String, Facets> {
    let mut out: BTreeMap<String, Facets> = BTreeMap::new();
    for e in model.entities.values() {
        let Some(subject) = subject_of(e) else {
            continue;
        };
        let f = facets_of(model, e);
        let slot = out.entry(subject).or_default();
        slot.verb = f.verb;
        slot.surface.extend(f.surface);
        slot.labels.extend(f.labels);
    }
    out
}

/// The subject digest a reviewer's row must carry as `reviewed`: the digest of the packet's
/// class, subject and fingerprint, recomputed now.
#[must_use]
pub fn subject_digest(subject: &str, fingerprint: &str) -> String {
    packet(subject, fingerprint, String::new()).subject_digest()
}

/// The subject digest of a packet of class `class`.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
#[must_use]
pub fn subject_digest_of(class: &str, subject: &str, fingerprint: &str) -> String {
    let mut p = packet(subject, fingerprint, String::new());
    class.clone_into(&mut p.class);
    p.subject_digest()
}

/// The review packet of one pending flow: class `flow`, the facets diff base to head.
#[must_use]
pub fn packet(subject: &str, fingerprint: &str, diff: String) -> gob_lock::Packet {
    gob_lock::Packet {
        class: CLASS.to_owned(),
        subject: subject.to_owned(),
        fingerprint: fingerprint.to_owned(),
        claim: BTreeMap::new(),
        derived: BTreeMap::new(),
        diff,
        history: Vec::new(),
        probes: Vec::new(),
    }
}

/// Who may approve and where stored verdicts are read: the facts a row is judged against.
#[derive(Clone, Debug, Default)]
pub struct Judge {
    /// `[evidence] attesters`: a person's row counts when its email is listed.
    pub attesters: Vec<String>,
    /// `[evidence] reviewer_agents` at the base ref.
    pub reviewers: Vec<String>,
    /// `[review] require_verdict` at the base ref.
    pub require_verdict: bool,
    /// The repository root, where stored verdicts are read.
    pub root: std::path::PathBuf,
}

/// True when `row` is a live approval of `subject` at `fingerprint`.
#[must_use]
pub fn row_live(
    row: &gob_lock::ApprovalEntry,
    subject: &str,
    fingerprint: &str,
    j: &Judge,
) -> bool {
    row_live_of(CLASS, row, subject, fingerprint, j)
}

/// [`row_live`] for the approval class `class`: the one review path every class shares.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
#[must_use]
pub fn row_live_of(
    want: &str,
    row: &gob_lock::ApprovalEntry,
    subject: &str,
    fingerprint: &str,
    j: &Judge,
) -> bool {
    if row.class != want
        || row.subject != subject
        || row.fingerprint != fingerprint
        || row.decision != gob_lock::ApprovalVerdict::Approved
    {
        return false;
    }
    let (class, name) = row.approved_by.split_once(':').unwrap_or(("", ""));
    // Independence: the approver is never one of the authors recorded with the row.
    if row
        .authors
        .iter()
        .any(|a| a == &row.approved_by || a.eq_ignore_ascii_case(name))
    {
        tracing::debug!(subject, approver = %row.approved_by, "flow approval by an author is inert");
        return false;
    }
    match class {
        "human" => j.attesters.iter().any(|a| a == name),
        "agent" | "reviewer" => {
            row.reviewed.as_deref() == Some(subject_digest_of(want, subject, fingerprint).as_str())
                && gob_review::row_meets_review(
                    Some(&format!("{}{name}", gob_lock::AGENT_PREFIX)),
                    row.reviewed.as_deref(),
                    row.verdict.as_deref(),
                    &j.reviewers,
                    j.require_verdict,
                    &|rel| std::fs::read_to_string(j.root.join(rel)).ok(),
                )
                .is_ok()
        }
        _ => false,
    }
}

/// The flow subjects of `model` that need an approval against `base` (`None`: fail closed, every
/// subject is new) and have no live row in `rows`.
#[must_use]
pub fn pending(
    model: &Model,
    base: Option<&Model>,
    rows: &[gob_lock::ApprovalEntry],
    j: &Judge,
) -> Vec<Pending> {
    let now = facets(model);
    let then = base.map(facets).unwrap_or_default();
    let mut out = Vec::new();
    for (subject, f) in &now {
        let old = then.get(subject);
        let kind = match old {
            None => Kind::Added,
            Some(o) if f.widens(o) => Kind::Widened,
            Some(_) => continue,
        };
        let fingerprint = f.fingerprint();
        if rows.iter().any(|r| row_live(r, subject, &fingerprint, j)) {
            continue;
        }
        let flows: Vec<&Entity> = model
            .entities
            .values()
            .filter(|e| subject_of(e).as_deref() == Some(subject.as_str()))
            .collect();
        let site = flows
            .first()
            .map(|e| (e.file.clone(), (e.span.start, e.span.end)))
            .unwrap_or_default();
        out.push(Pending {
            subject: subject.clone(),
            fingerprint,
            base: old.map(Facets::fingerprint),
            kind,
            flows: flows.iter().map(|e| e.anchor.clone()).collect(),
            site,
        });
    }
    out
}

/// Judge every pending flow as if its edit were absent (D4): its flows are replaced by the flows
/// of the same subject at the base (none for a new subject), and the node pair is recorded in
/// [`Model::unapproved`] so SYS013 and SYS014 name the reason.
pub fn apply(model: &mut Model, base: Option<&Model>, pending: &[Pending]) {
    for p in pending {
        let mut pair = None;
        for anchor in &p.flows {
            if let Some(e) = model.entities.remove(anchor)
                && let Some((Some(a), Some(b))) = e.ends
            {
                pair = Some((a, b));
            }
        }
        if let Some(base) = base {
            for e in base
                .entities
                .values()
                .filter(|e| subject_of(e).as_deref() == Some(p.subject.as_str()))
            {
                model.entities.insert(e.anchor.clone(), pinned(base, e));
            }
        }
        if let Some(pair) = pair {
            tracing::info!(subject = %p.subject, kind = ?p.kind, "flow edit is unapproved; judged as absent");
            model.unapproved.insert(pair, p.subject.clone());
        }
    }
}

/// A base flow with its seam pinned: with no `only`, the base `surface` of its object becomes its
/// `only`, so a widened `surface` on the object does not widen the unapproved flow either.
fn pinned(base: &Model, e: &Entity) -> Entity {
    let mut e = e.clone();
    if e.only.is_empty()
        && let Some(obj) = e
            .ends
            .as_ref()
            .and_then(|(_, b)| b.as_ref())
            .and_then(|b| base.entities.get(b))
    {
        e.only.clone_from(&obj.surface);
        e.seam_text.only.clone_from(&obj.seam_text.surface);
    }
    e
}

/// The path of the project `root` inside the repository work tree, with a trailing `/` (empty at
/// the top level): a project in a subdirectory reads its base files under that directory.
fn project_prefix(repo: &gob_git::Repo, root: &Path) -> String {
    let canon = |p: &Path| gob_fs::canonical(p).unwrap_or_else(|_| p.to_path_buf());
    let Some(top) = repo.work_dir().map(canon) else {
        return String::new();
    };
    // The top level itself is not strictly under itself: no prefix.
    gob_path::RelPath::from_host(&top, &canon(root))
        .map(|r| format!("{}/", r.as_str()))
        .unwrap_or_default()
}

// frob:ticket 01MAP8ZKC0SYBHRRCYCEK7SKWA
/// The merge-base of the base ref and `HEAD` in `repo`, or the reason it does not resolve.
fn base_rev(repo: &gob_git::Repo, root: &Path) -> Result<String, String> {
    let name = gob_review::base_name(root, None);
    let rev = [format!("origin/{name}"), name.clone()]
        .into_iter()
        .find(|c| repo.rev_parse(c).is_ok())
        .and_then(|c| repo.merge_base(&c, "HEAD").ok().flatten());
    rev.map(|r| r.to_string())
        .ok_or_else(|| format!("the base ref `{name}` has no merge-base with HEAD"))
}

// frob:ticket 01MAP8ZKC0SYBHRRCYCEK7SKWA
/// What the gate's verdict depends on besides the walked files: the base commit, or why there is none.
/// A binding cached under one fingerprint must not serve another (a first commit changes it).
#[must_use]
pub fn base_fingerprint(root: &Path) -> String {
    match gob_git::Repo::discover(root) {
        Err(_) => "norepo".to_owned(),
        Ok(repo) => match base_rev(&repo, root) {
            Ok(rev) => format!("base {rev}"),
            Err(why) => format!("unresolved {why}"),
        },
    }
}

// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
/// The model of `files` as committed at the merge-base of the base ref and `HEAD` of the
/// repository at `root`.
#[must_use]
pub fn base_model(root: &Path, files: &ModelFiles) -> Base {
    let Ok(repo) = gob_git::Repo::discover(root) else {
        tracing::info!("no git repository; the flow approval gate is off");
        return Base::NoRepo;
    };
    let rev = match base_rev(&repo, root) {
        Ok(rev) => rev,
        Err(why) => {
            tracing::warn!(%why, "flow approval fails closed: every flow is new");
            return Base::Unresolved(why);
        }
    };
    Base::Model(Box::new(crate::model::load(&files_at(
        &repo, &rev, root, files,
    ))))
}

// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
/// `files` with each file's bytes read from `rev` (files absent there are dropped) and no walk.
fn files_at(repo: &gob_git::Repo, rev: &str, root: &Path, files: &ModelFiles) -> ModelFiles {
    let prefix = project_prefix(repo, root);
    let mut at_base = files.clone();
    at_base.walk = None;
    at_base.files = files
        .files
        .keys()
        .filter_map(|p| {
            let blob = repo.read_blob_at(rev, &format!("{prefix}{p}")).ok()??;
            Some((p.clone(), blob))
        })
        .collect();
    at_base
}

/// The `flow` rows of the lock.
#[must_use]
pub fn rows(lock: Option<&gob_lock::LockFile>) -> Vec<gob_lock::ApprovalEntry> {
    lock.map(|l| {
        l.approvals
            .iter()
            .filter(|r| r.class == CLASS)
            .cloned()
            .collect()
    })
    .unwrap_or_default()
}

/// True when the model has anything the approval gate judges: survival claims, a plan or a flow.
// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
fn gate_applies(model: &Model) -> bool {
    model.entities.values().any(|e| e.survives.is_some())
        || model
            .entities
            .keys()
            .any(|a| grimble_model::member_parent(a).is_some())
        || !model.plan.is_empty()
        || model.entities.values().any(|e| e.kind == EntityKind::Flow)
}

/// Gate `model` against the base of `root`: returns the pending flows after judging them absent.
// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
pub fn gate(
    root: &Path,
    files: &ModelFiles,
    model: &mut Model,
    lock: Option<&gob_lock::LockFile>,
    j: &Judge,
) -> Vec<Pending> {
    if !gate_applies(model) {
        return Vec::new();
    }
    let base = match base_model(root, files) {
        Base::NoRepo => return Vec::new(),
        Base::Unresolved(_) => None,
        Base::Model(m) => Some(m),
    };
    let rows = rows(lock);
    let mut out = pending(model, base.as_deref(), &rows, j);
    apply(model, base.as_deref(), &out);
    // frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2
    let weakened = crate::claim_approval::pending(model, base.as_deref(), &rows, j);
    crate::claim_approval::apply(model, base.as_deref(), &weakened);
    out.extend(weakened);
    tracing::info!(pending = out.len(), "flow approvals gated");
    out
}

/// The one-line facets diff a reviewer reads: base to head.
#[must_use]
pub fn diff_line(p: &Pending) -> String {
    format!(
        "{:?} {}: {} -> {}",
        p.kind,
        p.subject,
        p.base.as_deref().unwrap_or("(absent at base)"),
        p.fingerprint
    )
}
