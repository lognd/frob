//! The side tables an example supplies: `diff`, `lease` and `config` inputs as typed rows.
//!
//! `config` text is read as the small TOML subset the corpus writes: `[table]` and `[[array]]`
//! headers and `key = value` lines with string, integer, boolean or string-array values.

// frob:ticket 01M4XJMM949EHC6X13TYJPYE5V
use crate::catalog::{Column, FieldType};
use crate::exec::Scalar;
use crate::exec::relations::{CELLS, SideData, SideTable};
use crate::plan::{Op, Plan};
use gob_ir::Model;
use gob_text::SourceText;

use super::cells::cell_table;
use super::model_reader::{read_artifacts, read_flows, read_model};
use super::paths::{attr_paths, flow_paths};
use super::runner::RunError;

/// The status column value of every example `diff` path.
const EXAMPLE_STATUS: &str = "modified";
/// The ticket an example `lease` is held for.
const EXAMPLE_TICKET: (&str, &str) = ("01EXAMPLE", "~EXAMPLE");

fn col(name: &str, ty: FieldType) -> Column {
    Column {
        name: name.to_owned(),
        ty,
    }
}

fn s(v: &str) -> Scalar {
    Scalar::Str(v.to_owned())
}

/// What an example wrote besides its files.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct SideInputs {
    /// The `config` TOML text.
    pub(crate) config: Option<String>,
    /// The `diff` paths, when the example has a `diff` input.
    pub(crate) diff: Option<Vec<String>>,
    /// The `lease` globs, when the example has a `lease` input.
    pub(crate) lease: Option<Vec<String>>,
    /// The `model` text (grmb), read into `model.nodes` and `model.selectors`.
    pub(crate) model: Option<String>,
}

/// One parsed config value.
fn value(raw: &str) -> Option<Scalar> {
    let raw = raw.trim();
    if let Some(inner) = raw.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        return Some(s(inner));
    }
    match raw {
        "true" => Some(Scalar::Bool(true)),
        "false" => Some(Scalar::Bool(false)),
        _ => raw.parse().ok().map(Scalar::Int),
    }
}

fn ty_of(v: &Scalar) -> FieldType {
    match v {
        Scalar::Str(_) => FieldType::Str,
        Scalar::Int(_) => FieldType::Int,
        Scalar::Bool(_) => FieldType::Bool,
    }
}

