//! Evaluation of SYS001 to SYS005 and SYS009 to SYS011 over the relation and the owners.
//!
//! Every rule follows docs/design/grimble/binding.md section 6: fire only from `lo` (P+) or from an empty `hi`
//! (P-), certify clean only from the opposite bound, and report Unresolved with a reason code
//! otherwise. Nothing here passes silently on an Unknown answer.

// frob:ticket 01M3Z71450ZE377RBK3EG1XSWC
// frob:ticket 01M404FZ1G52F6QMYYGS3AFCP4
// frob:ticket 01M41H9Y7TTWDN6DAQ5C06R6B7
// frob:ticket 01M4FGXX1F6W7Z1K22NFSW5067

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use gob_ir::select;
use gob_rules::Severity;
use gob_symbols::{Fidelity, SymbolGraph, SymbolKind, Visibility};
use gob_walk::{Owner, Selector, select_files};
use grimble_model::ast::EntityKind;

use crate::code::Code;
use crate::model::{Clause, Entity, Model};
use crate::owner::Owners;
use crate::relation::{ClauseResult, Relation, hidden_reason};
use crate::types::{BindFinding, Reason, Role, Source, Status};

/// Everything the rules read.
pub struct Cx<'a> {
    /// The model's entities.
    pub model: &'a Model,
    /// The folded code.
    pub code: &'a Code,
    /// The relation B before the owner merge.
    pub rel: &'a Relation,
    /// Ownership per identity.
    pub owners: &'a Owners,
    /// The parsed `[grimble] modeled` selectors.
    pub modeled: &'a [Selector],
    /// `[grimble] strict`: Warn rules become Error.
    pub strict: bool,
    /// The symbol graph of the snapshot: the import and call edges SYS013 walks.
    pub graph: &'a SymbolGraph,
    /// The ledger directory; with `changelog.d/`, `frob.lock` and `.frob/` it is frob-owned.
    pub ledger_dir: &'a str,
    /// `[grimble] profile`: the active grant profile; `None` judges each use by its file path.
    pub profile: Option<&'a str>,
    /// The enabled packs by id: their atoms and detector rows (CAP001 and CAP002 enforce them).
    pub packs: &'a BTreeMap<String, grimble_model::PackPin>,
    /// `[packs.severity]` overrides: atom -> rule id -> `error` or `warn` (CAP001 reads them).
    pub pack_severity: &'a BTreeMap<String, BTreeMap<String, String>>,
    /// The grant approvals ledger; `None` when the repository keeps none (CAP005 off).
    pub grant_ledger: Option<&'a crate::grant_ack::Ledger>,
    /// `[grimble] unknowns`: whether an undecidable capability use gates the run.
    // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
    pub unknowns: grimble_model::Unknowns,
}

impl Cx<'_> {
    /// True when an undecidable capability use in `e` gates the run (`[grimble] unknowns`).
    // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
    pub(crate) fn unknown_gates(&self, e: &Entity) -> bool {
        match self.unknowns {
            grimble_model::Unknowns::Error => true,
            grimble_model::Unknowns::Warn => false,
            grimble_model::Unknowns::TrustedExempt => crate::caps::below_trusted(e),
        }
    }

    /// True when an undecidable use that no node owns gates the run.
    // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
    pub(crate) fn unowned_unknown_gates(&self) -> bool {
        self.unknowns != grimble_model::Unknowns::Warn
    }
}

/// The findings and subject counts of one evaluation.
#[derive(Debug, Default)]
pub struct Output {
    /// Findings in rule order.
    pub findings: Vec<BindFinding>,
    /// Subjects examined per rule.
    pub subjects: BTreeMap<&'static str, usize>,
    /// Capability matrix cell counts per node anchor, keyed by cell spelling (`uses`, `denied`, ...).
    pub matrix: BTreeMap<String, BTreeMap<&'static str, usize>>,
    /// Every capability cell the evaluation judged: grant cells plus CAP001 undeclared and unknown ones.
    pub cells: Vec<crate::caps::GrantCell>,
    /// Index into `cells` of each flagged `(node, atom)` cell, so `push_flagged` is O(1) per use.
    pub(crate) flagged: std::collections::HashMap<(String, String), usize>,
    /// The CLAIM004 certificates of the `never` claims no use refuted, by node (corpus harness).
    pub(crate) never_certs: Vec<(String, grimble_model::proof::Certificate)>,
}

impl Output {
    pub(crate) fn count(&mut self, rule: &'static str, n: usize) {
        *self.subjects.entry(rule).or_default() += n;
    }

    pub(crate) fn fire(
        &mut self,
        rule: &'static str,
        severity: Severity,
        message: String,
        anchor: &str,
        site: Option<(&str, (usize, usize))>,
    ) {
        tracing::debug!(rule, anchor, %message, "rule fires");
        self.findings.push(BindFinding {
            rule,
            severity,
            file: site.map(|(f, _)| f.to_owned()),
            range: site.map(|(_, r)| r),
            message,
            reason: None,
            required: false,
            anchor: anchor.to_owned(),
        });
    }

    pub(crate) fn unresolved(
        &mut self,
        rule: &'static str,
        reason: Reason,
        message: &str,
        anchor: &str,
        site: Option<(&str, (usize, usize))>,
    ) {
        tracing::debug!(rule, anchor, reason = reason.code(), %message, "rule unresolved");
        self.findings
            .push(BindFinding::unresolved(rule, reason, message, anchor, site));
    }

