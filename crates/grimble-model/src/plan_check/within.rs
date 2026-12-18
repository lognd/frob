//! Unit checks of the `within` windows of `retry` (UNIT001-UNIT004).
//!
//! A `within` is a declared time budget, so it takes a duration (the `latency` slot of the unit
//! table). It is checked once per written clause: a `retry .. within Q` in a scenario chain or
//! `handle` arm, and the `retry|restart .. within Q` of an `on_fault` policy (system or scenario
//! override), each exactly once however many arms or includers reach it. The window is not added
//! to a `bound latency` sum: it is a budget, not an observed delay, so only `attr delay` adds up
//! (`bound.rs`) and a scenario that retries stays Unresolved there.

// frob:ticket 01MA3A28P460EHFAKXK4X6FNTQ

use super::{Rec, Tables, Tail, ambient_of, override_of, policy_chain, visit_scenario};
use crate::ast::Quantity;
use crate::quantity_check::quantity_issue;
use crate::span::Span;
use crate::units::UnitTable;

/// Every `within` written in the model, with the record it sits under and what it belongs to.
fn windows<'a>(t: &Tables<'a>) -> Vec<(Rec, &'a Quantity, &'static str)> {
    let mut out: Vec<(Rec, &'a Quantity, &'static str)> = Vec::new();
    for sr in t.scenarios.values() {
        visit_scenario(sr.sc, &mut |chain, _| {
            if let Tail::Retry {
                within: Some(q), ..
            } = &chain.tail
            {
                out.push((sr.rec.clone(), q, "`retry .. within`"));
            }
        });
    }
    let mut roots = Vec::new();
    for (rec, sys) in t.system_decls.values() {
        roots.extend(ambient_of(&sys.clauses).map(|a| (rec.clone(), &a.policy)));
    }
    for (key, sr) in &t.scenarios {
        roots.extend(override_of(t, key).map(|p| (sr.rec.clone(), p)));
    }
    for (rec, root) in roots {
        for p in policy_chain(root) {
            if let Some(q) = &p.within {
                out.push((rec.clone(), q, "`on_fault .. within`"));
            }
        }
    }
    out
}

/// UNIT001-UNIT004 for every `within` window: one finding per clause.
// frob:ticket 01MA3A28P460EHFAKXK4X6FNTQ
pub(super) fn within_checks(t: &mut Tables<'_>, table: &UnitTable) {
    let Some(metric) = table.metric("latency") else {
        return;
    };
    let mut found: Vec<(&'static str, Rec, Span, String)> = Vec::new();
    for (rec, q, what) in windows(t) {
        if let Some(i) = quantity_issue(q, metric, what, table) {
            tracing::debug!(rule = i.rule, scope = %rec.full, "within unit finding");
            found.push((i.rule, rec, i.span, i.message));
        }
    }
    for (rule, rec, span, msg) in found {
        t.raise(rule, &rec, span, msg);
    }
}
