//! The MDL checks (grmb-spec 11) over the AST and the loaded model.

// frob:ticket 01M8ZHE7TABREK8G87Q3R90XTE
// frob:ticket 01M4FGXTB8T0F8AHNN604XCAZV
// frob:ticket 01M4FGXVQTN5NJ0JBGWAMVHK82
// frob:ticket 01M3Z713VGKF4Z0JJ3263XJMC3

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use gob_directives::is_full_ulid;
use gob_rules::{
    Finding, Registry, RequiredReason, RuleId, Severity, UNKNOWN_REASONS, is_unknown_reason,
};
use gob_text::{FileInterner, Span as TextSpan, TextRange};
use gob_walk::selector::{Expr, Node};

use crate::ast::{
    ClaimWhat, Clause, ClauseKind, Direction, Entity, EntityKind, Evidence, Exception, FileStatus,
    FlowLabel, Header, Ident, Item, KeyVal, Link, LinkKind, ModuleKind, Quantity, RefPath, Sel,
    Spanned, StandsFor, Value,
};
use crate::claim::Verdict;
use crate::fold::{LABELS, TRUST_LEVELS};
use crate::keywords::is_table_word;
use crate::model::{EntityRec, Index, LoadedRoot, ModelFiles, Via, load_roots, root_list};
use crate::refspec::malformed_ref;
use crate::span::Span;
use crate::text::{canonical_level, clause_key, clause_text, clause_written_key, selector_text};

/// Core node kinds (grmb-spec 4.1); a pack may add more.
const NODE_KINDS: [&str; 7] = [
    "component",
    "store",
    "queue",
    "cache",
    "gateway",
    "external",
    "test",
];
/// Vmodel levels, requirement side first (grmb-spec 4.5).
const LEVEL_PAIRS: [(&str, &str); 5] = [
    ("requirements", "customer_test"),
    ("requirement_spec", "customer_test_plan"),
    ("system_spec", "system_integration_test_plan"),
    ("system_design", "subsystem_integration_test_plan"),
    ("component_design", "component_unit_test"),
];

/// A deterministic file table: every supplied path interned in sorted order.
pub fn file_table(files: &ModelFiles) -> FileInterner {
    let mut t = FileInterner::new();
    for p in files.files.keys() {
        t.intern(p);
    }
    t
}

/// Runs every MDL rule over the models of `files` and returns the findings, sorted.
///
/// Spans use the ids of [`file_table`]. No file is read: the caller supplies bytes.
pub fn check_model(files: &ModelFiles) -> Vec<Finding> {
    check_model_facts(files).0
}

/// What the model checker decided about each proposition, by item anchor (`claim/NAME`,
/// `flow/NAME`, `boundary/NAME`). The findings of [`check_model`] carry no anchor, so a consumer
/// that needs a verdict per proposition (`grimble status --view vmodel`) reads this instead.
// frob:ticket 01MA5M8VXEHXEYQ8R45PZG4K9H
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PropFacts {
    /// Every verdict the checker reached, `Satisfied` ones included; one anchor may appear twice.
    pub verdicts: Vec<(String, Verdict)>,
    /// Propositions the checker cannot hold on its own because a code rule decides them (the
    /// binding rule id): a `never ... uses` claim (`CLAIM004`), a `bound units_used` (`FLOW008`)
    /// and a dependency claim whose premise `E1` the binding reads (`CLAIM003`).
    pub deferred: Vec<(String, &'static str)>,
    /// A boundary anchor and the flow anchor it acts on; the boundary reads the flow's verdict.
    pub boundary_flows: Vec<(String, String)>,
}

/// [`check_model`] plus the per-proposition [`PropFacts`].
// frob:ticket 01MA5M8VXEHXEYQ8R45PZG4K9H
pub fn check_model_facts(files: &ModelFiles) -> (Vec<Finding>, PropFacts) {
    let mut facts = PropFacts::default();
    let roots = load_roots(files);
    let mut ids = file_table(files);
    let mut out = root_findings(files, &roots, &mut ids);
    let mut seen_modules: Vec<(String, String)> = Vec::new();
    for root in &roots {
        let mut ck = Checker::new(files, root, &mut ids);
        ck.run();
        let module = root.files[0]
            .parsed
            .module
            .as_ref()
            .filter(|m| m.kind == ModuleKind::Module);
        if let Some(m) = module {
            if let Some((_, other)) = seen_modules.iter().find(|(n, _)| *n == m.name.text) {
                let msg = format!(
                    "root `{}` declares module `{}` which root `{other}` already declares",
                    root.root, m.name.text
                );
                ck.raise("MDL011", None, 0, m.name.span, msg, "file");
            }
            seen_modules.push((m.name.text.clone(), root.root.clone()));
        }
        out.extend(ck.out);
        facts.verdicts.extend(ck.facts.verdicts);
        facts.deferred.extend(ck.facts.deferred);
        facts.boundary_flows.extend(ck.facts.boundary_flows);
    }
    out.sort_by(|a, b| {
        let key = |f: &Finding| {
            f.span
                .map(|s| (s.file, u32::from(s.range.start()), u32::from(s.range.end())))
        };
        key(a)
            .cmp(&key(b))
            .then_with(|| a.rule.cmp(&b.rule))
            .then_with(|| a.message.cmp(&b.message))
    });
    out.dedup_by(|a, b| a.rule == b.rule && a.span == b.span && a.message == b.message);
    tracing::info!(findings = out.len(), roots = roots.len(), "model checked");
    (out, facts)
}

/// MDL021 (no usable root) and MDL019 (orphan files) for the model roots of `files`.
// frob:ticket 01M3ZP159QB9VT8D4MBB5XVMKR
// frob:ticket 01M9ME7KMDP31968Q9XV26RYXP
fn root_findings(files: &ModelFiles, roots: &[LoadedRoot], ids: &mut FileInterner) -> Vec<Finding> {
    let mut out = Vec::new();
    if files.files.is_empty() {
        return out;
    }
    let declared = root_list(files);
    let mut unresolved = |msg: String| {
        tracing::warn!(%msg, "no usable model root");
        if let Ok(id) = "MDL021".parse::<RuleId>() {
            out.push(
                Finding::new(id, Severity::Unresolved, None, msg, "model-root").with_required(
                    RequiredReason::ZeroSubjects {
                        rule: "MDL021".to_owned(),
                    },
                ),
            );
        }
    };
    if declared.is_empty() {
        unresolved(format!(
            "{} .grmb file(s) found but no model root is declared; list the entry file under `[grimble] models` in grimble.toml (`grimble init` writes `design/model.grmb`)",
            files.files.len()
        ));
        return out;
    }
    for r in declared.iter().filter(|r| !files.files.contains_key(*r)) {
        unresolved(format!(
            "declared model root `{r}` is not a .grmb file of the walk; fix `[grimble] models` in grimble.toml"
        ));
    }
    let reached: BTreeSet<&str> = roots
        .iter()
        .flat_map(|r| r.files.iter().map(|f| f.parsed.path.as_str()))
        .collect();
    let Ok(rule) = "MDL019".parse::<RuleId>() else {
        return out;
    };
    for path in files.files.keys().filter(|p| !reached.contains(p.as_str())) {
        tracing::debug!(%path, "orphan model file");
        let fid = ids.intern(path);
        out.push(Finding::new(
            rule.clone(),
            Severity::Error,
            Some(TextSpan::new(fid, TextRange::new(0.into(), 0.into()))),
            format!(
                "`{path}` is reachable from no model root; add `use \"PATH\";` for it in a root, list it under `[grimble] models`, or exclude it in `[check] exclude`"
            ),
            path,
        ));
    }
    out
}

/// The ledger rule that audits capability exceptions; it is never itself excepted.
pub const CAP_LEDGER_RULE: &str = "CAP005";

/// Parse the `at=` text of a capability exception: a selector, or a bare path glob taken as a quoted literal.
pub fn parse_exception_at(text: &str) -> Option<gob_walk::Selector> {
    gob_walk::Selector::parse(text)
        .or_else(|_| gob_walk::Selector::parse(&format!("{text:?}")))
        .ok()
}

/// True for the capability rules whose exceptions must name an atom and expire.
pub fn is_cap_exception_rule(rule: &str) -> bool {
    matches!(rule, "CAP001" | "CAP002")
}

/// The non-capability rules whose Unresolved finding means an unmodelled edge, with the `reason=`
/// codes that fit it: the only rules an `accept` may vouch (EXC016). Every other Unresolved rule
/// (CLAIM003 on a `never ... depends on` claim, a missing detector, ...) is never parked by a
/// vouch: parking it would pass a claim on code the checker could not see (fail open).
// frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
pub const VOUCHABLE_RULES: [(&str, &[&str]); 1] =
    [("SYS013", &["unresolved-edge", "may-only-owner"])];

/// The `reason=` codes an `accept` of `rule` may vouch, or `None` when the rule is not vouchable.
// frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
#[must_use]
pub fn vouchable_reasons(rule: &str) -> Option<&'static [&'static str]> {
    VOUCHABLE_RULES
        .iter()
        .find(|(r, _)| *r == rule)
        .map(|(_, reasons)| *reasons)
}

/// Atoms whose atom-wide `accept` is refused outright: each is a high grant (debt-forms.md 6.2).
const ATOM_WIDE_REFUSED: [&str; 2] = ["process.spawn", "eval"];

/// The guard rules: they police the policy itself, so no exception may park them.
///
/// Each maps to the fix the reviewer should ask for instead (audit 16 F3).
// frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD
pub const GUARD_RULES: [(&str, &str); 9] = [
    (
        "CAP005",
        "have a human attest the grant in grimble.grants.toml",
    ),
    ("CAP006", "remove the grant or raise the node's trust level"),
    (
        "CAP007",
        "renew the grant's date in a reviewed change or remove the grant",
    ),
    (
        "MDL008",
        "give the grant a `because=` or fix the malformed clause",
    ),
    ("MDL013", "fix the exception clause"),
    ("MDL016", "name a registered atom"),
    ("SYS003", "fix the binding the message names"),
    (
        "PLAN046",
        "call the unit from a route, command or timer, or write `sorry ticket=\"...\"` in the impl until it is wired",
    ),
    (
        "UNIT008",
        "rename the alias to a name that is not a table unit",
    ),
];

/// The default longest an `accept` may run, in days (`[grimble] accept_max_days`).
pub const DEFAULT_ACCEPT_MAX_DAYS: u32 = 90;

/// The hard ceiling of `[grimble] accept_max_days`, in days (ten years): a larger setting is clamped to it, so no config makes an `accept` effectively permanent.
// frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD
pub const MAX_ACCEPT_MAX_DAYS: u32 = 3650;

/// Days since 1970-01-01 of the civil date `YYYY-MM-DD`; `None` for a malformed date.
// frob:ticket 01M9PXTXEFHFCZK6JN1DTBC9FZ
fn day_number(date: &str) -> Option<i64> {
    parse_day(date).map(gob_time::Day::unix_days)
}

// frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
/// True when a selector path component names a test-support directory that [`gob_symbols::is_test_path`]
/// does not know (end-to-end, spec and mock directories).
fn is_test_support_component(component: &str) -> bool {
    matches!(
        component.to_ascii_lowercase().as_str(),
        "e2e" | "specs" | "spec" | "fixture" | "mock" | "mocks"
    )
}

// frob:ticket 01M8MRTCNNMQX8XJKW2JPWCPHW
// frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
/// True when the `owns` selector text names a test path: [`gob_symbols::is_test_path`] read on the
/// glob, or a whole path component that is a test-support directory. A word inside a longer name
/// (`contest`, `latest`) no longer counts.
fn owns_test_code(text: &str) -> bool {
    let glob = text.trim().trim_matches('"');
    gob_symbols::is_test_path(glob) || glob.split(['/', '\\']).any(is_test_support_component)
}

/// True when `owner=` names an owner: a plain identifier (`lognd`, `team-sec`) or an email address.
fn owner_ok(v: &Value) -> bool {
    let text = match v {
        Value::Ident(s) | Value::Str(s) => s.as_str(),
        _ => return false,
    };
    if let Some((local, domain)) = text.split_once('@') {
        return !local.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
            && !text.chars().any(|c| c.is_whitespace() || !c.is_ascii());
    }
    text.starts_with(|c: char| c.is_ascii_alphabetic())
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// True when `s` is a `YYYY-MM-DD` date that exists on the calendar.
// frob:ticket 01M9PXTXEFHFCZK6JN1DTBC9FZ
fn date_ok(s: &str) -> bool {
    parse_day(s).is_some()
}

/// The calendar day of `s` (`YYYY-MM-DD`, each part unsigned digits), if it exists.
// frob:ticket 01M9PXTXEFHFCZK6JN1DTBC9FZ
fn parse_day(s: &str) -> Option<gob_time::Day> {
    let p: Vec<&str> = s.split('-').collect();
    let [year, month, day] = p[..] else {
        return None;
    };
    gob_time::Day::from_ymd(
        year.parse::<u32>().ok()?.into(),
        month.parse::<u32>().ok()?.into(),
        day.parse::<u32>().ok()?.into(),
    )
}

// frob:ticket 01M9XFK6WXJPFRWZAFFQFSQZ9J
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
fn allowed(kind: EntityKind, key: &str) -> bool {
    if matches!(key, "alias" | "renamed_from" | "attr" | "accept" | "exempt") {
        return true;
    }
    match kind {
        EntityKind::Node => matches!(
            key,
            "kind"
                | "implements"
                | "clearance"
                | "owns"
                | "may"
                | "callback"
                | "forbid"
                | "use"
                | "provides"
                | "surface"
                | "config"
                | "key"
                | "ships"
                | "retention"
                | "retention(backup)"
        ),
        EntityKind::Flow => matches!(
            key,
            "sends"
                | "returns"
                | "only"
                | "may"
                | "rate"
                | "age"
                | "size"
                | "critical"
                | "satisfies"
        ),
        EntityKind::Contract => matches!(key, "shape" | "versioning" | "critical"),
        EntityKind::Claim => matches!(
            key,
            "noflow"
                | "reach"
                | "depends"
                | "never"
                | "assumed statement"
                | "bound"
                | "assumed"
                | "evidence"
                | "critical"
                | "satisfies"
        ),
        EntityKind::Vmodel => {
            matches!(key, "ref" | "evidence" | "critical")
                || LinkKind::ALL.iter().any(|l| l.keyword() == key)
        }
        EntityKind::Boundary => matches!(key, "evidence" | "satisfies"),
        EntityKind::Pack => matches!(key, "ref" | "version" | "digest"),
        EntityKind::Template => key == "exempt",
        EntityKind::Policy => matches!(key, "may" | "forbid" | "use"),
        EntityKind::Double => matches!(key, "unit" | "stands_for" | "evidence" | "assumed"),
        EntityKind::Link => matches!(key, "from" | "to" | "key" | "assumed"),
    }
}

/// List clauses may repeat and be added by `extend`; everything else is scalar.
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
fn is_list(key: &str) -> bool {
    matches!(
        key,
        "owns"
            | "may"
            | "callback"
            | "forbid"
            | "use"
            | "provides"
            | "exempt"
            | "surface"
            | "config"
            | "ships"
            | "implements"
            | "only"
            | "evidence"
            | "alias"
            | "renamed_from"
            | "attr"
            | "accept"
    ) || LinkKind::ALL.iter().any(|l| l.keyword() == key)
}

fn scalar_group(key: &str) -> &str {
    match key {
        "noflow" | "reach" | "depends" | "never" | "assumed statement" | "bound" => "what",
        k => k,
    }
}

/// Where an exception clause sits.
#[derive(Clone, Copy)]
struct ExcCtx {
    file: usize,
    top: bool,
}

/// A `; did you mean ...` hint naming registered atoms whose last segment is `name` (`env` for `process.env`).
fn near_miss(name: &str) -> String {
    let tail = format!(".{name}");
    let hits: Vec<String> = gob_ir::registry::atoms()
        .into_iter()
        .filter(|a| a.name.ends_with(&tail))
        .map(|a| format!("`{}`", a.name))
        .collect();
    if hits.is_empty() {
        String::new()
    } else {
        format!("; did you mean {}?", hits.join(" or "))
    }
}

/// One selector that matches no walk file, with every clause that writes it (MDL005).
struct NoFile {
    /// Index of the file holding the first clause.
    file: usize,
    /// Span of the first clause's selector.
    span: Span,
    /// Anchor of the first clause (the fingerprint source).
    anchor: String,
    /// The canonical selector text.
    text: String,
    /// `path:line` of each clause, in encounter order.
    sites: Vec<String>,
    /// The same sites as a set, so a repeated one is found without scanning `sites`.
    site_set: BTreeSet<String>,
}

/// The globs the `owns` clauses of each node name cover, over its declarations and extensions;
/// `None` for a name with an `owns` that is not a plain glob or a union of globs.
fn owned_globs(idx: &Index<'_>) -> BTreeMap<String, Option<Vec<gob_walk::Glob>>> {
    let mut by_full: BTreeMap<String, Option<Vec<gob_walk::Glob>>> = BTreeMap::new();
    for r in idx.entities.iter().chain(idx.extensions.iter()) {
        if r.entity.kind != EntityKind::Node {
            continue;
        }
        let slot = by_full
            .entry(r.full.clone())
            .or_insert_with(|| Some(Vec::new()));
        for oc in &r.entity.clauses {
            let ClauseKind::Owns(sel) = &oc.kind else {
                continue;
            };
            match (&sel.parsed, slot.as_mut()) {
                (Ok(parsed), Some(globs)) if plain_globs(parsed.root()) => {
                    collect_globs(parsed.root(), globs);
                }
                _ => *slot = None,
            }
        }
    }
    by_full
}

/// The unit table of one root: the built-in table (with the SI pack when `si` says the model loads it) plus
/// every file's aliases.
// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
// frob:ticket 01MBBCHND9ZSG5HWNHEYZXQ6KF
fn alias_table(
    root: &LoadedRoot,
    si: bool,
) -> (crate::units::UnitTable, Vec<crate::unit_alias::Issue>) {
    let mut decls = Vec::new();
    for (fi, f) in root.files.iter().enumerate() {
        if f.parsed.status == FileStatus::Parsed {
            crate::unit_alias::collect(fi, &f.parsed.items, &mut decls);
        }
    }
    let base = if si {
        crate::units::si()
    } else {
        crate::units::builtin()
    };
    crate::unit_alias::extend(base, &decls)
}

mod call;
mod decl;
mod fail_rule;
mod family;
mod func;
mod interface;
mod where_expr;
pub use decl::attrs_page;
pub use interface::interface_page;

struct Checker<'a> {
    input: &'a ModelFiles,
    root: &'a LoadedRoot,
    idx: Index<'a>,
    ids: &'a mut FileInterner,
    out: Vec<Finding>,
    /// What each proposition (claim, flow, boundary) was decided as, for `status --view vmodel`.
    facts: PropFacts,
    known_rules: BTreeSet<String>,
    /// MDL005 candidates: one entry per distinct selector (and exception scope), flushed at the end of the run.
    no_file: Vec<NoFile>,
    /// Index into `no_file` by selector text and exception scope.
    no_file_idx: BTreeMap<(String, Option<String>), usize>,
    /// True when the model declares a `pack` item (a pack may add node kinds).
    has_pack: bool,
    /// The `ref` id of the first `pack` item of each name (`None` when it writes none).
    pack_refs: BTreeMap<String, Option<String>>,
    /// The globs every `owns` of a node's declarations and extensions names, by full name; `None`
    /// when some `owns` is not a plain glob or union of globs (undecidable).
    owns_by_full: BTreeMap<String, Option<Vec<gob_walk::Glob>>>,
    /// Byte offset of each line start, by file index, built when a site needs a line number.
    line_starts: BTreeMap<usize, Vec<usize>>,
    /// The planning graph, built the first time a V-model link target resolves to no item.
    plan: Option<crate::plan_index::PlanModel>,
    /// The scenario path trees, built the first time a `bound` claim names a scenario.
    paths: Option<crate::plan_check::ScenarioPaths>,
    /// The unit table with the model's `unit NAME = ...;` aliases added.
    table: crate::units::UnitTable,
    /// Findings about the aliases, raised once by `file_level`.
    alias_issues: Vec<crate::unit_alias::Issue>,
    // frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
    /// While a member of a `where` claim is judged: the claim's anchor and the root edge of a refuted member.
    member: Option<(String, String, Option<String>)>,
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    /// The declared attr types: the std pack's keys, then every `declare attr` of the model.
    decls: decl::DeclTable,
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    /// The `interface` items of the model by name.
    ifaces: interface::IfaceTable,
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    /// The load-time `fn` items of the model by name.
    fns: func::FnTable,
}

