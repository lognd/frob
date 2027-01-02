//! The model-side facts of a run: items, exceptions and file status, read from the `.grmb` files.
//!
//! Everything here is derived from `grimble-model` and is deterministic: rows are sorted by
//! anchor (items) or by file and offset (exceptions), so two runs print equal documents.

use std::collections::BTreeMap;

use gob_ir::DIGEST_SCHEME;
use gob_rules::{BoundException, Exception, ExceptionKind, RuleId};
use grimble_model::ast::{ClauseKind, EntityKind, ExcKind, FileStatus, Header, Spanned, Value};
use grimble_model::model::{Index, LoadedRoot, load_roots};
use grimble_model::plan_index::PlanModel;
use grimble_model::text::selector_text;
use grimble_model::{ModelFiles, fold_file, parse_file};
use serde_json::{Value as Json, json};

/// A `frob:` directive written in a `.grmb` file, handed to frob unparsed (sibling-contract 3.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectiveRow {
    /// The verb after `frob:`.
    pub verb: String,
    /// The raw argument text.
    pub args: String,
    /// 1-based line of the directive.
    pub line: u32,
    /// Byte range of the directive text.
    pub range: (usize, usize),
}

/// One declared model item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityRow {
    /// `kind/full-name`, the target of a `design:` link.
    pub anchor: String,
    /// Item kind keyword.
    pub kind: String,
    /// Declared name.
    pub name: String,
    /// The model (module) name, empty when the root declares none.
    pub module: String,
    /// Repo-relative file.
    pub file: String,
    /// 1-based line of the item.
    pub line: u32,
    /// Byte range of the whole item.
    pub range: (usize, usize),
    /// Former names (`renamed_from`).
    pub renamed_from: Vec<String>,
    /// `frob:` directives bound to the item or one of its clauses.
    pub directives: Vec<DirectiveRow>,
}

/// One parsed exception clause with the region it covers.
#[derive(Debug, Clone)]
pub struct ExceptionRow {
    /// Stable hex id from kind, rule and site.
    pub id: String,
    /// `accept`, `defer` or `hotfix`.
    pub kind: &'static str,
    /// The excepted rule id as written.
    pub rule: String,
    /// The target: an item anchor or the `on` path as written.
    pub on: String,
    /// File the exception is written in.
    pub file: String,
    /// 1-based line.
    pub line: u32,
    /// The `because=` text, verbatim.
    pub because: String,
    /// The `until=` date, if written.
    pub until: Option<String>,
    /// The `ticket=` value, verbatim; on an `accept` it is the exit event (live while the ticket is open).
    pub ticket: Option<String>,
    /// Why an `accept` of a non-capability rule no longer silences (no exit, expired, ticket closed or unreadable); `None` while live.
    // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
    pub lapsed: Option<String>,
    /// The binding `gob_rules` matches findings against, when the rule id is well formed.
    pub bound: Option<BoundException>,
    /// A non-capability `accept` of a vouchable rule (`grimble_model::check::VOUCHABLE_RULES`) that names a fitting `reason=` and a site `at=`: the only form that parks an Unresolved finding (EXC016).
    pub vouches: bool,
    /// The `reason=` code a vouching accept names (the kind of unknown it parks); `None` unless `vouches`.
    pub reason: Option<String>,
    /// A capability exception with `atom=` and no `at=`: it covers every use of the atom in the node (debt-forms.md 6.2).
    pub atom_wide: bool,
}

/// One matrix-build template excuse (grmb-spec 4.7), as listed in `template_excuses`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateExcuseRow {
    /// The template's full name.
    pub template: String,
    /// The excused atom as written.
    pub atom: String,
    /// The `for` selector as written (empty when missing, which MDL008 reports).
    pub selector: String,
    /// The `because=` text, verbatim (empty when missing).
    pub because: String,
    /// `model:TEMPLATE` (pack templates are not loaded yet).
    pub source: String,
}

/// How one `.grmb` file was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    /// Repo-relative path.
    pub path: String,
    /// `parsed`, `opaque` or `refused`.
    pub status: &'static str,
    /// Why, for `opaque` and `refused`.
    pub reason: Option<String>,
    /// Syntax holes in the file.
    pub holes: usize,
}

