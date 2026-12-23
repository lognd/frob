//! GUAR005 `infra-graph-mismatch` (design-guarantees.md 9, language-v2.md L19).
//!
//! A node's `config SEL;` names the files that hold the allow rows of its resource. Today the only
//! reader is SQL `GRANT` (`infra_sql.rs`): the node that writes the `config` clause is the grant
//! target, and a role named like a node is that node. Reasons: `permits-undeclared`, `verb-wider`,
//! `wildcard` and `denies-declared`. Anything the reader cannot decide (a template, a privilege with
//! no row, a role that names no node, a file format with no reader, a selector that matches nothing)
//! is a required Unresolved `config-opaque`, never a pass.
//!
//! The reverse `verb-wider` (a `writes` flow whose caller's rows never write) is read with
//! `denies-declared`, only when every row is decided.
//!
//! Not built: the `shared-identity` reason, other formats (Kubernetes, IAM, Kafka, buckets) and
//! premise `I1` on explain.
//! The work is split: `gather` reads the files, `judge` decides from facts alone, `emit` reports.

// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E

use gob_rules::Severity;
use grimble_model::ast::{EntityKind, FlowVerb};

use crate::eval::{Cx, Output};
use crate::infra_sql::{GrantRow, Principal};
use crate::model::{Entity, Model};
use crate::types::Reason;

/// The rules read from a node's `config` files.
#[derive(Default)]
struct Rules {
    /// Decided rows with the file that holds them.
    rows: Vec<(String, GrantRow)>,
    /// Undecided places: file, line and why.
    opaque: Vec<(String, usize, String)>,
}

/// One decided reading of the rules against the model.
struct Verdict {
    /// `Some(reason)` fires; `None` is a required Unresolved `config-opaque`.
    fires: Option<&'static str>,
    /// The message.
    message: String,
    /// The distinguishing part of the anchor.
    key: String,
}

/// The nodes that write a `config` clause.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn config_nodes(model: &Model) -> impl Iterator<Item = &Entity> {
    model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.config.is_empty())
}

/// Why GUAR005 has no subject, or `None` when a node writes `config`.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
pub fn guar005_inapplicable(model: &Model) -> Option<&'static str> {
    config_nodes(model)
        .next()
        .is_none()
        .then_some("no node writes a `config` clause")
}

/// The node a role name stands for: the one node whose name or last segment is `role`.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn node_of_role<'m>(model: &'m Model, role: &str) -> Option<&'m Entity> {
    let mut found = model.entities.values().filter(|e| {
        e.kind == EntityKind::Node && {
            let full = e.anchor.strip_prefix("node/").unwrap_or(&e.anchor);
            full.rsplit('.').next() == Some(role)
        }
    });
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// Read every file the node's `config` selectors name.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn gather(cx: &Cx<'_>, node: &Entity) -> Rules {
    let mut rules = Rules::default();
    for sel in &node.config {
        let matches = gob_walk::select_files(sel, &cx.code.walk);
        if matches.is_empty() {
            rules.opaque.push((
                node.file.clone(),
                0,
                "its `config` selects no file".to_owned(),
            ));
        }
        for m in matches {
            let path = m.path;
            let is_sql = path.to_ascii_lowercase().ends_with(".sql");
            let source = cx.code.file(&path).and_then(crate::code::CodeFile::source);
            match (m.status, is_sql, source) {
                (gob_walk::MatchStatus::Must, true, Some(text)) => {
                    let parsed = crate::infra_sql::parse(&text);
                    rules
                        .rows
                        .extend(parsed.rows.into_iter().map(|r| (path.clone(), r)));
                    rules.opaque.extend(
                        parsed
                            .opaque
                            .into_iter()
                            .map(|o| (path.clone(), o.line, o.why)),
                    );
                }
                (_, false, _) => rules.opaque.push((
                    path,
                    0,
                    "no allow-row reader for this file format (only SQL GRANT is read)".to_owned(),
                )),
                _ => rules
                    .opaque
                    .push((path, 0, "the file cannot be read exactly".to_owned())),
            }
        }
    }
    rules
}

/// The verbs of the flows from `x` to `b` (any verb is a dependency `x => b`).
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn flows_between<'m>(model: &'m Model, x: &str, b: &str) -> Vec<&'m Entity> {
    model
        .entities
        .values()
        .filter(|f| {
            f.kind == EntityKind::Flow
                && matches!(&f.ends, Some((Some(a), Some(o))) if a == x && o == b)
        })
        .collect()
}

/// A decided row of a resolved role against the flows that declare it.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn judge_row(
    model: &Model,
    target: &Entity,
    x: &Entity,
    file: &str,
    row: &GrantRow,
) -> Option<Verdict> {
    let flows = flows_between(model, &x.anchor, &target.anchor);
    let at = format!("{file}:{}", row.line);
    let (xn, bn) = (short(&x.anchor), short(&target.anchor));
    if flows.is_empty() {
        return Some(Verdict {
            fires: Some("permits-undeclared"),
            message: format!(
                "permits-undeclared: {at} lets `{xn}` reach `{bn}` and no flow has the dependency `{xn} => {bn}`. Narrow the grant, or declare the flow (a reviewed model edit)"
            ),
            key: format!("{xn}|{file}:{}", row.line),
        });
    }
    let only_reads = flows.iter().all(|f| f.verb == Some(FlowVerb::Reads));
    (row.write && only_reads).then(|| Verdict {
        fires: Some("verb-wider"),
        message: format!("verb-wider: {at} lets `{xn}` write `{bn}` and the only flows are `{xn} reads {bn}`. Grant SELECT only, or declare a writes flow"),
        key: format!("{xn}|{file}:{}", row.line),
    })
}