    /// An Unresolved finding that gates the run: the use or edge sits in a node below `trusted`.
    pub(crate) fn unresolved_required(
        &mut self,
        rule: &'static str,
        reason: Reason,
        message: &str,
        anchor: &str,
        site: Option<(&str, (usize, usize))>,
    ) {
        self.unresolved(rule, reason, message, anchor, site);
        if let Some(f) = self.findings.last_mut() {
            f.required = true;
        }
    }
}

fn dir_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(d, _)| d)
}

/// The path part of a symref text.
pub fn path_of(symref: &str) -> &str {
    let p = symref.split('#').next().unwrap_or(symref);
    p.split("::").next().unwrap_or(p)
}

fn qual_of(symref: &str) -> &str {
    symref.split_once("::").map_or("", |(_, q)| q)
}

// frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
// frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
/// True when a unit looks like a test item: in a test path ([`gob_symbols::is_test_path`]), a
/// bracketed qualifier or a `test`/`tests` qualifier. A stand-in for the adapter query `test_items` (Q35).
pub fn is_test_unit(symref: &str) -> bool {
    let path = path_of(symref);
    gob_symbols::is_test_path(path)
        || qual_of(symref).starts_with('[')
        || qual_of(symref)
            .split('.')
            .any(gob_symbols::is_test_module_segment)
}

fn list(items: &[String], max: usize) -> String {
    let mut s = items
        .iter()
        .take(max)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if items.len() > max {
        write!(s, " (+{} more)", items.len() - max).ok();
    }
    s
}

fn first_reason(rs: &[Reason]) -> Reason {
    rs.first().copied().unwrap_or(Reason::UnseenRemainder)
}

fn modeled_paths(cx: &Cx<'_>) -> BTreeSet<String> {
    cx.modeled
        .iter()
        .flat_map(|s| select_files(s, &cx.code.walk))
        .map(|m| m.path)
        .collect()
}

/// Why SYS001 has no subject, or `None` when the model declares a node that could own a file.
///
/// With no node at all, "no node owns this file" is vacuous (every file would read as unowned);
/// with a node, each unowned file is a real finding.
pub fn sys001_inapplicable(model: &Model) -> Option<&'static str> {
    let has = model.entities.values().any(|e| e.kind == EntityKind::Node);
    (!has).then_some("the model declares no node, so no file can be unowned")
}

/// Why SYS002 has no subject, or `None` when an `owns` row or a directive owner exists.
///
/// Subjects: an identity with an owner candidate, so an `owns` clause that matched an identity
/// or a directive owner.
pub fn sys002_inapplicable(rel: &Relation) -> Option<&'static str> {
    let has = !rel.dir_owns.is_empty() || rel.rows.iter().any(|r| r.role == Role::Owns);
    (!has).then_some("no `owns` clause matches an identity and no directive names an owner, so no ownership can tie")
}

/// Why SYS004 has no subject, or `None` when a clause or flow it checks for code exists.
///
/// Subjects: a node `owns` clause, a contract `shape` clause, a claim `evidence` selector that
/// is not itself a checked claim, or a flow.
pub fn sys004_inapplicable(model: &Model) -> Option<&'static str> {
    let has = model
        .entities
        .values()
        .any(|e| e.kind == EntityKind::Flow || e.clauses.iter().any(|c| sys004_clause(e, c)))
        || model
            .plan
            .iter()
            .any(|p| p.clauses.iter().any(|c| c.role == Role::Realization));
    (!has).then_some("the model has no node owns, contract shape, claim evidence selector or flow to check for code")
}

/// Whether SYS004 checks this clause of `e` for code.
fn sys004_clause(e: &Entity, c: &Clause) -> bool {
    match (e.kind, c.role) {
        (EntityKind::Node, Role::Owns) | (EntityKind::Contract, Role::Shape) => true,
        (EntityKind::Claim, Role::Evidence) => !is_checked_claim(e) && c.selector.is_some(),
        _ => false,
    }
}