/// Everything the document and the verbs need from the model.
#[derive(Debug, Clone, Default)]
pub struct ModelView {
    /// Number of `.grmb` files supplied.
    pub files: usize,
    /// Items sorted by anchor then file.
    pub entities: Vec<EntityRow>,
    /// Exceptions sorted by file then line.
    pub exceptions: Vec<ExceptionRow>,
    /// Template excuses sorted by `(template, atom)`.
    pub template_excuses: Vec<TemplateExcuseRow>,
    /// One row per file, sorted by path.
    pub file_rows: Vec<FileRow>,
    /// Declared flows as model edges, sorted by source, target and contract.
    flow_edges: Vec<FlowEdge>,
}

/// One declared flow, read as an edge from its source node to its target node.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct FlowEdge {
    /// Anchor of the source node.
    from: String,
    /// Anchor of the target node.
    to: String,
    /// Anchor of the flow's contract, when it names one.
    contract: Option<String>,
}

/// 1-based line of byte `offset` in `text`.
fn line_of(text: &str, offset: usize) -> u32 {
    u32::try_from(gob_text::line_of(text, offset)).unwrap_or(u32::MAX)
}

fn str_of(v: &Spanned<Value>) -> Option<String> {
    match &v.value {
        Value::Str(s) | Value::Date(s) => Some(s.clone()),
        _ => None,
    }
}

fn exception_id(kind: &str, rule: &str, file: &str, start: usize) -> String {
    let mut h = blake3::Hasher::new();
    for part in [kind, rule, file] {
        h.update(part.as_bytes());
        h.update(b"\0");
    }
    h.update(&start.to_le_bytes());
    h.finalize().to_hex().as_str()[..16].to_owned()
}

fn bound_kind(kind: ExcKind) -> ExceptionKind {
    match kind {
        // The rule-form `exempt` is permanent; frob's kinds have no separate word for it yet (debt-forms.md D5).
        ExcKind::Accept | ExcKind::Exempt => ExceptionKind::Accept,
    }
}

/// Where an exception is written and what it covers.
struct Site<'a> {
    file: &'a str,
    text: &'a str,
    start: usize,
    on: String,
    cover_file: &'a str,
    cover: (usize, usize),
    /// The anchor of the one `where`-claim member an `accept ... on C[X, Y]` names, resolved; `None` when it names none.
    member: Option<String>,
}

// frob:ticket 01MAFY8J81GSF02B94AZ5XZ8EV
// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
fn exception_row(x: &grimble_model::ast::Exception, site: &Site<'_>) -> ExceptionRow {
    let attr = |k: &str| {
        x.attrs
            .iter()
            .find(|a| a.key.text == k)
            .and_then(|a| str_of(&a.value))
    };
    let kind = x.kind.keyword();
    let because = attr("because").unwrap_or_default();
    let ticket = attr("ticket");
    let until = attr("until");
    let atom_wide = grimble_model::check::is_cap_exception_rule(&x.rule.text)
        && attr("atom").is_some()
        && attr("at").is_none();
    // A CAP exception silences one atom, decided by the capability pass itself (CAP005 audits it);
    // binding it over the whole entity range would silence every atom of the rule.
    let bound = x
        .rule
        .text
        .parse::<RuleId>()
        .ok()
        .filter(|_| !grimble_model::check::is_cap_exception_rule(&x.rule.text))
        // frob:ticket 01MB9N5HT87Y0KBT2XFQ21BWS3
        // An accept on `C[X, Y]` binds to that one member: every member finding of C shares C's span, so
        // the cover also names the member anchor and a finding of any other member stays in force. A
        // written member that did not resolve to a member of the claim binds nothing (fails closed).
        .filter(|_| x.member.is_none() || site.member.is_some())
        .map(|rule| BoundException {
            exception: Exception {
                kind: bound_kind(x.kind),
                rule,
                reason: because.clone(),
                // An accept's `ticket=` is its exit, judged by `ModelView::settle`; the rule engine sees none.
                ticket: ticket.clone().filter(|_| x.kind != ExcKind::Accept),
                until: until.clone(),
            },
            path: site.cover_file.to_owned(),
            range: Some(site.cover.0..site.cover.1),
            member: site.member.clone(),
        });
    let vouches = x.kind == ExcKind::Accept
        && !grimble_model::check::is_cap_exception_rule(&x.rule.text)
        && gob_rules::Vouch::of(attr("reason").as_deref(), attr("at").is_some())
            == gob_rules::Vouch::Parks
        && grimble_model::check::vouchable_reasons(&x.rule.text)
            .zip(attr("reason"))
            .is_some_and(|(fit, r)| fit.contains(&r.as_str()));
    ExceptionRow {
        id: exception_id(kind, &x.rule.text, site.file, site.start),
        kind,
        rule: x.rule.text.clone(),
        on: site.on.clone(),
        file: site.file.to_owned(),
        line: line_of(site.text, site.start),
        because,
        until,
        ticket,
        lapsed: None,
        bound,
        reason: attr("reason").filter(|_| vouches),
        vouches,
        atom_wide,
    }
}

