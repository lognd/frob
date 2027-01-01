//! The DRIFT and AFFECT evaluators and their entry points; the rule declarations are in `rules/`.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use gob_cache::Cache;
use gob_lock::LockEntry;
use gob_rules::{Finding, RuleDecl, RuleDef, Severity};
use gob_symbols::{Status, SymbolKind, SymbolRecord, Symref, Target};
use gob_text::{FileInterner, Span};

use crate::age::drift008;
use crate::inputs::{DocDirective, Inputs, section_digest};
use crate::mirror::gen001;
use crate::pins::{PinState, pins};
use crate::repo_rule;
use crate::rules::affect001::Affect001;
use crate::rules::drift001::Drift001;
use crate::rules::drift002::Drift002;
use crate::rules::drift003::Drift003;
use crate::rules::drift004::Drift004;
use crate::rules::drift005::Drift005;
use crate::rules::drift006::Drift006;
use crate::rules::drift007::Drift007;
use crate::rules::drift008::Drift008;
use crate::rules::drift009::Drift009;
use crate::rules::gen001::Gen001;
use crate::tier::{class_of, reader, row_meets_tier};

/// How many dependent names an AFFECT001 message lists.
const LISTED_DEPENDENTS: usize = 5;

/// A finding before it becomes a [`Finding`]: plain data, cacheable.
#[derive(Debug, Clone)]
pub(crate) struct Raw {
    /// The rule that fired.
    pub meta: &'static RuleDef,
    /// Severity of this finding.
    pub severity: Severity,
    /// Location, when the finding has one.
    pub span: Option<Span>,
    /// The message.
    pub message: String,
    /// The symref the finding is about (its fingerprint anchor).
    pub anchor: String,
}

impl Raw {
    pub(crate) fn new(
        meta: &'static RuleDef,
        span: Option<Span>,
        message: String,
        anchor: &impl ToString,
    ) -> Self {
        Self {
            meta,
            severity: meta.severity,
            span,
            message,
            anchor: anchor.to_string(),
        }
    }

    pub(crate) fn into_finding(self) -> Finding {
        let id = self.meta.id.parse().unwrap_or_else(|e| {
            unreachable!("the rule macro validated rule id {}: {e}", self.meta.id)
        });
        Finding::new(id, self.severity, self.span, self.message, &self.anchor)
    }
}

type RuleFn = fn(&Inputs) -> Vec<Raw>;

