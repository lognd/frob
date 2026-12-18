//! The `bound METRIC <= Q;` clause of a goal leaf (language v3 row 10).
//!
//! A goal's bound is the same claim as `bound METRIC SCENARIO <= Q;` written once for every
//! scenario that realizes the goal, so it reuses the scenario sum of `bound.rs` and the unit
//! judgement of `quantity_check.rs`: a metric that is not in the unit table is UNIT007, a limit of
//! another dimension, an unknown unit or an overflow is UNIT001 to UNIT004 (the clause is then not
//! compared), a scenario whose declared quantities already exceed the limit is CLAIM001, and every
//! case that cannot be decided (no realizing scenario, an undeclared step, a metric no scenario
//! sum reads) is CLAIM003, so an unknown never passes.

// frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ

use super::{Rec, Tables, find, join, path};
use crate::ast::{Ident, Quantity};
use crate::bound::path_bound;
use crate::claim::Verdict;
use crate::plan::{PClauseKind, Variant};
use crate::quantity_check::quantity_issue;
use crate::units::UnitTable;

/// One goal bound: the variant it sits on and what it says.
struct Bar<'a> {
    rec: Rec,
    variant: &'a Variant,
    metric: &'a Ident,
    limit: &'a Quantity,
}

// frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
/// Every `bound` clause of every goal leaf.
fn bars<'a>(t: &Tables<'a>) -> Vec<Bar<'a>> {
    let mut out = Vec::new();
    for (rec, g) in &t.goal_blocks {
        let all = g
            .variants
            .iter()
            .chain(g.groups.iter().flat_map(|o| o.variants.iter()));
        for variant in all {
            for c in &variant.clauses {
                if let PClauseKind::Bound { metric, limit } = &c.kind {
                    out.push(Bar {
                        rec: Rec {
                            full: join(std::slice::from_ref(&rec.full), &variant.name.text),
                            ctx: vec![rec.full.clone()],
                            file: rec.file,
                        },
                        variant,
                        metric,
                        limit,
                    });
                }
            }
        }
    }
    out
}

// frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
/// The full names of the scenarios that realize the goal variant `full`.
fn realizers(t: &Tables<'_>, full: &str) -> Vec<String> {
    t.scenarios
        .iter()
        .filter(|(_, sr)| {
            sr.sc
                .realizes
                .iter()
                .any(|r| find(&t.variants, &sr.rec.ctx, r).is_some_and(|(k, _)| k == full))
        })
        .map(|(k, _)| k.clone())
        .collect()
}

// frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
/// The verdicts of one bound whose metric and limit are sound: one per realizing scenario.
fn verdicts(
    t: &Tables<'_>,
    bar: &Bar<'_>,
    m: &crate::units::Metric,
    table: &UnitTable,
) -> Vec<Verdict> {
    if crate::keywords::COUNT_BOUND_METRICS.contains(&bar.metric.text.as_str()) {
        return vec![Verdict::Unresolved(format!(
            "`bound {}` on goal `{}`: `{}` counts nodes or flows of the declared graph, and a goal has none, so the bound is undecided",
            bar.metric.text, bar.variant.name.text, bar.metric.text
        ))];
    }
    let keys = realizers(t, &bar.rec.full);
    if keys.is_empty() {
        return vec![Verdict::Unresolved(format!(
            "`bound {}` on goal `{}`: no scenario realizes the goal, so there is no path to compare with the limit. Realize it with a scenario that declares `attr delay = ...;` on its steps",
            bar.metric.text, bar.variant.name.text
        ))];
    }
    let paths = path::paths_of(t);
    keys.iter()
        .filter_map(|k| {
            let node = paths.get(k)?;
            Some(path_bound((m, k, bar.limit), (k, node), (&paths, table)))
        })
        .collect()
}

// frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
/// UNIT001-UNIT004 and UNIT007, CLAIM001 and CLAIM003 for every goal `bound`.
pub(super) fn goal_bound_checks(t: &mut Tables<'_>, table: &UnitTable) {
    let mut found: Vec<(&'static str, Rec, crate::span::Span, String, bool)> = Vec::new();
    for bar in bars(t) {
        let Some(m) = table.metric(&bar.metric.text) else {
            let msg = format!(
                "`{}` is not a registered metric ({}). Write one of those, or register `{}` as a [[metric]] row in a pack unit fragment",
                bar.metric.text,
                table.metric_names().join(", "),
                bar.metric.text
            );
            found.push(("UNIT007", bar.rec.clone(), bar.metric.span, msg, false));
            continue;
        };
        let what = format!("`bound {}`", bar.metric.text);
        if let Some(i) = quantity_issue(bar.limit, m, &what, table) {
            found.push((i.rule, bar.rec.clone(), i.span, i.message, false));
            continue;
        }
        for v in verdicts(t, &bar, m, table) {
            match v {
                Verdict::Satisfied => {}
                Verdict::Refuted(msg) => {
                    found.push(("CLAIM001", bar.rec.clone(), bar.metric.span, msg, false));
                }
                Verdict::Unresolved(msg) => {
                    found.push(("CLAIM003", bar.rec.clone(), bar.metric.span, msg, true));
                }
            }
        }
    }
    for (rule, rec, span, msg, unresolved) in found {
        tracing::debug!(rule, goal = %rec.full, "goal bound finding");
        t.emit_as(rule, &rec, span, msg, unresolved);
    }
}