/// The short name of a node anchor.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn short(anchor: &str) -> &str {
    anchor.strip_prefix("node/").unwrap_or(anchor)
}

/// The verdicts of one decided row.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn judge_one(model: &Model, target: &Entity, file: &str, row: &GrantRow) -> Option<Verdict> {
    match &row.principal {
        Principal::Public => (target.trust.as_deref() != Some("foreign")).then(|| Verdict {
            fires: Some("wildcard"),
            message: format!("wildcard: {file}:{} grants to PUBLIC, so everyone reaches `{}`, which is above foreign. Grant to the roles of the declared flows", row.line, short(&target.anchor)),
            key: format!("public|{file}:{}", row.line),
        }),
        Principal::Role(r) => match node_of_role(model, r) {
            Some(x) if x.anchor != target.anchor => judge_row(model, target, x, file, row),
            Some(_) => None,
            None => Some(Verdict {
                fires: None,
                message: format!("config-opaque: role `{r}` ({file}:{}) names no node, so what it reaches is not decided", row.line),
                key: format!("role|{r}"),
            }),
        },
    }
}

/// Whether some decided row lets `x` write (a row for `PUBLIC` counts for everyone).
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn grants_write(model: &Model, rules: &Rules, x: &Entity) -> bool {
    rules.rows.iter().any(|(_, r)| {
        r.write
            && match &r.principal {
                Principal::Public => true,
                Principal::Role(n) => node_of_role(model, n).is_some_and(|y| y.anchor == x.anchor),
            }
    })
}

/// Each declared flow into the target that no decided row permits (only when every row is decided).
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn denied(model: &Model, target: &Entity, rules: &Rules) -> Vec<Verdict> {
    if !rules.opaque.is_empty()
        || rules.rows.iter().any(
            |(_, r)| matches!(&r.principal, Principal::Role(n) if node_of_role(model, n).is_none()),
        )
    {
        return Vec::new();
    }
    let permits = |x: &Entity| {
        rules.rows.iter().any(|(_, r)| match &r.principal {
            Principal::Public => true,
            Principal::Role(n) => node_of_role(model, n).is_some_and(|y| y.anchor == x.anchor),
        })
    };
    model
        .entities
        .values()
        .filter(|f| f.kind == EntityKind::Flow)
        .filter_map(|f| {
            let Some((Some(a), Some(b))) = &f.ends else { return None };
            let x = model.entities.get(a)?;
            if *b != target.anchor || *a == target.anchor {
                return None;
            }
            if !permits(x) {
                return Some(Verdict {
                    fires: Some("denies-declared"),
                    message: format!("denies-declared: the flow `{} {} {}` is declared and no allow row of `{}` permits `{}`. Add the grant, or remove the flow", short(a), f.verb.map_or("calls", FlowVerb::keyword), short(b), short(b), short(a)),
                    key: format!("{}|{}", short(a), f.anchor),
                });
            }
            // The reverse verb-wider: a `writes` flow whose caller holds rows and none writes.
            (f.verb == Some(FlowVerb::Writes) && !grants_write(model, rules, x)).then(|| Verdict {
                fires: Some("verb-wider"),
                message: format!("verb-wider: the flow `{} writes {}` is declared and no allow row of `{}` lets `{}` write. Grant the write, or declare a reads flow", short(a), short(b), short(b), short(a)),
                key: format!("{}|{}", short(a), f.anchor),
            })
        })
        .collect()
}

/// Decide every verdict for one node, from the facts alone.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn judge(model: &Model, target: &Entity, rules: &Rules) -> Vec<Verdict> {
    let mut out: Vec<Verdict> = rules
        .opaque
        .iter()
        .map(|(file, line, why)| Verdict {
            fires: None,
            message: format!("config-opaque: {file}:{line}: {why}, so the permitted graph of `{}` is not decided", short(&target.anchor)),
            key: format!("opaque|{file}:{line}"),
        })
        .collect();
    out.extend(
        rules
            .rows
            .iter()
            .filter_map(|(f, r)| judge_one(model, target, f, r)),
    );
    out.extend(denied(model, target, rules));
    out
}

/// Report the verdicts of one node.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
fn emit(target: &Entity, verdicts: Vec<Verdict>, out: &mut Output) {
    let site = Some((target.file.as_str(), (target.span.start, target.span.end)));
    for v in verdicts {
        let anchor = format!(
            "{}|{}|{}",
            target.anchor,
            v.fires.unwrap_or("config-opaque"),
            v.key
        );
        match v.fires {
            Some(_) => out.fire("GUAR005", Severity::Error, v.message, &anchor, site),
            None => {
                out.unresolved_required("GUAR005", Reason::ConfigOpaque, &v.message, &anchor, site);
            }
        }
    }
}

/// Evaluate GUAR005.
// frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
pub(crate) fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    for node in config_nodes(cx.model) {
        let rules = gather(cx, node);
        out.count("GUAR005", rules.rows.len() + rules.opaque.len());
        emit(node, judge(cx.model, node, &rules), out);
    }
}