fn rules() -> [(&'static RuleDef, RuleFn); 11] {
    [
        (Drift001::DEF, drift001),
        (Drift002::DEF, drift002),
        (Drift003::DEF, drift003),
        (Drift004::DEF, drift004),
        (Drift005::DEF, drift005),
        (Drift006::DEF, drift006),
        (Drift007::DEF, drift007),
        (Drift008::DEF, drift008),
        (Drift009::DEF, drift009),
        (Gen001::DEF, gen001),
        (Affect001::DEF, affect001),
    ]
}

fn hex(d: gob_symbols::FacetDigest) -> String {
    d.to_string()
}

/// The facets of `d`'s bound symbol and doc section that drifted from `entry`, each with what changed.
pub(crate) fn drifted_facets(
    inputs: &Inputs,
    d: &DocDirective,
    entry: &LockEntry,
) -> Vec<(&'static str, &'static str)> {
    let mut out = Vec::new();
    if let Some(rec) = inputs.graph.get(&d.symbol) {
        let cur = &rec.digests;
        for (facet, now, was, what) in [
            (
                "sig",
                hex(cur.sig),
                &entry.sig,
                "the signature changed under the doc",
            ),
            (
                "body",
                hex(cur.body),
                &entry.body,
                "the body changed under the doc",
            ),
            ("doc", hex(cur.doc), &entry.doc, "the doc comment changed"),
            (
                "attr",
                hex(cur.attr),
                &entry.attr,
                "the attributes changed under the doc",
            ),
        ] {
            if &now != was {
                out.push((facet, what));
            }
        }
    }
    let target = d.target.to_string();
    if let (Some(rec), Some(was)) = (inputs.graph.get(&d.target), entry.target_digest(&target))
        && hex(section_digest(&rec.digests)) != was
    {
        out.push(("target", "the doc section changed under the code"));
    }
    out
}

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB
/// The command that clears a stale lock row for `key`: copy, read the diff first, then run.
pub(crate) fn ack_command(key: &str) -> String {
    format!("frob ack {key} --reason \"<why the new text is right>\"")
}

pub(crate) fn drift001(inputs: &Inputs) -> Vec<Raw> {
    let meta = Drift001::DEF;
    let mut out = Vec::new();
    if inputs.lock.is_stale() {
        return out;
    }
    for d in &inputs.docs {
        let key = d.symbol.to_string();
        let Some(entry) = inputs.lock.entries.get(&key) else {
            continue;
        };
        let target = d.target.to_string();
        for (facet, what) in drifted_facets(inputs, d, entry) {
            out.push(Raw::new(
                meta,
                Some(d.span),
                format!(
                    "`{key}` is bound to `{target}` and its {facet} facet drifted since the ack: {what}; re-read both, then `frob ack {key}`"
                ),
                &d.symbol,
            ));
        }
    }
    out.extend(stale_pins(inputs));
    out
}

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB
/// DRIFT001 for each tutorial topic that changed since its ack (class `tutorial`).
fn stale_pins(inputs: &Inputs) -> Vec<Raw> {
    if inputs.lock.is_stale() {
        return Vec::new();
    }
    pins(&inputs.graph, &inputs.lock)
        .into_iter()
        .filter_map(|p| match p.state {
            PinState::Stale { acked_by, acked_at } => Some(Raw::new(
                Drift001::DEF,
                None,
                format!(
                    "tutorial topic `{path}` changed since it was acked by {acked_by} at {acked_at}; read `frob stale --diff {path}`, then `{cmd}`",
                    path = p.path,
                    cmd = ack_command(&p.path)
                ),
                &Symref::file(&p.path),
            )),
            _ => None,
        })
        .collect()
}

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB
pub(crate) fn drift005(inputs: &Inputs) -> Vec<Raw> {
    if inputs.lock.is_stale() {
        return Vec::new();
    }
    let revoked = inputs.lock.entries.iter().filter_map(|(key, e)| {
        let r = e.revoked.as_ref()?;
        Some(Raw::new(
            Drift005::DEF,
            None,
            format!(
                "lock row `{key}` was revoked by {} on {} ({}); re-ack it through a reviewer once it is right: `{}`",
                r.by,
                r.at,
                r.reason,
                ack_command(key)
            ),
            &key,
        ))
    });
    revoked
        .chain(pins(&inputs.graph, &inputs.lock)
        .into_iter()
        .filter(|p| p.state == PinState::Missing)
        .map(|p| {
            Raw::new(
                Drift005::DEF,
                None,
                format!(
                    "tutorial topic `{path}` has no row in frob.lock; read it, then `{cmd}`",
                    path = p.path,
                    cmd = ack_command(&p.path)
                ),
                &Symref::file(&p.path),
            )
        }))
        .collect()
}

// frob:ticket 01MB7BF4K8B8HRBJDF602HRAK1
/// DRIFT009: a lock row keyed on a markdown file (a tutorial topic, a doc section) whose file is gone.
///
/// A file that cannot be examined is reported as `unresolved`, never passed.
pub(crate) fn drift009(inputs: &Inputs) -> Vec<Raw> {
    let meta = Drift009::DEF;
    if inputs.lock.is_stale() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for key in inputs.lock.entries.keys() {
        let Ok(symref) = Symref::parse(key) else {
            continue;
        };
        let path = symref.path();
        let is_md = Path::new(path)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"));
        if !is_md {
            continue;
        }
        let severity = match inputs.root.join(path).try_exists() {
            Ok(true) => continue,
            Ok(false) => meta.severity,
            Err(_) => Severity::Unresolved,
        };
        let moved = inputs
            .moved
            .hint(path, None)
            .map_or_else(String::new, |m| format!("{m}; "));
        let mut raw = Raw::new(
            meta,
            None,
            format!(
                "lock row `{key}` is bound to `{path}`, which no longer exists; {moved}restore the file, or delete the `[[symbol]]` row for `{key}` from frob.lock (remove its table; `frob ack --all` re-attests the rest)"
            ),
            &symref,
        );
        raw.severity = severity;
        out.push(raw);
    }
    out
}

// frob:ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V
/// DRIFT007: a row's recorded ticket is missing from the ledger, or closed under a class at tier `review` or above.
///
/// A ledger that cannot be read leaves the standing unknown: that is reported at the lowest severity, never passed.
pub(crate) fn drift007(inputs: &Inputs) -> Vec<Raw> {
    let meta = Drift007::DEF;
    let Some(standings) = &inputs.standings else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (key, entry) in &inputs.lock.entries {
        let Some(ticket) = &entry.ticket else {
            continue;
        };
        if !crate::ack::is_ticket_id(ticket) {
            out.push(Raw::new(
                meta,
                None,
                format!(
                    "lock row `{key}` names `{ticket}`, which is not a ticket id (26 characters, as `frob ticket show` prints); re-ack with `frob ack {key} --ticket ID --reason \"...\"`"
                ),
                &key,
            ));
            continue;
        }
        let class = class_of(key);
        let tier = inputs
            .drift
            .as_ref()
            .map_or(gob_config::DriftTier::Review, |p| p.tier(class));
        let (message, unknown) = match standings {
            Err(why) => (
                format!(
                    "lock row `{key}` names ticket {ticket}, but its standing cannot be read ({why})"
                ),
                true,
            ),
            Ok(s) => match s.lookup(ticket) {
                gob_ticket_standing::Lookup::Open => continue,
                gob_ticket_standing::Lookup::Missing => (
                    format!(
                        "lock row `{key}` names ticket {ticket}, which the ledger does not hold; name a real ticket with `frob ack {key} --ticket ID --reason \"...\"`"
                    ),
                    false,
                ),
                gob_ticket_standing::Lookup::Closed(outcome) => {
                    if tier < gob_config::DriftTier::Review {
                        continue;
                    }
                    (
                        format!(
                            "lock row `{key}` (class {class}, tier `{}`) rests on ticket {ticket}, which is closed ({outcome}); re-ack it under an open ticket with `frob ack {key} --ticket ID --review --reason \"...\"`",
                            tier.as_str()
                        ),
                        false,
                    )
                }
                gob_ticket_standing::Lookup::Unreadable(why) => (
                    format!(
                        "lock row `{key}` names ticket {ticket}, whose events cannot be read ({why})"
                    ),
                    true,
                ),
            },
        };
        let mut raw = Raw::new(meta, None, message, &key);
        if unknown {
            raw.severity = Severity::Unresolved;
        }
        out.push(raw);
    }
    out
}

// frob:ticket 01MA5F9DRZ7WHKT0JGXXT3AYNF
/// DRIFT006: each row of a configured class judged by `row_meets_tier`; an unreadable policy fires once.
pub(crate) fn drift006(inputs: &Inputs) -> Vec<Raw> {
    let meta = Drift006::DEF;
    if inputs.lock.is_stale() {
        return Vec::new();
    }
    let policy = match &inputs.drift {
        Ok(p) => p,
        Err(e) => {
            return vec![Raw::new(
                meta,
                None,
                format!(
                    "the drift tiers cannot be read ({e}); no row can be shown to meet its tier, so fix `[drift.*]` in frob.toml"
                ),
                &"drift-config",
            )];
        }
    };
    let now = inputs.now.parse::<jiff::Timestamp>().ok();
    let mut out = Vec::new();
    for (key, entry) in &inputs.lock.entries {
        let class = class_of(key);
        let Some(setting) = policy
            .class(class)
            .filter(|_| policy.configured.contains(&class))
        else {
            continue;
        };
        let tier = policy.tier(class);
        let Err(why) = row_meets_tier(
            entry,
            tier,
            &policy.reviewer_agents,
            policy.review.require_verdict,
            &policy.approval,
            &reader(&inputs.root),
        ) else {
            continue;
        };
        let age = now
            .zip(entry.acked_at.parse::<jiff::Timestamp>().ok())
            .map(|(n, a)| u64::try_from(n.as_second() - a.as_second()).unwrap_or(0));
        let mut raw = Raw::new(
            meta,
            None,
            format!(
                "lock row `{key}` (class {class}) does not meet tier `{}`: {why}; run `frob ack {key} --reason \"...\"` with the approval the tier needs",
                tier.as_str()
            ),
            &key,
        );
        let aged = setting.error_after_secs.is_some();
        // An unreadable time or a row past `error_after` is an error; a younger row under an age ladder, or a `warn` class, is Unresolved (the rule system has no warning level).
        let error = !aged
            || setting
                .error_after_secs
                .is_none_or(|e| age.is_none_or(|a| a >= e));
        if setting.severity == gob_config::DriftSeverity::Warn || !error {
            raw.severity = Severity::Unresolved;
        }
        out.push(raw);
    }
    out
}

/// The heading slugs of every markdown file, grouped by path.
type Headings<'g> = HashMap<&'g str, Vec<&'g str>>;

fn headings_by_path(inputs: &Inputs) -> Headings<'_> {
    let mut out: Headings<'_> = HashMap::new();
    for r in inputs
        .graph
        .records()
        .filter(|r| r.kind == SymbolKind::Heading)
    {
        if let Some(slug) = r.symref.name() {
            out.entry(r.symref.path()).or_default().push(slug);
        }
    }
    out
}

