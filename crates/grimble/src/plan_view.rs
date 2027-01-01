//! The data and text of `grimble status --view plan` (work-truth.md section 9, slice W3): each
//! deliverable of `design/plan/` with its `delivers` probes compared to what the binary contains.
//! Read-only; the table goes to stdout and nothing fails.

// frob:ticket 01MA4K30RQS3DA18KHFX5Q859P

use std::collections::BTreeMap;
use std::path::Path;

use gob_cli::CliError;
use grimble_check::config::GrimbleTable;
use grimble_model::work_plan::WorkItem;
use schemars::JsonSchema;
use serde::Serialize;

/// Where the plan files live.
pub use grimble_model::work_plan::PLAN_DIR;

/// The plan report (`status --view plan`).
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PlanData {
    /// One row per deliverable, in file then source order.
    pub items: Vec<PlanRow>,
    /// Deliverables per state word.
    pub by_state: BTreeMap<String, usize>,
    /// Advisory findings of the plan itself (WORK003); they never fail the view.
    pub advisories: Vec<String>,
}

/// One deliverable and its probes.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PlanRow {
    /// The item name.
    pub item: String,
    /// `built` (every probe found), `planned` (a probe absent), `unprobed` (nothing absent, a probe the binary cannot answer) or `no-delivers`.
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

/// The deliverables of every plan file under `design/plan/` at `root`, in file then source order.
///
/// # Errors
/// The tree could not be walked or `grimble.toml` is invalid.
// frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
pub fn load_items(root: &Path) -> Result<Vec<WorkItem>, CliError> {
    let entries = grimble_check::walk_repo(root).map_err(crate::workspace::check_error)?;
    let table = GrimbleTable::load(root).map_err(|e| crate::workspace::config_refusal(&e))?;
    let content = gob_walk::ContentSource::locate(root);
    let files = content
        .with_reader(|r| grimble_check::read_models(root, &entries, &table, &mut |p| r.read(p)));
    Ok(grimble_model::work_plan::work_items(&files, PLAN_DIR))
}

/// The report over `items`; `exists(kind, name)` is `None` for a probe the binary cannot answer.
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
    let advisories = delivers_nothing(items);
    PlanData {
        items: rows,
        by_state,
        advisories,
    }
}

/// WORK003 delivers-nothing (advisory): a `component_design` deliverable with no `delivers` and no
/// `verified_by` is a plan nobody can check (work-truth.md 3.3). Advisory only: the check rules are
/// all Error, so the finding stays in this view until the family has an advisory tier.
// frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
fn delivers_nothing(items: &[WorkItem]) -> Vec<String> {
    items
        .iter()
        .filter(|it| it.level == "component_design" && it.delivers.is_empty() && it.evidence == 0)
        .map(|it| {
            format!(
                "WORK003 delivers-nothing: {} has no `delivers` and no `verified_by`",
                it.name
            )
        })
        .collect()
}

/// One item's line: its state, then each set field.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn row_line(r: &PlanRow) -> String {
    let joined = |label: &str, items: &[String], sep: &str, tail: &str| {
        (!items.is_empty()).then(|| format!(" {label}{}{tail}", items.join(sep)))
    };
    let parts = [
        r.size.as_ref().map(|s| format!(" size {s}")),
        joined("lane ", &r.lane, ", ", ""),
        r.ticket.as_ref().map(|t| format!(" ticket {t}")),
        joined("after ", &r.waiting_on, ", ", " (not built)"),
        joined("[", &r.probes, "; ", "]"),
    ];
    let tail: String = parts.into_iter().flatten().collect();
    format!("{}: {}{tail}", r.item, r.state)
}

/// The table: one line per item, then the totals.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub fn render(d: &PlanData) -> Vec<String> {
    let mut out: Vec<String> = d.items.iter().map(row_line).collect();
    let totals: Vec<String> = d.by_state.iter().map(|(k, v)| format!("{v} {k}")).collect();
    out.extend(d.advisories.iter().cloned());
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

/// One markdown cell: `|` escaped, empty as a dash, so the row keeps its column count.
// frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
fn cell(text: &str) -> String {
    if text.is_empty() {
        "-".to_owned()
    } else {
        text.replace('|', "\\|")
    }
}

/// One item as a markdown table row (work-truth.md 2.3 columns).
// frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
fn table_row(r: &PlanRow) -> String {
    let cells = [
        cell(&r.item),
        cell(&r.state),
        cell(&r.lane.join(", ")),
        cell(r.size.as_deref().unwrap_or("")),
        cell(&r.waiting_on.join(", ")),
        cell(r.ticket.as_deref().unwrap_or("")),
        r.obligations.to_string(),
    ];
    format!("| {} |", cells.join(" | "))
}

