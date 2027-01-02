//! Reads the `model` text of a GRL example into node rows, for gob-plan's example runner.
//!
//! gob-plan sits below `grimble-model`, so this crate (which has both) supplies the reader and
//! the grimble binary installs it at startup.

// frob:ticket 01M5FRCMBS9DHQ223JWGN6RNW7
use gob_plan::examples::{ModelArtifactRow, ModelFlowRow, ModelNodeRow, ScopedGrant};
use grimble_model::ast::{ClauseKind, EntityKind, Header, Item, LinkKind, May, Value};
use grimble_model::model::{Index, load_roots};
use grimble_model::text::canonical_level;

/// The path an example `model` text is read as.
const EXAMPLE_MODEL_PATH: &str = "example.grmb";
/// The version header and module line an example `model` without one is read under.
const MODEL_HEADER: &str = "grimble = \"2\";\nmodule example;";
/// The kind of a model node that declares none.
const DEFAULT_NODE_KIND: &str = "component";

/// True when the grant `m` is in force on `today` under the default profile, as the binder judges it:
/// an `until=` that is past or unreadable, or a `profile=` that excludes the profile, grants nothing.
// frob:ticket 01M8NH6S464BB5HKFBRFKEJJS6
fn grant_in_force(m: &May, today: gob_time::Day, profile: &str) -> bool {
    let window = m.until().is_none_or(|kv| match &kv.value.value {
        Value::Date(d) => d.parse::<gob_time::Day>().is_ok_and(|d| d >= today),
        _ => false,
    });
    let scoped = match m.profiles() {
        Some(names) => names.iter().any(|n| n == profile),
        None => !m.attrs.iter().any(|kv| kv.key.text == "profile"),
    };
    window && scoped
}

/// The text of an attribute value: a string without its quotes, any other scalar as written, none as empty.
// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
fn attr_text(value: Option<&Value>) -> String {
    match value {
        None => String::new(),
        Some(Value::Str(s)) => s.clone(),
        Some(v) => grimble_model::text::value_text(v),
    }
}

/// Pushes the node rows of `items`, namespaces joined with `.`.
fn model_items(items: &[Item], ns: &str, rows: &mut Vec<ModelNodeRow>) {
    let today = gob_time::Clock::today(&gob_time::SystemClock::pin());
    let profile = grimble_bind::caps::profile_of("", None);
    model_items_on(items, ns, (today, &profile), rows);
}

/// [`model_items`] judging grants on `today` under `profile`.
// frob:ticket 01MAN76VDAR02EM75NCR67PVHD
fn model_items_on(
    items: &[Item],
    ns: &str,
    (today, profile): (gob_time::Day, &str),
    rows: &mut Vec<ModelNodeRow>,
) {
    for item in items {
        match item {
            Item::Entity(e) if e.kind == EntityKind::Node && !e.extension => {
                let kind = e
                    .clauses
                    .iter()
                    .find_map(|c| match &c.kind {
                        ClauseKind::Kind(k) => Some(k.text.as_str()),
                        _ => None,
                    })
                    .unwrap_or(DEFAULT_NODE_KIND);
                let selectors = e
                    .clauses
                    .iter()
                    .filter_map(|c| match &c.kind {
                        ClauseKind::Owns(sel) => Some(sel.text.clone()),
                        _ => None,
                    })
                    .collect();
                let grants = e
                    .clauses
                    .iter()
                    .filter_map(|c| match &c.kind {
                        ClauseKind::May(m)
                            if m.at.is_none() && grant_in_force(m, today, profile) =>
                        {
                            Some(m.atom.name.clone())
                        }
                        _ => None,
                    })
                    .collect();
                let scoped_grants = e
                    .clauses
                    .iter()
                    .filter_map(|c| match &c.kind {
                        ClauseKind::May(m) if grant_in_force(m, today, profile) => {
                            m.at.as_ref().map(|at| ScopedGrant {
                                atom: m.atom.name.clone(),
                                at: at.text.clone(),
                            })
                        }
                        _ => None,
                    })
                    .collect();
                // Node-level `excuses` is gone (debt-forms.md 5); the row keeps the field, always empty.
                let excuses = Vec::new();
                let mut attrs: Vec<(String, String)> = Vec::new();
                for c in &e.clauses {
                    if let ClauseKind::Attr { key, value } = &c.kind {
                        let pair = (
                            key.text.clone(),
                            attr_text(value.as_ref().map(|v| &v.value)),
                        );
                        if !attrs.contains(&pair) {
                            attrs.push(pair);
                        }
                    }
                }
                rows.push(ModelNodeRow {
                    name: format!("{ns}{}", e.name.text),
                    kind: kind.to_owned(),
                    path: EXAMPLE_MODEL_PATH.to_owned(),
                    selectors,
                    grants,
                    scoped_grants,
                    attrs,
                    excuses,
                });
            }
            _ => {}
        }
    }
}