impl<'a> Checker<'a> {
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn new(input: &'a ModelFiles, root: &'a LoadedRoot, ids: &'a mut FileInterner) -> Self {
        // frob:ticket 01M48R04HAG82FJV1T77Z6YH8P
        let mut known_rules: BTreeSet<String> =
            Registry::global().iter().map(|m| m.id.to_owned()).collect();
        known_rules.extend(crate::rules::METAS.iter().map(|d| d.id.to_owned()));
        known_rules.extend(input.extra_rules.iter().cloned());
        let idx = Index::build(root);
        let has_pack = idx
            .entities
            .iter()
            .any(|x| x.entity.kind == EntityKind::Pack);
        let mut pack_refs: BTreeMap<String, Option<String>> = BTreeMap::new();
        for e in idx
            .entities
            .iter()
            .filter(|x| x.entity.kind == EntityKind::Pack)
        {
            pack_refs
                .entry(e.entity.name.text.clone())
                .or_insert_with(|| pack_id(e.entity).map(str::to_owned));
        }
        let owns_by_full = owned_globs(&idx);
        let si = pack_refs
            .values()
            .flatten()
            .any(|id| id == crate::units::SI_PACK);
        let (table, alias_issues) = alias_table(root, si);
        let decls = decl::DeclTable::std(&table);
        Self {
            input,
            root,
            idx,
            ids,
            out: Vec::new(),
            facts: PropFacts::default(),
            known_rules,
            no_file: Vec::new(),
            no_file_idx: BTreeMap::new(),
            has_pack,
            pack_refs,
            owns_by_full,
            line_starts: BTreeMap::new(),
            plan: None,
            paths: None,
            table,
            alias_issues,
            member: None,
            decls,
            ifaces: interface::IfaceTable::new(),
            fns: func::FnTable::new(),
        }
    }

    /// The 1-based line of byte offset `at` in file `file`, from a per-file table of line starts.
    fn line_of(&mut self, file: usize, at: usize) -> usize {
        let root = self.root;
        let starts = self.line_starts.entry(file).or_insert_with(|| {
            let text = &root.files[file].parsed.text;
            let mut v = vec![0];
            v.extend(
                text.bytes()
                    .enumerate()
                    .filter(|(_, b)| *b == b'\n')
                    .map(|(i, _)| i + 1),
            );
            v
        });
        starts.partition_point(|&st| st <= at)
    }

    // frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
    fn raise(
        &mut self,
        rule: &str,
        sev: Option<Severity>,
        file: usize,
        span: Span,
        msg: String,
        anchor: &str,
    ) {
        let Ok(id) = rule.parse::<RuleId>() else {
            return;
        };
        // frob:ticket 01M48R04HAG82FJV1T77Z6YH8P
        let severity = sev.unwrap_or_else(|| {
            crate::rules::METAS
                .iter()
                .find(|d| d.id == rule)
                .map(|d| d.severity)
                .or_else(|| Registry::global().by_id(rule).map(|m| m.severity))
                .unwrap_or(Severity::Error)
        });
        let path = &self.root.files[file].parsed.path;
        let fid = self.ids.intern(path);
        let clamp = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let range = TextRange::new(
            clamp(span.start).into(),
            clamp(span.end.max(span.start)).into(),
        );
        tracing::debug!(rule, path = %path, %span, %msg, "mdl finding");
        let finding = Finding::new(id, severity, Some(TextSpan::new(fid, range)), msg, anchor);
        self.out.push(match &self.member {
            Some((parent, member, root)) => finding.with_member(parent, member, root.as_deref()),
            None => finding,
        });
    }

    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn run(&mut self) {
        self.file_level();
        self.collect_declarations();
        self.check_implements();
        self.plan_claims();
        self.plan_header_claims();
        self.fail_rules();
        self.alias_findings();
        self.duplicates();
        self.link_duplicates();
        let n = self.idx.entities.len();
        for i in 0..n {
            let rec = self.idx.entities[i].clone();
            self.entity(&rec);
        }
        // frob:ticket 01MA5M8VXEHXEYQ8R45PZG4K9H
        for full in crate::kernel::examined_flows(&self.idx) {
            self.facts
                .verdicts
                .push((format!("flow/{full}"), Verdict::Satisfied));
        }
        self.boundary_flows();
        for f in crate::kernel::kernel_findings(&self.idx) {
            let anchor = format!("flow/{}", f.flow);
            self.facts
                .verdicts
                .push((anchor.clone(), Verdict::Refuted(f.message.clone())));
            self.raise(f.rule.id(), None, f.file, f.span, f.message, &anchor);
        }
        for f in crate::kernel::vmodel_findings(&self.idx) {
            let anchor = format!("vmodel/{}", f.vmodel);
            self.raise(f.rule.id(), None, f.file, f.span, f.message, &anchor);
        }
        let atoms: std::collections::BTreeSet<String> = self
            .input
            .packs
            .values()
            .flat_map(|p| p.atoms.iter().cloned())
            .collect();
        for f in crate::plan_check::plan_findings(&self.idx, &atoms, &self.table) {
            let sev = f.unresolved.then_some(Severity::Unresolved);
            self.raise(f.rule, sev, f.file, f.span, f.message, &f.anchor);
        }
        self.plan_attrs();
        self.planned_landed();
        for rec in self.idx.extensions.clone() {
            self.extension(&rec);
        }
        for top in self.idx.top_exceptions.clone() {
            self.top_exception(&top);
        }
        self.packs();
        self.flush_no_file();
    }

    // frob:ticket 01MB9DFBCE2AJCNX2V4XZSTKWY
    /// The scope an `accept` for MDL005 gives a selector: its item or file, else none (groupable model-wide).
    fn mdl005_scope(&self, rec: &EntityRec<'_>) -> Option<String> {
        let is_mdl005 = |x: &crate::ast::Exception| x.rule.text == "MDL005";
        if rec
            .entity
            .clauses
            .iter()
            .any(|c| matches!(&c.kind, ClauseKind::Exception(x) if is_mdl005(x)))
        {
            return Some(format!("item/{}", rec.full));
        }
        self.idx
            .top_exceptions
            .iter()
            .any(|t| t.file == rec.file && is_mdl005(&t.exc.exception))
            .then(|| format!("file/{}", self.root.files[rec.file].parsed.path))
    }

    /// Record a selector with no walk file; clauses writing the same selector share one finding.
    fn note_no_file(&mut self, rec: &EntityRec<'_>, sel: &Sel, text: String, anchor: &str) {
        let line = self.line_of(rec.file, sel.span.start);
        let site = format!("{}:{line}", self.root.files[rec.file].parsed.path);
        let key = (text.clone(), self.mdl005_scope(rec));
        if let Some(&i) = self.no_file_idx.get(&key) {
            tracing::debug!(selector = %text, %site, "selector with no file repeated; folded into one MDL005");
            let entry = &mut self.no_file[i];
            if entry.site_set.insert(site.clone()) {
                entry.sites.push(site);
            }
            return;
        }
        self.no_file_idx.insert(key, self.no_file.len());
        self.no_file.push(NoFile {
            file: rec.file,
            span: sel.span,
            anchor: anchor.to_owned(),
            text,
            site_set: BTreeSet::from([site.clone()]),
            sites: vec![site],
        });
    }

    /// Emit one MDL005 per distinct selector, listing every clause site when there are several.
    fn flush_no_file(&mut self) {
        for n in std::mem::take(&mut self.no_file) {
            let mut msg = format!("selector {} matches no file in the walk", n.text);
            if n.sites.len() > 1 {
                write!(
                    msg,
                    " (written in {} clauses: {})",
                    n.sites.len(),
                    n.sites.join(", ")
                )
                .ok();
            }
            self.raise("MDL005", None, n.file, n.span, msg, &n.anchor);
        }
    }

    // ----- files, versions, modules, includes -----

    fn file_level(&mut self) {
        for fd in self.root.diags.clone() {
            let path = self.root.files[fd.file].parsed.path.clone();
            self.raise(
                fd.diag.rule,
                None,
                fd.file,
                fd.diag.span,
                fd.diag.message,
                &path,
            );
        }
        let majors: BTreeSet<&str> = self
            .root
            .files
            .iter()
            .filter_map(|f| f.parsed.version.as_ref().map(|v| v.value.as_str()))
            .collect();
        let root_module = self.root.files[0]
            .parsed
            .module
            .as_ref()
            .map(|m| m.name.text.clone());
        for (fi, f) in self.root.files.clone().iter().enumerate() {
            let p = &f.parsed;
            let path = p.path.clone();
            for d in &p.diags {
                self.raise(d.rule, None, fi, d.span, d.message.clone(), &path);
            }
            if let Some(v) = &p.version
                && majors.len() > 1
                && v.value
                    != self.root.files[0]
                        .parsed
                        .version
                        .as_ref()
                        .map_or("", |r| r.value.as_str())
            {
                self.raise(
                    "MDL007",
                    None,
                    fi,
                    v.span,
                    format!(
                        "file carries language major `{}` but the model's root differs",
                        v.value
                    ),
                    &path,
                );
            }
            if p.status != FileStatus::Parsed {
                continue;
            }
            for hit in crate::directive::scan(&p.comments) {
                if let Some((rule, msg)) = &hit.problem {
                    self.raise(rule, None, fi, hit.span, msg.clone(), &path);
                }
            }
            self.ceiling_levels(fi, &p.items);
            if let Some(m) = &p.module {
                match (m.kind, f.is_root) {
                    (ModuleKind::Module, false) => self.raise(
                        "MDL011",
                        None,
                        fi,
                        m.span,
                        format!("included file `{path}` declares `module`; only the root does"),
                        &path,
                    ),
                    (ModuleKind::PartOf, false) if Some(&m.name.text) != root_module.as_ref() => {
                        self.raise(
                            "MDL011",
                            None,
                            fi,
                            m.name.span,
                            format!(
                                "`part of {}` does not match the root module `{}`",
                                m.name.text,
                                root_module.as_deref().unwrap_or("?")
                            ),
                            &path,
                        );
                    }
                    (ModuleKind::PartOf, true) => self.raise(
                        "MDL011",
                        None,
                        fi,
                        m.span,
                        "the root file must declare `module`, not `part of`".to_owned(),
                        &path,
                    ),
                    _ => {}
                }
            }
        }
    }

    /// WORK004: two deliverables of the plan files claim the same `delivers KIND NAME`.
    // frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
    fn plan_claims(&mut self) {
        let mut items = Vec::new();
        for f in &self.root.files {
            if f.parsed.status == FileStatus::Parsed
                && f.parsed.path.starts_with(crate::work_plan::PLAN_DIR)
            {
                items.extend(crate::work_plan::items_in(&f.parsed));
            }
        }
        let found: Vec<(usize, Span, String, String)> = crate::work_plan::double_claims(&items)
            .into_iter()
            .filter_map(|(first, later, (kind, name))| {
                let fi = self
                    .root
                    .files
                    .iter()
                    .position(|f| f.parsed.path == later.file)?;
                let msg = format!(
                    "work-truth WORK004 two-claims: `{first}` and `{}` both deliver {kind} {name}; one item owns a deliverable, so drop the clause from one of them",
                    later.name
                );
                Some((fi, later.span, msg, format!("plan/{}", later.name)))
            })
            .collect();
        for (fi, span, msg, anchor) in found {
            self.raise("WORK004", None, fi, span, msg, &anchor);
        }
    }

