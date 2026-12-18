//! The data and text of `grimble status --view plan` (work-truth.md section 9, slice W3): each
//! deliverable of `design/plan/` with its `delivers` probes compared to what the binary contains.
//! Read-only; the table goes to stdout and nothing fails.

// frob:ticket 01MA4K30RQS3DA18KHFX5Q859P

use std::collections::BTreeMap;
use std::fmt::Write as _;

use grimble_model::work_plan::WorkItem;
use schemars::JsonSchema;
use serde::Serialize;

/// Where the plan files live.
pub const PLAN_DIR: &str = "design/plan/";

/// The plan report (`status --view plan`).
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PlanData {
    /// One row per deliverable, in file then source order.
    pub items: Vec<PlanRow>,
    /// Deliverables per state word.
    pub by_state: BTreeMap<String, usize>,
}

/// One deliverable and its probes.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PlanRow {
    /// The item name.
    pub item: String,
    /// `built` (every probe found), `planned` (a probe absent), `unprobed` (nothing absent, a kind W4 probes) or `no-delivers`.
    pub state: String,
    /// `size` clause.
    pub size: Option<String>,
    /// `lane` clause.
    pub lane: Vec<String>,
    /// The ledger ticket, when written.
    pub ticket: Option<String>,
    /// `after` items that are not built yet.
    pub waiting_on: Vec<String>,
    /// Each `delivers` as `KIND NAME: found|absent|unprobed`.
    pub probes: Vec<String>,
    /// Stated `verified_by` obligations.
    pub obligations: usize,
}

/// `found`, `absent` or `unprobed` for one `delivers`; `exists` answers rules and keywords.
fn probe(kind: &str, name: &str, exists: &dyn Fn(&str, &str) -> Option<bool>) -> &'static str {
    match exists(kind, name) {
        Some(true) => "found",
        Some(false) => "absent",
        None => "unprobed",
    }
}

/// The report over `items`; `exists(kind, name)` is `None` for a kind W3 does not probe.
// frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
pub fn data(items: &[WorkItem], exists: &dyn Fn(&str, &str) -> Option<bool>) -> PlanData {
    let mut rows: Vec<PlanRow> = items
        .iter()
        .map(|it| {
            let probes: Vec<(String, &str)> = it
                .delivers
                .iter()
                .map(|(k, n)| (format!("{k} {n}"), probe(k, n, exists)))
                .collect();
            let state = if probes.is_empty() {
                "no-delivers"
            } else if probes.iter().any(|p| p.1 == "absent") {
                "planned"
            } else if probes.iter().any(|p| p.1 == "unprobed") {
                "unprobed"
            } else {
                "built"
            };
            PlanRow {
                item: it.name.clone(),
                state: state.to_owned(),
                size: it.size.clone(),
                lane: it.lane.clone(),
                ticket: it.ticket.clone(),
                waiting_on: it.after.clone(),
                probes: probes.iter().map(|(d, s)| format!("{d}: {s}")).collect(),
                obligations: it.evidence,
            }
        })
        .collect();
    let built: Vec<String> = rows
        .iter()
        .filter(|r| r.state == "built")
        .map(|r| r.item.clone())
        .collect();
    for r in &mut rows {
        r.waiting_on.retain(|a| !built.contains(a));
    }
    let mut by_state = BTreeMap::new();
    for r in &rows {
        *by_state.entry(r.state.clone()).or_insert(0) += 1;
    }
    PlanData {
        items: rows,
        by_state,
    }
}

/// The table: one line per item, then the totals.
pub fn render(d: &PlanData) -> Vec<String> {
    let mut out = Vec::new();
    for r in &d.items {
        let mut line = format!("{}: {}", r.item, r.state);
        if let Some(s) = &r.size {
            let _ = write!(line, " size {s}");
        }
        if !r.lane.is_empty() {
            let _ = write!(line, " lane {}", r.lane.join(", "));
        }
        if let Some(t) = &r.ticket {
            let _ = write!(line, " ticket {t}");
        }
        if !r.waiting_on.is_empty() {
            let _ = write!(line, " after {} (not built)", r.waiting_on.join(", "));
        }
        if !r.probes.is_empty() {
            let _ = write!(line, " [{}]", r.probes.join("; "));
        }
        out.push(line);
    }
    let totals: Vec<String> = d.by_state.iter().map(|(k, v)| format!("{v} {k}")).collect();
    out.push(format!(
        "{} deliverables: {}",
        d.items.len(),
        if totals.is_empty() {
            "none".to_owned()
        } else {
            totals.join(", ")
        }
    ));
    out
}

/// What the binary contains: rules by id, keywords by word; other kinds wait for slice W4.
pub fn binary_has(kind: &str, name: &str) -> Option<bool> {
    match kind {
        "rule" => Some(grimble_check::knows_rule(name)),
        "keyword" => Some(grimble_model::keywords::is_keyword(name)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, after: &[&str], delivers: &[(&str, &str)]) -> WorkItem {
        WorkItem {
            name: name.to_owned(),
            after: after.iter().map(|s| (*s).to_owned()).collect(),
            delivers: delivers
                .iter()
                .map(|(k, n)| ((*k).to_owned(), (*n).to_owned()))
                .collect(),
            ..WorkItem::default()
        }
    }

    // frob:tests crates/grimble/src/plan_view.rs::data
    // frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
    #[test]
    fn states_follow_the_probes_and_waiting_drops_built_items() {
        let items = [
            item("a", &[], &[("rule", "HAVE")]),
            item("b", &["a"], &[("rule", "HAVE"), ("rule", "GONE")]),
            item("c", &["a", "b"], &[("verb", "x")]),
            item("d", &[], &[]),
        ];
        let exists = |k: &str, n: &str| (k == "rule").then_some(n == "HAVE");
        let d = data(&items, &exists);
        let st: Vec<&str> = d.items.iter().map(|r| r.state.as_str()).collect();
        assert_eq!(st, ["built", "planned", "unprobed", "no-delivers"]);
        assert!(d.items[1].waiting_on.is_empty());
        assert_eq!(d.items[2].waiting_on, ["b"]);
        assert!(
            render(&d)
                .last()
                .is_some_and(|l| l.starts_with("4 deliverables"))
        );
    }

    // frob:tests crates/grimble/src/plan_view.rs::binary_has
    // frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
    #[test]
    fn the_binary_probes_rules_and_keywords_only() {
        assert_eq!(binary_has("rule", "FLOW006"), Some(true));
        assert_eq!(binary_has("rule", "FLOW999"), Some(false));
        assert_eq!(binary_has("keyword", "surface"), Some(true));
        assert_eq!(binary_has("verb", "frob stale"), None);
    }
}
