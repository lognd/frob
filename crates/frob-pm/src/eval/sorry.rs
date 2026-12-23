//! `PM040`: the `ticket=` of a written `sorry` names an open work ticket.
//!
//! The pure cores [`pm040`] and [`group_by_ticket`] take the sorries of the grimble graph show and a
//! ticket lookup; [`evaluate`] and [`lookup_in`] read the ledger. A story is an allowed ticket, and many
//! sorries may share one ticket (debt-forms.md 4.2).

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5

use std::collections::BTreeMap;

use frob_ledger::Ledger;
use frob_ledger::design::DesignGraph;
use gob_rules::{Finding, Severity};

use crate::eval::id_of;
use crate::rules::pm040::Pm040;

/// What the ledger knows about the ticket a `sorry` names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketState {
    /// The sorry names no `ticket=`.
    Unnamed,
    /// The ledger has no such ticket.
    Unknown,
    /// The ticket exists and is not done.
    Open,
    /// The ticket is done (any outcome): its work is over, the debt is not.
    Closed,
}

/// One written `sorry` with the state of its ticket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SorryRow {
    /// The anchor of the entity carrying the sorry.
    pub anchor: String,
    /// The `ticket=` as written.
    pub ticket: Option<String>,
    /// The `because=` as written.
    pub because: Option<String>,
    /// What the ledger says about the ticket.
    pub state: TicketState,
}

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5
/// Every written sorry of `graph`, its ticket judged by `lookup` (called once per distinct ticket text).
pub fn rows(graph: &DesignGraph, lookup: &dyn Fn(&str) -> TicketState) -> Vec<SorryRow> {
    let mut seen: BTreeMap<String, TicketState> = BTreeMap::new();
    let mut out = Vec::new();
    for e in graph.entities() {
        for s in &e.sorries {
            let state = match s.ticket.as_deref() {
                None | Some("") => TicketState::Unnamed,
                Some(t) => *seen.entry(t.to_owned()).or_insert_with(|| lookup(t)),
            };
            out.push(SorryRow {
                anchor: e.anchor.clone(),
                ticket: s.ticket.clone(),
                because: s.because.clone(),
                state,
            });
        }
    }
    out
}

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5
/// One finding per sorry whose ticket is missing (Unresolved), unknown or closed (Error).
pub fn pm040(rows: &[SorryRow]) -> Vec<Finding> {
    let mut out = Vec::new();
    for r in rows {
        let (severity, message) = match (r.state, r.ticket.as_deref()) {
            (TicketState::Open, _) => continue,
            (TicketState::Unnamed, _) => (
                Severity::Unresolved,
                format!(
                    "`sorry` on `{}` names no ticket; write `ticket=\"~XXXXXXX\"` naming an open work ticket (create one with `frob ticket new`), or replace the sorry with the real chain",
                    r.anchor
                ),
            ),
            (TicketState::Unknown, t) => (
                Severity::Error,
                format!(
                    "`sorry` on `{}` names ticket `{}` which is not in the ledger; name an open work ticket (see `frob ticket list`)",
                    r.anchor,
                    t.unwrap_or_default()
                ),
            ),
            (_, t) => (
                Severity::Error,
                format!(
                    "`sorry` on `{}` names ticket `{}` which is closed; name an open work ticket, or pay the debt and remove the sorry",
                    r.anchor,
                    t.unwrap_or_default()
                ),
            ),
        };
        tracing::debug!(anchor = %r.anchor, state = ?r.state, "PM040: sorry ticket");
        out.push(Finding::new(
            id_of::<Pm040>(),
            severity,
            None,
            message,
            &format!("design:{}", r.anchor),
        ));
    }
    out
}

/// The sorries sharing one `ticket=` (`None` for those naming none), for `frob doctor --sorries`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketGroup {
    /// The ticket as written; `None` for the sorries with no ticket.
    pub ticket: Option<String>,
    /// What the ledger says about it.
    pub state: TicketState,
    /// `(anchor, because)` of each sorry, in graph order.
    pub sorries: Vec<(String, Option<String>)>,
}