fn nearest_heading<'g>(headings: &Headings<'g>, target: &Symref) -> Option<(&'g str, usize)> {
    let want = target.name()?;
    headings
        .get(target.path())?
        .iter()
        .map(|slug| (*slug, strsim::levenshtein(slug, want)))
        .min_by_key(|(slug, dist)| (*dist, *slug))
}

pub(crate) fn drift002(inputs: &Inputs) -> Vec<Raw> {
    let meta = Drift002::DEF;
    let mut out = Vec::new();
    // Built on the first broken target, so each one costs its own file's headings, not all records.
    let headings = std::cell::OnceCell::new();
    for d in &inputs.docs {
        if inputs.graph.get(&d.target).is_some() {
            continue;
        }
        let mut hint = if inputs.graph.get(&Symref::file(d.target.path())).is_none() {
            format!("the file `{}` is not in the repository", d.target.path())
        } else if let Some((slug, dist)) =
            nearest_heading(headings.get_or_init(|| headings_by_path(inputs)), &d.target)
        {
            format!(
                "nearest heading is `{}#{slug}` (edit distance {dist})",
                d.target.path()
            )
        } else {
            format!("`{}` has no headings", d.target.path())
        };
        // frob:ticket 01M4H0WXVXJ18DX9SVX6EHT0AD
        let locator = match d.target.target() {
            Target::Anchor(slug) => Some(gob_text::Locator::Anchor(slug.to_owned())),
            _ => None,
        };
        if let Some(moved) = inputs.moved.hint(d.target.path(), locator.as_ref()) {
            hint = format!("{moved}; {hint}");
        }
        out.push(Raw::new(
            meta,
            Some(d.span),
            format!("frob:doc target `{}` does not exist; {hint}", d.target),
            &d.symbol,
        ));
    }
    out
}

