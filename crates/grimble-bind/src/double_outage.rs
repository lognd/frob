//! VMOD021 reason `no-outage-case`: the item-to-double link (language-v2.md L18, design-guarantees.md 10).
//!
//! An item is cited for an outage variant when a waypoint of an impl writes `verified_by SEL for
//! STEP.VARIANT` and `VARIANT` is a target of that waypoint's outcome map (`=>`). The item runs on a
//! double when a test that clause cites reaches, over resolved Must calls, a unit the double's `unit`
//! selectors cover (evidence-foundations.md 6.2, `dbl(p)`). The link is explicit and never read from
//! file proximity: a test whose reach is open (an unresolved or May call on the way) or that reaches
//! no unit of the double gives no finding.
//!
//! A `double` that stands for a flow and cites no `verified_by ... for outage` case, while an item on
//! it is cited for an outage variant, fires `no-outage-case`.

// frob:ticket 01MADSSWAK9EBJA8ZYMTM60JEG

use std::collections::BTreeMap;

use gob_rules::Severity;
use gob_symbols::Symref;
use grimble_model::ast::EntityKind;

use crate::eval::Output;
use crate::evidence::Reach;
use crate::model::{Entity, Model};
use crate::plan::pair_names;
use crate::relation::{ClauseResult, Relation};

/// The doubles that stand for a flow, declare a `unit` and cite no outage case.
// frob:ticket 01MADSSWAK9EBJA8ZYMTM60JEG
fn uncovered_doubles(model: &Model) -> Vec<&Entity> {
    model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Double)
        .filter(|e| {
            e.double
                .as_ref()
                .is_some_and(|d| d.flow.is_some() && d.outage_cases == 0 && !d.units.is_empty())
        })
        .collect()
}

/// Whether `symref` is a unit one of the `unit` selectors of `d` covers.
// frob:ticket 01MADSSWAK9EBJA8ZYMTM60JEG
fn on_double(d: &Entity, symref: &str) -> bool {
    let Ok(r) = Symref::parse(symref) else {
        return false;
    };
    d.double.as_ref().is_some_and(|f| {
        f.units
            .iter()
            .any(|sel| gob_walk::selects_unit_or_enclosing(sel, r.path(), r.segments()))
    })
}

/// The double of `doubles` a test reaches, or `None` when it reaches none or its walk is open.
// frob:ticket 01MADSSWAK9EBJA8ZYMTM60JEG
fn double_run_by<'d>(reach: Reach<'_>, doubles: &[&'d Entity], test: &str) -> Option<&'d Entity> {
    let (reached, open) = reach.reached(&std::iter::once(test).collect());
    if open.is_some() {
        return None;
    }
    doubles
        .iter()
        .copied()
        .find(|d| reached.iter().any(|u| on_double(d, u)))
}

/// One item cited for an outage variant: its test symrefs and the pair written.
struct Cited<'m> {
    anchor: &'m str,
    variant: &'m str,
    tests: Vec<String>,
}

/// The outage-variant citations of the waypoints of every impl of the model.
// frob:ticket 01MADSSWAK9EBJA8ZYMTM60JEG
fn citations<'m>(model: &'m Model, results: &BTreeMap<&str, &ClauseResult>) -> Vec<Cited<'m>> {
    let mut out = Vec::new();
    for n in model.plan.iter().map(|p| &p.node) {
        let Some(step) = n.impl_step.as_deref() else {
            continue;
        };
        for w in &n.waypoints {
            for c in &w.clauses {
                let Some(written) = c.pair.as_ref().and_then(|p| p.pair_text()) else {
                    continue;
                };
                let Some(variant) = w.targets.iter().find(|v| pair_names(written, step, v)) else {
                    continue;
                };
                let tests = results
                    .get(c.anchor.as_str())
                    .map(|r| r.test_hits().map(|h| h.symref.clone()).collect())
                    .unwrap_or_default();
                out.push(Cited {
                    anchor: c.anchor.as_str(),
                    variant,
                    tests,
                });
            }
        }
    }
    out
}

/// One `no-outage-case` finding, fired by the caller once the reach it was read from is released.
pub(crate) struct Hit {
    pub(crate) message: String,
    pub(crate) anchor: String,
    pub(crate) file: String,
    pub(crate) range: (usize, usize),
}

impl Hit {
    /// Fire the finding on `out`.
    // frob:ticket 01MADSSWAK9EBJA8ZYMTM60JEG
    pub(crate) fn fire(self, out: &mut Output) {
        out.count("VMOD021", 1);
        out.fire(
            "VMOD021",
            Severity::Error,
            self.message,
            &self.anchor,
            Some((self.file.as_str(), self.range)),
        );
    }
}

/// The `no-outage-case` findings: a double with an item cited for an outage variant and no outage case.
// frob:ticket 01MADSSWAK9EBJA8ZYMTM60JEG
pub(crate) fn evaluate(model: &Model, rel: &Relation, reach: Reach<'_>) -> Vec<Hit> {
    let doubles = uncovered_doubles(model);
    if doubles.is_empty() {
        return Vec::new();
    }
    let results: BTreeMap<&str, &ClauseResult> = rel
        .clauses
        .iter()
        .map(|r| (r.clause.anchor.as_str(), r))
        .collect();
    let mut seen = std::collections::BTreeSet::new();
    let mut hits = Vec::new();
    for cited in citations(model, &results) {
        for test in &cited.tests {
            let Some(d) = double_run_by(reach, &doubles, test) else {
                continue;
            };
            if !seen.insert((d.anchor.as_str(), cited.anchor)) {
                continue;
            }
            hits.push(Hit {
                message: format!(
                    "no-outage-case: `{}` is cited for the outage variant `{}` and runs on the double `{}`, which cites no `verified_by ... for outage` case. Add one that makes the double fail the way the real far end does",
                    cited.anchor, cited.variant, d.anchor
                ),
                anchor: format!("{}|no-outage-case|{}", d.anchor, cited.anchor),
                file: d.file.clone(),
                range: (d.span.start, d.span.end),
            });
        }
    }
    hits
}