fn sys001(cx: &Cx<'_>, out: &mut Output) {
    let skip = modeled_paths(cx);
    let mut unowned: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut soft: BTreeMap<(&str, &'static str), (Reason, Vec<String>)> = BTreeMap::new();
    for f in &cx.code.files {
        if crate::frob_owned::is_frob_owned(&f.path, cx.ledger_dir) {
            continue;
        }
        out.count("SYS001", 1);
        let Some(fo) = cx.owners.files.get(&f.path) else {
            continue;
        };
        let (mut owned, mut may, mut hidden) = (false, false, false);
        if fo.expanded {
            for u in &fo.units {
                let Some(uo) = cx.owners.units.get(u) else {
                    continue;
                };
                match &uo.merged.owner {
                    Owner::Must(_) => owned = true,
                    Owner::Unknown(set) if !set.is_empty() => owned = true,
                    Owner::May(_) => may = true,
                    Owner::Unknown(_) => hidden = true,
                    Owner::Foreign => {}
                }
            }
        }
        if owned || skip.contains(&f.path) {
            continue;
        }
        let dir = dir_of(&f.path);
        if may {
            let e = soft
                .entry((dir, Reason::MayOnlyOwner.code()))
                .or_insert((Reason::MayOnlyOwner, Vec::new()));
            e.1.push(f.path.clone());
        } else if hidden {
            let r = hidden_reason(f).unwrap_or(Reason::UnseenRemainder);
            let e = soft.entry((dir, r.code())).or_insert((r, Vec::new()));
            e.1.push(f.path.clone());
        } else {
            unowned.entry(dir).or_default().push(f.path.clone());
        }
    }
    for (dir, mut files) in unowned {
        files.sort();
        out.fire(
            "SYS001",
            Severity::Error,
            format!(
                "{} unowned file(s) in `{dir}`: {}",
                files.len(),
                list(&files, 5)
            ),
            dir,
            None,
        );
    }
    for ((dir, _), (reason, mut files)) in soft {
        files.sort();
        out.unresolved(
            "SYS001",
            reason,
            &format!(
                "{} file(s) in `{dir}` may be unowned: {}",
                files.len(),
                list(&files, 5)
            ),
            dir,
            None,
        );
    }
}

fn owns_anchors(cx: &Cx<'_>) -> BTreeMap<(String, String), Vec<String>> {
    let mut m: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for r in &cx.rel.rows {
        if let (Role::Owns, Some(id), Some(a)) = (r.role, &r.identity, &r.anchor) {
            m.entry((id.clone(), r.entity.clone()))
                .or_default()
                .push(a.clone());
        }
    }
    m
}

fn sys002(cx: &Cx<'_>, out: &mut Output) {
    let anchors = owns_anchors(cx);
    // (file, tied node names, fires) -> identities
    let mut groups: BTreeMap<(String, Vec<String>, bool), Vec<String>> = BTreeMap::new();
    for (sym, uo) in &cx.owners.units {
        if !uo.merged.candidates.is_empty() {
            out.count("SYS002", 1);
        }
        let Some(t) = &uo.merged.tie else { continue };
        let mut names: Vec<String> = t.nodes.iter().map(|(n, _)| n.to_string()).collect();
        names.sort();
        names.dedup();
        groups
            .entry((uo.file.clone(), names, t.fires))
            .or_default()
            .push(sym.clone());
    }
    for ((file, names, fires), ids) in groups {
        let first = &ids[0];
        let spec = cx
            .owners
            .units
            .get(first)
            .and_then(|u| u.merged.tie.as_ref())
            .and_then(|t| t.nodes.first().map(|(_, s)| s.components()));
        let clauses: Vec<String> = names
            .iter()
            .flat_map(|n| {
                anchors
                    .get(&(first.clone(), n.clone()))
                    .cloned()
                    .unwrap_or_default()
            })
            .collect();
        let msg = format!(
            "{} identity(ies) in `{file}` are owned equally by {} (specificity {spec:?}; clauses {}); first: {first}",
            ids.len(),
            names.join(" and "),
            clauses.join(", "),
        );
        if fires {
            out.fire(
                "SYS002",
                Severity::Error,
                msg,
                &format!("{file}|{}", names.join("|")),
                None,
            );
        } else {
            out.unresolved(
                "SYS002",
                Reason::MayOnlyOwner,
                &format!("{msg}; a May row is in the tie, so it may not be one"),
                &format!("{file}|{}", names.join("|")),
                None,
            );
        }
    }
}

/// The identities the `must` rows of one entity and role name.
fn singleton_rows(cx: &Cx<'_>, e: &Entity, role: Role) -> BTreeSet<String> {
    singleton_rows_by_clause(cx, e, role)
        .into_values()
        .flatten()
        .collect()
}

/// The identities the `must` rows of one entity and role name, grouped by the clause that produced them.
fn singleton_rows_by_clause(
    cx: &Cx<'_>,
    e: &Entity,
    role: Role,
) -> BTreeMap<Option<String>, BTreeSet<String>> {
    let mut by_clause: BTreeMap<Option<String>, BTreeSet<String>> = BTreeMap::new();
    for r in cx.rel.rows.iter().filter(|r| {
        r.entity == e.anchor
            && r.role == role
            && r.status == Status::Must
            && r.source != Source::Residual
    }) {
        if let Some(id) = &r.identity {
            by_clause
                .entry(r.anchor.clone())
                .or_default()
                .insert(id.clone());
        }
    }
    by_clause
}

fn sys003(cx: &Cx<'_>, out: &mut Output) {
    out.count("SYS003", cx.rel.operands);
    out.findings.extend(cx.rel.findings.iter().cloned());
    for (sym, uo) in &cx.owners.units {
        let m = &uo.merged;
        if let Some(nodes) = &m.directive_directive {
            let names: Vec<String> = nodes.iter().map(ToString::to_string).collect();
            out.fire(
                "SYS003",
                Severity::Error,
                format!("directive-directive: directives give `{sym}` several owners: {}; its owner is Unknown", names.join(", ")),
                sym,
                cx.rel.dir_owns.get(sym).and_then(|d| d.first()).map(|d| (d.file.as_str(), d.range)),
            );
        }
        if let Some((x, top)) = &m.directive_selector {
            let sel: Vec<String> = top
                .iter()
                .map(|(n, s)| format!("{n} {:?}", s.components()))
                .collect();
            let message = if m.directive_outside {
                let owner = if sel.is_empty() {
                    "no node owns it".to_owned()
                } else {
                    format!("the selectors name {}", sel.join(", "))
                };
                format!(
                    "directive-selector: a directive names `{x}` for `{sym}` but no `owns` selector of `{x}` reaches it, so the directive is ignored and the selector owner stands ({owner}); add the selector to the model instead"
                )
            } else {
                format!(
                    "directive-selector: a directive makes `{x}` own `{sym}` but the most specific selectors name {}; the owner stays `{x}`",
                    sel.join(", ")
                )
            };
            out.fire(
                "SYS003",
                Severity::Error,
                message,
                sym,
                cx.rel
                    .dir_owns
                    .get(sym)
                    .and_then(|d| d.first())
                    .map(|d| (d.file.as_str(), d.range)),
            );
        }
    }
    for e in cx.model.entities.values() {
        for role in [Role::Shape, Role::Runnable, Role::Ref] {
            if e.clauses_of(role).next().is_none() {
                continue;
            }
            let by_clause = singleton_rows_by_clause(cx, e, role);
            // A runnable names one test unit per clause (one runner id each), so it is
            // judged per clause; shape and ref are singletons of the whole role.
            let groups: Vec<(Option<String>, BTreeSet<String>)> = if role == Role::Runnable {
                e.clauses_of(role)
                    .map(|c| {
                        let ids = by_clause.get(&Some(c.anchor.clone())).cloned();
                        (Some(c.anchor.clone()), ids.unwrap_or_default())
                    })
                    .collect()
            } else {
                vec![(None, by_clause.into_values().flatten().collect())]
            };
            for (clause_anchor, ids) in groups {
                out.count("SYS003", 1);
                if ids.len() < 2 {
                    continue;
                }
                let site = e
                    .clauses_of(role)
                    .find(|c| clause_anchor.as_ref().is_none_or(|a| *a == c.anchor))
                    .map(|c| (c.file.as_str(), (c.span.start, c.span.end)));
                let names: Vec<String> = ids.into_iter().collect();
                out.fire(
                    "SYS003",
                    Severity::Error,
                    format!(
                        "ambiguous-singleton: {} `{}` must name exactly one identity but names {}",
                        e.anchor,
                        role.as_str(),
                        names.join(", ")
                    ),
                    &clause_anchor.unwrap_or_else(|| format!("{}/{}", e.anchor, role.as_str())),
                    site,
                );
            }
        }
        end_owner(cx, e, out);
    }
}

/// Units named in an end-owner message before it folds the rest into `(+N more)`.
const END_OWNER_SAMPLE: usize = 3;

/// The end-owner units of one flow clause that break (or may break) the flow's endpoint.
#[derive(Default)]
struct EndOwnerGroup {
    /// Units owned by a node other than the endpoint, with that owner (sorted by unit).
    wrong: Vec<(String, String)>,
    /// Units whose owner is only May or Unknown and not known to be the endpoint.
    maybe: Vec<String>,
}

/// Name `units` as `count` plus a bounded sample, e.g. `3 units (a, b, c)` or `5 units (a, b, c; +2 more)`.
fn unit_sample(units: &[&str]) -> String {
    let shown: Vec<&str> = units.iter().take(END_OWNER_SAMPLE).copied().collect();
    let mut s = format!("{} units (", units.len());
    for (i, u) in shown.iter().enumerate() {
        write!(s, "{}`{u}`", if i == 0 { "" } else { ", " }).ok();
    }
    if units.len() > shown.len() {
        write!(s, "; +{} more", units.len() - shown.len()).ok();
    }
    s.push(')');
    s
}

fn end_owner(cx: &Cx<'_>, flow: &Entity, out: &mut Output) {
    let Some((from, to)) = &flow.ends else { return };
    for (role, end) in [(Role::Producer, from), (Role::Consumer, to)] {
        let Some(end) = end else { continue };
        if cx.model.entities.get(end).is_some_and(|n| n.external) {
            continue;
        }
        if flow.clauses_of(role).next().is_some() {
            out.count("SYS003", 1);
        }
        let mut group = EndOwnerGroup::default();
        for sym in singleton_rows(cx, flow, role) {
            let Some(uo) = cx.owners.units.get(&sym) else {
                continue;
            };
            match &uo.merged.owner {
                Owner::Must(n) if n.as_str() != end => group.wrong.push((sym, n.to_string())),
                Owner::May(set) | Owner::Unknown(set)
                    if set.iter().any(|n| n.as_str() != end) && !set.is_empty() =>
                {
                    group.maybe.push(sym);
                }
                _ => {}
            }
        }
        let site = flow
            .clauses_of(role)
            .next()
            .map(|c| (c.file.as_str(), (c.span.start, c.span.end)));
        end_owner_findings(flow, role, end, &group, site, out);
    }
}

/// Emit the end-owner findings of one clause: per unit for a single unit, one grouped finding otherwise.
fn end_owner_findings(
    flow: &Entity,
    role: Role,
    end: &str,
    group: &EndOwnerGroup,
    site: Option<(&str, (usize, usize))>,
    out: &mut Output,
) {
    let role_name = role.as_str();
    match group.wrong.as_slice() {
        [] => {}
        [(sym, n)] => out.fire(
            "SYS003",
            Severity::Error,
            format!(
                "end-owner: the {role_name} of {} is `{sym}`, owned by `{n}`, not by `{end}`",
                flow.anchor
            ),
            &format!("{}/{role_name}|{sym}", flow.anchor),
            site,
        ),
        many => {
            let mut owners: BTreeMap<&str, usize> = BTreeMap::new();
            for (_, n) in many {
                *owners.entry(n.as_str()).or_default() += 1;
            }
            let by: Vec<String> = owners.iter().map(|(n, c)| format!("`{n}` ({c})")).collect();
            let units: Vec<&str> = many.iter().map(|(u, _)| u.as_str()).collect();
            tracing::debug!(flow = %flow.anchor, role = role_name, units = units.len(), "end-owner findings folded per clause");
            out.fire(
                "SYS003",
                Severity::Error,
                format!(
                    "end-owner: the {role_name} clause of {} reaches {}, none owned by `{end}`; owners: {}; per-unit rows are in the bindings of `check --json`",
                    flow.anchor,
                    unit_sample(&units),
                    by.join(", ")
                ),
                &format!("{}/{role_name}|end-owner", flow.anchor),
                site,
            );
        }
    }
    match group.maybe.as_slice() {
        [] => {}
        [sym] => out.unresolved(
            "SYS003",
            Reason::MayOnlyOwner,
            &format!("end-owner: the owner of `{sym}` (the {role_name} of {}) is not known to be `{end}`", flow.anchor),
            &format!("{}/{role_name}|{sym}", flow.anchor),
            site,
        ),
        many => {
            let units: Vec<&str> = many.iter().map(String::as_str).collect();
            out.unresolved(
                "SYS003",
                Reason::MayOnlyOwner,
                &format!(
                    "end-owner: the owner of {} (the {role_name} clause of {}) is not known to be `{end}`; per-unit rows are in the bindings of `check --json`",
                    unit_sample(&units),
                    flow.anchor
                ),
                &format!("{}/{role_name}|end-owner-maybe", flow.anchor),
                site,
            );
        }
    }
}

fn clause_result<'a>(cx: &'a Cx<'_>, anchor: &str) -> Option<&'a ClauseResult> {
    cx.rel.clauses.iter().find(|c| c.clause.anchor == anchor)
}

/// SYS004 on the `realization` clauses of impls and pages (grmb-spec 11.7): an empty selection
/// is listed again as the `unbound_impl` obligation, not as a second finding.
fn sys004_plan(cx: &Cx<'_>, out: &mut Output) {
    for p in &cx.model.plan {
        for c in p.clauses.iter().filter(|c| c.role == Role::Realization) {
            let Some(r) = clause_result(cx, &c.anchor) else {
                continue;
            };
            out.count("SYS004", 1);
            let site = Some((c.file.as_str(), (c.span.start, c.span.end)));
            if r.files_matched == 0 && r.hidden.is_empty() {
                tracing::debug!(clause = %c.anchor, "selector path matches no file; MDL005 owns this");
            } else if r.hi_empty() {
                out.fire(
                    "SYS004",
                    Severity::Error,
                    format!("{} matches no unit and hides none", c.anchor),
                    &c.anchor,
                    site,
                );
            } else if r.lo() == 0 {
                let reason = if r.hidden.is_empty() {
                    Reason::MayOnlyOwner
                } else {
                    first_reason(&r.hidden)
                };
                out.unresolved(
                    "SYS004",
                    reason,
                    &format!("{} matches only May rows or hidden units", c.anchor),
                    &c.anchor,
                    site,
                );
            }
        }
    }
}

fn sys004(cx: &Cx<'_>, out: &mut Output) {
    sys004_plan(cx, out);
    for e in cx.model.entities.values() {
        for c in &e.clauses {
            if !sys004_clause(e, c) {
                continue;
            }
            let Some(r) = clause_result(cx, &c.anchor) else {
                continue;
            };
            out.count("SYS004", 1);
            let site = Some((c.file.as_str(), (c.span.start, c.span.end)));
            if r.files_matched == 0 && r.hidden.is_empty() {
                tracing::debug!(clause = %c.anchor, "selector path matches no file; MDL005 owns this");
            } else if r.hi_empty() {
                if e.infer_requested {
                    out.unresolved(
                        "SYS004",
                        Reason::InferenceUnavailable,
                        &format!(
                            "{} matches no code and asked for pack inference, which cannot run yet",
                            c.anchor
                        ),
                        &c.anchor,
                        site,
                    );
                } else {
                    out.fire(
                        "SYS004",
                        Severity::Error,
                        format!("{} matches no unit and hides none", c.anchor),
                        &c.anchor,
                        site,
                    );
                }
            } else if r.lo() == 0 {
                let reason = if r.hidden.is_empty() {
                    Reason::MayOnlyOwner
                } else {
                    first_reason(&r.hidden)
                };
                out.unresolved(
                    "SYS004",
                    reason,
                    &format!("{} matches only May rows or hidden units", c.anchor),
                    &c.anchor,
                    site,
                );
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum End {
    Bound,
    Maybe(Reason),
    Empty,
    Future,
}

fn end_state(cx: &Cx<'_>, flow: &Entity, role: Role) -> End {
    let rows: Vec<_> = cx
        .rel
        .rows
        .iter()
        .filter(|r| r.entity == flow.anchor && r.role == role)
        .collect();
    if rows
        .iter()
        .any(|r| r.status == Status::Must && r.source != Source::Residual)
    {
        return End::Bound;
    }
    if let Some(r) = rows.first() {
        let reason = if rows.iter().any(|r| r.source == Source::Residual) {
            first_reason(
                &cx.rel
                    .clauses
                    .iter()
                    .filter(|c| c.entity == flow.anchor && c.clause.role == role)
                    .flat_map(|c| c.hidden.clone())
                    .collect::<Vec<_>>(),
            )
        } else {
            let _ = r;
            Reason::MayOnlyOwner
        };
        return End::Maybe(reason);
    }
    unbound_end(cx, flow, role)
}

/// The state of an end with no rows: `Future` when its clauses matched no file, else `Empty`.
fn unbound_end(cx: &Cx<'_>, flow: &Entity, role: Role) -> End {
    let clauses: Vec<_> = cx
        .rel
        .clauses
        .iter()
        .filter(|c| c.entity == flow.anchor && c.clause.role == role)
        .collect();
    if !clauses.is_empty() && clauses.iter().all(|c| c.files_matched == 0) {
        End::Future
    } else {
        End::Empty
    }
}

/// Names the selectors of an empty end whose file was found but whose symbol was not, so the
/// reader learns the symbol did not resolve rather than that the end is merely unbound.
// frob:ticket 01M9R5GQDX3XAD6PBQ11BJS961
fn unresolved_hint(cx: &Cx<'_>, flow: &Entity, role: Role) -> String {
    let missing: Vec<&str> = cx
        .rel
        .clauses
        .iter()
        .filter(|c| c.entity == flow.anchor && c.clause.role == role)
        .filter(|c| c.files_matched > 0 && c.matches.is_empty() && c.hidden.is_empty())
        .filter_map(|c| c.clause.selector_text.as_deref())
        .filter(|t| t.contains("::"))
        .collect();
    if missing.is_empty() {
        return String::new();
    }
    format!(
        "; the file was found but the symbol did not resolve: {}",
        missing
            .iter()
            .map(|t| format!("`{t}`"))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn expected(model: &Model, flow: &Entity, role: Role) -> bool {
    let Some((from, to)) = &flow.ends else {
        return false;
    };
    let end = if role == Role::Producer { from } else { to };
    end.as_ref()
        .and_then(|a| model.entities.get(a))
        .is_some_and(|n| n.owns_code() && !n.external)
}

/// Why SYS003 has no subject, or `None` when the model or the code gives it one.
///
/// Subjects: an operand (`grimble:binds`), a `shape`, `ref` or `runnable` clause, a directive
/// owner, or a flow `producer`/`consumer` clause.
pub fn sys003_inapplicable(model: &Model, rel: &Relation) -> Option<&'static str> {
    let has = rel.operands > 0
        || !rel.dir_owns.is_empty()
        || model.entities.values().any(|e| {
            e.clauses.iter().any(|c| {
                matches!(
                    c.role,
                    Role::Shape | Role::Runnable | Role::Ref | Role::Producer | Role::Consumer
                )
            })
        });
    (!has).then_some(
        "the model has no operand, directive owner, shape, ref, runnable, producer or consumer clause to examine",
    )
}

/// Why SYS009 has no subject, or `None` when a flow end's node owns code.
pub fn sys009_inapplicable(model: &Model) -> Option<&'static str> {
    let has = model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Flow)
        .any(|f| expected(model, f, Role::Producer) || expected(model, f, Role::Consumer));
    (!has).then_some("the model declares no flow whose endpoint node owns code")
}

/// Why SYS010 has no subject, or `None` when a claim that writes evidence and is not assumed exists.
pub fn sys010_inapplicable(model: &Model) -> Option<&'static str> {
    let has = model.entities.values().any(is_checked_claim);
    (!has).then_some("the model declares no claim that writes evidence and is not assumed")
}

/// Why SYS011 has no subject, or `None` when a vmodel `ref` or `runnable` clause exists.
pub fn sys011_inapplicable(model: &Model) -> Option<&'static str> {
    let has = model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Vmodel)
        .any(|e| {
            e.clauses
                .iter()
                .any(|c| matches!(c.role, Role::Ref | Role::Runnable))
        });
    (!has).then_some("the model declares no vmodel ref or runnable clause")
}

// frob:ticket 01MA0DKBJ3MGMA3NF5RFN7S63N
/// A claim that writes evidence and is not assumed: its checker did not decide it alone, so the
/// evidence it cites must be real (evidence-strength.md 8).
fn is_checked_claim(e: &Entity) -> bool {
    e.kind == EntityKind::Claim && !e.assumed && e.clauses_of(Role::Evidence).next().is_some()
}

// frob:ticket 01M9ME7K5A7HM2ZQH5EY0WW65C
// frob:ticket 01M9R5GQDX3XAD6PBQ11BJS961
fn flows(cx: &Cx<'_>, out: &mut Output) {
    for f in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Flow)
    {
        let (p, c) = (
            end_state(cx, f, Role::Producer),
            end_state(cx, f, Role::Consumer),
        );
        let (pe, ce) = (
            expected(cx.model, f, Role::Producer),
            expected(cx.model, f, Role::Consumer),
        );
        out.count("SYS009", usize::from(pe) + usize::from(ce));
        let site = Some((f.file.as_str(), (f.span.start, f.span.end)));
        let empty = |s: End| matches!(s, End::Empty | End::Future);
        out.count("SYS004", 1);
        if empty(p) && empty(c) {
            if p == End::Future && c == End::Future {
                continue;
            }
            if (p == End::Empty && pe) || (c == End::Empty && ce) {
                if f.infer_requested {
                    out.unresolved("SYS004", Reason::InferenceUnavailable, &format!("{} has no code at either end and asked for pack inference, which cannot run yet", f.anchor), &f.anchor, site);
                } else {
                    out.fire(
                        "SYS004",
                        Severity::Error,
                        format!(
                            "{} is a flow without code: neither end binds anything; add `producer \"PATH::symbol\";` and `consumer \"PATH::symbol\";` to the flow",
                            f.anchor
                        ),
                        &f.anchor,
                        site,
                    );
                }
            }
            continue;
        }
        for (role, state, exp) in [(Role::Producer, p, pe), (Role::Consumer, c, ce)] {
            if !exp {
                continue;
            }
            let anchor = format!("{}/{}", f.anchor, role.as_str());
            match state {
                End::Empty if f.infer_requested => out.unresolved("SYS009", Reason::InferenceUnavailable, &format!("the {} end of {} is unbound and asked for pack inference, which cannot run yet", role.as_str(), f.anchor), &anchor, site),
                End::Empty => out.fire("SYS009", Severity::Error, format!("the {} end of {} binds no code while the other end does{}", role.as_str(), f.anchor, unresolved_hint(cx, f, role)), &anchor, site),
                End::Maybe(reason) => out.unresolved("SYS009", reason, &format!("the {} end of {} binds only May rows or hidden units", role.as_str(), f.anchor), &anchor, site),
                End::Bound | End::Future => {}
            }
        }
    }
}

