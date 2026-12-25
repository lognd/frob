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

    // frob:tests crates/frob/src/doctor_sorries.rs::word
    #[test]
    fn every_ticket_state_has_its_own_word() {
        assert_eq!(word(TicketState::Unnamed), "unnamed");
        assert_eq!(word(TicketState::Unknown), "unknown");
        assert_eq!(word(TicketState::Open), "open");
        assert_eq!(word(TicketState::Closed), "closed");
    }

    // frob:tests crates/frob/src/doctor_sorries.rs::row_of
    #[test]
    fn a_group_becomes_a_row_keeping_ticket_state_and_sorries() {
        let g = TicketGroup {
            ticket: Some("~T".to_owned()),
            state: TicketState::Open,
            sorries: vec![
                ("a.s".to_owned(), Some("why".to_owned())),
                ("b.s".to_owned(), None),
            ],
        };
        let r = row_of(g);
        assert_eq!(
            (r.ticket.as_deref(), r.state.as_str()),
            (Some("~T"), "open")
        );
        assert_eq!(r.sorries.len(), 2);
        assert_eq!(r.sorries[0].anchor, "a.s");
        assert_eq!(r.sorries[0].because.as_deref(), Some("why"));
        assert_eq!(r.sorries[1].because, None);
    }

    // frob:tests crates/frob/src/doctor_sorries.rs::unavailable
    #[test]
    fn an_unreadable_graph_lists_nothing_and_says_how_to_retry() {
        let r = unavailable("no grimble");
        assert_eq!(r.total, 0);
        assert!(r.tickets.is_empty());
        let e = r.error.expect("error");
        assert!(e.starts_with("no grimble;"), "{e}");
        assert!(e.contains("frob doctor --sorries"), "{e}");
    }

    // frob:tests crates/frob/src/doctor_sorries.rs::rows_of
    #[test]
    fn the_text_rows_show_the_error_alone() {
        let err = rows_of(&unavailable("boom"));
        assert_eq!(err.len(), 1);
        assert_eq!(err[0][0], "error");
        assert!(err[0][1].starts_with("boom"));
    }

    // frob:tests crates/frob/src/doctor_sorries.rs::rows_of
    #[test]
    fn the_text_rows_show_a_head_row_then_each_sorry() {
        let r = SorriesReport {
            total: 2,
            tickets: vec![SorryTicketRow {
                ticket: None,
                state: "unnamed".to_owned(),
                sorries: vec![
                    SorryItem {
                        anchor: "x.s".to_owned(),
                        because: Some("b".to_owned()),
                    },
                    SorryItem {
                        anchor: "y.s".to_owned(),
                        because: None,
                    },
                ],
            }],
            error: None,
        };
        let rows = rows_of(&r);
        assert_eq!(rows.len(), 3);
        assert!(rows[0][0].contains("add ticket="), "{:?}", rows[0]);
        assert_eq!(
            (rows[0][1].as_str(), rows[0][2].as_str()),
            ("unnamed", "2 sorries")
        );
        assert_eq!(rows[1], ["", "x.s", "b"]);
        assert_eq!(rows[2], ["", "y.s", ""]);
    }
}