fn template_excuse_row(
    template: &str,
    x: &grimble_model::ast::TemplateExcuse,
) -> TemplateExcuseRow {
    let because = x
        .attrs
        .iter()
        .find(|a| a.key.text == "because")
        .and_then(|a| str_of(&a.value))
        .unwrap_or_default();
    TemplateExcuseRow {
        template: template.to_owned(),
        atom: x.atom.written(),
        selector: x.selector.as_ref().map(selector_text).unwrap_or_default(),
        because,
        source: format!("model:{template}"),
    }
}

fn root_module(root: &LoadedRoot) -> String {
    root.files
        .first()
        .and_then(|f| f.parsed.module.as_ref())
        .map(|m| m.name.text.clone())
        .unwrap_or_default()
}

/// The first two `/` segments of an anchor: `flow/f/producer[0]` gives `flow/f`.
fn entity_part(anchor: &str) -> Option<String> {
    let mut it = anchor.splitn(3, '/');
    let (kind, name) = (it.next()?, it.next()?);
    (kind != "file").then(|| format!("{kind}/{name}"))
}

fn directives_of(root: &LoadedRoot) -> BTreeMap<(String, String), Vec<DirectiveRow>> {
    let mut out: BTreeMap<(String, String), Vec<DirectiveRow>> = BTreeMap::new();
    for f in &root.files {
        let Ok(folded) = fold_file(&f.parsed, &f.mount) else {
            continue;
        };
        for d in folded
            .directives
            .iter()
            .filter(|d| d.hit.namespace == "frob")
        {
            let Some(entity) = entity_part(&d.anchor) else {
                continue;
            };
            out.entry((f.parsed.path.clone(), entity))
                .or_default()
                .push(DirectiveRow {
                    verb: d.hit.verb.clone(),
                    args: d.hit.args.clone(),
                    line: line_of(&f.parsed.text, d.hit.span.start),
                    range: (d.hit.span.start, d.hit.span.end),
                });
        }
    }
    out
}

/// The anchor `kind/full` of the item `p` names from `ctx`, when it has kind `kind`.
fn anchor_of(
    idx: &Index<'_>,
    ctx: &[String],
    p: &grimble_model::ast::RefPath,
    kind: EntityKind,
) -> Option<String> {
    let r = idx.resolve(ctx, p)?;
    (idx.kind(r.rec) == kind).then(|| format!("{}/{}", kind.keyword(), idx.entities[r.rec].full))
}

