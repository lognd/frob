//! `frob doctor --sorries`: every written `sorry` of the grimble model, grouped by the ticket it names.

// frob:ticket 01MAG8DHT9ZE1EHPTPTM0SRKEH

use frob_ledger::Ledger;
use frob_ledger::design::DesignGraph;
use frob_pm::eval::sorry::{TicketGroup, TicketState, group_by_ticket, lookup_in, rows};
use schemars::JsonSchema;
use serde::Serialize;

/// One sorry of a group.
#[derive(Debug, Serialize, JsonSchema)]
pub struct SorryItem {
    /// The anchor of the entity carrying the sorry.
    pub anchor: String,
    /// Its `because=`, when written.
    pub because: Option<String>,
}

/// The sorries naming one ticket (or none).
#[derive(Debug, Serialize, JsonSchema)]
pub struct SorryTicketRow {
    /// The `ticket=` as written; null for the sorries that name none.
    pub ticket: Option<String>,
    /// `open`, `closed`, `unknown` or `unnamed`.
    pub state: String,
    /// The sorries, in graph order.
    pub sorries: Vec<SorryItem>,
}

/// The `sorries` section of `doctor --sorries`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct SorriesReport {
    /// Every written sorry.
    pub total: usize,
    /// One row per ticket; the unnamed group is last.
    pub tickets: Vec<SorryTicketRow>,
    /// Why the section is empty when it could not be read, with the fix.
    pub error: Option<String>,
}

fn word(s: TicketState) -> &'static str {
    match s {
        TicketState::Unnamed => "unnamed",
        TicketState::Unknown => "unknown",
        TicketState::Open => "open",
        TicketState::Closed => "closed",
    }
}

// frob:ticket 01MAG8DHT9ZE1EHPTPTM0SRKEH
fn row_of(g: TicketGroup) -> SorryTicketRow {
    SorryTicketRow {
        ticket: g.ticket,
        state: word(g.state).to_owned(),
        sorries: g
            .sorries
            .into_iter()
            .map(|(anchor, because)| SorryItem { anchor, because })
            .collect(),
    }
}

// frob:ticket 01MAG8DHT9ZE1EHPTPTM0SRKEH
/// The report for `graph`, tickets judged in `ledger` (every named ticket reads `unknown` without one).
pub fn report(graph: &DesignGraph, ledger: Option<&Ledger>) -> SorriesReport {
    let lookup = |t: &str| ledger.map_or(TicketState::Unknown, |l| lookup_in(l, t));
    let all = rows(graph, &lookup);
    SorriesReport {
        total: all.len(),
        tickets: group_by_ticket(&all).into_iter().map(row_of).collect(),
        error: None,
    }
}

// frob:ticket 01MAG8DHT9ZE1EHPTPTM0SRKEH
/// The report when the graph could not be read: nothing listed, the reason and how to retry.
pub fn unavailable(why: &str) -> SorriesReport {
    SorriesReport {
        total: 0,
        tickets: Vec::new(),
        error: Some(format!(
            "{why}; install grimble beside frob, then run `frob doctor --sorries` again"
        )),
    }
}

// frob:ticket 01MAG8DHT9ZE1EHPTPTM0SRKEH
/// The text rows of the section.
pub fn rows_of(r: &SorriesReport) -> Vec<Vec<String>> {
    if let Some(e) = &r.error {
        return vec![vec!["error".to_owned(), e.clone()]];
    }
    let mut out = Vec::new();
    for t in &r.tickets {
        let head = t.ticket.clone().unwrap_or_else(|| {
            "(no ticket; add ticket=\"~XXXXXXX\" naming an open work ticket)".to_owned()
        });
        out.push(vec![
            head,
            t.state.clone(),
            format!("{} sorries", t.sorries.len()),
        ]);
        out.extend(t.sorries.iter().map(|s| {
            vec![
                String::new(),
                s.anchor.clone(),
                s.because.clone().unwrap_or_default(),
            ]
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/doctor_sorries.rs::report
    #[test]
    fn sorries_are_grouped_by_ticket_with_the_unnamed_group_last() {
        let graph = DesignGraph::from_json(
            r#"{"entities":[{"anchor":"scenario/a.s","kind":"scenario","name":"S","plan":{"sorries":[{"ticket":null},{"ticket":"~T","because":"b"},{"ticket":"~T"}]}}],"obligations":[],"edges":[]}"#,
        )
        .expect("graph");
        let r = report(&graph, None);
        assert_eq!(r.total, 3);
        assert_eq!(r.tickets[0].ticket.as_deref(), Some("~T"));
        assert_eq!(r.tickets[0].sorries.len(), 2);
        assert_eq!(r.tickets[1].state, "unnamed");
        assert!(rows_of(&r)[2][0].is_empty());
    }
}
