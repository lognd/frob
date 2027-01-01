//! `PM047`: a ticket closed `done` while an entity it implements still owes evidence (vmodel-v2.md 3.2).
//!
//! Closeout is a gate of its own in the design: a node the ticket implements must be at least `bound`
//! (its own evidence in place) before the work is called done. The planning graph carries that as an
//! open evidence obligation (`PLAN005` own evidence, `PLAN006` arm evidence) or a written `sorry`
//! (planned evidence, which is below `bound` by definition), so this rule reads exactly those.

// frob:ticket 01MAGTVDHNBF76ZZZDVXCTTEHR

use std::collections::BTreeSet;

use frob_ledger::Ledger;
use frob_ledger::design::DesignGraph;
use frob_ledger::model::Outcome;
use gob_rules::{Finding, Severity};

use crate::eval::id_of;
use crate::rules::pm047::Pm047;

/// The obligation rules that say an entity still owes its own evidence.
const OWES: [&str; 2] = ["PLAN005", "PLAN006"];

/// What still keeps `anchor` below `bound`: open evidence obligations and written sorries, as words.
fn owed(graph: &DesignGraph, anchor: &str) -> Vec<String> {
    let mut why: Vec<String> = graph
        .obligations()
        .iter()
        .filter(|o| o.anchor == anchor && OWES.contains(&o.rule.as_str()))
        .map(|o| format!("{} {}", o.rule, o.kind))
        .collect();
    let sorries = graph.entity(anchor).map_or(0, |e| e.sorries.len());
    if sorries > 0 {
        why.push(format!("{sorries} written sorry"));
    }
    why.sort();
    why.dedup();
    why
}

// frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
// frob:ticket 01MAGTVDHNBF76ZZZDVXCTTEHR
/// Flag every ticket closed `done` that implements an entity still owing evidence; one finding per ticket and anchor.
///
/// A link the graph cannot resolve is the guard's and `PM040`'s concern, so it is skipped here.
pub fn pm047(
    graph: &DesignGraph,
    links: &[(frob_ledger::design::TicketFacts, Vec<String>)],
) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for (facts, implements) in links {
        if facts.outcome != Some(Outcome::Done) {
            continue;
        }
        for link in implements {
            let Ok(entity) = graph.validate(link) else {
                continue;
            };
            let why = owed(graph, &entity.anchor);
            if why.is_empty() || !seen.insert((facts.id, entity.anchor.clone())) {
                continue;
            }
            tracing::debug!(ticket = %facts.id, anchor = %entity.anchor, ?why, "PM047: done ticket implements an unverified item");
            out.push(Finding::new(
                id_of::<Pm047>(),
                Severity::Error,
                None,
                format!(
                    "ticket {} closed done but implements `{link}`, which still owes evidence ({}); write the `verified_by` test (a sorry is planned evidence, not done), or reopen the ticket",
                    facts.id,
                    why.join(", ")
                ),
                &facts.id.to_string(),
            ));
        }
    }
    out
}

// frob:ticket 01MAGTVDHNBF76ZZZDVXCTTEHR
/// Read the `implements` links from `ledger` and run [`pm047`]; empty when no ticket implements anything.
///
/// # Errors
///
/// The ledger read failure rendered as text.
pub fn evaluate_pm047(ledger: &Ledger, graph: &DesignGraph) -> Result<Vec<Finding>, String> {
    let links = ledger.design_links().map_err(|e| e.to_string())?;
    let out = pm047(graph, &links);
    tracing::info!(findings = out.len(), "PM047 evaluated");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use frob_ledger::TicketId;
    use frob_ledger::design::TicketFacts;
    use frob_ledger::model::Category;

    const GRAPH: &str = r#"{"schema":"grimble.graph/1","entities":[{"anchor":"scenario/a.s","kind":"scenario","name":"S"},{"anchor":"scenario/a.t","kind":"scenario","name":"T","plan":{"sorries":[{"ticket":"~T"}]}},{"anchor":"scenario/a.u","kind":"scenario","name":"U"}],"obligations":[{"rule":"PLAN005","kind":"unverified","anchor":"scenario/a.s","detail":"d"},{"rule":"PLAN001","kind":"unrealized","anchor":"scenario/a.u","detail":"d"}],"edges":[]}"#;

    fn facts(outcome: Option<Outcome>) -> TicketFacts {
        TicketFacts {
            id: TicketId::mint(),
            category: Category::Done,
            outcome,
        }
    }

    // frob:tests crates/frob-pm/src/eval/verified.rs::pm047
    #[test]
    fn done_over_an_owing_or_sorried_entity_fires_and_the_rest_do_not() {
        let graph = DesignGraph::from_json(GRAPH).expect("graph");
        let links = |o, a: &str| (facts(o), vec![format!("design:{a}")]);
        let done = Some(Outcome::Done);
        assert_eq!(pm047(&graph, &[links(done, "scenario/a.s")]).len(), 1);
        let sorried = pm047(&graph, &[links(done, "scenario/a.t")]);
        assert_eq!(sorried.len(), 1);
        assert!(sorried[0].message.contains("written sorry"));
        assert!(pm047(&graph, &[links(done, "scenario/a.u")]).is_empty());
        assert!(pm047(&graph, &[links(Some(Outcome::WontFix), "scenario/a.s")]).is_empty());
        assert!(pm047(&graph, &[links(done, "scenario/missing")]).is_empty());
    }
}