/// Facts gathered while walking the modeled selectors.
#[derive(Default)]
struct Modeled {
    unknown_vis: BTreeMap<String, usize>,
    may_sel: BTreeMap<String, usize>,
    seen: BTreeSet<String>,
}

const CODE_KINDS: [SymbolKind; 10] = [
    SymbolKind::Module,
    SymbolKind::Function,
    SymbolKind::Method,
    SymbolKind::Struct,
    SymbolKind::Enum,
    SymbolKind::Trait,
    SymbolKind::Const,
    SymbolKind::Static,
    SymbolKind::TypeAlias,
    SymbolKind::Macro,
];

fn modeled_unit(
    cx: &Cx<'_>,
    f: &crate::code::CodeFile,
    text: &str,
    acc: &mut Modeled,
    out: &mut Output,
) {
    let Some(syms) = f.symbols() else { return };
    if f.fidelity < Fidelity::F2 {
        *acc.unknown_vis.entry(f.path.clone()).or_default() += 1;
        return;
    }
    let Some(rec) = syms.symbols.iter().find(|s| s.symref.to_string() == text) else {
        return;
    };
    if !CODE_KINDS.contains(&rec.kind) {
        return;
    }
    out.count("SYS005", 1);
    if rec.visibility != Visibility::Public {
        return;
    }
    let Some(uo) = cx.owners.units.get(text) else {
        return;
    };
    let range = (
        u32::from(rec.span.start()) as usize,
        u32::from(rec.span.end()) as usize,
    );
    let site = Some((f.path.as_str(), range));
    match &uo.merged.owner {
        Owner::Foreign => out.fire(
            "SYS005",
            Severity::Error,
            format!("public unit `{text}` is in a modeled selector and no node owns it"),
            text,
            site,
        ),
        Owner::May(_) => out.unresolved(
            "SYS005",
            Reason::MayOnlyOwner,
            &format!("public unit `{text}` may be unowned"),
            text,
            site,
        ),
        Owner::Unknown(set) if set.is_empty() => out.unresolved(
            "SYS005",
            Reason::UnseenRemainder,
            &format!("public unit `{text}` may be claimed by a hidden unit"),
            text,
            site,
        ),
        Owner::Must(_) | Owner::Unknown(_) => {}
    }
}

