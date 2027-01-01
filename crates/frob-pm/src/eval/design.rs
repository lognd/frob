//! `PM037`: a design obligation with no live implementing ticket (pm-and-releases.md 10.3).
//!
//! The pure core [`pm037`] takes the grimble graph show and the overlay computed by
//! [`frob_ledger::design::overlay`]; [`evaluate`] reads the ledger's `implements` links for `frob-check`.
//! It stays silent until some live ticket carries an `implements` link, so a repo that has not adopted
//! the planning join sees nothing.

// frob:ticket 01M4FDBDC401KMNN4C12QTA3PK
// frob:ticket 01MAG8DHT9ZE1EHPTPTM0SRKEH

use std::collections::BTreeSet;

use frob_ledger::Ledger;
use frob_ledger::design::{DesignGraph, DesignStatus, Overlay, overlay};
use frob_ledger::model::Outcome;
use gob_rules::{Finding, RuleId, Severity};

use crate::eval::id_of;
use crate::rules::pm037::Pm037;
use crate::rules::pm038::Pm038;
use crate::rules::pm039::Pm039;

fn rule_id() -> RuleId {
    id_of::<Pm037>()
}

/// What `PM039` needs about one ticket closed `done`: the entities it implements and what its landed diff touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandedDesign {
    /// The ticket handle for the message, such as `~5JKQ2BP`.
    pub ticket: String,
    /// Each implemented entity anchor with the code identities (symrefs) bound to it.
    pub entities: Vec<(String, BTreeSet<String>)>,
    /// The code identities (symrefs) the landed diff touches.
    pub touched: BTreeSet<String>,
}

/// Flag every landed ticket whose diff touches none of the identities bound to the entities it implements.
///
/// A ticket whose implemented entities have no bound identity at all is skipped: there is nothing to compare against.
pub fn pm039(landed: &[LandedDesign]) -> Vec<Finding> {
    let mut out = Vec::new();
    for t in landed {
        let bound: BTreeSet<&String> = t.entities.iter().flat_map(|(_, ids)| ids).collect();
        if bound.is_empty() {
            tracing::debug!(ticket = %t.ticket, "PM039: no bound identities to compare");
            continue;
        }
        if t.touched.iter().any(|id| bound.contains(id)) {
            continue;
        }
        let anchors: Vec<&str> = t.entities.iter().map(|(a, _)| a.as_str()).collect();
        tracing::debug!(ticket = %t.ticket, ?anchors, "PM039: done ticket touched none of its bound identities");
        out.push(Finding::new(
            id_of::<Pm039>(),
            Severity::Error,
            None,
            format!(
                "ticket {} closed done but its landed diff touches none of the identities bound to {}; bind the code it changed with `grimble:binds`, or fix the `implements` link",
                t.ticket,
                anchors.join(", ")
            ),
            &t.ticket,
        ));
    }
    out
}

/// Flag every obligation anchor of `graph` that no live ticket implements; one finding per anchor.
pub fn pm037(
    graph: &DesignGraph,
    links: &[(frob_ledger::design::TicketFacts, Vec<String>)],
) -> Vec<Finding> {
    let state = overlay(graph, links);
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for ob in graph.obligations() {
        let unplanned = state
            .get(&ob.anchor)
            .is_some_and(|o| o.state == Overlay::Unplanned);
        if !unplanned || !seen.insert(ob.anchor.clone()) {
            continue;
        }
        tracing::debug!(anchor = %ob.anchor, kind = %ob.kind, "PM037: obligation without a ticket");
        out.push(Finding::new(
            rule_id(),
            Severity::Error,
            None,
            format!(
                "design obligation `{}` on `{}` has no implementing ticket; run `frob ticket plan --from-design --apply` or create one with `--implements design:{}`",
                ob.kind, ob.anchor, ob.anchor
            ),
            &format!("design:{}", ob.anchor),
        ));
    }
    out
}