// frob:ticket 01M9KTGD8N689709R0N16J3QAX
/// Every declared flow whose two ends resolve to nodes, as an edge between the node anchors.
fn flow_edges_of(idx: &Index<'_>) -> Vec<FlowEdge> {
    idx.entities
        .iter()
        .filter(|r| r.entity.kind == EntityKind::Flow)
        .filter_map(|rec| {
            let Header::Flow { from, to, .. } = &rec.entity.header else {
                return None;
            };
            let contract = rec.entity.clauses.iter().find_map(|c| match &c.kind {
                ClauseKind::Sends(l) | ClauseKind::Returns(l) => l
                    .contract
                    .as_ref()
                    .and_then(|p| anchor_of(idx, &rec.ctx, p, EntityKind::Contract)),
                _ => None,
            });
            Some(FlowEdge {
                from: anchor_of(idx, &rec.ctx, from, EntityKind::Node)?,
                to: anchor_of(idx, &rec.ctx, to, EntityKind::Node)?,
                contract,
            })
        })
        .collect()
}

impl ModelView {
    // frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
    /// Read items, exceptions and file status out of `files`.
    #[allow(
        clippy::too_many_lines,
        reason = "one pass over items, exceptions and template excuses per root"
    )]
    pub fn build(files: &ModelFiles) -> Self {
        let mut entities: BTreeMap<(String, String, usize), EntityRow> = BTreeMap::new();
        let mut exceptions: BTreeMap<(String, usize), ExceptionRow> = BTreeMap::new();
        let mut template_excuses: Vec<TemplateExcuseRow> = Vec::new();
        let mut flow_edges: Vec<FlowEdge> = Vec::new();
        for root in &load_roots(files) {
            let module = root_module(root);
            let directives = directives_of(root);
            let idx = Index::build(root);
            flow_edges.extend(flow_edges_of(&idx));
            for rec in &idx.entities {
                let parsed = &root.files[rec.file].parsed;
                let e = rec.entity;
                let anchor = format!("{}/{}", e.kind.keyword(), rec.full);
                let renamed_from = e
                    .clauses
                    .iter()
                    .filter_map(|c| match &c.kind {
                        ClauseKind::RenamedFrom(i) => Some(i.text.clone()),
                        _ => None,
                    })
                    .collect();
                let row = EntityRow {
                    directives: directives
                        .get(&(parsed.path.clone(), anchor.clone()))
                        .cloned()
                        .unwrap_or_default(),
                    anchor: anchor.clone(),
                    kind: e.kind.keyword().to_owned(),
                    name: e.name.text.clone(),
                    module: module.clone(),
                    file: parsed.path.clone(),
                    line: line_of(&parsed.text, e.span.start),
                    range: (e.span.start, e.span.end),
                    renamed_from,
                };
                entities.insert((anchor, parsed.path.clone(), e.span.start), row);
                template_excuses.extend(e.clauses.iter().filter_map(|c| match &c.kind {
                    ClauseKind::Excuse(x) => Some(template_excuse_row(&rec.full, x)),
                    _ => None,
                }));
                for c in &e.clauses {
                    if let ClauseKind::Exception(x) = &c.kind {
                        let site = Site {
                            file: &parsed.path,
                            text: &parsed.text,
                            start: c.span.start,
                            on: format!("{}/{}", e.kind.keyword(), rec.full),
                            cover_file: &parsed.path,
                            cover: (e.span.start, e.span.end),
                            member: None,
                        };
                        exceptions
                            .insert((parsed.path.clone(), c.span.start), exception_row(x, &site));
                    }
                }
            }
            for n in PlanModel::build(&idx).nodes {
                let parsed = &root.files[n.file].parsed;
                let row = EntityRow {
                    anchor: n.anchor.clone(),
                    kind: n.kind.to_owned(),
                    name: n.name.clone(),
                    module: module.clone(),
                    file: parsed.path.clone(),
                    line: line_of(&parsed.text, n.span.start),
                    range: (n.span.start, n.span.end),
                    renamed_from: Vec::new(),
                    directives: Vec::new(),
                };
                entities.insert((n.anchor, parsed.path.clone(), n.span.start), row);
            }
            for top in &idx.top_exceptions {
                let parsed = &root.files[top.file].parsed;
                let x = &top.exc.exception;
                let target =
                    x.on.as_ref()
                        .and_then(|on| idx.resolve(&top.ctx, on))
                        .map(|r| &idx.entities[r.rec]);
                let (cover_file, cover) = match target {
                    Some(t) => (
                        root.files[t.file].parsed.path.as_str(),
                        (t.entity.span.start, t.entity.span.end),
                    ),
                    None => (parsed.path.as_str(), (top.exc.span.start, top.exc.span.end)),
                };
                let site = Site {
                    file: &parsed.path,
                    text: &parsed.text,
                    start: top.exc.span.start,
                    on: x.on_written().unwrap_or_default(),
                    cover_file,
                    cover,
                    member: grimble_model::accept_member_anchor(&idx, &top.ctx, x),
                };
                exceptions.insert(
                    (parsed.path.clone(), top.exc.span.start),
                    exception_row(x, &site),
                );
            }
        }
        let mut file_rows: Vec<FileRow> = files
            .files
            .iter()
            .map(|(path, bytes)| file_row(path, bytes))
            .collect();
        file_rows.sort_by(|a, b| a.path.cmp(&b.path));
        template_excuses.sort_by(|a, b| {
            (&a.template, &a.atom, &a.selector).cmp(&(&b.template, &b.atom, &b.selector))
        });
        flow_edges.sort();
        flow_edges.dedup();
        let view = Self {
            flow_edges,
            files: files.files.len(),
            template_excuses,
            entities: entities.into_values().collect(),
            exceptions: exceptions.into_values().collect(),
            file_rows,
        };
        tracing::info!(
            files = view.files,
            entities = view.entities.len(),
            exceptions = view.exceptions.len(),
            template_excuses = view.template_excuses.len(),
            "model view built"
        );
        view
    }

    /// Judge every `accept` of a non-capability rule against its exits on `today`: one that lapsed
    /// (no exit, a passed date, a ticket that is not open) is unbound, so it silences nothing, and
    /// carries the reason for CAP007. Capability accepts are judged by the binding pass.
    // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
    pub fn settle(&mut self, today: gob_time::Day, tickets: &grimble_bind::tickets::Tickets) {
        for e in &mut self.exceptions {
            if e.kind != "accept" || grimble_model::check::is_cap_exception_rule(&e.rule) {
                continue;
            }
            let standing = e.ticket.as_deref().map(|t| tickets.standing(t));
            e.lapsed = grimble_bind::tickets::exit_problem(
                e.until.as_deref(),
                e.ticket.as_deref(),
                standing.as_ref(),
                today,
            );
            if e.lapsed.is_some() {
                tracing::debug!(rule = %e.rule, file = %e.file, "accept lapsed; it silences nothing");
                e.bound = None;
            }
        }
    }

    /// The bound exceptions, in the order of [`Self::exceptions`] (rows with a malformed rule id are skipped).
    pub fn bound(&self) -> Vec<(usize, &BoundException)> {
        self.exceptions
            .iter()
            .enumerate()
            .filter_map(|(i, e)| e.bound.as_ref().map(|b| (i, b)))
            .collect()
    }

    /// The `template_excuses` array of the sibling document, sorted by `(template, atom)`.
    pub fn template_excuses_json(&self) -> Vec<Json> {
        self.template_excuses
            .iter()
            .map(|t| {
                json!({
                    "template": t.template,
                    "atom": t.atom,
                    "selector": t.selector,
                    "because": t.because,
                    "source": t.source,
                })
            })
            .collect()
    }

    // frob:ticket 01M9KTGD8N689709R0N16J3QAX
    /// The model edges of the graph export: one `flow` edge per declared flow between two nodes.
    pub fn edges_json(&self) -> Vec<Json> {
        self.flow_edges
            .iter()
            .map(|e| {
                json!({
                    "kind": "flow",
                    "from": e.from,
                    "to": e.to,
                    "anchor": Json::Null,
                    "contract": e.contract,
                })
            })
            .collect()
    }

    /// The `entities` array of the sibling document.
    pub fn entities_json(&self) -> Vec<Json> {
        self.entities
            .iter()
            .map(|e| {
                json!({
                    "anchor": e.anchor,
                    "kind": e.kind,
                    "name": e.name,
                    "module": e.module,
                    "file": e.file,
                    "line": e.line,
                    "range": {"start": e.range.0, "end": e.range.1},
                    "digest_scheme": DIGEST_SCHEME,
                    "body_digest": Json::Null,
                    "doc_digest": Json::Null,
                    "renamed_from": e.renamed_from,
                    "directives": e.directives.iter().map(|d| json!({
                        "namespace": "frob",
                        "verb": d.verb,
                        "args": d.args,
                        "line": d.line,
                        "range": {"start": d.range.0, "end": d.range.1},
                    })).collect::<Vec<_>>(),
                })
            })
            .collect()
    }
}