    /// WORK001 and WORK002: the `Implementation:` claim of a page against the probes of the plan
    /// file of the same stem (work-truth.md 3.3). The product supplies both; a plan file with no
    /// claim, or a probe nobody answered, is quiet.
    // frob:ticket 01MA57MR6CG7JMT33JF374814W
    fn plan_header_claims(&mut self) {
        let mut found: Vec<(&'static str, usize, Span, String, String)> = Vec::new();
        for (fi, f) in self.root.files.iter().enumerate() {
            if f.parsed.status != FileStatus::Parsed {
                continue;
            }
            let Some(claim) = self.input.plan_claims.get(&f.parsed.path) else {
                continue;
            };
            let items = crate::work_plan::items_in(&f.parsed);
            let probe = |(k, n): &(String, String)| {
                self.input.plan_probes.get(&format!("{k} {n}")).copied()
            };
            let stem = f.parsed.path.trim_end_matches(".grmb");
            match claim.as_str() {
                "implemented" => {
                    for it in &items {
                        for d in it.delivers.iter().filter(|d| probe(d) == Some(false)) {
                            found.push((
                                "WORK001",
                                fi,
                                it.span,
                                format!(
                                    "work-truth WORK001 claimed-built-not-found: the page of {stem} says `Implementation: implemented`, but `{}` delivers {} {} and it is not found",
                                    it.name, d.0, d.1
                                ),
                                format!("plan/{}", it.name),
                            ));
                        }
                    }
                }
                "planned" => {
                    let all: Vec<&(String, String)> =
                        items.iter().flat_map(|i| i.delivers.iter()).collect();
                    if !all.is_empty()
                        && all.iter().all(|d| probe(d) == Some(true))
                        && let Some(first) = items.first()
                    {
                        found.push((
                            "WORK002",
                            fi,
                            first.span,
                            format!(
                                "work-truth WORK002 built-still-planned: the page of {stem} says `Implementation: planned`, but all {} deliverables are found; update the header",
                                all.len()
                            ),
                            format!("plan/{}", first.name),
                        ));
                    }
                }
                _ => {}
            }
        }
        for (rule, fi, span, msg, anchor) in found {
            self.raise(rule, None, fi, span, msg, &anchor);
        }
    }

    // frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
    /// UNIT008 (and UNIT001 / UNIT004 for a right side the table cannot read) for each alias.
    fn alias_findings(&mut self) {
        for i in std::mem::take(&mut self.alias_issues) {
            let anchor = format!("unit/{}", i.name);
            self.raise(i.rule, None, i.file, i.span, i.message, &anchor);
        }
    }

    /// A misspelt ceiling level would silently bind no node, so it is an error like a misspelt
    /// node trust level.
    fn ceiling_levels(&mut self, fi: usize, items: &[Item]) {
        for item in items {
            if let Item::Ceiling(c) = item
                && !TRUST_LEVELS.contains(&c.level.text.as_str())
            {
                self.raise(
                    "MDL009",
                    None,
                    fi,
                    c.level.span,
                    format!(
                        "`{}` is not a trust level ({}); a ceiling for it would bind no node",
                        c.level.text,
                        TRUST_LEVELS.join(", ")
                    ),
                    &format!("ceiling/{}", c.level.text),
                );
            }
        }
    }

    fn duplicates(&mut self) {
        for (name, claims) in self.idx.claims.clone() {
            let Some(first) = claims.first() else {
                continue;
            };
            for d in claims.iter().skip(1) {
                let msg = format!(
                    "`{name}` is already declared at {}:{}",
                    self.idx.path(first.file),
                    first.span
                );
                self.raise("MDL001", None, d.file, d.span, msg, &name);
            }
        }
    }

    // ----- helpers -----

    fn unresolved_sev(&self) -> Option<Severity> {
        self.idx.degraded.then_some(Severity::Unresolved)
    }

    // frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
    fn resolve_kind(
        &mut self,
        (file, ctx): (usize, &[String]),
        path: &RefPath,
        want: &[EntityKind],
        wrong_kind_rule: &str,
        anchor: &str,
    ) -> Option<usize> {
        let Some(r) = self.idx.resolve(ctx, path) else {
            let sev = self.unresolved_sev();
            self.raise(
                "MDL006",
                sev,
                file,
                path.span,
                format!("`{}` resolves to no item", path.written()),
                anchor,
            );
            return None;
        };
        if r.via == Via::Renamed {
            self.raise(
                "MDL012",
                None,
                file,
                path.span,
                format!(
                    "`{}` is a `renamed_from` name; use `{}`",
                    path.written(),
                    self.idx.entities[r.rec].full
                ),
                anchor,
            );
        }
        if let Some(sh) = r.shadows {
            self.raise(
                "MDL015",
                None,
                file,
                path.span,
                format!(
                    "`{}` resolves to `{}` which shadows `{}`; write `::{}` for the outer one",
                    path.written(),
                    self.idx.entities[r.rec].full,
                    self.idx.entities[sh].full,
                    path.dotted()
                ),
                anchor,
            );
        }
        let kind = self.idx.kind(r.rec);
        if !want.contains(&kind) {
            let names: Vec<&str> = want.iter().map(|k| k.keyword()).collect();
            self.raise(
                wrong_kind_rule,
                None,
                file,
                path.span,
                format!(
                    "`{}` is a {} but a {} is required here",
                    path.written(),
                    kind.keyword(),
                    names.join(" or ")
                ),
                anchor,
            );
            return None;
        }
        Some(r.rec)
    }

    fn lattice(&mut self, rec: &EntityRec<'_>, id: &Ident, set: &[&str], what: &str, anchor: &str) {
        if !set.contains(&id.text.as_str()) {
            self.raise(
                "MDL009",
                None,
                rec.file,
                id.span,
                format!("`{}` is not {what} ({})", id.text, set.join(", ")),
                anchor,
            );
        }
    }

    // frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
    // frob:ticket 01MA302GTR90HTBSVJ6A70Q0VR
    // frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
    fn quantity(
        &mut self,
        rec: &EntityRec<'_>,
        q: &Quantity,
        metric: &crate::units::Metric,
        what: &str,
        anchor: &str,
    ) {
        if self.compound_bare(rec, q, anchor) {
            return;
        }
        if let Some(i) = crate::quantity_check::quantity_issue(q, metric, what, &self.table) {
            // UNIT002 of an attr is raised with its declaration by the declared-type pass.
            if i.rule == "UNIT002" && what.starts_with("`attr ") {
                return;
            }
            let message = if i.rule == "UNIT010" {
                self.with_flow_line(q, &i.message)
            } else {
                i.message
            };
            self.raise(i.rule, None, rec.file, i.span, message, anchor);
        }
    }

    /// The UNIT010 message with an `or:` line naming a flow of the same dimension, or saying to declare one.
    // frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0
    fn with_flow_line(&mut self, q: &Quantity, message: &str) -> String {
        let found = match self.table.resolve(&q.unit) {
            Ok(r) => self.flow_of_dimension(&r.dim),
            Err(_) => None,
        };
        let or = match found {
            Some(f) => format!(
                "this model has a flow of that dimension, `{}` ({}); bound that flow instead",
                f.flow, f.place
            ),
            None => format!(
                "if the limit is on what `{}` counts, declare a flow whose rate is in it and bound that flow",
                crate::unit_expr::unbracket(&q.unit)
            ),
        };
        message.replacen("\n  see:", &format!("\n  or: {or}\n  see:"), 1)
    }

    /// UNIT005 for a compound unit written without brackets; true when it fired.
    // frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
    fn compound_bare(&mut self, rec: &EntityRec<'_>, q: &Quantity, anchor: &str) -> bool {
        if !crate::unit_expr::is_bare_compound(&q.unit) {
            return false;
        }
        let glued = crate::unit_expr::glue(&q.number, &q.unit);
        let written = format!("{}{}", q.number, q.unit);
        let msg = format!(
            "`{written}` is a compound unit written without brackets\n  here: `{written}`\n  wants: a compound in brackets right after its number, with the denominator grouped (`3[KiB/(req*s)]`)\n  got: `{written}`, where the grouping of `{}` is a guess\n  fix: write `{glued}`\n  see: `frob explain UNIT005`",
            q.unit
        );
        self.raise("UNIT005", None, rec.file, q.span, msg, anchor);
        true
    }

    /// UNIT006 for a duration written where a date is expected; true when it fired.
    // frob:ticket 01MA302HQCVSXD6GHY40646PX3
    fn duration_for_date(
        &mut self,
        file: usize,
        key: &str,
        v: &Spanned<Value>,
        anchor: &str,
    ) -> bool {
        let Value::Quantity(q) = &v.value else {
            return false;
        };
        if self.table.unit_kind(&q.unit) != Some("duration") {
            return false;
        }
        let msg = format!(
            "`{key}=` needs a date (an instant) but `{}` is a duration. Write a calendar date, YYYY-MM-DD; a duration is only for `age`, `period` and `bound`",
            crate::text::quantity_text(q)
        );
        self.raise("UNIT006", None, file, v.span, msg, anchor);
        true
    }

    /// UNIT006 for a date written where a duration is expected.
    // frob:ticket 01MA302HQCVSXD6GHY40646PX3
    fn date_for_duration(
        &mut self,
        rec: &EntityRec<'_>,
        what: &str,
        d: &str,
        metric: &crate::units::Metric,
        span: Span,
        anchor: &str,
    ) {
        let msg = format!(
            "{what} needs a {} ({}) but `{d}` is a date (an instant). Write a duration such as 5 {}; `until=` is where a date goes",
            metric.noun,
            crate::units::builtin().describe(&metric.dim),
            metric.example,
        );
        self.raise("UNIT006", None, rec.file, span, msg, anchor);
    }

    // frob:ticket 01MA302GTR90HTBSVJ6A70Q0VR
    fn unit_metric_unregistered(&mut self, rec: &EntityRec<'_>, metric: &Ident, anchor: &str) {
        let table = crate::units::builtin();
        let msg = format!(
            "`{}` is not a registered metric ({}). Write one of those, or register `{}` as a [[metric]] row in a pack unit fragment",
            metric.text,
            table.metric_names().join(", "),
            metric.text
        );
        self.raise("UNIT007", None, rec.file, metric.span, msg, anchor);
    }

    // frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
    fn unit_overflow(&mut self, rec: &EntityRec<'_>, q: &Quantity, anchor: &str) {
        if let Some(msg) = crate::quantity_check::overflow_message(q, &self.table) {
            self.raise("UNIT004", None, rec.file, q.span, msg, anchor);
        }
    }

    // frob:ticket 01MA302EQBJCY8G5PFD76E91MQ
    fn unit_unknown(
        &mut self,
        rec: &EntityRec<'_>,
        q: &Quantity,
        err: &crate::units::UnitError,
        anchor: &str,
    ) {
        let msg = crate::quantity_check::unknown_message(q, err);
        self.raise(
            crate::quantity_check::unknown_rule(err),
            None,
            rec.file,
            q.span,
            msg,
            anchor,
        );
    }

    fn value_dates(&mut self, rec: &EntityRec<'_>, v: &Value, span: Span, anchor: &str) {
        match v {
            Value::Date(d) if !date_ok(d) => self.raise(
                "MDL009",
                None,
                rec.file,
                span,
                format!("`{d}` is not a valid calendar date"),
                anchor,
            ),
            Value::Quantity(q) => self.quantity_any(rec, q, anchor),
            Value::List(items) => {
                for i in items {
                    self.value_dates(rec, i, span, anchor);
                }
            }
            _ => {}
        }
    }

    // frob:ticket 01MA302FRPP5933YJJK8P6DJ1F
    fn quantity_any(&mut self, rec: &EntityRec<'_>, q: &Quantity, anchor: &str) {
        if self.compound_bare(rec, q, anchor) {
            return;
        }
        if !q.unit.is_empty()
            && let Err(e) = self.table.resolve(&q.unit)
        {
            self.unit_unknown(rec, q, &e, anchor);
        } else if !q.unit.is_empty() {
            self.unit_overflow(rec, q, anchor);
        }
    }

    /// MDL008 for each `may` argument that is the wrong type for its atom (args.rs): a path
    /// pattern for `fs`, a host pattern for `net`, a name for `process.env` / `process.spawn`.
    /// A pack atom is judged by the `args` kind its pack declares; one that declares none takes
    /// no arguments.
    // frob:ticket 01M5XNNH61Z437EDDB05X9CAQE
    // frob:ticket 01M61Y35AKW4QDRE70W6HFQAJ5
    fn grant_args(&mut self, rec: &EntityRec<'_>, m: &crate::ast::May, anchor: &str) {
        self.grant_breadth(rec, m, anchor);
        if m.args.is_empty() {
            return;
        }
        let in_pack = m.atom.pack.is_some()
            || (gob_ir::registry::atom(&m.atom.name).is_none()
                && self
                    .input
                    .packs
                    .values()
                    .any(|pin| pin.atoms.contains(&m.atom.name)));
        let kind = if in_pack {
            crate::model::pack_arg_kind(&self.input.packs, &m.atom.name)
        } else {
            let canonical = gob_ir::registry::canonical(&m.atom.name).unwrap_or(&m.atom.name);
            crate::args::arg_kind(canonical)
        };
        for a in &m.args {
            let problem = match kind {
                None => Some(format!("`{}` takes no arguments", m.atom.written())),
                Some(k)
                    if m.slots
                        .iter()
                        .any(|sl| !k.slot_names().contains(&sl.name.text.as_str())) =>
                {
                    Some(format!(
                        "`{}` takes {}: its named slot is `{}`",
                        m.atom.written(),
                        k.describe(),
                        k.slot_names().join("`, `")
                    ))
                }
                Some(k) => crate::args::validate(k, &a.value).err().map(|why| {
                    format!(
                        "`may {}({})`: {} is expected, but {why}",
                        m.atom.written(),
                        crate::args::render_arg(k, &a.value),
                        k.describe()
                    )
                }),
            };
            if let Some(msg) = problem {
                tracing::debug!(atom = %m.atom.written(), arg = %a.value, "malformed grant argument");
                self.raise(
                    "MDL008",
                    Some(Severity::Error),
                    rec.file,
                    a.span,
                    msg,
                    anchor,
                );
            }
        }
    }

    /// The `(slot=V, ...)` groups of an `only` clause (language-v2 L10): every slot is one a grant
    /// names, and a group lowers to a pattern as the grant of that atom kind does.
    // frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
    fn only_slots(
        &mut self,
        rec: &EntityRec<'_>,
        groups: &[Vec<crate::ast::GrantSlot>],
        anchor: &str,
    ) {
        for g in groups {
            let named: Vec<(String, crate::args::SlotArg)> = g
                .iter()
                .map(|s| (s.name.text.clone(), s.value.clone()))
                .collect();
            if let Err(why) = crate::args::lower_slots(&named) {
                self.raise(
                    "MDL008",
                    Some(Severity::Error),
                    rec.file,
                    g[0].name.span,
                    format!(
                        "`only ({})`: {why}",
                        crate::text::slot_group_text(g).trim_matches(['(', ')'])
                    ),
                    anchor,
                );
            }
        }
    }

    /// A `may` in a flow that also writes `only (slot=V)` groups stays inside them: every argument of
    /// the grant is matched by a group of the same slot kind. A grant with no argument, or one of
    /// another slot kind, is wider than the groups (language-v2 L10; the allowed part of the object).
    // frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
    fn flow_grant_within_only(
        &mut self,
        rec: &EntityRec<'_>,
        m: &crate::ast::May,
        span: crate::span::Span,
        anchor: &str,
    ) {
        let groups: Vec<&Vec<crate::ast::GrantSlot>> = rec
            .entity
            .clauses
            .iter()
            .filter_map(|c| match &c.kind {
                ClauseKind::Only(_, g) => Some(g),
                _ => None,
            })
            .flatten()
            .collect();
        if groups.is_empty() {
            return;
        }
        let canonical = gob_ir::registry::canonical(&m.atom.name).unwrap_or(&m.atom.name);
        let kind = crate::args::arg_kind(canonical);
        let allowed: Vec<String> = kind.map_or_else(Vec::new, |k| {
            groups
                .iter()
                .filter(|g| {
                    g.iter()
                        .all(|s| k.slot_names().contains(&s.name.text.as_str()))
                })
                .filter_map(|g| {
                    let named: Vec<_> = g
                        .iter()
                        .map(|s| (s.name.text.clone(), s.value.clone()))
                        .collect();
                    crate::args::lower_slots(&named).ok()
                })
                .flatten()
                .collect()
        });
        let outside = |arg: &str| {
            kind.is_none_or(|k| {
                !allowed
                    .iter()
                    .any(|q| crate::args::judge(k, q, arg) == crate::args::Judgement::Match)
            })
        };
        let wide = m.args.is_empty() || m.args.iter().any(|a| outside(&a.value));
        if wide {
            self.raise(
                "MDL008",
                Some(Severity::Error),
                rec.file,
                span,
                format!(
                    "`may {}` is wider than the `only (...)` of its flow: name only what the flow allows, or widen the flow's `only`",
                    m.atom.written()
                ),
                anchor,
            );
        }
    }

    /// The shortest spelling must not be the broadest grant (audit 16 F6): a grouping atom grants
    /// nothing by name and a network grant names a host. The open host `*` is written out and is
    /// undated (a dated grant is MDL013); it is priced `grant-high`, tier `dual` (l9-l12.md D6).
    // frob:ticket 01M8MYEDSWEA0MMFZ5TAHSEB1X
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    fn grant_breadth(&mut self, rec: &EntityRec<'_>, m: &crate::ast::May, anchor: &str) {
        if m.atom.pack.is_some() {
            return;
        }
        let written = m.atom.written();
        let Some(canonical) = gob_ir::registry::canonical(&m.atom.name) else {
            return;
        };
        let open = crate::lex::slot_text("host", "\"*\"");
        let mut problem = None;
        if !canonical.contains('.') && gob_ir::registry::family(canonical).len() > 1 {
            problem = Some(format!(
                "`may {written}` grants every `{canonical}.*` atom; grant the specific atom with its argument"
            ));
        } else if canonical == "net.connect" && m.args.is_empty() {
            problem = Some(format!(
                "`may {written}` with no argument allows every host and port; name the host, or write the open host `{open}` at one site (`at=`), which needs a `dual` approval"
            ));
        }
        if let Some(msg) = problem {
            self.raise(
                "MDL008",
                Some(Severity::Error),
                rec.file,
                m.atom.span,
                msg,
                anchor,
            );
        }
    }

    // frob:ticket 01MAJ03CS6HNK6JBC1NFRGBDSB
    fn atom(&mut self, rec: &EntityRec<'_>, atom: &crate::ast::Atom, anchor: &str) {
        let known = match &atom.pack {
            None => {
                gob_ir::registry::atom(&atom.name).is_some()
                    || self
                        .input
                        .packs
                        .values()
                        .any(|pin| pin.atoms.contains(&atom.name))
            }
            Some(p) => self
                .pack_refs
                .get(p)
                .and_then(Option::as_deref)
                .and_then(|id| self.input.packs.get(id))
                .is_some_and(|pin| pin.atoms.contains(&atom.name)),
        };
        if !known {
            self.raise(
                "MDL016",
                None,
                rec.file,
                atom.span,
                format!(
                    "`{}` is in no registry and no enabled pack{}",
                    atom.written(),
                    near_miss(&atom.name)
                ),
                anchor,
            );
        }
    }

    fn selector(&mut self, rec: &EntityRec<'_>, sel: &Sel, anchor: &str) {
        self.selector_at(rec, sel, anchor, true);
    }

    /// A `verified_by` selector: a PATH matching no file is `planned`, not MDL005 (grmb-selectors-exceptions 8.3).
    // frob:ticket 01M9P4MYK7XDNM6TYX4JMHVA75
    fn selector_planned(&mut self, rec: &EntityRec<'_>, sel: &Sel, anchor: &str) {
        self.selector_at(rec, sel, anchor, false);
    }

    /// MDL035: a `verified_by planned SEL;` whose path now matches a file in the walk is a stale marker.
    // frob:ticket 01M9PNSY1RAXAV8K2MM9C2EJE2
    fn planned_landed(&mut self) {
        let Some(walk) = self.input.walk.as_ref() else {
            return;
        };
        let idx = &self.idx;
        let plan = self
            .plan
            .get_or_insert_with(|| crate::plan_index::PlanModel::build(idx));
        let mut stale = Vec::new();
        for node in &plan.nodes {
            for row in &node.planned_rows {
                let Ok(parsed) = &row.sel.parsed else {
                    continue;
                };
                let mut globs = Vec::new();
                collect_globs(parsed.root(), &mut globs);
                if globs.iter().any(|g| walk.iter().any(|p| g.matches_path(p))) {
                    stale.push((
                        node.file,
                        row.span,
                        selector_text(&row.sel),
                        row.anchor.clone(),
                    ));
                }
            }
        }
        for (file, span, text, anchor) in stale {
            let msg = format!(
                "`verified_by planned {text}` names a file that now exists; drop `planned` so the clause counts as evidence"
            );
            self.raise("MDL035", None, file, span, msg, &anchor);
        }
    }

    fn selector_at(&mut self, rec: &EntityRec<'_>, sel: &Sel, anchor: &str, no_file: bool) {
        let Ok(parsed) = &sel.parsed else { return };
        if let Some(walk) = self.input.walk.as_ref().filter(|_| no_file) {
            let mut globs = Vec::new();
            collect_globs(parsed.root(), &mut globs);
            if !globs.is_empty() && !globs.iter().any(|g| walk.iter().any(|p| g.matches_path(p))) {
                self.note_no_file(rec, sel, selector_text(sel), anchor);
            }
        }
        if !satisfiable(parsed.root()) {
            self.raise(
                "MDL010",
                None,
                rec.file,
                sel.span,
                format!(
                    "selector {} cannot match anything whatever the repository holds",
                    selector_text(sel)
                ),
                anchor,
            );
        }
    }

    /// MDL008 when a node's `provides C via S` names a provider `S` its own `owns` does not cover
    /// (capabilities.md 5.3): an unowned or foreign-owned `S` is no boundary of this node.
    /// Undecidable shapes (an `owns` that is not a plain glob or a union of globs) are not reported.
    // frob:ticket 01M67CF0W52MK6V31FN6DP3TY9
    fn provider_owned(
        &mut self,
        rec: &EntityRec<'_>,
        p: &crate::ast::Provides,
        span: Span,
        anchor: &str,
    ) {
        if rec.entity.kind != EntityKind::Node {
            return;
        }
        let Ok(via) = &p.via.parsed else { return };
        let mut provided = Vec::new();
        collect_globs(via.root(), &mut provided);
        if provided.is_empty() {
            return;
        }
        let Some(Some(owned)) = self.owns_by_full.get(&rec.full) else {
            return;
        };
        let covered = |g: &gob_walk::Glob| {
            owned.iter().any(|o| {
                o.matches_path(g.path())
                    && (o.qual().is_none()
                        || g.qual().is_some() && o.matches_qual(&g.qual_segments()))
            })
        };
        let bad = provided
            .iter()
            .find(|g| !covered(g))
            .map(|g| g.text().clone());
        if let Some(bad) = bad {
            self.raise(
                "MDL008",
                None,
                rec.file,
                span,
                format!(
                    "`provides {} via` names `{}`, which node `{}` does not own",
                    p.atom.written(),
                    bad,
                    rec.full
                ),
                anchor,
            );
        }
    }

    /// MDL013 `dated-grant`: a `may ... until=` is a temporary widening, which is an `accept`
    /// (l9-l12.md D8); an undated `may` is unchanged. The fix line prints the accept.
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    fn dated_grant(&mut self, rec: &EntityRec<'_>, m: &crate::ast::May, anchor: &str) {
        let Some(kv) = m.until() else { return };
        let site =
            m.at.as_ref()
                .map_or_else(|| "PATH::SYMBOL".to_owned(), |s| s.text.trim().to_owned());
        let site = site.trim_matches('"');
        let date = match &kv.value.value {
            Value::Date(d) => d.clone(),
            _ => "YYYY-MM-DD".to_owned(),
        };
        let msg = format!(
            "dated-grant: `may {} ... until=` is a temporary widening, and a temporary widening is an `accept`: `accept CAP001 for {} at \"{site}\" until={date} owner=ID because=\"...\";` (or `ticket=\"ULID\"` for an exit event); a permanent grant takes no `until=`",
            m.atom.written(),
            m.atom.written()
        );
        self.raise("MDL013", None, rec.file, kv.key.span, msg, anchor);
    }

    /// Validates the `until=` date and `profile=` names of a grant (MDL009) and refuses a dated
    /// grant (MDL013).
    // frob:ticket 01M5XNNJTK08K3CB98MCT14W34
    // frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
    fn grant_window(&mut self, rec: &EntityRec<'_>, m: &crate::ast::May, anchor: &str) {
        self.dated_grant(rec, m, anchor);
        if let Some(kv) = m.until() {
            let ok = matches!(&kv.value.value, Value::Date(d) if date_ok(d));
            if !ok && self.duration_for_date(rec.file, "until", &kv.value, anchor) {
                // UNIT006 said it
            } else if !ok {
                tracing::debug!(span = %kv.value.span, "malformed grant `until=`");
                self.raise(
                    "MDL009",
                    None,
                    rec.file,
                    kv.value.span,
                    "`until=` needs a calendar date, YYYY-MM-DD".to_owned(),
                    anchor,
                );
            }
        }
        if let Some(kv) = m.attrs.iter().find(|kv| kv.key.text == "profile")
            && m.profiles().is_none_or(|p| p.is_empty())
        {
            tracing::debug!(span = %kv.value.span, "malformed grant `profile=`");
            self.raise(
                "MDL009",
                None,
                rec.file,
                kv.value.span,
                "`profile=` needs a profile name or a list of names".to_owned(),
                anchor,
            );
        }
    }

    /// Resolves `use NAME;` to a policy and refuses a cycle of policies (MDL006, MDL012).
    // frob:ticket 01M5XNNJTK08K3CB98MCT14W34
    fn use_policy(&mut self, rec: &EntityRec<'_>, name: &Ident, anchor: &str) {
        let path = RefPath {
            rooted: false,
            segments: vec![name.text.clone()],
            span: name.span,
        };
        let Some(target) = self.resolve_kind(
            (rec.file, &rec.ctx),
            &path,
            &[EntityKind::Policy],
            "MDL006",
            anchor,
        ) else {
            return;
        };
        if rec.entity.kind == EntityKind::Policy && self.policy_reaches(target, &rec.full) {
            tracing::debug!(policy = %rec.full, used = %name.text, "policy cycle");
            self.raise(
                "MDL012",
                None,
                rec.file,
                name.span,
                format!("`use {}` makes policy `{}` use itself", name.text, rec.full),
                anchor,
            );
        }
    }

    /// True when policy item `from` (an index) reaches the policy named `full` through `use`.
    fn policy_reaches(&self, from: usize, full: &str) -> bool {
        let mut seen = BTreeSet::new();
        let mut stack = vec![from];
        while let Some(i) = stack.pop() {
            let r = &self.idx.entities[i];
            if r.entity.kind != EntityKind::Policy || !seen.insert(i) {
                continue;
            }
            if r.full == full {
                return true;
            }
            for c in &r.entity.clauses {
                if let ClauseKind::Use(n) = &c.kind {
                    let path = RefPath {
                        rooted: false,
                        segments: vec![n.text.clone()],
                        span: n.span,
                    };
                    if let Some(next) = self.idx.resolve(&r.ctx, &path) {
                        stack.push(next.rec);
                    }
                }
            }
        }
        false
    }

    /// MDL008: two links with one identity `(mechanism, from, to, key)` (links.md 4.1); the name,
    /// `because` and clause order are not part of it.
    // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
    fn link_duplicates(&mut self) {
        let mut seen: BTreeMap<(String, String, String, String), String> = BTreeMap::new();
        let mut dups = Vec::new();
        for rec in &self.idx.entities {
            let e = rec.entity;
            let Header::Link { mechanism } = &e.header else {
                continue;
            };
            if e.kind != EntityKind::Link || e.extension {
                continue;
            }
            let end = |want_from: bool| {
                e.clauses
                    .iter()
                    .find_map(|c| match &c.kind {
                        ClauseKind::LinkFrom(s) if want_from => Some(selector_text(s)),
                        ClauseKind::LinkTo(s) if !want_from => Some(selector_text(s)),
                        _ => None,
                    })
                    .unwrap_or_default()
            };
            let key = e
                .clauses
                .iter()
                .find_map(|c| match &c.kind {
                    ClauseKind::LinkKey(k) => Some(k.value.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            let id = (mechanism.text.clone(), end(true), end(false), key);
            if let Some(first) = seen.get(&id) {
                dups.push((
                    rec.file,
                    e.name.span,
                    format!(
                        "link `{}` has the identity of link `{first}` (mechanism, from, to, key): one connection is declared once",
                        e.name.text
                    ),
                    format!("link/{}", rec.full),
                ));
            } else {
                seen.insert(id, e.name.text.clone());
            }
        }
        for (file, span, msg, anchor) in dups {
            self.raise("MDL008", None, file, span, msg, &anchor);
        }
    }

    // ----- entities -----

    fn entity(&mut self, rec: &EntityRec<'_>) {
        let e = rec.entity;
        let anchor = format!("{}/{}", e.kind.keyword(), rec.full);
        let has_hole = e
            .clauses
            .iter()
            .any(|c| matches!(c.kind, ClauseKind::Hole(_)));
        let missing_sev = has_hole.then_some(Severity::Unresolved);
        self.header(rec, &anchor, missing_sev);
        self.clauses(rec, &anchor, false);
        self.required(rec, &anchor, missing_sev);
        if e.kind == EntityKind::Vmodel {
            self.vmodel(rec, &anchor);
        }
        if e.kind == EntityKind::Claim {
            self.claim_evidence(rec, &anchor);
        }
        if matches!(
            e.kind,
            EntityKind::Claim | EntityKind::Flow | EntityKind::Boundary
        ) {
            self.proposition_links(rec, &anchor);
        }
    }

    /// The `satisfies` links of a claim, a flow or a boundary: each joins the proposition to a
    /// requirement artifact, which then reads the proposition's verdict (language-v2.md 11, slice L8).
    // frob:ticket 01MA5HBXZBJK5ZEJETHGRXQBD6
    fn proposition_links(&mut self, rec: &EntityRec<'_>, anchor: &str) {
        let source = rec.entity.kind.keyword();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for c in &rec.entity.clauses {
            let ClauseKind::Link(l) = &c.kind else {
                continue;
            };
            if !seen.insert(clause_text(&c.kind)) {
                let msg = format!("duplicate link `{}`", clause_text(&c.kind));
                self.raise("MDL014", None, rec.file, c.span, msg, anchor);
                continue;
            }
            self.vmodel_link(rec, anchor, c, l, Some(source));
        }
    }

    // frob:ticket 01MA0DKBJ3MGMA3NF5RFN7S63N
    /// A statement-form `assumed` with no evidence is Unresolved (grmb-spec 8.3), never satisfied.
    ///
    /// Any other claim is decided by its own checker (`noflow`, `reach`, `never`, `bound`); the
    /// model holds no rung that would owe it evidence on top (evidence-strength.md 8).
    fn claim_evidence(&mut self, rec: &EntityRec<'_>, anchor: &str) {
        let statement = rec.entity.clauses.iter().find_map(|c| match &c.kind {
            ClauseKind::What(ClaimWhat::Assumed { attrs, .. }) => Some((c.span, attrs)),
            _ => None,
        });
        if let Some((at, attrs)) = statement {
            self.assumed_statement_verdict(rec, at, attrs, anchor);
        }
    }

    /// A statement-form `assumed` with no evidence is Unresolved, naming its owner (grmb-spec 4.4).
    fn assumed_statement_verdict(
        &mut self,
        rec: &EntityRec<'_>,
        span: Span,
        attrs: &[KeyVal],
        anchor: &str,
    ) {
        let owner = attrs
            .iter()
            .find(|kv| kv.key.text == "owner")
            .map(|kv| crate::text::value_text(&kv.value.value));
        let has_evidence = rec
            .entity
            .clauses
            .iter()
            .any(|c| matches!(c.kind, ClauseKind::Evidence(_)));
        let v = crate::claim::assumed_statement_verdict(owner.as_deref(), has_evidence);
        self.claim_verdict(rec, span, &v, anchor);
    }

    // frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
    fn header(&mut self, rec: &EntityRec<'_>, anchor: &str, missing_sev: Option<Severity>) {
        let e = rec.entity;
        match &e.header {
            Header::Node { trust: Some(t) } => self.lattice(rec, t, &TRUST_LEVELS, "a trust level", anchor),
            Header::Node { trust: None } => self.raise(
                "MDL008",
                missing_sev,
                rec.file,
                e.name.span,
                format!("node `{}` has no trust level (`node {} : trusted`); there is no security default", e.name.text, e.name.text),
                anchor,
            ),
            Header::Flow { from, to, .. } => {
                for r in [from, to] {
                    self.resolve_kind((rec.file, &rec.ctx), r, &[EntityKind::Node], "MDL006", anchor);
                }
            }
            Header::Boundary {
                direction,
                flow,
                part,
                from,
                to,
                via,
            } => {
                self.resolve_kind((rec.file, &rec.ctx), flow, &[EntityKind::Flow], "MDL006", anchor);
                let (set, what): (&[&str], &str) = match direction {
                    Direction::Endorse => (&TRUST_LEVELS, "an element of the trust lattice"),
                    Direction::Declassify => (&LABELS, "an element of the label lattice"),
                };
                for id in [from, to] {
                    self.lattice(rec, id, set, what, anchor);
                }
                self.boundary_pair(rec, *direction, (flow, part.as_ref()), (from, to), set, anchor);
                self.boundary_enforcer(rec, *direction, flow, to, via, anchor);
            }
            Header::Artifact { level } => {
                let canon = canonical_level(&level.text);
                let known = LEVEL_PAIRS.iter().any(|(a, b)| *a == canon || *b == canon);
                if !known {
                    self.raise(
                        "MDL009",
                        None,
                        rec.file,
                        level.span,
                        format!("`{}` is not a vmodel level", level.text),
                        anchor,
                    );
                }
            }
            Header::Decision | Header::Link { .. } | Header::None => {}
        }
    }

    /// The pair checks of a boundary (boundaries.md 2, S10): the direction of the lattice, the
    /// flow's label for a `declassify`, and one boundary per `(direction, flow, A, B)`.
    // frob:ticket 01M9XVXBDJ6Z6XV48ZWVTTXYT7
    // frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
    fn boundary_pair(
        &mut self,
        rec: &EntityRec<'_>,
        direction: Direction,
        (flow, part): (&RefPath, Option<&Ident>),
        (from, to): (&Ident, &Ident),
        set: &[&str],
        anchor: &str,
    ) {
        let rank = |id: &Ident| set.iter().position(|e| *e == id.text);
        if let (Some(a), Some(b)) = (rank(from), rank(to)) {
            let wrong = match direction {
                Direction::Endorse => (a >= b).then_some("endorse raises trust"),
                Direction::Declassify => (a <= b).then_some("declassify lowers a label"),
            };
            if let Some(why) = wrong {
                self.raise(
                    "MDL009",
                    None,
                    rec.file,
                    from.span.to(to.span),
                    format!(
                        "{why}, and `{} -> {}` does not; write the pair as before -> after",
                        from.text, to.text
                    ),
                    anchor,
                );
            }
        }
        let Some(target) = self
            .idx
            .resolve(&rec.ctx, flow)
            .filter(|r| self.idx.kind(r.rec) == EntityKind::Flow)
        else {
            return;
        };
        // `for sends` / `for returns` names one data direction; the flow must carry it.
        let dirs: Vec<(&str, String)> = self.idx.entities[target.rec]
            .entity
            .clauses
            .iter()
            .filter_map(|c| match &c.kind {
                ClauseKind::Sends(l) => Some(("sends", l.label.text.clone())),
                ClauseKind::Returns(l) => Some(("returns", l.label.text.clone())),
                _ => None,
            })
            .collect();
        if let Some(p) = part
            && !dirs.iter().any(|(w, _)| *w == p.text)
        {
            self.raise(
                "MDL009",
                None,
                rec.file,
                p.span,
                format!(
                    "flow `{}` has no `{}` direction: `for {}` names a data direction the flow carries (part-not-on-flow)",
                    self.idx.entities[target.rec].full, p.text, p.text
                ),
                anchor,
            );
        }
        if direction == Direction::Declassify {
            let labels: Vec<String> = dirs
                .iter()
                .filter(|(w, _)| part.is_none_or(|p| p.text == *w))
                .map(|(_, l)| l.clone())
                .collect();
            if !labels.is_empty() && !labels.contains(&from.text) {
                let label = labels.join("`, `");
                self.raise(
                    "MDL009",
                    None,
                    rec.file,
                    from.span,
                    format!(
                        "`{}` is not the label of flow `{}` (`{label}`): a declassify starts at the flow's label (pair-not-on-flow)",
                        from.text,
                        self.idx.entities[target.rec].full
                    ),
                    anchor,
                );
            }
        }
        self.boundary_span(rec, direction, target.rec, from, to, anchor);
        self.boundary_repeat(rec, direction, (flow, part), (from, to), target.rec, anchor);
    }

    /// A boundary repeats an earlier one declared on the same flow: same direction, part and pair.
    // frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
    fn boundary_repeat(
        &mut self,
        rec: &EntityRec<'_>,
        direction: Direction,
        (flow, part): (&RefPath, Option<&Ident>),
        (from, to): (&Ident, &Ident),
        target_rec: usize,
        anchor: &str,
    ) {
        let mut earlier = false;
        for i in 0..self.idx.entities.len() {
            let other = &self.idx.entities[i];
            if std::ptr::eq(other.entity, rec.entity) {
                break;
            }
            if let Header::Boundary {
                direction: d,
                flow: f,
                part: other_part,
                from: a,
                to: b,
                ..
            } = &other.entity.header
                && *d == direction
                && other_part.as_ref().map(|p| &p.text) == part.map(|p| &p.text)
                && a.text == from.text
                && b.text == to.text
                && self
                    .idx
                    .resolve(&other.ctx, f)
                    .is_some_and(|r| r.rec == target_rec)
            {
                earlier = true;
                break;
            }
        }
        if earlier {
            self.raise(
                "MDL001",
                None,
                rec.file,
                rec.entity.name.span,
                format!(
                    "boundary `{}` repeats `{} {}{} : {} -> {}` already declared on this flow",
                    rec.entity.name.text,
                    direction.keyword(),
                    flow.written(),
                    part.map_or_else(String::new, |p| format!(" for {}", p.text)),
                    from.text,
                    to.text
                ),
                anchor,
            );
        }
    }

    /// A written `via` enforcer must be owned by the checking end of the flow (boundaries.md 4,
    /// `enforcer-wrong-end` and `enforcer-off-flow`, S7): the receiving node for `endorse`, the
    /// sending node for `declassify`. A node that is neither end passes only for an `endorse`
    /// whose own trust is at or above the pair's `to` (a shared library); a `declassify` fails
    /// closed. Only statically owned selectors are judged: an enforcer no node owns, or any
    /// `owns` that is not a plain glob, is skipped (the code-side judgement is FLOW005).
    // frob:ticket 01M9Z7MCK0HQSZ6PYAC7KBK59R
    fn boundary_enforcer(
        &mut self,
        rec: &EntityRec<'_>,
        direction: Direction,
        flow: &RefPath,
        to: &Ident,
        via: &[Sel],
        anchor: &str,
    ) {
        use crate::kernel::{node_levels, rank};
        let Some(fr) = self
            .idx
            .resolve(&rec.ctx, flow)
            .filter(|r| self.idx.kind(r.rec) == EntityKind::Flow)
        else {
            return;
        };
        let fe = &self.idx.entities[fr.rec];
        let Header::Flow {
            from: src, to: dst, ..
        } = &fe.entity.header
        else {
            return;
        };
        let end = |p: &RefPath| {
            self.idx
                .resolve(&fe.ctx, p)
                .filter(|r| self.idx.kind(r.rec) == EntityKind::Node)
                .map(|r| r.rec)
        };
        let (Some(s), Some(d)) = (end(src), end(dst)) else {
            return;
        };
        let (checking, other) = match direction {
            Direction::Endorse => (d, s),
            Direction::Declassify => (s, d),
        };
        let checking_full = self.idx.entities[checking].full.clone();
        let other_full = self.idx.entities[other].full.clone();
        let b_rank = match direction {
            Direction::Endorse => rank(&TRUST_LEVELS, &to.text),
            Direction::Declassify => None,
        };
        let mut found = Vec::new();
        for sel in via {
            let Ok(parsed) = &sel.parsed else { continue };
            let mut globs = Vec::new();
            collect_globs(parsed.root(), &mut globs);
            for g in &globs {
                let mut owners: Vec<usize> = Vec::new();
                let mut decidable = true;
                for (i, n) in self.idx.entities.iter().enumerate() {
                    if n.entity.kind != EntityKind::Node {
                        continue;
                    }
                    match self.owns_by_full.get(&n.full) {
                        Some(Some(owned)) => {
                            if owned.iter().any(|o| {
                                o.matches_path(g.path())
                                    && (o.qual().is_none()
                                        || g.qual().is_some() && o.matches_qual(&g.qual_segments()))
                            }) {
                                owners.push(i);
                            }
                        }
                        Some(None) => decidable = false,
                        None => {}
                    }
                }
                if !decidable || owners.is_empty() || owners.contains(&checking) {
                    continue;
                }
                let off_flow = !owners.contains(&other);
                if off_flow
                    && let Some(b) = b_rank
                    && owners.iter().any(|&o| {
                        node_levels(&self.idx, o)
                            .0
                            .and_then(|t| rank(&TRUST_LEVELS, &t))
                            .is_some_and(|t| t >= b)
                    })
                {
                    continue;
                }
                let why = if off_flow {
                    "is owned by a node that is not an end of the flow and is below the pair's `to` level (enforcer-off-flow)".to_owned()
                } else {
                    format!("is owned by `{other_full}`, the wrong end (enforcer-wrong-end)")
                };
                found.push(format!(
                    "`via {}` {why}; the enforcer belongs to `{checking_full}`",
                    g.text()
                ));
            }
        }
        for msg in found {
            self.raise("MDL009", None, rec.file, rec.entity.name.span, msg, anchor);
        }
    }

    /// The level pair must lie on the flow (boundaries.md 2 row 3, MDL009 `pair-not-on-flow`): an
    /// `endorse` runs between the flow's source trust and destination trust, and a `declassify`
    /// ends at or below the destination's clearance. Unranked or unresolved ends are skipped.
    // frob:ticket 01M9Z5XHJ0PGJTWY0SJ54NQBEF
    fn boundary_span(
        &mut self,
        rec: &EntityRec<'_>,
        direction: Direction,
        flow: usize,
        from: &Ident,
        to: &Ident,
        anchor: &str,
    ) {
        use crate::kernel::{node_levels, rank};
        let fe = &self.idx.entities[flow];
        let Header::Flow {
            from: src, to: dst, ..
        } = &fe.entity.header
        else {
            return;
        };
        let node = |p: &RefPath| {
            self.idx
                .resolve(&fe.ctx, p)
                .filter(|r| self.idx.kind(r.rec) == EntityKind::Node)
                .map(|r| r.rec)
        };
        let (Some(s), Some(d)) = (node(src), node(dst)) else {
            return;
        };
        let flow_name = fe.full.clone();
        let msg = match direction {
            Direction::Endorse => {
                let lo = node_levels(&self.idx, s)
                    .0
                    .and_then(|t| rank(&TRUST_LEVELS, &t));
                let hi = node_levels(&self.idx, d)
                    .0
                    .and_then(|t| rank(&TRUST_LEVELS, &t));
                let (Some(lo), Some(hi), Some(a), Some(b)) = (
                    lo,
                    hi,
                    rank(&TRUST_LEVELS, &from.text),
                    rank(&TRUST_LEVELS, &to.text),
                ) else {
                    return;
                };
                (a < lo || b > hi).then(|| {
                    format!(
                        "`{} -> {}` is not between the trust of flow `{flow_name}` (`{}` to `{}`) (pair-not-on-flow)",
                        from.text, to.text, TRUST_LEVELS[lo], TRUST_LEVELS[hi]
                    )
                })
            }
            Direction::Declassify => {
                let clearance = node_levels(&self.idx, d).1;
                let (Some(c), Some(b)) = (rank(&LABELS, &clearance), rank(&LABELS, &to.text))
                else {
                    return;
                };
                (b > c).then(|| {
                    format!(
                        "`{}` is above the clearance `{clearance}` of the node flow `{flow_name}` ends at (pair-not-on-flow)",
                        to.text
                    )
                })
            }
        };
        if let Some(msg) = msg {
            self.raise("MDL009", None, rec.file, from.span.to(to.span), msg, anchor);
        }
    }

    /// A `sends`/`returns` clause: its label is a lattice element, its contract a contract, and
    /// the verb of the flow must move data that way (language-v2.md 3.1).
    // frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
    fn flow_label(&mut self, rec: &EntityRec<'_>, c: &Clause, l: &FlowLabel, anchor: &str) {
        self.lattice(rec, &l.label, &LABELS, "a label", anchor);
        if let Some(r) = &l.contract {
            self.resolve_kind(
                (rec.file, &rec.ctx),
                r,
                &[EntityKind::Contract],
                "MDL006",
                anchor,
            );
        }
        let Header::Flow { verb, .. } = &rec.entity.header else {
            return;
        };
        let (word, ok, fix) = match &c.kind {
            ClauseKind::Sends(_) => (
                "sends",
                verb.sends(),
                "a `reads` flow moves data to the subject: write `returns`, or change the verb to `calls` or `writes`",
            ),
            _ => (
                "returns",
                verb.returns(),
                "a `writes` flow moves data to the object only: write `sends`, or change the verb to `calls` or `reads`",
            ),
        };
        if !ok {
            self.raise(
                "MDL009",
                None,
                rec.file,
                c.span,
                format!("`{word}` does not fit a `{}` flow; {fix}", verb.keyword()),
                anchor,
            );
        }
    }

    // frob:ticket 01M9X5TCH4K3TSZ6JBEQM41GKK
    fn required(&mut self, rec: &EntityRec<'_>, anchor: &str, sev: Option<Severity>) {
        let e = rec.entity;
        let has = |keys: &[&str]| {
            e.clauses
                .iter()
                .any(|c| keys.contains(&clause_key(&c.kind)))
        };
        let need: &[(&str, &[&str])] = match e.kind {
            EntityKind::Node => &[("clearance", &["clearance"])],
            EntityKind::Contract => &[("shape", &["shape"])],
            EntityKind::Claim => &[(
                "what",
                &[
                    "noflow",
                    "reach",
                    "depends",
                    "never",
                    "assumed statement",
                    "bound",
                ],
            )],
            EntityKind::Pack => &[("ref", &["ref"]), ("version", &["version"])],
            EntityKind::Template => &[("exempt", &["exempt"])],
            EntityKind::Double => &[("unit", &["unit"]), ("stands_for", &["stands_for"])],
            EntityKind::Link => &[
                ("from", &["from"]),
                ("to", &["to"]),
                ("assumed", &["assumed"]),
            ],
            _ => &[],
        };
        if e.kind == EntityKind::Boundary && !e.extension {
            let parsed = &self.root.files[rec.file].parsed;
            let sentence = parsed
                .attachments
                .of(e.id)
                .iter()
                .any(|&i| parsed.comments[i].kind == crate::lex::CommentKind::Doc);
            if !sentence {
                self.raise(
                    "MDL008",
                    sev,
                    rec.file,
                    e.name.span,
                    format!(
                        "boundary `{}` is missing its sentence: write what it guarantees as a `///` line above it",
                        e.name.text
                    ),
                    anchor,
                );
            }
        }
        let flow_need: Vec<(&str, &[&str])> = match &e.header {
            Header::Flow { verb, .. } if e.kind == EntityKind::Flow && !e.extension => {
                let mut v: Vec<(&str, &[&str])> = Vec::new();
                if verb.sends() {
                    v.push(("sends", &["sends"]));
                }
                if verb.returns() {
                    v.push(("returns", &["returns"]));
                }
                v
            }
            _ => Vec::new(),
        };
        for (name, keys) in need.iter().copied().chain(flow_need) {
            if !has(keys) {
                self.raise(
                    "MDL008",
                    sev,
                    rec.file,
                    e.name.span,
                    format!(
                        "{} `{}` is missing required field `{name}`",
                        e.kind.keyword(),
                        e.name.text
                    ),
                    anchor,
                );
            }
        }
    }

    // frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn clauses(&mut self, rec: &EntityRec<'_>, anchor: &str, extension: bool) {
        let e = rec.entity;
        let mut seen: BTreeMap<(&str, String), Span> = BTreeMap::new();
        let mut scalar_seen: BTreeSet<String> = BTreeSet::new();
        let mut attr_keys: BTreeMap<&str, String> = BTreeMap::new();
        for c in &e.clauses {
            let key = clause_key(&c.kind);
            let canon = clause_text(&c.kind);
            if matches!(c.kind, ClauseKind::Hole(_)) {
                continue;
            }
            if let ClauseKind::Unbuilt(u) = &c.kind {
                // plan facts of a deliverable are inert until work-truth W4 reads them
                if u.slice == crate::parse::PLAN_FACT_SLICE && e.kind == EntityKind::Vmodel {
                    continue;
                }
                self.not_built(rec.file, c.span, &format!("`{}`", u.text), u.slice, anchor);
                continue;
            }
            // `exempt ATOM at SEL` belongs to a template; `exempt RULE` to every other entity.
            let exempt_misplaced = key == "exempt"
                && matches!(c.kind, ClauseKind::Excuse(_)) != (e.kind == EntityKind::Template);
            if exempt_misplaced || !allowed(e.kind, key) {
                self.raise(
                    "MDL000",
                    None,
                    rec.file,
                    c.span,
                    format!(
                        "clause `{}` is not valid in a {}",
                        clause_written_key(&c.kind),
                        e.kind.keyword()
                    ),
                    anchor,
                );
                continue;
            }
            if !is_list(key) {
                if extension {
                    self.raise(
                        "MDL008",
                        None,
                        rec.file,
                        c.span,
                        format!("`extend` may only add list clauses; `{key}` is scalar"),
                        anchor,
                    );
                } else if !scalar_seen.insert(scalar_group(key).to_owned()) {
                    self.raise(
                        "MDL008",
                        None,
                        rec.file,
                        c.span,
                        format!("scalar clause `{}` appears twice", scalar_group(key)),
                        anchor,
                    );
                }
            }
            if let ClauseKind::Attr { key: k, value } = &c.kind {
                let txt = value
                    .as_ref()
                    .map(|v| crate::text::value_text(&v.value))
                    .unwrap_or_default();
                if let Some(prev) = attr_keys.get(k.text.as_str()) {
                    if *prev != txt {
                        self.raise(
                            "MDL008",
                            None,
                            rec.file,
                            c.span,
                            format!("attribute `{}` is set twice with different values", k.text),
                            anchor,
                        );
                    }
                } else {
                    attr_keys.insert(k.text.as_str(), txt);
                }
            }
            if is_list(key)
                && key != "implements"
                && !matches!(c.kind, ClauseKind::Link(_))
                && let Some(first) = seen.get(&(key, canon.clone()))
            {
                let msg = format!("`{canon}` repeats the clause at bytes {first}");
                self.raise("MDL017", None, rec.file, c.span, msg, anchor);
            }
            seen.entry((key, canon)).or_insert(c.span);
            self.clause(rec, c, anchor);
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "a flat dispatch with one arm per clause kind (grmb-spec 4 and 11)"
    )]
    // frob:ticket 01M9XFK6WXJPFRWZAFFQFSQZ9J
    // frob:ticket 01MA2PV2Y2V9H62AHATBXQZN6Z
    // frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
    // frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    fn clause(&mut self, rec: &EntityRec<'_>, c: &Clause, anchor: &str) {
        let e = rec.entity;
        self.entity_attr(rec, c, anchor);
        match &c.kind {
            ClauseKind::Owns(s)
            | ClauseKind::Surface(s)
            | ClauseKind::Config(s)
            | ClauseKind::Unit(s)
            | ClauseKind::LinkFrom(s)
            | ClauseKind::LinkTo(s)
            | ClauseKind::StandsFor(StandsFor::Unit(s))
            | ClauseKind::Shape(s)
            | ClauseKind::Evidence(Evidence::Tests(s)) => {
                self.selector(rec, s, anchor);
            }
            ClauseKind::Only(v, groups) => {
                for s in v {
                    self.selector(rec, s, anchor);
                }
                self.only_slots(rec, groups, anchor);
            }
            // frob:ticket 01M9P4MYK7XDNM6TYX4JMHVA75
            ClauseKind::StandsFor(StandsFor::Flow(name)) => {
                self.resolve_kind(
                    (rec.file, &rec.ctx),
                    name,
                    &[EntityKind::Flow],
                    "MDL006",
                    anchor,
                );
            }
            ClauseKind::Evidence(Evidence::VerifiedBy(s) | Evidence::Outage(s)) => {
                // a `verified_by` naming no file is `planned`, not MDL005 (grmb-selectors-exceptions 8.3)
                self.selector_planned(rec, s, anchor);
            }
            ClauseKind::May(m) => {
                self.atom(rec, &m.atom, anchor);
                if let Some(at) = &m.at {
                    self.selector(rec, at, anchor);
                }
                self.grant_args(rec, m, anchor);
                self.grant_window(rec, m, anchor);
                if e.kind == EntityKind::Flow {
                    self.flow_grant_within_only(rec, m, c.span, anchor);
                }
                // frob:ticket 01M4GYBTXAPBEX9QYWYX5FKR67
                if !m.has_reason() {
                    self.raise(
                        "MDL008",
                        Some(Severity::Error),
                        rec.file,
                        c.span,
                        format!(
                            "`may {}` states no reason; add `because=\"...\"` or `ticket=\"...\"`",
                            m.atom.written()
                        ),
                        anchor,
                    );
                }
            }
            // frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
            ClauseKind::Forbid(f) => {
                self.atom(rec, &f.atom, anchor);
                match &f.except {
                    Some(crate::ast::ForbidExcept::Via(s)) => self.selector(rec, s, anchor),
                    Some(crate::ast::ForbidExcept::Atom { atom, .. }) => {
                        self.atom(rec, atom, anchor);
                    }
                    None => {}
                }
                if let Some(at) = &f.at {
                    self.selector(rec, at, anchor);
                }
            }
            // frob:ticket 01MA47BVQD5JWEAD49N429W1R8
            ClauseKind::Callback(cb) => {
                for atom in &cb.atoms {
                    self.atom(rec, atom, anchor);
                }
                self.selector(rec, &cb.at, anchor);
                if !cb.has_reason() {
                    self.raise(
                        "MDL008",
                        Some(Severity::Error),
                        rec.file,
                        c.span,
                        format!(
                            "`callback {}` states no reason; add `because=\"...\"` or `ticket=\"...\"`",
                            cb.param.text
                        ),
                        anchor,
                    );
                }
            }
            ClauseKind::Use(name) => self.use_policy(rec, name, anchor),
            ClauseKind::ShipsWith(nodes) => self.ships_with(rec, nodes, anchor),
            ClauseKind::Provides(p) => {
                self.atom(rec, &p.atom, anchor);
                self.selector(rec, &p.via, anchor);
                self.provider_owned(rec, p, c.span, anchor);
            }
            ClauseKind::Excuse(x) => {
                self.atom(rec, &x.atom, anchor);
                match &x.selector {
                    Some(sel) => self.selector(rec, sel, anchor),
                    None => self.raise(
                        "MDL008",
                        None,
                        rec.file,
                        c.span,
                        format!("`exempt {}` requires `for SELECTOR`", x.atom.written()),
                        anchor,
                    ),
                }
                let because = x.attrs.iter().find(|a| a.key.text == "because");
                let ok = matches!(because, Some(KeyVal { value, .. }) if matches!(&value.value, Value::Str(s) if !s.trim().is_empty()));
                if !ok {
                    self.raise(
                        "MDL008",
                        None,
                        rec.file,
                        c.span,
                        format!(
                            "`exempt {}` requires a non-empty `because=\"...\"`",
                            x.atom.written()
                        ),
                        anchor,
                    );
                }
            }
            ClauseKind::Clearance(i) => {
                self.lattice(rec, i, &LABELS, "a label", anchor);
            }
            ClauseKind::Sends(l) | ClauseKind::Returns(l) => self.flow_label(rec, c, l, anchor),
            ClauseKind::Kind(i) if e.kind == EntityKind::Node => {
                // frob:ticket 01M8MA2XBXMHP0RQ4VVX5HAS9X
                if i.text == "external"
                    && e.clauses
                        .iter()
                        .any(|x| matches!(x.kind, ClauseKind::Owns(_)))
                {
                    self.raise(
                        "MDL008",
                        Some(Severity::Error),
                        rec.file,
                        i.span,
                        "`kind external` on a node that owns code switches off every capability rule for that code; an external node owns nothing, so remove its `owns` or change the kind".to_owned(),
                        anchor,
                    );
                }
                // `kind test` selects the `test` grant profile for everything the node owns, so it
                // may own only test code: a production glob here would widen every `profile=test` grant.
                if i.text == "test" {
                    for c in &e.clauses {
                        if let ClauseKind::Owns(sel) = &c.kind
                            && !owns_test_code(&sel.text)
                        {
                            self.raise(
                                "MDL008",
                                Some(Severity::Error),
                                rec.file,
                                sel.span,
                                format!(
                                    "`kind test` node owns {}, which names no test path (`test`, `tests`, `spec`, `fixtures`, `e2e`); the `test` profile would widen grants over production code",
                                    sel.text
                                ),
                                anchor,
                            );
                        }
                    }
                }
                if !self.has_pack && !NODE_KINDS.contains(&i.text.as_str()) {
                    self.raise(
                        "MDL009",
                        None,
                        rec.file,
                        i.span,
                        format!(
                            "`{}` is not a node kind ({})",
                            i.text,
                            NODE_KINDS.join(", ")
                        ),
                        anchor,
                    );
                }
            }
            ClauseKind::Quantity(k, q) => {
                if let Some(m) = crate::units::builtin().metric(k.keyword()) {
                    self.quantity(rec, q, m, k.keyword(), anchor);
                }
            }
            ClauseKind::Retention { quantity, .. } => {
                if let Some(m) = crate::units::builtin().metric("age") {
                    self.quantity(rec, quantity, m, "`offers retention`", anchor);
                }
            }
            ClauseKind::Versioning(v) => self.versioning(rec, v, anchor),
            ClauseKind::What(w) => self.what(rec, w, anchor),
            ClauseKind::Assumed(kvs) => self.assumed_keys(rec, c.span, kvs, anchor),
            ClauseKind::Attr {
                key,
                value: Some(v),
            } => match (
                &v.value,
                self.decls.std_metric(&key.text, crate::units::builtin()),
            ) {
                (Value::Quantity(qty), Some(slot)) => {
                    self.quantity(rec, qty, slot, &format!("`attr {}`", key.text), anchor);
                }
                (Value::Date(d), Some(slot))
                    if crate::units::builtin().class(&slot.dim) == "Time" =>
                {
                    let what = format!("`attr {}`", key.text);
                    self.date_for_duration(rec, &what, d, slot, v.span, anchor);
                }
                _ => self.value_dates(rec, &v.value, v.span, anchor),
            },
            ClauseKind::Version(s) => {
                let ok = s.value.split('.').count() == 3
                    && s.value
                        .split('.')
                        .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
                if !ok {
                    self.raise(
                        "MDL009",
                        None,
                        rec.file,
                        s.span,
                        format!("`{}` is not an exact X.Y.Z version (no ranges)", s.value),
                        anchor,
                    );
                }
            }
            ClauseKind::Exception(x) => {
                let ctx = ExcCtx {
                    file: rec.file,
                    top: false,
                };
                self.exception(ctx, x, c.span, anchor);
                // frob:ticket 01M8MYGK6VP15DVFY43D3DG495
                if rec.entity.kind == EntityKind::Policy && is_cap_exception_rule(&x.rule.text) {
                    self.raise(
                        "MDL013",
                        None,
                        rec.file,
                        c.span,
                        format!(
                            "`{}` of `{}` inside a policy applies to no node, so it would silence nothing; write it in the node that needs it",
                            x.kind.keyword(),
                            x.rule.text
                        ),
                        anchor,
                    );
                }
            }
            _ => {}
        }
    }

    fn versioning(&mut self, rec: &EntityRec<'_>, v: &crate::ast::Versioning, anchor: &str) {
        for kv in &v.attrs {
            let val = match &kv.value.value {
                Value::Ident(i) => Some(i.as_str()),
                _ => None,
            };
            let (ok, what) = match kv.key.text.as_str() {
                "scheme" => (
                    val.is_some_and(|s| ["semver", "date", "integer", "none"].contains(&s)),
                    "scheme is one of semver, date, integer, none",
                ),
                "compat" => (
                    val.is_some_and(|s| ["backward", "forward", "full", "none"].contains(&s)),
                    "compat is one of backward, forward, full, none",
                ),
                "current" => (
                    matches!(kv.value.value, Value::Str(_)),
                    "current is a string",
                ),
                _ => (false, "versioning knows scheme, current and compat"),
            };
            if !ok {
                self.raise(
                    "MDL009",
                    None,
                    rec.file,
                    kv.value.span,
                    what.to_owned(),
                    anchor,
                );
            }
        }
    }

    /// The keys of an `assumed` in either form: `owner`, `until` and `because` are required and dates are dates.
    fn assumed_keys(&mut self, rec: &EntityRec<'_>, span: Span, kvs: &[KeyVal], anchor: &str) {
        // a link's `until=` is optional (links.md 4.2): the approval, not an expiry, keeps it honest
        let required: &[&str] = if rec.entity.kind == EntityKind::Link {
            &["owner", "because"]
        } else {
            &["owner", "until", "because"]
        };
        for &k in required {
            // `review=` is the bridged major-2 spelling of `until=` (grmb-spec 7, D160)
            let alt = if k == "until" { "review" } else { k };
            if !kvs.iter().any(|kv| kv.key.text == k || kv.key.text == alt) {
                self.raise(
                    "MDL008",
                    None,
                    rec.file,
                    span,
                    format!("`assumed` requires `{k}=`"),
                    anchor,
                );
            }
        }
        for kv in kvs {
            if kv.key.text == "review" {
                tracing::debug!(span = %kv.key.span, "bridged `review=` key; reporting MDL012");
                self.raise(
                    "MDL012",
                    None,
                    rec.file,
                    kv.key.span,
                    "`review=` is a deprecated spelling; write `until=` (grmb-spec 7, 11.1)"
                        .to_owned(),
                    anchor,
                );
            }
            if matches!(kv.key.text.as_str(), "review" | "until")
                && !matches!(kv.value.value, Value::Date(_))
                && !self.duration_for_date(rec.file, &kv.key.text, &kv.value, anchor)
            {
                self.raise(
                    "MDL009",
                    None,
                    rec.file,
                    kv.value.span,
                    format!("`{}=` needs a date", kv.key.text),
                    anchor,
                );
            }
            self.value_dates(rec, &kv.value.value, kv.value.span, anchor);
        }
    }

    // frob:ticket 01M9XFK6WXJPFRWZAFFQFSQZ9J
    // frob:ticket 01MA302GTR90HTBSVJ6A70Q0VR
    // frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
    /// A `bound METRIC TARGET <= Q` claim: resolve the target, check the metric and its unit.
    fn bound_claim(
        &mut self,
        rec: &EntityRec<'_>,
        parts: (&Ident, &RefPath, &Quantity),
        anchor: &str,
    ) {
        let (metric, target, limit) = parts;
        let scenario = self.idx.resolve(&rec.ctx, target).is_none()
            && self.scenario_paths().lookup(&rec.ctx, target).is_some();
        let hit = (!scenario)
            .then(|| {
                self.resolve_kind(
                    (rec.file, &rec.ctx),
                    target,
                    &[EntityKind::Node, EntityKind::Flow],
                    "MDL006",
                    anchor,
                )
            })
            .flatten();
        match crate::units::builtin().metric(&metric.text) {
            Some(m) => {
                self.quantity(rec, limit, m, &format!("`bound {}`", metric.text), anchor);
            }
            None => self.unit_metric_unregistered(rec, metric, anchor),
        }
        if metric.text == "units_used" {
            self.facts.deferred.push((anchor.to_owned(), "FLOW008"));
        }
        if crate::keywords::COUNT_BOUND_METRICS.contains(&metric.text.as_str()) {
            let v = self.count_bound((metric, target, limit), hit);
            self.claim_verdict(rec, metric.span, &v, anchor);
            return;
        }
        let v = self.bound_decided(rec, (metric, target, limit), hit);
        self.claim_verdict(rec, metric.span, &v, anchor);
    }

    // frob:ticket 01MA5DR08428SVB225X3K8SCFH
    /// The verdict of a count budget (`fan_out`, `fan_in`, `writers`, `units_used`) on the declared
    /// flows: refuted above the limit, Unresolved when a hole may hide a flow or the target is not
    /// what the metric counts, else held. `units_used` reads the crossing, so binding decides it.
    fn count_bound(&self, parts: (&Ident, &RefPath, &Quantity), hit: Option<usize>) -> Verdict {
        let (metric, target, limit) = parts;
        let (m, name) = (metric.text.as_str(), target.written());
        let want = if m == "units_used" {
            EntityKind::Flow
        } else {
            EntityKind::Node
        };
        let Some(i) = hit.filter(|i| self.idx.kind(*i) == want) else {
            return Verdict::Unresolved(format!(
                "`bound {m} {name}`: `{m}` counts on a {}, and `{name}` is not one, so nothing is measured",
                if want == EntityKind::Flow {
                    "flow"
                } else {
                    "node"
                }
            ));
        };
        if !limit.unit.is_empty() {
            // UNIT002 has already refused the unit; nothing is measured against it
            return Verdict::Satisfied;
        }
        let Some(n) = crate::claim::count_limit(limit) else {
            return Verdict::Unresolved(format!(
                "`bound {m} {name}`: the limit `{}` is not a whole count, so it cannot be compared",
                limit.number
            ));
        };
        if m == "units_used" {
            return Verdict::Satisfied;
        }
        let triples = self.declared_triples();
        let flows: Vec<_> = triples
            .iter()
            .map(|(a, v, b)| (a.as_str(), *v, b.as_str()))
            .collect();
        let full = &self.idx.entities[i].full;
        let found = crate::claim::count_names(m, full, &flows).unwrap_or_default();
        let list = found.iter().copied().collect::<Vec<_>>().join(", ");
        if found.len() as u64 > n {
            return Verdict::Refuted(format!(
                "`{m} {name}` is {} ({list}), over the bound {n}: raising the bound is a model edit under review",
                found.len()
            ));
        }
        if self.idx.degraded {
            return Verdict::Unresolved(format!(
                "`bound {m} {name} <= {n}`: {} declared so far ({list}), but a hole or an unread file may hide a flow",
                found.len()
            ));
        }
        Verdict::Satisfied
    }

    /// Every declared flow between two nodes as `(subject, verb, object)` full names.
    fn declared_triples(&self) -> Vec<(String, crate::ast::FlowVerb, String)> {
        self.idx
            .entities
            .iter()
            .filter(|r| r.entity.kind == EntityKind::Flow)
            .filter_map(|r| {
                let Header::Flow { verb, from, to } = &r.entity.header else {
                    return None;
                };
                let a = crate::claim::node_of(&self.idx, &r.ctx, from)?;
                let b = crate::claim::node_of(&self.idx, &r.ctx, to)?;
                Some((
                    self.idx.entities[a].full.clone(),
                    *verb,
                    self.idx.entities[b].full.clone(),
                ))
            })
            .collect()
    }

    // frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
    /// The verdict of a `bound`: a scenario or flow target from its declared quantities, else the
    /// generic Unresolved naming what to bound.
    fn bound_decided(
        &mut self,
        rec: &EntityRec<'_>,
        parts: (&Ident, &RefPath, &Quantity),
        hit: Option<usize>,
    ) -> Verdict {
        let (metric, target, limit) = parts;
        let Some(m) = crate::units::builtin().metric(&metric.text) else {
            return crate::claim::bound_verdict(&metric.text, target);
        };
        if let Some(i) = hit
            && self.idx.kind(i) == EntityKind::Flow
        {
            let declared = crate::bound::flow_declared(self.idx.entities[i].entity, m);
            return crate::bound::flow_bound(
                (m, &target.written(), limit),
                declared.as_ref(),
                &self.table,
            );
        }
        let table = self.table.clone();
        crate::bound::scenario_bound(
            (m, target, limit),
            &rec.ctx,
            (self.scenario_paths(), &table),
        )
        .unwrap_or_else(|| crate::claim::bound_verdict(&metric.text, target))
    }

    // frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
    /// The scenario path trees, built the first time a `bound` needs them.
    fn scenario_paths(&mut self) -> &crate::plan_check::ScenarioPaths {
        let idx = &self.idx;
        self.paths
            .get_or_insert_with(|| crate::plan_check::scenario_paths(idx))
    }

    /// A `never` claim: its subject is a node and its `except via` a selector; CLAIM004 judges it.
    fn never_claim(
        &mut self,
        rec: &EntityRec<'_>,
        subject: &RefPath,
        except_via: Option<&Sel>,
        anchor: &str,
    ) {
        self.resolve_kind(
            (rec.file, &rec.ctx),
            subject,
            &[EntityKind::Node],
            "MDL006",
            anchor,
        );
        if let Some(s) = except_via {
            self.selector(rec, s, anchor);
        }
        self.facts.deferred.push((anchor.to_owned(), "CLAIM004"));
    }

    /// `ships with N, ...;`: every name is a node other than the one that writes it (MDL006, MDL009);
    /// whether the two really are one deployable is FLOW016, judged by bind.
    // frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
    fn ships_with(&mut self, rec: &EntityRec<'_>, nodes: &[RefPath], anchor: &str) {
        for n in nodes {
            let hit = self.resolve_kind(
                (rec.file, &rec.ctx),
                n,
                &[EntityKind::Node],
                "MDL006",
                anchor,
            );
            if let Some(h) = hit
                && self.idx.entities[h].full == rec.full
            {
                self.raise(
                    "MDL009",
                    None,
                    rec.file,
                    n.span,
                    format!(
                        "`{}` is the node that writes this `ships with`; a node cannot ship with itself (self-ship): name the other node",
                        n.written()
                    ),
                    anchor,
                );
            }
        }
    }

    /// An outage claim: each unit is a node and an outage unit (MDL006, MDL009); the verdict is bind's.
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    fn survives_claim(
        &mut self,
        rec: &EntityRec<'_>,
        subject: &RefPath,
        units: &[RefPath],
        anchor: &str,
    ) {
        for u in units {
            let hit = self.resolve_kind(
                (rec.file, &rec.ctx),
                u,
                &[EntityKind::Node],
                "MDL006",
                anchor,
            );
            if let Some(n) = hit
                && !crate::claim::is_outage_unit(&self.idx, n)
            {
                self.raise(
                        "MDL009",
                        None,
                        rec.file,
                        u.span,
                        format!(
                            "`{}` is not an outage unit (not-an-outage-unit): it is no flow's object and its kind is not store, queue, cache, external or service, so it cannot be out alone",
                            u.written()
                        ),
                        anchor,
                    );
            }
        }
        self.facts.deferred.push((anchor.to_owned(), "CLAIM001"));
        self.claim_verdict(rec, subject.span, &Verdict::Satisfied, anchor);
    }

    // frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
    /// A `where` claim: lower it to one `never X rel Y` member per ordered pair (claim-compaction.md 4.3) and judge each
    /// member with the verdict of its hand-written twin. The parent's verdict is the conjunction (Q2).
    fn where_members(&mut self, rec: &EntityRec<'_>, w: &ClaimWhat, span: Span, anchor: &str) {
        let (ClaimWhat::Where { depends, .. }, Some(spec)) =
            (w, crate::where_claim::Spec::of(w, span, &rec.ctx))
        else {
            return;
        };
        self.claim_binding(rec.file, &rec.full, w, span, anchor);
        if !self.where_expr_sound((rec.file, &rec.ctx), &rec.full, w, anchor) {
            return;
        }
        let low = crate::where_claim::lower(&self.idx, rec.file, &spec);
        for p in low.problems {
            self.raise("MDL009", None, p.file, p.span, p.message, anchor);
        }
        let graph = if *depends {
            crate::claim::Graph::Dependency
        } else {
            crate::claim::Graph::Data
        };
        let path = |full: &str| RefPath {
            rooted: false,
            segments: full.split('.').map(str::to_owned).collect(),
            span,
        };
        let mut parent = Verdict::Satisfied;
        for m in &low.members {
            let name = format!("{anchor}[{}, {}]", m.ends.0, m.ends.1);
            let v = if let Some(why) = &m.undecided {
                Verdict::Unresolved(format!(
                    "`never {} {} {}` ({}): {why}",
                    m.ends.0,
                    if *depends { "depends on" } else { "flows to" },
                    m.ends.1,
                    m.note
                ))
            } else {
                let v = crate::claim::flow_verdict(
                    &self.idx,
                    &[],
                    (&path(&m.ends.0), &path(&m.ends.1)),
                    (false, graph),
                    self.idx.degraded,
                );
                crate::claim::with_note(v, &m.note)
            };
            if *depends {
                self.facts.deferred.push((name.clone(), "CLAIM003"));
            }
            parent = match (&parent, &v) {
                (Verdict::Refuted(_), _) | (_, Verdict::Satisfied) => parent,
                (_, Verdict::Refuted(_)) | (Verdict::Satisfied, _) => v.clone(),
                _ => parent,
            };
            let root = matches!(v, Verdict::Refuted(_))
                .then(|| {
                    crate::where_claim::root_of(
                        &self.idx,
                        graph,
                        (&m.ends.0, &m.ends.1),
                        &spec,
                        &low.domain,
                    )
                })
                .flatten();
            self.member = Some((anchor.to_owned(), name.clone(), root));
            self.claim_verdict(rec, span, &v, &name);
            self.member = None;
        }
        self.facts.verdicts.push((anchor.to_owned(), parent));
    }

    // frob:ticket 01M9XFK6WXJPFRWZAFFQFSQZ9J
    fn what(&mut self, rec: &EntityRec<'_>, w: &ClaimWhat, anchor: &str) {
        match w {
            ClaimWhat::Where { subject, .. } => self.where_members(rec, w, subject.span, anchor),
            ClaimWhat::Family { .. } => self.family_members(rec, w, anchor),
            ClaimWhat::DependsVia(a, b, via) => {
                for r in [a, b].into_iter().chain(via) {
                    self.resolve_kind(
                        (rec.file, &rec.ctx),
                        r,
                        &[EntityKind::Node],
                        "MDL006",
                        anchor,
                    );
                }
                self.facts.deferred.push((anchor.to_owned(), "CLAIM003"));
                let v = crate::claim::depends_via_verdict(
                    &self.idx,
                    &rec.ctx,
                    (a, b, via),
                    self.idx.degraded,
                );
                self.claim_verdict(rec, a.span, &v, anchor);
            }
            ClaimWhat::Survives { units, subject, .. } => {
                self.survives_claim(rec, subject, units, anchor);
            }
            ClaimWhat::Noflow(a, b) | ClaimWhat::Reach(a, b) | ClaimWhat::Depends(a, b) => {
                for r in [a, b] {
                    self.resolve_kind(
                        (rec.file, &rec.ctx),
                        r,
                        &[EntityKind::Node],
                        "MDL006",
                        anchor,
                    );
                }
                if matches!(w, ClaimWhat::Depends(..)) {
                    self.facts.deferred.push((anchor.to_owned(), "CLAIM003"));
                }
                let reach = matches!(w, ClaimWhat::Reach(..));
                let graph = if matches!(w, ClaimWhat::Depends(..)) {
                    crate::claim::Graph::Dependency
                } else {
                    crate::claim::Graph::Data
                };
                let v = crate::claim::flow_verdict(
                    &self.idx,
                    &rec.ctx,
                    (a, b),
                    (reach, graph),
                    self.idx.degraded,
                );
                self.claim_verdict(rec, a.span, &v, anchor);
            }
            ClaimWhat::Never {
                subject,
                except_via,
                ..
            } => self.never_claim(rec, subject, except_via.as_ref(), anchor),
            ClaimWhat::Assumed {
                statement,
                on,
                attrs,
                ..
            } => {
                if statement.value.is_empty() {
                    self.raise(
                        "MDL008",
                        None,
                        rec.file,
                        statement.span,
                        "`assumed` needs a non-empty statement".to_owned(),
                        anchor,
                    );
                }
                self.assumed_keys(rec, statement.span, attrs, anchor);
                if let Some(n) = on {
                    self.resolve_kind(
                        (rec.file, &rec.ctx),
                        n,
                        &[EntityKind::Node],
                        "MDL006",
                        anchor,
                    );
                }
            }
            ClaimWhat::Bound {
                metric,
                target,
                limit,
            } => self.bound_claim(rec, (metric, target, limit), anchor),
        }
    }

    /// MDL000 `not-built`: the production parses and prints, but no rule reads it yet, so it is
    /// refused naming the slice that will (language-v2.md 8, L3).
    // frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
    fn not_built(&mut self, file: usize, span: Span, what: &str, slice: &str, anchor: &str) {
        self.raise(
            "MDL000",
            None,
            file,
            span,
            crate::keywords::not_built_message(what, slice),
            anchor,
        );
    }

    /// Note which flow each boundary acts on, so the boundary reads that flow's verdict.
    // frob:ticket 01MA5M8VXEHXEYQ8R45PZG4K9H
    fn boundary_flows(&mut self) {
        for b in &self.idx.entities {
            let Header::Boundary { flow, .. } = &b.entity.header else {
                continue;
            };
            let Some(r) = self.idx.resolve(&b.ctx, flow) else {
                continue;
            };
            if self.idx.kind(r.rec) == EntityKind::Flow {
                self.facts.boundary_flows.push((
                    format!("boundary/{}", b.full),
                    format!("flow/{}", self.idx.entities[r.rec].full),
                ));
            }
        }
    }

    /// Turn a claim verdict into its finding: CLAIM001 when refuted, CLAIM003 when unresolved.
    // frob:ticket 01MA5M8VXEHXEYQ8R45PZG4K9H
    fn claim_verdict(&mut self, rec: &EntityRec<'_>, span: Span, v: &Verdict, anchor: &str) {
        self.facts.verdicts.push((anchor.to_owned(), v.clone()));
        match v {
            Verdict::Satisfied => {}
            Verdict::Refuted(m) => self.raise("CLAIM001", None, rec.file, span, m.clone(), anchor),
            Verdict::Unresolved(m) => self.raise(
                "CLAIM003",
                Some(Severity::Unresolved),
                rec.file,
                span,
                m.clone(),
                anchor,
            ),
        }
    }

    // ----- exceptions -----

    /// MDL013 for a capability exception whose `atom=` is the old `unknown-callee`, a bare
    /// `unbounded-effect`, or an `unbounded-effect/<cause>` naming no cause (unknown-callee.md 2, 5).
    // frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
    fn unbounded_atom(&mut self, file: usize, x: &Exception, anchor: &str) {
        for a in &x.attrs {
            let Value::Str(s) = &a.value.value else {
                continue;
            };
            if a.key.text != "atom" {
                continue;
            }
            let Some(Err(msg)) = gob_rules::unbounded::parse_atom(s) else {
                continue;
            };
            let msg = crate::keywords::renamed_message(s.trim()).unwrap_or(msg);
            self.raise("MDL013", None, file, a.value.span, msg, anchor);
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one pass over an accept/waive/effects clause: required keys, then each value's shape"
    )]
    // frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
    // frob:ticket 01MAF60DWFK002AVR9411QE91E
    // frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
    fn exception(&mut self, ctx: ExcCtx, x: &Exception, span: Span, anchor: &str) {
        let ExcCtx { file, top } = ctx;
        if !self.known_rules.contains(&x.rule.text) && crate::parse::is_rule_token(&x.rule.text) {
            self.raise(
                "MDL013",
                None,
                file,
                x.rule.span,
                format!("`{}` is not a known rule id", x.rule.text),
                anchor,
            );
        }
        match (&x.on, top) {
            (Some(on), false) => self.raise(
                "MDL013",
                None,
                file,
                on.span,
                "`on` is omitted inside an item body; the target is that item".to_owned(),
                anchor,
            ),
            (None, true) => self.raise(
                "MDL013",
                None,
                file,
                span,
                "a top-level exception needs `on REF`".to_owned(),
                anchor,
            ),
            _ => {}
        }
        let (mut required, mut optional): (Vec<&str>, Vec<&str>) = match x.kind {
            // One shape: who owns the deviation, why, and how it ends: `until=` (a date), `ticket=`
            // (the work item, live while it is open) or both, the earlier exit winning (debt-forms.md 4.2).
            // The exit is checked below: one of the two must be written.
            // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
            crate::ast::ExcKind::Accept => (vec!["because", "owner"], vec!["until", "ticket"]),
            // Permanent: no date and no ticket (debt-forms.md 4.2).
            crate::ast::ExcKind::Exempt => (vec!["because", "owner"], vec!["at"]),
        };
        if x.kind == crate::ast::ExcKind::Exempt && is_cap_exception_rule(&x.rule.text) {
            self.raise(
                "MDL013",
                None,
                file,
                x.rule.span,
                format!(
                    "`{}` cannot be exempted; the permanent form is a `may` grant (or remove the unused one)",
                    x.rule.text
                ),
                anchor,
            );
        }
        // frob:ticket 01M8MRTCNNMQX8XJKW2JPWCPHW
        if is_cap_exception_rule(&x.rule.text) && x.kind == crate::ast::ExcKind::Accept {
            // A capability exception names the atom it covers and expires.
            required.push("atom");
        }
        // frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
        if x.kind == crate::ast::ExcKind::Accept {
            // The kind of undecidable use the accept passes and the site it vouches for: an
            // Unresolved finding is parked only with both (the shared gob-rules vouch).
            optional.push("at");
            optional.push("reason");
        }
        if let Some((_, fix)) = GUARD_RULES.iter().find(|(r, _)| *r == x.rule.text) {
            self.raise(
                "MDL013",
                None,
                file,
                x.rule.span,
                format!(
                    "`{}` is a guard rule and cannot be excepted; instead {fix}",
                    x.rule.text
                ),
                anchor,
            );
        }
        for r in &required {
            if !x.attrs.iter().any(|a| a.key.text == *r) {
                self.raise(
                    "MDL013",
                    None,
                    file,
                    span,
                    if *r == "atom" {
                        format!("`{}` requires `for ATOM`", x.kind.keyword())
                    } else {
                        format!("`{}` requires `{r}=`", x.kind.keyword())
                    },
                    anchor,
                );
            }
        }
        // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
        // An accept ends: by a date, by its ticket closing, or by whichever comes first.
        if x.kind == crate::ast::ExcKind::Accept
            && !x
                .attrs
                .iter()
                .any(|a| matches!(a.key.text.as_str(), "until" | "ticket"))
        {
            self.raise(
                "MDL013",
                None,
                file,
                span,
                "`accept` requires an exit: `until=YYYY-MM-DD`, `ticket=\"ULID\"` (live while that ticket is open) or both; if this is the design, write `exempt`".to_owned(),
                anchor,
            );
        }
        // frob:ticket 01M9XWQH2SAJNKJCZJQ3QM6R8G
        // A vouched unknown names the one site it covers (debt-forms.md 4.4): `reason=` needs `at=`.
        if x.attrs.iter().any(|a| a.key.text == "reason")
            && !x.attrs.iter().any(|a| a.key.text == "at")
        {
            self.raise(
                "MDL013",
                None,
                file,
                span,
                "`reason=` needs `at \"SELECTOR\"`: an unknown is vouched for one site, never for the whole atom"
                    .to_owned(),
                anchor,
            );
        }
        // frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
        // A vouch parks an Unresolved finding, so it is allowed only on a rule whose Unresolved
        // means an unmodelled edge, and only with a reason that fits it.
        if x.kind == crate::ast::ExcKind::Accept
            && !is_cap_exception_rule(&x.rule.text)
            && let Some(reason) = x.attrs.iter().find(|a| a.key.text == "reason")
        {
            match (vouchable_reasons(&x.rule.text), &reason.value.value) {
                (None, _) => self.raise(
                    "MDL013",
                    None,
                    file,
                    reason.value.span,
                    format!(
                        "`accept {}` cannot carry `reason=`: a vouch parks an Unresolved finding and is allowed only on {} (an unmodelled edge); `{}` stays Unresolved until it is decided, so remove `reason=` or fix the cause",
                        x.rule.text,
                        VOUCHABLE_RULES.map(|(r, _)| r).join(", "),
                        x.rule.text
                    ),
                    anchor,
                ),
                (Some(fit), Value::Str(r)) if !fit.contains(&r.as_str()) => self.raise(
                    "MDL013",
                    None,
                    file,
                    reason.value.span,
                    format!(
                        "`reason=\"{r}\"` does not fit `{}`: it may vouch only {}",
                        x.rule.text,
                        fit.join(", ")
                    ),
                    anchor,
                ),
                _ => {}
            }
        }
        // frob:ticket 01M9XWQH2SAJNKJCZJQ3QM6R8G
        // An atom-wide accept of a high-grant atom is a dated grant (debt-forms.md 6.2): refused.
        if x.kind == crate::ast::ExcKind::Accept
            && is_cap_exception_rule(&x.rule.text)
            && !x.attrs.iter().any(|a| a.key.text == "at")
            && let Some(atom) = x.attrs.iter().find_map(|a| match &a.value.value {
                Value::Str(s) if a.key.text == "atom" && ATOM_WIDE_REFUSED.contains(&s.trim()) => {
                    Some(s.trim())
                }
                _ => None,
            })
        {
            self.raise(
                "MDL013",
                None,
                file,
                span,
                format!(
                    "an atom-wide `accept` of `{atom}` is a grant with a date on it; name the site with `at \"SELECTOR\"`, or write a reviewed `may {atom}` grant"
                ),
                anchor,
            );
        }
        if is_cap_exception_rule(&x.rule.text) {
            self.unbounded_atom(file, x, anchor);
        }
        // frob:ticket 01M8MRTCNNMQX8XJKW2JPWCPHW
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for a in &x.attrs {
            let k = a.key.text.as_str();
            if !seen.insert(k) {
                self.raise(
                    "MDL013",
                    None,
                    file,
                    a.key.span,
                    format!("`{k}=` is written twice in one `{}`", x.kind.keyword()),
                    anchor,
                );
                continue;
            }
            if !required.contains(&k) && !optional.contains(&k) {
                self.raise(
                    "MDL013",
                    None,
                    file,
                    a.key.span,
                    if x.kind == crate::ast::ExcKind::Exempt && matches!(k, "until" | "ticket") {
                        format!(
                            "`exempt` is permanent and takes no `{k}=`; for a deviation that ends, write `accept RULE ... until=DATE`"
                        )
                    } else {
                        format!("`{}` does not take `{k}=`", x.kind.keyword())
                    },
                    anchor,
                );
                continue;
            }
            let ok = match (k, &a.value.value) {
                ("because" | "atom", Value::Str(s)) => !s.trim().is_empty(),
                ("owner", v) => owner_ok(v),
                ("at", Value::Str(s)) => parse_exception_at(s).is_some(),
                ("reason", Value::Str(s) | Value::Ident(s)) => is_unknown_reason(s),
                ("ticket", Value::Str(s)) => is_full_ulid(s),
                ("until", Value::Date(d)) => date_ok(d),
                _ => false,
            };
            if !ok && k == "until" && self.duration_for_date(file, k, &a.value, anchor) {
                continue;
            }
            if !ok {
                self.raise(
                    "MDL013",
                    None,
                    file,
                    a.value.span,
                    format!("`{k}=` is malformed (because: non-blank string, owner: identifier or email, atom: non-empty string, at: selector string, reason: one of {}, ticket: full ULID string, until: calendar date)", UNKNOWN_REASONS.join(", ")),
                    anchor,
                );
            }
        }
        // frob:ticket 01MAF60DWFK002AVR9411QE91E
        // An accept is debt that must be traceable: with the accept horizon in force (a real
        // `grimble check`), an accept names the ticket that tracks its exit.
        if x.kind == crate::ast::ExcKind::Accept
            && self.input.accept_horizon.is_some()
            && !x.attrs.iter().any(|a| a.key.text == "ticket")
        {
            self.raise(
                "MDL013",
                None,
                file,
                span,
                "`accept` has no `ticket=\"ULID\"`: an accept is debt and names the ticket that removes it; file one (`frob ticket new`) and add `ticket=`, or fix the finding".to_owned(),
                anchor,
            );
        }
        // frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD
        if (x.kind == crate::ast::ExcKind::Accept || is_cap_exception_rule(&x.rule.text))
            && let Some((today, max)) = &self.input.accept_horizon
            && let Some(a) = x.attrs.iter().find(|a| a.key.text == "until")
            && let Value::Date(d) = &a.value.value
            && let (Some(t), Some(u)) = (day_number(today), day_number(d))
            && u - t > i64::from(*max)
        {
            self.raise(
                "MDL013",
                None,
                file,
                a.value.span,
                format!(
                    "`until={d}` is {} days out; a `{}` runs at most {max} days (`[grimble] accept_max_days`); renew it when it lapses",
                    u - t,
                    x.kind.keyword()
                ),
                anchor,
            );
        }
    }

    fn top_exception(&mut self, top: &crate::model::TopExcRec<'_>) {
        let x = &top.exc.exception;
        let anchor = format!("exception/{}", x.rule.text);
        let ctx = ExcCtx {
            file: top.file,
            top: true,
        };
        self.exception(ctx, x, top.exc.span, &anchor);
        if let Some(on) = &x.on {
            let rec = self.resolve_kind(
                (top.file, &top.ctx),
                on,
                &EntityKind::ALL,
                "MDL006",
                &anchor,
            );
            if let Some(rec) = rec {
                self.accept_member(top, rec, &anchor);
            }
        }
    }

    // frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
    // frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
    /// An accept on a `where` claim names one member `C[X, Y]` (claim-compaction.md 4.4): on the parent it is MDL009
    /// `accept-names-member`, and a member the claim does not have is MDL006.
    fn accept_member(&mut self, top: &crate::model::TopExcRec<'_>, rec: usize, anchor: &str) {
        use crate::where_claim::{AcceptTarget, accept_target};
        let x = &top.exc.exception;
        let ctx = (top.file, top.ctx.as_slice());
        let ends: Option<Vec<Option<String>>> = x.member.as_ref().map(|ps| {
            ps.iter()
                .map(|p| {
                    let at = self.resolve_kind(ctx, p, &[EntityKind::Node], "MDL006", anchor)?;
                    Some(self.idx.entities[at].full.clone())
                })
                .collect()
        });
        let names: Option<Vec<String>> = match ends {
            Some(e) => match e.into_iter().collect::<Option<Vec<String>>>() {
                Some(full) => Some(full),
                None => return,
            },
            None => None,
        };
        let span = x.on.as_ref().map_or(top.exc.span, |o| o.span);
        let target = accept_target(&self.idx.entities[rec], &self.idx, names.as_deref());
        let (rule, msg) = match target {
            AcceptTarget::Plain | AcceptTarget::Member(_) => return,
            AcceptTarget::NotWhere => (
                "MDL009",
                "`[X, Y]` and `[X]` name a member of a `where` claim or of a one-variable family, and this item is neither; see `grimble explain where`".to_owned(),
            ),
            AcceptTarget::Parent(all) => {
                // frob:ticket 01MB9N5JXSFWQY6R0W4C93J93F
                // the entities ran first, so `facts.verdicts` holds every member's verdict
                let refuted: Vec<String> = all
                    .iter()
                    .filter(|n| {
                        self.facts.verdicts.iter().any(|(a, v)| {
                            matches!(v, Verdict::Refuted(_))
                                && a.strip_prefix("claim/") == Some(n.as_str())
                        })
                    })
                    .cloned()
                    .collect();
                let written = x.on.as_ref().map(RefPath::written).unwrap_or_default();
                // a family names one node per member, a `where` claim two
                let shape = if all.iter().any(|n| n.contains(", ")) { "X, Y" } else { "X" };
                let which = if refuted.is_empty() {
                    format!("no member is refuted now; members: {}", list_head(&all))
                } else {
                    format!("refuted members: {}", list_head(&refuted))
                };
                (
                    "MDL009",
                    format!(
                        "accept-names-member: an accept on a `where` claim would silence members that break later; name one member, `accept {} on {written}[{shape}] ...` ({which}; `grimble explain claim {written}` lists every member)",
                        x.rule.text,
                    ),
                )
            }
            AcceptTarget::NoMember(all) => (
                "MDL006",
                format!(
                    "`{}` is not a member of the claim (members: {}); `grimble explain claim {}` lists them",
                    x.on_written().unwrap_or_default(),
                    list_head(&all),
                    x.on.as_ref().map(RefPath::written).unwrap_or_default()
                ),
            ),
        };
        self.raise(rule, None, top.file, span, msg, anchor);
    }

    // ----- extensions -----

    fn extension(&mut self, rec: &EntityRec<'_>) {
        let e = rec.entity;
        let anchor = format!("{}/{}", e.kind.keyword(), rec.full);
        if self
            .resolve_kind(
                (rec.file, &rec.ctx),
                &e.target,
                &[e.kind],
                "MDL006",
                &anchor,
            )
            .is_some()
        {
            self.clauses(rec, &anchor, true);
        }
    }

    // ----- vmodel -----

    fn vmodel(&mut self, rec: &EntityRec<'_>, anchor: &str) {
        let e = rec.entity;
        let kind = e.vmodel_kind();
        let has = |k: &str| e.clauses.iter().any(|c| clause_key(&c.kind) == k);
        if kind == Some("artifact") && !has("ref") {
            let msg = format!("artifact `{}` needs `ref \"SYMREF\"`", e.name.text);
            self.raise("MDL014", None, rec.file, e.name.span, msg, anchor);
        }
        for c in &e.clauses {
            if let ClauseKind::Ref(s) = &c.kind
                && let Some(msg) = malformed_ref(&s.value)
            {
                self.raise("MDL014", None, rec.file, s.span, msg, anchor);
            }
        }
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for c in &e.clauses {
            let ClauseKind::Link(l) = &c.kind else {
                continue;
            };
            let text = clause_text(&c.kind);
            if !seen.insert(text.clone()) {
                self.raise(
                    "MDL014",
                    None,
                    rec.file,
                    c.span,
                    format!("duplicate link `{text}`"),
                    anchor,
                );
                continue;
            }
            self.vmodel_link(rec, anchor, c, l, kind);
        }
    }

    /// True when `target`, read from inside `ctx`, names a planning item (a goal, scenario, step,
    /// impl or page): a V-model link may end there (grmb-items 4.5).
    // frob:ticket 01M9P4MZDB3YVBN0AA9TF34XYZ
    fn names_planning_entity(&mut self, ctx: &[String], target: &crate::ast::RefPath) -> bool {
        let idx = &self.idx;
        let plan = self
            .plan
            .get_or_insert_with(|| crate::plan_index::PlanModel::build(idx));
        let dotted = target.dotted();
        let top = if target.rooted { 0 } else { ctx.len() };
        (0..=top).rev().any(|n| {
            let full = crate::plan_check::join(&ctx[..n], &dotted);
            plan.nodes
                .iter()
                .any(|node| node.anchor.split_once('/').is_some_and(|(_, f)| f == full))
        })
    }

    // frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
    fn vmodel_link(
        &mut self,
        rec: &EntityRec<'_>,
        anchor: &str,
        c: &Clause,
        l: &Link,
        kind: Option<&str>,
    ) {
        let file = rec.file;
        if l.kind == LinkKind::Supersedes && l.because.is_none() {
            let msg = "`supersedes` requires `because=\"...\"`".to_owned();
            self.raise("MDL014", None, file, c.span, msg, anchor);
        }
        let Some(r) = self.idx.resolve(&rec.ctx, &l.target) else {
            // frob:ticket 01M9P4MZDB3YVBN0AA9TF34XYZ
            if self.names_planning_entity(&rec.ctx, &l.target) {
                tracing::debug!(target = %l.target.written(), "V-model link to a planning item");
                return;
            }
            let sev = self.unresolved_sev();
            let msg = format!("`{}` resolves to no item", l.target.written());
            self.raise("MDL006", sev, file, l.target.span, msg, anchor);
            return;
        };
        let target = self.idx.entities[r.rec].entity;
        if r.via == Via::Renamed {
            let msg = format!("`{}` is a `renamed_from` name", l.target.written());
            self.raise("MDL012", None, file, l.target.span, msg, anchor);
        }
        if target.kind != EntityKind::Vmodel {
            let msg = format!(
                "link target `{}` is a {}, not a vmodel",
                l.target.written(),
                target.kind.keyword()
            );
            self.raise("MDL014", None, file, l.target.span, msg, anchor);
            return;
        }
        let tkind = target.vmodel_kind();
        if let Some(msg) = link_error(l.kind, kind, tkind) {
            self.raise("MDL014", None, file, c.span, msg, anchor);
        }
    }

    // ----- packs -----

    fn packs(&mut self) {
        for rec in self.idx.entities.clone() {
            let e = rec.entity;
            if e.kind != EntityKind::Pack {
                continue;
            }
            let anchor = format!("pack/{}", rec.full);
            let Some(id) = pack_id(e) else { continue };
            if id == crate::units::SI_PACK {
                continue; // built in: its rows are compiled into the binary, so there is no file to pin
            }
            let pin = |key: &str| {
                e.clauses.iter().find_map(|c| match (&c.kind, key) {
                    (ClauseKind::Version(s), "version") | (ClauseKind::Digest(s), "digest") => {
                        Some(s.clone())
                    }
                    _ => None,
                })
            };
            let Some(avail) = self.input.packs.get(id).cloned() else {
                self.raise(
                    "MDL004",
                    None,
                    rec.file,
                    e.name.span,
                    match self.input.pack_problems.get(id) {
                        Some(why) => format!("pack `{id}` cannot be loaded: {why}"),
                        None => format!("pack `{id}` is not enabled or not under `packs/`"),
                    },
                    &anchor,
                );
                continue;
            };
            // frob:ticket 01M6BYJWDYKT5B9DCXFA1W814E
            for atom in avail.atoms.iter().filter(|a| is_table_word(a)) {
                tracing::debug!(pack = id, atom = %atom, "pack kind equals a keyword table word");
                self.raise(
                    "MDL031",
                    None,
                    rec.file,
                    e.name.span,
                    format!(
                        "pack `{id}` kind `{atom}` equals a word of the keyword table (grmb-spec 2.6)"
                    ),
                    &anchor,
                );
            }
            if let Some(v) = pin("version")
                && v.value != avail.version
            {
                self.raise(
                    "MDL004",
                    None,
                    rec.file,
                    v.span,
                    format!(
                        "pack `{id}` is pinned at {} but {} is available",
                        v.value, avail.version
                    ),
                    &anchor,
                );
            }
            if let (Some(d), Some(have)) = (pin("digest"), &avail.digest)
                && d.value != *have
            {
                self.raise(
                    "MDL004",
                    None,
                    rec.file,
                    d.span,
                    format!("pack `{id}` digest differs from the pin"),
                    &anchor,
                );
            }
        }
    }
}

fn pack_id(e: &Entity) -> Option<&str> {
    e.clauses.iter().find_map(|c| match &c.kind {
        ClauseKind::Ref(s) => Some(s.value.as_str()),
        _ => None,
    })
}

fn collect_globs(n: &Node, out: &mut Vec<gob_walk::Glob>) {
    match &n.expr {
        Expr::Glob(g) => out.push(g.clone()),
        Expr::Not(i) => collect_globs(i, out),
        Expr::And(ops) | Expr::Or(ops) => ops.iter().for_each(|o| collect_globs(o, out)),
        _ => {}
    }
}

/// True when `n` is a glob or a union of globs (an `owns` shape whose coverage is decidable).
fn plain_globs(n: &Node) -> bool {
    match &n.expr {
        Expr::Glob(_) => true,
        Expr::Or(ops) => ops.iter().all(plain_globs),
        _ => false,
    }
}

fn text_of(n: &Node) -> String {
    gob_walk::Selector::new(n.clone()).to_string()
}

/// False when the selector cannot match any identity whatever the repository holds.
fn satisfiable(n: &Node) -> bool {
    match &n.expr {
        Expr::Or(ops) => ops.iter().any(satisfiable),
        Expr::And(ops) => {
            if !ops.iter().all(satisfiable) {
                return false;
            }
            let mut langs: Vec<&str> = ops
                .iter()
                .filter_map(|o| match &o.expr {
                    Expr::Lang(l) => Some(l.as_str()),
                    _ => None,
                })
                .collect();
            langs.sort_unstable();
            langs.dedup();
            if langs.len() > 1 {
                return false;
            }
            let kinds: Vec<&Vec<String>> = ops
                .iter()
                .filter_map(|o| match &o.expr {
                    Expr::Kind(k) => Some(k),
                    _ => None,
                })
                .collect();
            if kinds.len() > 1
                && kinds[0]
                    .iter()
                    .all(|k| kinds.iter().any(|ks| !ks.contains(k)))
            {
                return false;
            }
            let positive: Vec<String> = ops
                .iter()
                .filter(|o| !matches!(o.expr, Expr::Not(_)))
                .map(text_of)
                .collect();
            !ops.iter().any(|o| match &o.expr {
                Expr::Not(inner) => positive.contains(&text_of(inner)),
                _ => false,
            })
        }
        _ => true,
    }
}

/// Why a link between two vmodel items is ill-formed (grmb-spec 4.5), if it is.
fn link_error(link: LinkKind, kind: Option<&str>, tkind: Option<&str>) -> Option<String> {
    match link {
        LinkKind::Satisfies
            if !matches!(kind, Some("artifact" | "claim" | "flow" | "boundary"))
                || tkind != Some("artifact") =>
        {
            Some("`satisfies` joins an artifact, claim, flow or boundary to an artifact".to_owned())
        }
        LinkKind::Supersedes if kind != Some("decision") || tkind != Some("decision") => {
            Some("`supersedes` joins two decisions".to_owned())
        }
        _ => None,
    }
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
/// The first few names of `all`, with how many more there are.
fn list_head(all: &[String]) -> String {
    const SHOWN: usize = 4;
    let shown = all
        .iter()
        .take(SHOWN)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    match all.len().saturating_sub(SHOWN) {
        0 => shown,
        more => format!("{shown}, and {more} more"),
    }
}