// frob:ticket 01MAG8DHT9ZE1EHPTPTM0SRKEH
/// Flag every scenario that carries a written `sorry` and has no live story implementing it.
///
/// The scenario is the spec of record; the story is the planning wrapper that carries the debt in the
/// ledger. A sorry names an open work ticket by `ticket=`; this asks only that the sorry-ed scenario
/// itself has a live story, so no story is filed per sorry.
pub fn pm037_sorry_stories(
    graph: &DesignGraph,
    links: &[(frob_ledger::design::TicketFacts, Vec<String>)],
    stories: &BTreeSet<frob_ledger::TicketId>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for e in graph.entities() {
        if e.kind != "scenario" || e.sorries.is_empty() {
            continue;
        }
        let link = frob_ledger::design::link_of(&e.anchor);
        let has_story = links
            .iter()
            .any(|(f, impls)| f.is_live() && stories.contains(&f.id) && impls.contains(&link));
        if has_story {
            continue;
        }
        tracing::debug!(anchor = %e.anchor, "PM037: sorry-ed scenario without a live story");
        out.push(Finding::new(
            rule_id(),
            Severity::Error,
            None,
            format!(
                "scenario `{}` carries a `sorry` and has no live story; create one with `frob ticket new --type story --implements design:{}` (or `frob ticket plan --from-design --apply`), one story covers all its sorries",
                e.anchor, e.anchor
            ),
            &format!("design:{}", e.anchor),
        ));
    }
    out
}

// frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
/// Flag every ticket closed `done` that implements an entity whose `status_hi` is still `declared`.
///
/// The close guard `design_bound` refuses such a close up front; this rule is the audit of the
/// ledger as it stands, which catches a ticket that reached `done` another way (a land, a manual
/// edit, a design that changed after the close). An `implements` link the graph cannot resolve is
/// not this rule's concern (the guard reports it at close time), so it is skipped.
pub fn pm038(
    graph: &DesignGraph,
    links: &[(frob_ledger::design::TicketFacts, Vec<String>)],
) -> Vec<Finding> {
    let mut out = Vec::new();
    for (facts, implements) in links {
        if facts.outcome != Some(Outcome::Done) {
            continue;
        }
        for link in implements {
            let Ok(entity) = graph.validate(link) else {
                continue;
            };
            if entity.status_hi != Some(DesignStatus::Declared) {
                continue;
            }
            tracing::debug!(ticket = %facts.id, anchor = %entity.anchor, "PM038: done ticket implements a declared item");
            out.push(Finding::new(
                id_of::<Pm038>(),
                Severity::Error,
                None,
                format!(
                    "ticket {} closed done but implements `{link}` whose status_hi is still declared; bind the item (realize it with a frob:ticket directive and evidence), or reopen the ticket",
                    facts.id
                ),
                &facts.id.to_string(),
            ));
        }
    }
    out
}

/// Read the `implements` links from `ledger` and run [`pm038`]; empty when no ticket implements anything.
///
/// # Errors
///
/// The ledger read failure rendered as text.
pub fn evaluate_pm038(ledger: &Ledger, graph: &DesignGraph) -> Result<Vec<Finding>, String> {
    let links = ledger.design_links().map_err(|e| e.to_string())?;
    let out = pm038(graph, &links);
    tracing::info!(findings = out.len(), "PM038 evaluated");
    Ok(out)
}