pub(crate) fn drift003(inputs: &Inputs) -> Vec<Raw> {
    let meta = Drift003::DEF;
    let covered: HashSet<String> = inputs.docs.iter().map(|d| d.symbol.to_string()).collect();
    let mut out = Vec::new();
    if inputs.lock.is_stale() {
        return out;
    }
    for (key, entry) in &inputs.lock.entries {
        if covered.contains(key) {
            continue;
        }
        let Ok(symref) = Symref::parse(key) else {
            continue;
        };
        let Some(rec) = inputs.graph.get(&symref) else {
            continue;
        };
        if hex(rec.digests.sig) != entry.sig {
            out.push(Raw::new(
                meta,
                None,
                format!(
                    "ack of `{key}` is stale: its signature changed since {} and no frob:doc covers it; `frob ack {key}` after review",
                    entry.acked_at
                ),
                &symref,
            ));
        }
    }
    out
}

/// Symrefs that contain `rec`: its parent chain and its file node.
fn containers(inputs: &Inputs, rec: &SymbolRecord) -> HashSet<Symref> {
    let mut out = HashSet::new();
    out.insert(Symref::file(rec.symref.path()));
    let mut cur = rec.parent.clone();
    while let Some(p) = cur {
        cur = inputs.graph.get(&p).and_then(|r| r.parent.clone());
        out.insert(p);
    }
    out
}

fn acked_after(entry: &LockEntry, dependent: &LockEntry) -> bool {
    let parse = |s: &str| s.parse::<jiff::Timestamp>().ok();
    matches!((parse(&dependent.acked_at), parse(&entry.acked_at)), (Some(d), Some(e)) if d > e)
}

pub(crate) fn drift004(inputs: &Inputs) -> Vec<Raw> {
    let meta = Drift004::DEF;
    inputs
        .lock
        .reattest()
        .into_iter()
        .map(|r| {
            Raw::new(
                meta,
                None,
                format!(
                    "lock entry `{}` was recorded under {}; its digests are not comparable, so it is not trusted; re-attest with `frob ack --all --reason ...`",
                    r.key,
                    r.why()
                ),
                &r.key,
            )
        })
        .collect()
}

/// True when some call edge of the graph names `name` without resolving to a target.
fn unknown_callers(inputs: &Inputs, name: &str) -> bool {
    inputs
        .graph
        .edges_with_status()
        .iter()
        .any(|e| e.status == Status::Unknown && e.name.as_deref() == Some(name))
}