/// How the model file at `path` reads: its status and hole count.
pub fn file_row(path: &str, bytes: &[u8]) -> FileRow {
    let parsed = parse_file(path, bytes);
    let (status, reason) = match &parsed.status {
        FileStatus::Parsed => ("parsed", None),
        FileStatus::Opaque(r) => ("opaque", Some((*r).to_owned())),
        FileStatus::Refused(r) => ("refused", Some((*r).to_owned())),
    };
    FileRow {
        path: path.to_owned(),
        status,
        reason,
        holes: parsed.holes,
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;

    // frob:ticket 01M9ZZQXEV20H6T10AA9TEHWKR
    // frob:tests crates/grimble-check/src/model_view.rs::ModelView.settle
    #[test]
    fn a_dated_accept_past_its_date_lapses_and_is_unbound() {
        let src = "grimble = \"2\";\nmodule m;\n\nnode n : trusted {\n  kind component;\n  clearance Internal;\n  owns \"crates/**\";\n  accept COH001 owner=lognd until=2026-01-01 because=\"a reviewed exception\";\n}\n";
        let mut files = ModelFiles::new();
        files
            .files
            .insert("m.grmb".to_owned(), src.as_bytes().to_vec());
        let mut view = ModelView::build(&files);
        let row = view
            .exceptions
            .iter()
            .position(|e| e.kind == "accept" && e.rule == "COH001")
            .expect("the accept is read");
        assert!(view.exceptions[row].lapsed.is_none());
        let today = "2026-12-18".parse().expect("day");
        view.settle(today, &grimble_bind::tickets::Tickets::unavailable());
        assert!(view.exceptions[row].lapsed.is_some());
        assert!(view.exceptions[row].bound.is_none());
    }

    /// The member anchor each `accept CLAIM001` of a three-node fence binds to, in source order.
    fn member_binds(accepts: &str) -> Vec<Option<String>> {
        let mut src = String::from("grimble = \"2\";\nmodule m;\n");
        for (n, l) in [("a", 2), ("b", 1), ("c", 1)] {
            write!(
                src,
                "node {n} : trusted {{\n  clearance Secret;\n  attr layer = {l};\n}}\n"
            )
            .unwrap();
        }
        src.push_str(
            "claim fence {\n  never A depends on B where attr layer of A <= attr layer of B;\n}\n",
        );
        src.push_str(accepts);
        let mut files = ModelFiles::new();
        files.files.insert("m.grmb".to_owned(), src.into_bytes());
        ModelView::build(&files)
            .exceptions
            .iter()
            .filter(|e| e.rule == "CLAIM001")
            .map(|e| {
                e.bound
                    .as_ref()
                    .map(|b| b.member.clone().unwrap_or_default())
            })
            .collect()
    }

    // frob:ticket 01MB9N5HT87Y0KBT2XFQ21BWS3
    // frob:tests crates/grimble-check/src/model_view.rs::exception_row
    #[test]
    fn a_member_accept_binds_to_its_member_and_an_unresolved_one_binds_nothing() {
        let acc = "owner=\"me\" until=2099-01-01 because=\"legacy\"";
        let got = member_binds(&format!(
            "accept CLAIM001 on fence[b, c] {acc};\naccept CLAIM001 on fence[b, nope] {acc};\naccept CLAIM001 on fence[a, b] {acc};\n"
        ));
        assert_eq!(got.len(), 3);
        assert_eq!(got[0].as_deref(), Some("claim/fence[b, c]"));
        assert_eq!(got[1], None, "an unknown node binds nothing");
        assert_eq!(got[2], None, "a pair the claim does not have binds nothing");
    }
}
