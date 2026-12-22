//! Typed side relations: rows supplied by tools outside the code model (docs/design/shared/grl-spec.md section 6).
//!
//! `diff.changed`, `diff.added`, `lease.globs`, `lease.ticket`, `model.nodes`, `model.selectors` and the other `model.*` relations (`units`, `artifacts`, `flows`, `requirements`, `traces`, `evidence`)
//! have fixed columns in the catalog; a table supplied under one of those
//! names must match them exactly. `config.<table>` rows take whatever columns the caller types.
//! A `find p: diff.changed` binds `p` to each row in the order supplied, and `p.path` reads the
//! column.

use std::collections::BTreeMap;

use crate::catalog::{Column, FieldType, side_relation};
use crate::plan::StrId;

use super::super::core::{Datum, Scalar};

/// Why a side table was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SideError {
    /// The name is not a fixed side relation and not under `config.`.
    #[error("`{name}` is not a side relation (fixed relations and `config.<table>` only)")]
    UnknownRelation {
        /// The name supplied.
        name: String,
    },
    /// The columns differ from the catalog's for a fixed relation.
    #[error("`{name}` must have columns {want}, got {got}")]
    WrongColumns {
        /// The relation.
        name: String,
        /// The catalog's columns, rendered.
        want: String,
        /// The supplied columns, rendered.
        got: String,
    },
    /// A row has the wrong width or a value of the wrong type.
    #[error("`{name}` row {row}: {why}")]
    BadRow {
        /// The relation.
        name: String,
        /// The row index.
        row: usize,
        /// What is wrong.
        why: String,
    },
}

/// One side table: typed columns and rows of scalars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideTable {
    columns: Vec<Column>,
    rows: Vec<Vec<Scalar>>,
    /// The source could not be read: the table is one row whose every cell is Unknown.
    unavailable: bool,
}

impl SideTable {
    /// A table with `columns` and `rows`; row values are checked against the column types when
    /// the table is inserted into [`SideData`].
    pub fn new(columns: Vec<Column>, rows: Vec<Vec<Scalar>>) -> Self {
        Self {
            columns,
            rows,
            unavailable: false,
        }
    }

    /// A table whose source could not be read (a tool that is absent, a file that cannot be
    /// listed): one row with every cell Unknown, so a rule over it is Unresolved, never Clean.
    ///
    /// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
    pub fn unavailable(columns: Vec<Column>) -> Self {
        Self {
            columns,
            rows: Vec::new(),
            unavailable: true,
        }
    }

    /// Whether the table's source was unavailable.
    // frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
    pub fn is_unavailable(&self) -> bool {
        self.unavailable
    }

    /// The table's columns.
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// The number of rows.
    // frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
    pub fn len(&self) -> usize {
        if self.unavailable { 1 } else { self.rows.len() }
    }

    /// Whether the table has no rows.
    // frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The value of column `name` in row `row`, or [`Datum::Absent`] when there is no such
    /// column (a row has no field it does not declare).
    // frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
    pub(crate) fn cell(&self, row: u32, name: &str) -> Datum {
        let Some(col) = self.columns.iter().position(|c| c.name == name) else {
            return Datum::Absent;
        };
        if self.unavailable {
            return Datum::Unknown;
        }
        self.rows
            .get(row as usize)
            .and_then(|r| r.get(col))
            .map_or(Datum::Absent, |s| Datum::Known(s.clone()))
    }
}

/// A binding to one row of a side table: the table's name (plan string) and the row index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SideRow {
    /// The relation name as a plan string id.
    pub table: StrId,
    /// The row index in supply order.
    pub index: u32,
}

/// The side tables of a run, by dotted name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SideData {
    tables: BTreeMap<String, SideTable>,
}

fn accepts(ty: FieldType, v: &Scalar) -> bool {
    matches!(
        (ty, v),
        (FieldType::Str | FieldType::Glob, Scalar::Str(_))
            | (FieldType::Int | FieldType::Float, Scalar::Int(_))
            | (FieldType::Bool, Scalar::Bool(_))
            | (FieldType::Any, _)
    )
}

fn render(cols: &[Column]) -> String {
    let items: Vec<String> = cols
        .iter()
        .map(|c| format!("{}: {}", c.name, c.ty.name()))
        .collect();
    format!("({})", items.join(", "))
}

/// Checks every row of `table` against its columns' widths and types.
fn check_rows(name: &str, table: &SideTable) -> Result<(), SideError> {
    for (i, row) in table.rows.iter().enumerate() {
        let bad = |why: String| SideError::BadRow {
            name: name.to_owned(),
            row: i,
            why,
        };
        if row.len() != table.columns.len() {
            return Err(bad(format!(
                "{} values for {} columns",
                row.len(),
                table.columns.len()
            )));
        }
        if let Some((c, _)) = table
            .columns
            .iter()
            .zip(row)
            .find(|(c, v)| !accepts(c.ty, v))
        {
            return Err(bad(format!("column `{}` expects {}", c.name, c.ty.name())));
        }
    }
    Ok(())
}