/// The `model.nodes`, `model.selectors` and `model.attrs` tables of an example's grmb `model` text.
///
/// # Errors
/// [`RunError::Model`] when the installed reader refuses the text.
// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
fn model_tables(text: &str) -> Result<[(&'static str, SideTable); 3], RunError> {
    let rows = read_model(text)
        .map_err(|e| RunError::Model(format!("the example `model` does not parse: {e}")))?;
    let mut nodes = Vec::new();
    let mut selectors = Vec::new();
    let mut attrs = Vec::new();
    for row in &rows {
        nodes.push(vec![s(&row.name), s(&row.kind), s(&row.path)]);
        selectors.extend(row.selectors.iter().map(|sel| vec![s(&row.name), s(sel)]));
        attrs.extend(
            row.attrs
                .iter()
                .map(|(k, v)| vec![s(&row.name), s(k), s(v)]),
        );
    }
    tracing::debug!(
        nodes = nodes.len(),
        selectors = selectors.len(),
        "example model read"
    );
    let node_cols = vec![
        col("name", FieldType::Str),
        col("kind", FieldType::Str),
        col("path", FieldType::Str),
    ];
    let sel_cols = vec![col("node", FieldType::Str), col("selector", FieldType::Str)];
    let attr_cols = vec![
        col("node", FieldType::Str),
        col("key", FieldType::Str),
        col("value", FieldType::Str),
    ];
    Ok([
        ("model.attrs", SideTable::new(attr_cols, attrs)),
        ("model.nodes", SideTable::new(node_cols, nodes)),
        ("model.selectors", SideTable::new(sel_cols, selectors)),
    ])
}

/// The level of an `artifact` the `model.requirements` table lists.
const REQUIREMENT_LEVEL: &str = "requirements";

/// The `model.artifacts`, `model.requirements` and `model.traces` tables of an example's grmb `model`
/// text: every artifact as (name, level), the requirement-level ones as (name, empty text), and each
/// resolving `satisfies` link of any V-model item as (from, to).
///
/// # Errors
/// [`RunError::Model`] when the installed reader refuses the text.
// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
fn vmodel_tables(text: &str) -> Result<[(&'static str, SideTable); 3], RunError> {
    let rows = read_artifacts(text)
        .map_err(|e| RunError::Model(format!("the example `model` does not parse: {e}")))?;
    let artifacts: Vec<Vec<Scalar>> = rows
        .iter()
        .filter(|r| !r.level.is_empty())
        .map(|r| vec![s(&r.name), s(&r.level)])
        .collect();
    let requirements: Vec<Vec<Scalar>> = rows
        .iter()
        .filter(|r| r.level == REQUIREMENT_LEVEL)
        .map(|r| vec![s(&r.name), s("")])
        .collect();
    let traces: Vec<Vec<Scalar>> = rows
        .iter()
        .flat_map(|r| r.satisfies.iter().map(|t| vec![s(&r.name), s(t)]))
        .collect();
    tracing::debug!(
        artifacts = artifacts.len(),
        traces = traces.len(),
        "example vmodel read"
    );
    Ok([
        (
            "model.artifacts",
            SideTable::new(
                vec![col("path", FieldType::Str), col("kind", FieldType::Str)],
                artifacts,
            ),
        ),
        (
            "model.requirements",
            SideTable::new(
                vec![col("id", FieldType::Str), col("text", FieldType::Str)],
                requirements,
            ),
        ),
        (
            "model.traces",
            SideTable::new(
                vec![col("from", FieldType::Str), col("to", FieldType::Str)],
                traces,
            ),
        ),
    ])
}

/// The `model.flows`, `model.flow_paths` and `model.attr_paths` tables of an example's grmb `model` text: each declared
/// flow between two nodes as (from, to, label), and every ordered pair of distinct nodes joined by
/// a chain of one or more flows as (from, to).
///
/// # Errors
/// [`RunError::Model`] when the installed reader refuses the text.
// frob:ticket 01MADYTK8PXCMRECGB0WGDSH79
// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
fn flow_tables(text: &str) -> Result<[(&'static str, SideTable); 3], RunError> {
    let rows = read_flows(text)
        .map_err(|e| RunError::Model(format!("the example `model` does not parse: {e}")))?;
    tracing::debug!(flows = rows.len(), "example flows read");
    let cols = vec![
        col("from", FieldType::Str),
        col("to", FieldType::Str),
        col("label", FieldType::Str),
    ];
    let data = rows
        .iter()
        .map(|r| vec![s(&r.from), s(&r.to), s(&r.label)])
        .collect();
    let ends: Vec<(&str, &str)> = rows
        .iter()
        .map(|r| (r.from.as_str(), r.to.as_str()))
        .collect();
    let closure = flow_paths(&ends);
    let paths = closure.iter().map(|(a, b)| vec![s(a), s(b)]).collect();
    let path_cols = vec![col("from", FieldType::Str), col("to", FieldType::Str)];
    let nodes = read_model(text)
        .map_err(|e| RunError::Model(format!("the example `model` does not parse: {e}")))?;
    let attrs: Vec<(&str, &str, &str)> = nodes
        .iter()
        .flat_map(|r| {
            r.attrs
                .iter()
                .map(|(k, v)| (r.name.as_str(), k.as_str(), v.as_str()))
        })
        .collect();
    let attr_rows = attr_paths(&closure, &attrs)
        .into_iter()
        .map(|(k, a, b, x, y)| vec![s(&k), s(&a), s(&b), Scalar::Int(x), Scalar::Int(y)])
        .collect();
    let attr_cols = vec![
        col("key", FieldType::Str),
        col("from", FieldType::Str),
        col("to", FieldType::Str),
        col("from_number", FieldType::Int),
        col("to_number", FieldType::Int),
    ];
    Ok([
        ("model.attr_paths", SideTable::new(attr_cols, attr_rows)),
        ("model.flows", SideTable::new(cols, data)),
        ("model.flow_paths", SideTable::new(path_cols, paths)),
    ])
}

/// A config table under construction: its rows as `(key, value)` pairs.
type Rows = Vec<Vec<(String, Scalar)>>;

/// Reads the config subset into `config.<path>` tables: an array of strings is a one-column
/// (`value`) table, an `[[array]]` header starts a row of keyed columns.
fn config_tables(text: &str) -> Result<Vec<(String, SideTable)>, RunError> {
    let bad = |line: &str| RunError::Model(format!("unsupported config line `{line}`"));
    let mut out: Vec<(String, Rows)> = Vec::new();
    let mut section = String::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if line.starts_with('#') {
            continue;
        }
        if let Some(h) = line.strip_prefix("[[").and_then(|l| l.strip_suffix("]]")) {
            h.trim().clone_into(&mut section);
            let name = format!("config.{section}");
            match out.iter_mut().find(|(n, _)| *n == name) {
                Some((_, rows)) => rows.push(Vec::new()),
                None => out.push((name, vec![Vec::new()])),
            }
        } else if let Some(h) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            h.trim().clone_into(&mut section);
        } else {
            let (key, raw) = line.split_once('=').ok_or_else(|| bad(line))?;
            let key = key.trim();
            if let Some(items) = raw
                .trim()
                .strip_prefix('[')
                .and_then(|r| r.strip_suffix(']'))
            {
                let rows = items
                    .split(',')
                    .filter(|i| !i.trim().is_empty())
                    .map(|i| value(i).map(|v| vec![("value".to_owned(), v)]))
                    .collect::<Option<Rows>>()
                    .ok_or_else(|| bad(line))?;
                let path = if section.is_empty() {
                    key.to_owned()
                } else {
                    format!("{section}.{key}")
                };
                out.push((format!("config.{path}"), rows));
            } else {
                let v = value(raw).ok_or_else(|| bad(line))?;
                let name = format!("config.{section}");
                match out.iter_mut().find(|(n, _)| *n == name) {
                    Some((_, rows)) if !rows.is_empty() => {
                        rows.last_mut()
                            .expect("non-empty")
                            .push((key.to_owned(), v));
                    }
                    Some((_, rows)) => rows.push(vec![(key.to_owned(), v)]),
                    None => out.push((name, vec![vec![(key.to_owned(), v)]])),
                }
            }
        }
    }
    Ok(out
        .into_iter()
        .map(|(name, rows)| {
            let mut columns: Vec<Column> = Vec::new();
            for (k, v) in rows.iter().flatten() {
                if !columns.iter().any(|c| c.name == *k) {
                    columns.push(col(k, ty_of(v)));
                }
            }
            let cells = rows
                .iter()
                .map(|r| {
                    columns
                        .iter()
                        .map(|c| {
                            r.iter()
                                .find(|(k, _)| *k == c.name)
                                .map_or_else(|| s(""), |(_, v)| v.clone())
                        })
                        .collect()
                })
                .collect();
            (name, SideTable::new(columns, cells))
        })
        .collect())
}

/// The `config.` tables the plan names, so a table the example never wrote can be empty.
fn named_config_tables(plan: &Plan) -> Vec<(String, bool)> {
    let p = plan.parts();
    p.ops
        .iter()
        .filter_map(|op| match op {
            Op::FindSide { table, .. } => Some((*table, false)),
            Op::MatchGlobSet { table, .. } | Op::InSide { table, .. } => Some((*table, true)),
            _ => None,
        })
        .map(|(t, glob)| (p.strings[t as usize].clone(), glob))
        .filter(|(n, _)| n.starts_with("config."))
        .collect()
}

/// Builds the side tables of one example for `plan`; a `config.` table the plan names but the
/// example does not write is supplied empty (the config default).
///
/// # Errors
/// [`RunError::Model`] when the config text or a table is not accepted.
// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
pub(crate) fn side_data(plan: &Plan, inputs: &SideInputs) -> Result<SideData, RunError> {
    let refuse = |e: crate::exec::relations::SideError| RunError::Model(e.to_string());
    let mut side = SideData::new();
    if let Some(paths) = &inputs.diff {
        let rows = paths
            .iter()
            .map(|p| vec![s(p), s(EXAMPLE_STATUS)])
            .collect();
        let cols = vec![col("path", FieldType::Str), col("status", FieldType::Str)];
        side.insert("diff.changed", SideTable::new(cols, rows))
            .map_err(refuse)?;
    }
    if let Some(globs) = &inputs.lease {
        let rows = globs.iter().map(|g| vec![s(g)]).collect();
        side.insert(
            "lease.globs",
            SideTable::new(vec![col("glob", FieldType::Str)], rows),
        )
        .map_err(refuse)?;
        let cols = vec![col("id", FieldType::Str), col("handle", FieldType::Str)];
        let row = vec![s(EXAMPLE_TICKET.0), s(EXAMPLE_TICKET.1)];
        side.insert("lease.ticket", SideTable::new(cols, vec![row]))
            .map_err(refuse)?;
    }
    if let Some(text) = inputs.model.as_ref().filter(|_| reads_grl_pack(plan)) {
        // A lint rule over `model.grl_*` takes the `model` input as GRL pack text, not as grmb.
        let parsed = crate::grl::parse(gob_text::FileInterner::new().intern("example.grl"), text);
        // A `"""` block cannot nest, so a pack inside an example cannot carry its own `explain`; that one error is allowed.
        let bad: Vec<_> = parsed
            .errors
            .iter()
            .filter(|e| !matches!(e.kind, crate::grl::ParseErrorKind::MissingExplain(_)))
            .collect();
        if !bad.is_empty() {
            return Err(RunError::Model(format!(
                "the example `model` is not GRL: {bad:?}"
            )));
        }
        crate::lintpack::fill(&mut side, text, &parsed.file).map_err(refuse)?;
    } else if let Some(text) = &inputs.model {
        for (name, t) in model_tables(text)? {
            side.insert(name, t).map_err(refuse)?;
        }
        for (name, t) in vmodel_tables(text)? {
            side.insert(name, t).map_err(refuse)?;
        }
        for (name, t) in flow_tables(text)? {
            side.insert(name, t).map_err(refuse)?;
        }
    }
    let mut written = Vec::new();
    if let Some(text) = &inputs.config {
        for (name, t) in config_tables(text)? {
            written.push(name.clone());
            side.insert(&name, t).map_err(refuse)?;
        }
    }
    for (name, glob) in named_config_tables(plan) {
        if !written.contains(&name) {
            let cols = if glob {
                vec![col("value", FieldType::Str)]
            } else {
                Vec::new()
            };
            side.insert(&name, SideTable::new(cols, Vec::new()))
                .map_err(refuse)?;
            written.push(name);
        }
    }
    tracing::debug!(tables = written.len(), "example side data built");
    Ok(side)
}

/// Whether `plan` reads the lint relations `model.grl_*` (slice S16).
// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
fn reads_grl_pack(plan: &Plan) -> bool {
    plan.parts()
        .strings
        .iter()
        .any(|w| w.starts_with("model.grl_"))
}

/// Whether `plan` ranges over the `cell` kind.
fn uses_cells(plan: &Plan) -> bool {
    plan.parts().strings.iter().any(|w| w == "cell")
}

/// Supplies `engine.cells` to `side` when `plan` uses the `cell` kind and the example has a
/// `model`: the cells of the example's code (`path`, `lang`) under that model.
///
/// frob:ticket 01M5ETB7SWJPH7EVK97WHEVEHY
///
/// # Errors
/// [`RunError::Model`] when the model text is refused or the table does not fit.
pub(crate) fn add_cells(
    side: &mut SideData,
    plan: &Plan,
    inputs: &SideInputs,
    code: (&Model, &SourceText, (Option<&str>, &str)),
) -> Result<(), RunError> {
    let (Some(text), true) = (&inputs.model, uses_cells(plan)) else {
        return Ok(());
    };
    let rows = read_model(text)
        .map_err(|e| RunError::Model(format!("the example `model` does not parse: {e}")))?;
    let (model, source, at) = code;
    let table = cell_table(model, source, at, &rows);
    side.insert_engine(CELLS, table)
        .map_err(|e| RunError::Model(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::model_tables;

    // frob:tests model_tables
    #[test]
    fn model_text_without_a_reader_is_refused() {
        let err = model_tables("node a {}").unwrap_err();
        assert!(err.to_string().contains("no model reader"));
    }
}