fn sys005(cx: &Cx<'_>, out: &mut Output) {
    if cx.modeled.is_empty() {
        return;
    }
    out.subjects.entry("SYS005").or_default();
    let mut acc = Modeled::default();
    for sel in cx.modeled {
        for m in select_files(sel, &cx.code.walk) {
            let Some(f) = cx.code.file(&m.path) else {
                continue;
            };
            let Some(folded) = f.folded() else {
                *acc.unknown_vis.entry(f.path.clone()).or_default() += 1;
                continue;
            };
            for u in select(sel, &folded.term, &folded.scopes, &cx.code.walk).matches {
                let text = u.symref.to_string();
                if u.status != gob_ir::Status::Must {
                    *acc.may_sel.entry(f.path.clone()).or_default() += 1;
                } else if acc.seen.insert(text.clone()) {
                    modeled_unit(cx, f, &text, &mut acc, out);
                }
            }
        }
    }
    for (path, n) in acc.unknown_vis {
        out.unresolved(
            "SYS005",
            Reason::Fidelity,
            &format!("{n} unit(s) of `{path}` have no known visibility at this fidelity"),
            &path,
            None,
        );
    }
    for (path, n) in acc.may_sel {
        out.unresolved(
            "SYS005",
            Reason::MayOnlyOwner,
            &format!("{n} unit(s) of `{path}` are in the modeled selector only at May"),
            &path,
            None,
        );
    }
}