/// Read the `implements` links from `ledger` and run [`pm037`]; empty when no live ticket implements anything.
///
/// # Errors
///
/// The ledger read failure rendered as text.
pub fn evaluate(ledger: &Ledger, graph: &DesignGraph) -> Result<Vec<Finding>, String> {
    let links = ledger.design_links().map_err(|e| e.to_string())?;
    if !links.iter().any(|(facts, _)| facts.is_live()) {
        tracing::debug!("PM037: no ticket uses implements; planning join not in use");
        return Ok(Vec::new());
    }
    let mut out = pm037(graph, &links);
    let filter = frob_ledger::index::ListFilter {
        ty: Some(frob_ledger::model::TicketType::Story),
        ..Default::default()
    };
    let stories = ledger
        .list(&filter)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|s| s.id)
        .collect();
    out.extend(pm037_sorry_stories(graph, &links, &stories));
    tracing::info!(findings = out.len(), "PM037 evaluated");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use frob_ledger::TicketId;
    use frob_ledger::design::TicketFacts;
    use frob_ledger::model::Category;

    const GRAPH: &str = r#"{"schema":"grimble.graph/1","entities":[{"anchor":"impl/a.b","kind":"impl","status":"declared","status_hi":null,"name":"B"},{"anchor":"impl/a.c","kind":"impl","status":"declared","status_hi":null,"name":"C"}],"obligations":[{"rule":"PLAN001","kind":"unbound_impl","anchor":"impl/a.b","detail":"d"},{"rule":"PLAN001","kind":"unbound_impl","anchor":"impl/a.c","detail":"d"}],"edges":[]}"#;

    // frob:tests crates/frob-pm/src/eval/design.rs::pm037
    #[test]
    fn an_obligation_without_a_ticket_fires_and_a_planned_one_does_not() {
        let graph = DesignGraph::from_json(GRAPH).expect("graph");
        let facts = TicketFacts {
            id: TicketId::mint(),
            category: Category::Todo,
            outcome: None,
        };
        let found = pm037(&graph, &[(facts, vec!["design:impl/a.b".to_owned()])]);
        assert_eq!(found.len(), 1);
        assert!(found[0].message.contains("impl/a.c"));
    }

    // frob:tests crates/frob-pm/src/eval/design.rs::pm037_sorry_stories
    #[test]
    fn a_sorry_scenario_needs_a_live_story() {
        let graph = DesignGraph::from_json(
            r#"{"entities":[{"anchor":"scenario/a.s","kind":"scenario","name":"S","plan":{"sorries":[{"ticket":"~T"}]}}],"obligations":[],"edges":[]}"#,
        )
        .expect("graph");
        let facts = TicketFacts {
            id: TicketId::mint(),
            category: Category::Todo,
            outcome: None,
        };
        let links = [(facts, vec!["design:scenario/a.s".to_owned()])];
        let none = BTreeSet::new();
        let found = pm037_sorry_stories(&graph, &links, &none);
        assert_eq!(found.len(), 1);
        assert!(found[0].message.contains("--type story"));
        let stories = BTreeSet::from([facts.id]);
        assert!(pm037_sorry_stories(&graph, &links, &stories).is_empty());
    }

    const GRAPH_HI: &str = r#"{"schema":"grimble.graph/1","entities":[{"anchor":"impl/a.b","kind":"impl","status":"declared","status_hi":"declared","name":"B"},{"anchor":"impl/a.c","kind":"impl","status":"bound","status_hi":"bound","name":"C"}],"obligations":[],"edges":[]}"#;

    fn facts(outcome: Option<Outcome>) -> TicketFacts {
        TicketFacts {
            id: TicketId::mint(),
            category: Category::Done,
            outcome,
        }
    }

    // frob:tests crates/frob-pm/src/eval/design.rs::pm038
    #[test]
    fn a_done_ticket_on_a_declared_entity_fires() {
        let graph = DesignGraph::from_json(GRAPH_HI).expect("graph");
        let found = pm038(
            &graph,
            &[(
                facts(Some(Outcome::Done)),
                vec!["design:impl/a.b".to_owned()],
            )],
        );
        assert_eq!(found.len(), 1);
        assert!(found[0].message.contains("impl/a.b"));
    }

    // frob:tests crates/frob-pm/src/eval/design.rs::pm038
    #[test]
    fn a_done_ticket_on_a_bound_entity_is_silent() {
        let graph = DesignGraph::from_json(GRAPH_HI).expect("graph");
        let links = [(
            facts(Some(Outcome::Done)),
            vec!["design:impl/a.c".to_owned()],
        )];
        assert!(pm038(&graph, &links).is_empty());
    }

    // frob:tests crates/frob-pm/src/eval/design.rs::pm038
    #[test]
    fn a_ticket_not_done_or_on_an_unknown_anchor_is_silent() {
        let graph = DesignGraph::from_json(GRAPH_HI).expect("graph");
        let open = (facts(None), vec!["design:impl/a.b".to_owned()]);
        let wont = (
            facts(Some(Outcome::WontFix)),
            vec!["design:impl/a.b".to_owned()],
        );
        let unknown = (
            facts(Some(Outcome::Done)),
            vec!["design:impl/missing".to_owned()],
        );
        assert!(pm038(&graph, &[open, wont, unknown]).is_empty());
    }

    // frob:tests crates/frob-pm/src/eval/design.rs::pm039
    #[test]
    fn a_done_ticket_that_touched_no_bound_identity_warns() {
        let ids = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<BTreeSet<_>>();
        let landed = |touched: &[&str], bound: &[&str]| LandedDesign {
            ticket: "~T".to_owned(),
            entities: vec![("impl/a.b".to_owned(), ids(bound))],
            touched: ids(touched),
        };
        let found = pm039(&[landed(&["x::y"], &["a::b"])]);
        assert_eq!(found.len(), 1);
        assert!(found[0].message.contains("impl/a.b"));
        assert!(pm039(&[landed(&["a::b"], &["a::b"])]).is_empty());
        assert!(pm039(&[landed(&["x::y"], &[])]).is_empty());
    }
}