// frob:ticket 01MAG8DHT9ZE1EHPTPTM0SRKEH
/// Group `rows` by ticket: named tickets in written order, the unnamed group last.
pub fn group_by_ticket(rows: &[SorryRow]) -> Vec<TicketGroup> {
    let mut groups: Vec<TicketGroup> = Vec::new();
    for r in rows {
        let key = r.ticket.clone().filter(|t| !t.is_empty());
        let item = (r.anchor.clone(), r.because.clone());
        match groups.iter_mut().find(|g| g.ticket == key) {
            Some(g) => g.sorries.push(item),
            None => groups.push(TicketGroup {
                ticket: key,
                state: r.state,
                sorries: vec![item],
            }),
        }
    }
    groups.sort_by_key(|g| g.ticket.is_none());
    groups
}

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5
/// The state of the ticket written as `text` in `ledger`.
pub fn lookup_in(ledger: &Ledger, text: &str) -> TicketState {
    let Ok(id) = ledger.resolve(text) else {
        return TicketState::Unknown;
    };
    match ledger
        .summaries_of(&[id])
        .ok()
        .and_then(|m| m.into_values().next())
    {
        None => TicketState::Unknown,
        Some(s) if s.category.is_terminal() => TicketState::Closed,
        Some(_) => TicketState::Open,
    }
}

// frob:ticket 01MAG8DEG4B1JG4752900JWZB5
/// Run [`pm040`] over the sorries of `graph`, judged against `ledger`.
///
/// # Errors
///
/// Never today; the signature matches the relay body contract.
pub fn evaluate(ledger: &Ledger, graph: &DesignGraph) -> Result<Vec<Finding>, String> {
    let r = rows(graph, &|t| lookup_in(ledger, t));
    let out = pm040(&r);
    tracing::info!(sorries = r.len(), findings = out.len(), "PM040 evaluated");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRAPH: &str = r#"{"entities":[{"anchor":"scenario/a.s","kind":"scenario","name":"S","plan":{"sorries":[{"ticket":"~OPEN","because":"x"},{"ticket":null,"because":"y"},{"ticket":"~DEAD"},{"ticket":"~GONE"},{"ticket":"~OPEN"}]}}],"obligations":[],"edges":[]}"#;

    fn state(t: &str) -> TicketState {
        match t {
            "~OPEN" => TicketState::Open,
            "~DEAD" => TicketState::Closed,
            _ => TicketState::Unknown,
        }
    }

    // frob:tests crates/frob-pm/src/eval/sorry.rs::pm040
    #[test]
    fn missing_is_unresolved_and_closed_or_unknown_error_and_open_is_silent() {
        let graph = DesignGraph::from_json(GRAPH).expect("graph");
        let found = pm040(&rows(&graph, &state));
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].severity, Severity::Unresolved);
        assert!(found[0].message.contains("frob ticket new"));
        assert_eq!(found[1].severity, Severity::Error);
        assert!(found[1].message.contains("closed"));
        assert_eq!(found[2].severity, Severity::Error);
        assert!(found[2].message.contains("not in the ledger"));
    }

    // frob:tests crates/frob-pm/src/eval/sorry.rs::group_by_ticket
    #[test]
    fn sorries_share_a_ticket_group_and_the_unnamed_group_is_last() {
        let graph = DesignGraph::from_json(GRAPH).expect("graph");
        let groups = group_by_ticket(&rows(&graph, &state));
        let names: Vec<_> = groups.iter().map(|g| g.ticket.as_deref()).collect();
        assert_eq!(names, [Some("~OPEN"), Some("~DEAD"), Some("~GONE"), None]);
        assert_eq!(groups[0].sorries.len(), 2);
    }
}