/// Reads an example's grmb `model` text (the version header is supplied unless the text has
/// one) into node rows.
///
/// # Errors
/// The first syntax diagnostic's message when the text does not parse.
pub fn read_example_model(text: &str) -> Result<Vec<ModelNodeRow>, String> {
    let full = if text.trim_start().starts_with("grimble") {
        text.to_owned()
    } else {
        format!("{MODEL_HEADER}\n{text}")
    };
    let file = grimble_model::parse_file(EXAMPLE_MODEL_PATH, full.as_bytes());
    if file.holes > 0 || !file.diags.is_empty() {
        let first = file
            .diags
            .first()
            .map_or("syntax error", |d| d.message.as_str());
        return Err(first.to_owned());
    }
    let mut rows = Vec::new();
    model_items(&file.items, "", &mut rows);
    Ok(rows)
}

/// The path the V-model reader loads an example `model` text under (a model root).
const VMODEL_ROOT_PATH: &str = "design/model.grmb";

/// The V-model rows of grmb `text`: each vmodel item (artifact, decision or test) with its canonical
/// level and the full names its `satisfies` links resolve to, in item order. The version header and
/// module line are supplied unless the text has a header.
///
/// # Errors
/// The first syntax diagnostic's message when the text does not parse.
// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
pub fn read_example_artifacts(text: &str) -> Result<Vec<ModelArtifactRow>, String> {
    let full = if text.trim_start().starts_with("grimble") {
        text.to_owned()
    } else {
        format!("{MODEL_HEADER}\n{text}")
    };
    let file = grimble_model::parse_file(VMODEL_ROOT_PATH, full.as_bytes());
    if file.holes > 0 || !file.diags.is_empty() {
        let first = file
            .diags
            .first()
            .map_or("syntax error", |d| d.message.as_str());
        return Err(first.to_owned());
    }
    let files = grimble_model::ModelFiles::new().with_file(VMODEL_ROOT_PATH, full.into_bytes());
    let mut rows = Vec::new();
    for root in load_roots(&files) {
        let idx = Index::build(&root);
        for rec in &idx.entities {
            if rec.entity.kind != EntityKind::Vmodel {
                continue;
            }
            let level = rec
                .entity
                .vmodel_level()
                .map(|l| canonical_level(&l.text).to_owned())
                .unwrap_or_default();
            let satisfies = rec
                .entity
                .clauses
                .iter()
                .filter_map(|c| match &c.kind {
                    ClauseKind::Link(l) if l.kind == LinkKind::Satisfies => {
                        idx.resolve(&rec.ctx, &l.target)
                    }
                    _ => None,
                })
                .map(|r| idx.entities[r.rec].full.clone())
                .collect();
            rows.push(ModelArtifactRow {
                name: rec.full.clone(),
                level,
                satisfies,
            });
        }
    }
    Ok(rows)
}

/// The flow rows of grmb `text`: each flow whose subject and object both resolve to nodes, as the
/// full names of the two nodes and the label it sends (or, with none, returns), in item order. The
/// version header and module line are supplied unless the text has a header.
///
/// # Errors
/// The first syntax diagnostic's message when the text does not parse.
// frob:ticket 01MADYTK8PXCMRECGB0WGDSH79
pub fn read_example_flows(text: &str) -> Result<Vec<ModelFlowRow>, String> {
    let full = if text.trim_start().starts_with("grimble") {
        text.to_owned()
    } else {
        format!("{MODEL_HEADER}\n{text}")
    };
    let file = grimble_model::parse_file(VMODEL_ROOT_PATH, full.as_bytes());
    if file.holes > 0 || !file.diags.is_empty() {
        let first = file
            .diags
            .first()
            .map_or("syntax error", |d| d.message.as_str());
        return Err(first.to_owned());
    }
    let files = grimble_model::ModelFiles::new().with_file(VMODEL_ROOT_PATH, full.into_bytes());
    let mut rows = Vec::new();
    for root in load_roots(&files) {
        let idx = Index::build(&root);
        for rec in &idx.entities {
            let Header::Flow { from, to, .. } = &rec.entity.header else {
                continue;
            };
            if rec.entity.kind != EntityKind::Flow {
                continue;
            }
            let node = |p| {
                idx.resolve(&rec.ctx, p)
                    .filter(|r| idx.kind(r.rec) == EntityKind::Node)
                    .map(|r| idx.entities[r.rec].full.clone())
            };
            let (Some(from), Some(to)) = (node(from), node(to)) else {
                continue;
            };
            let label = rec
                .entity
                .clauses
                .iter()
                .find_map(|c| match &c.kind {
                    ClauseKind::Sends(l) => Some(l.label.text.clone()),
                    _ => None,
                })
                .or_else(|| {
                    rec.entity.clauses.iter().find_map(|c| match &c.kind {
                        ClauseKind::Returns(l) => Some(l.label.text.clone()),
                        _ => None,
                    })
                })
                .unwrap_or_default();
            rows.push(ModelFlowRow { from, to, label });
        }
    }
    Ok(rows)
}