fn sys010(cx: &Cx<'_>, out: &mut Output) {
    for e in cx.model.entities.values() {
        if !is_checked_claim(e) {
            continue;
        }
        out.count("SYS010", 1);
        let site = e
            .clauses_of(Role::Evidence)
            .next()
            .map_or((e.file.as_str(), (e.span.start, e.span.end)), |c| {
                (c.file.as_str(), (c.span.start, c.span.end))
            });
        let rows: Vec<_> = cx
            .rel
            .rows
            .iter()
            .filter(|r| r.entity == e.anchor && r.role == Role::Evidence)
            .collect();
        let from_ref = |r: &crate::types::Row| {
            e.clauses
                .iter()
                .any(|c| Some(&c.anchor) == r.anchor.as_ref() && c.symref.is_some())
        };
        let clean = rows.iter().any(|r| {
            r.status == Status::Must
                && r.source != Source::Residual
                && (from_ref(r) || r.identity.as_deref().is_some_and(is_test_unit))
        });
        if clean {
            continue;
        }
        if rows
            .iter()
            .any(|r| r.status == Status::May && r.identity.as_deref().is_some_and(is_test_unit))
        {
            out.unresolved(
                "SYS010",
                Reason::MayOnlyOwner,
                &format!("{} has test evidence only at May", e.anchor),
                &e.anchor,
                Some(site),
            );
        } else if rows.iter().any(|r| r.source == Source::Residual) {
            let reason = first_reason(
                &cx.rel
                    .clauses
                    .iter()
                    .filter(|c| c.entity == e.anchor)
                    .flat_map(|c| c.hidden.clone())
                    .collect::<Vec<_>>(),
            );
            out.unresolved(
                "SYS010",
                reason,
                &format!("{} has evidence in files that hide units", e.anchor),
                &e.anchor,
                Some(site),
            );
        } else {
            out.fire(
                "SYS010",
                Severity::Error,
                format!("{} is a claim whose cited evidence is no test", e.anchor),
                &e.anchor,
                Some(site),
            );
        }
    }
}