/// The slice table as markdown: a header, one row per item, in source order. The state column is
/// derived from the probes, so no author writes "built" by hand (work-truth.md 2.3).
// frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
pub fn markdown(d: &PlanData) -> Vec<String> {
    let mut out = vec![
        "| Item | State | Lane | Size | Needs | Ticket | Obligations |".to_owned(),
        "|---|---|---|---|---|---|---|".to_owned(),
    ];
    out.extend(d.items.iter().map(table_row));
    out
}

/// What the binary contains: rules by id, keywords by word, productions by parsing their fixture,
/// `grimble` verbs by the command tree and config keys by the registered tables. `None` is "this
/// binary cannot say" (a `frob` verb, a table of a product it does not link, a pack).
pub fn binary_has(kind: &str, name: &str) -> Option<bool> {
    match kind {
        "rule" => Some(grimble_check::knows_rule(name)),
        "keyword" => Some(grimble_model::keywords::is_keyword(name)),
        "production" => grimble_model::work_plan::production_built(name),
        "verb" => verb_exists(&crate::cli(), name),
        "config_key" => config_key_exists(name),
        _ => None,
    }
}

/// `grimble VERB PATH` (the `grimble` word is optional): `None` for another product's verb.
// frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
fn verb_exists(cli: &gob_cli::Cli, name: &str) -> Option<bool> {
    let path = match name.split_once(' ') {
        Some(("grimble", rest)) => rest,
        Some(("frob" | "crunk", _)) => return None,
        _ => name,
    };
    let table = cli.verb_flags();
    let group = format!("{path} ");
    Some(table.contains_key(path) || table.keys().any(|k| k.starts_with(&group)))
}

/// `TABLE.KEY` (`grimble.accept_max_days`): found when a linked table has the key, absent when the
/// table is linked and lacks it, `None` when no linked table has that name.
// frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
fn config_key_exists(name: &str) -> Option<bool> {
    let (table, key) = name.rsplit_once('.')?;
    let mut linked = false;
    for t in gob_config::all_tables().filter(|t| t.table == table) {
        linked = true;
        if t.fields.iter().any(|f| f.key == key) {
            return Some(true);
        }
    }
    linked.then_some(false)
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
    fn the_binary_probes_rules_keywords_productions_verbs_and_config_keys() {
        assert_eq!(binary_has("rule", "FLOW006"), Some(true));
        assert_eq!(binary_has("rule", "FLOW999"), Some(false));
        assert_eq!(binary_has("keyword", "surface"), Some(true));
        assert_eq!(binary_has("verb", "frob stale"), None);
        assert_eq!(binary_has("verb", "grimble status"), Some(true));
        assert_eq!(binary_has("verb", "status"), Some(true));
        assert_eq!(binary_has("verb", "grimble nonesuch"), Some(false));
        assert_eq!(binary_has("production", "survives"), Some(true));
        assert_eq!(binary_has("production", "nonesuch"), None);
        assert_eq!(
            binary_has("config_key", "grimble.accept_max_days"),
            Some(true)
        );
        assert_eq!(binary_has("config_key", "grimble.nonesuch"), Some(false));
        assert_eq!(binary_has("config_key", "nonesuch.key"), None);
        assert_eq!(binary_has("pack", "x"), None);
    }

    // frob:tests crates/grimble/src/plan_view.rs::delivers_nothing
    // frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
    #[test]
    fn a_slice_that_delivers_and_proves_nothing_is_advised() {
        let mut bare = item("bare", &[], &[]);
        bare.level = "component_design".to_owned();
        let mut proved = item("proved", &[], &[]);
        proved.level = "component_design".to_owned();
        proved.evidence = 1;
        let need = item("need", &[], &[]);
        let mut full = item("full", &[], &[("rule", "X")]);
        full.level = "component_design".to_owned();
        let d = data(&[bare, proved, need, full], &|_, _| Some(true));
        assert_eq!(d.advisories.len(), 1, "{:?}", d.advisories);
        assert!(d.advisories[0].starts_with("WORK003") && d.advisories[0].contains("bare"));
        assert!(render(&d).iter().any(|l| l.starts_with("WORK003")));
    }

    // frob:tests crates/grimble/src/plan_view.rs::markdown
    // frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
    #[test]
    fn the_markdown_table_has_a_header_and_one_row_per_item() {
        let d = data(&[item("a", &[], &[("rule", "HAVE")])], &|_, _| Some(true));
        let md = markdown(&d);
        assert_eq!(md.len(), 3, "{md:?}");
        assert_eq!(md[2], "| a | built | - | - | - | - | 0 |");
    }

    // frob:tests crates/grimble/src/plan_view.rs::cell
    // frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
    #[test]
    fn a_cell_escapes_the_pipe_and_dashes_an_empty_value() {
        assert_eq!(
            (cell("a|b"), cell("")),
            ("a\\|b".to_owned(), "-".to_owned())
        );
    }
}