/// The model's node table (`name`, `kind`, `path`), the rows of the `node` kind.
pub(crate) const MODEL_NODES: &str = "model.nodes";

/// The model's ownership selectors (`node`, `selector`), read by `owned by`.
pub(crate) const MODEL_SELECTORS: &str = "model.selectors";

/// The engine-computed table behind the `cell` kind: one row per (node, atom) the model's code uses.
pub const CELLS: &str = "engine.cells";

/// The side table whose rows a model-backed kind word (`node`, `cell`) ranges over, or `None`
/// for a kind of the code term.
///
/// frob:ticket 01M5ETB7SWJPH7EVK97WHEVEHY
pub(crate) fn row_kind_table(word: &str) -> Option<&'static str> {
    match word {
        "node" => Some(MODEL_NODES),
        "cell" => Some(CELLS),
        _ => None,
    }
}

impl SideData {
    /// No tables.
    pub fn new() -> Self {
        Self::default()
    }

    /// Supplies `table` as `name`.
    ///
    /// # Errors
    /// [`SideError`] when `name` is neither a fixed relation nor under `config.`, when a fixed
    /// relation's columns differ from the catalog's, or when a row does not fit its columns.
    pub fn insert(&mut self, name: &str, table: SideTable) -> Result<(), SideError> {
        match side_relation(name) {
            Some(fixed) => {
                let want = fixed.typed_columns();
                if want != table.columns {
                    return Err(SideError::WrongColumns {
                        name: name.to_owned(),
                        want: render(&want),
                        got: render(&table.columns),
                    });
                }
            }
            None if name.starts_with("config.") => {}
            None => {
                return Err(SideError::UnknownRelation {
                    name: name.to_owned(),
                });
            }
        }
        check_rows(name, &table)?;
        tracing::debug!(name, rows = table.rows.len(), "side table supplied");
        self.tables.insert(name.to_owned(), table);
        Ok(())
    }

    /// Supplies `table` as the engine-computed relation `name` (one of [`CELLS`]); rows are
    /// checked against the columns but the name is not a catalog side relation.
    ///
    /// frob:ticket 01M5ETB7SWJPH7EVK97WHEVEHY
    ///
    /// # Errors
    /// [`SideError::UnknownRelation`] when `name` is not an engine relation, or
    /// [`SideError::BadRow`] when a row does not fit its columns.
    pub fn insert_engine(&mut self, name: &str, table: SideTable) -> Result<(), SideError> {
        if name != CELLS {
            return Err(SideError::UnknownRelation {
                name: name.to_owned(),
            });
        }
        check_rows(name, &table)?;
        tracing::debug!(name, rows = table.rows.len(), "engine table supplied");
        self.tables.insert(name.to_owned(), table);
        Ok(())
    }

    /// Supplies the fixed relation `name` as unavailable: its source could not be read, so a rule
    /// that ranges over it is Unresolved (one all-Unknown row), never Clean.
    ///
    /// frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
    ///
    /// # Errors
    /// [`SideError::UnknownRelation`] when `name` is not a fixed side relation.
    pub fn insert_unavailable(&mut self, name: &str) -> Result<(), SideError> {
        let fixed = side_relation(name).ok_or_else(|| SideError::UnknownRelation {
            name: name.to_owned(),
        })?;
        tracing::debug!(name, "side table unavailable");
        self.tables.insert(
            name.to_owned(),
            SideTable::unavailable(fixed.typed_columns()),
        );
        Ok(())
    }

    /// Whether the table supplied as `name` is unavailable (a missing table is not).
    // frob:ticket 01MADZH5H49T0J6DB95ZYAHWZ7
    pub fn is_unavailable(&self, name: &str) -> bool {
        self.tables.get(name).is_some_and(SideTable::is_unavailable)
    }

    /// The table supplied as `name`.
    pub fn get(&self, name: &str) -> Option<&SideTable> {
        self.tables.get(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-plan/src/exec/relations/side.rs::SideTable.is_unavailable
    // frob:tests crates/gob-plan/src/exec/relations/side.rs::SideTable.unavailable
    #[test]
    fn an_unavailable_table_says_so_and_an_ordinary_one_does_not() {
        assert!(SideTable::unavailable(Vec::new()).is_unavailable());
        assert!(!SideTable::new(Vec::new(), Vec::new()).is_unavailable());
    }
}