/// The real test ids of one file as `(qualifier text, selector spelling)` pairs.
fn real_ids(file: &crate::code::CodeFile) -> Vec<(String, String)> {
    if let Some(lang) = gob_languages::Language::detect(&file.path) {
        let ids = file
            .source()
            .map(|t| gob_languages::js_test_ids(lang, &t))
            .unwrap_or_default();
        if !ids.is_empty() {
            return ids
                .into_iter()
                .map(|id| {
                    let spelled = format!("{}::[{id}]", file.path);
                    (id, spelled)
                })
                .collect();
        }
    }
    let Some(folded) = file.folded() else {
        return Vec::new();
    };
    folded
        .term
        .units()
        .into_iter()
        .map(|u| u.symref.to_string())
        .filter(|s| is_test_unit(s))
        .map(|s| (qual_of(&s).to_owned(), s))
        .collect()
}

/// A `; nearest real id: ...` suffix naming the closest test id of the clause's files, or empty.
// frob:ticket 01M9R5EM9XMGQV2W12H3GFCG9Q
fn nearest_hint(cx: &Cx<'_>, c: &crate::model::Clause) -> String {
    let Some(sel) = c.selector.as_ref() else {
        return String::new();
    };
    let Some(glob) = sel.literal() else {
        return String::new();
    };
    let Some(want) = glob.qual() else {
        return String::new();
    };
    let want = want
        .strip_prefix('[')
        .and_then(|w| w.strip_suffix(']'))
        .unwrap_or(want);
    let wanted = want.chars().count();
    let reach = (wanted / 2).max(3);
    let best = gob_walk::select_files(sel, &cx.code.walk)
        .iter()
        .filter_map(|m| cx.code.file(&m.path))
        .flat_map(real_ids)
        .filter(|(q, _)| q.chars().count().abs_diff(wanted) <= reach)
        .map(|(q, spelled)| (gob_text::edit_distance(want, &q), spelled))
        .min_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    match best {
        Some((d, spelled)) if d <= reach => {
            tracing::debug!(clause = %c.anchor, %spelled, d, "nearest real id");
            format!("; nearest real id: `{spelled}`")
        }
        _ => String::new(),
    }
}