/// The files that parsed with holes, with the hole count; symbols inside a hole are unseen.
pub fn partial_parse_files(graph: &gob_symbols::SymbolGraph) -> Vec<(String, u32)> {
    graph
        .files()
        .filter_map(|(p, i)| match i.parse_status {
            gob_symbols::ParseStatus::Partial { holes } => Some((p.to_owned(), holes)),
            _ => None,
        })
        .collect()
}

pub(crate) fn affect001(inputs: &Inputs) -> Vec<Raw> {
    let meta = Affect001::DEF;
    let mut out = Vec::new();
    if inputs.lock.is_stale() {
        return out;
    }
    let partial = partial_parse_files(&inputs.graph);
    if let Some((first, _)) = partial.first() {
        let mut raw = Raw::new(
            meta,
            None,
            format!(
                "{} file(s) parsed partially (first `{first}`); public symbols inside a parse hole are unseen, so AFFECT001 is undecided for them",
                partial.len()
            ),
            &"partial-parse",
        );
        raw.severity = Severity::Unresolved;
        out.push(raw);
    }
    for rec in inputs.graph.public_api() {
        let Some(entry) = inputs.lock.entries.get(&rec.symref.to_string()) else {
            continue;
        };
        if hex(rec.digests.sig) == entry.sig {
            continue;
        }
        let own = containers(inputs, rec);
        let (mut stale, mut maybe_stale): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
        for (d, status) in inputs.graph.affects_with_status(&rec.symref) {
            let acked = inputs
                .lock
                .entries
                .get(&d.to_string())
                .is_some_and(|e| acked_after(entry, e));
            if own.contains(&d) || matches!(d.target(), Target::File) || acked {
                continue;
            }
            if status == Status::Must {
                stale.push(d.to_string());
            } else {
                maybe_stale.push(d.to_string());
            }
        }
        if stale.is_empty() {
            let unknown = rec
                .symref
                .name()
                .is_some_and(|n| unknown_callers(inputs, n));
            if !maybe_stale.is_empty() || unknown {
                tracing::info!(symref = %rec.symref, maybe = maybe_stale.len(), unknown, "AFFECT001 unresolved");
                let mut raw = Raw::new(
                    meta,
                    None,
                    format!(
                        "public `{}` changed its signature since its ack; its dependents cannot be decided ({} reached only through May edges, unresolved calls may name it)",
                        rec.symref,
                        maybe_stale.len()
                    ),
                    &rec.symref,
                );
                raw.severity = Severity::Unresolved;
                out.push(raw);
            }
            continue;
        }
        let shown: Vec<&str> = stale
            .iter()
            .take(LISTED_DEPENDENTS)
            .map(String::as_str)
            .collect();
        let more = stale.len().saturating_sub(shown.len());
        let tail = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        out.push(Raw::new(
            meta,
            None,
            format!(
                "public `{}` changed its signature since its ack and {} dependent(s) were not re-acked: {}{tail}",
                rec.symref,
                stale.len(),
                shown.join(", ")
            ),
            &rec.symref,
        ));
    }
    out
}

/// Every finding of every rule, in rule order, uncached.
pub fn check(inputs: &Inputs) -> Vec<Finding> {
    raw_all(inputs).into_iter().map(Raw::into_finding).collect()
}

/// Every raw finding of every rule, in rule order, uncached.
pub(crate) fn raw_all(inputs: &Inputs) -> Vec<Raw> {
    rules().into_iter().flat_map(|(_, f)| f(inputs)).collect()
}

/// Every finding of every rule for the repo at `root`, served from the gob-cache `repo_rule`
/// table when the inputs digest and rule version match.
pub fn evaluate(root: &Path, inputs: &Inputs) -> Vec<Finding> {
    // frob:ticket 01M4D6NH5VT2E2ZRRVYMD4XAA7
    let cache = Cache::open_shared(root, ".frob");
    let digest = inputs.digest();
    let mut files: FileInterner = inputs.files.clone();
    let mut out = Vec::new();
    for (meta, run) in rules() {
        let raws = repo_rule::load(&cache, &digest, meta, &mut files).unwrap_or_else(|| {
            let raws = run(inputs);
            repo_rule::store(&cache, &digest, meta, &inputs.files, &raws);
            raws
        });
        tracing::debug!(rule = meta.id, findings = raws.len(), "rule evaluated");
        out.extend(raws.into_iter().map(Raw::into_finding));
    }
    out
}

impl DocDirective {
    /// True when this directive binds `symref` or names it as its target.
    pub(crate) fn involves(&self, symref: &Symref) -> bool {
        &self.symbol == symref || &self.target == symref
    }
}