fn sys011(cx: &Cx<'_>, out: &mut Output) {
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Vmodel)
    {
        for c in e
            .clauses
            .iter()
            .filter(|c| matches!(c.role, Role::Ref | Role::Runnable))
        {
            let Some(r) = clause_result(cx, &c.anchor) else {
                continue;
            };
            out.count("SYS011", 1);
            let site = Some((c.file.as_str(), (c.span.start, c.span.end)));
            let tests = r
                .matches
                .iter()
                .filter(|(h, _)| h.status == Status::Must && is_test_unit(&h.symref))
                .count();
            let good = if c.role == Role::Runnable {
                tests >= 1
            } else {
                r.lo() >= 1
            };
            if good {
                continue;
            }
            if !r.hidden.is_empty() {
                out.unresolved(
                    "SYS011",
                    first_reason(&r.hidden),
                    &format!("{} may point into units its file hides", c.anchor),
                    &c.anchor,
                    site,
                );
            } else if r.may() > 0 {
                out.unresolved(
                    "SYS011",
                    Reason::MayOnlyOwner,
                    &format!("{} resolves only at May", c.anchor),
                    &c.anchor,
                    site,
                );
            } else if r.files_matched == 0 {
                tracing::debug!(clause = %c.anchor, "link target file is not in the walk; no finding");
            } else if c.role == Role::Runnable && r.lo() > 0 {
                out.fire(
                    "SYS011",
                    Severity::Error,
                    format!("{} selects no test unit{}", c.anchor, nearest_hint(cx, c)),
                    &c.anchor,
                    site,
                );
            } else {
                out.fire(
                    "SYS011",
                    Severity::Error,
                    format!(
                        "{} resolves to nothing although its file is in the walk{}",
                        c.anchor,
                        nearest_hint(cx, c)
                    ),
                    &c.anchor,
                    site,
                );
            }
        }
    }
}

/// Evaluate every binding rule.
pub fn evaluate(cx: &Cx<'_>) -> Output {
    let mut out = Output::default();
    for rule in [
        "SYS001", "SYS002", "SYS003", "SYS004", "SYS009", "SYS010", "SYS011", "SYS012", "SYS013",
        "SYS014", "CAP001", "CAP002", "CAP004",
    ] {
        out.subjects.entry(rule).or_default();
    }
    sys001(cx, &mut out);
    sys002(cx, &mut out);
    sys003(cx, &mut out);
    sys004(cx, &mut out);
    flows(cx, &mut out);
    sys005(cx, &mut out);
    sys010(cx, &mut out);
    sys011(cx, &mut out);
    crate::edges::sys013(cx, &mut out);
    crate::edges::sys014(cx, &mut out);
    crate::caps::evaluate(cx, &mut out);
    crate::grant_ack::evaluate(cx, &mut out);
    tracing::info!(findings = out.findings.len(), "binding rules evaluated");
    out
}
