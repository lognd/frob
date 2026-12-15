//! Model-backed kinds: the `owned by` ownership globs read from the `model.selectors` rows.

use std::collections::HashMap;

use gob_walk::{Dialect, Pattern, PatternSet};

use super::{Datum, Scalar};
use crate::exec::relations::SideTable;

/// The globs each model node owns, keyed by node name, from `model.selectors` rows.
///
/// Selector text may arrive quoted (`"src/**"`), as the model source writes it; the quotes are
/// stripped. On a bad glob, returns the offending selector and the reason.
///
/// frob:ticket 01M5ETB7SWJPH7EVK97WHEVEHY
pub(super) fn owners(
    selectors: &SideTable,
) -> Result<HashMap<String, PatternSet>, (String, String)> {
    build_sets(collect_globs(selectors)?)
}

/// Every selector row's glob, grouped by owning node; each is checked as it is read.
fn collect_globs(selectors: &SideTable) -> Result<HashMap<String, Vec<String>>, (String, String)> {
    let mut by_node: HashMap<String, Vec<String>> = HashMap::new();
    for row in 0..selectors.len() {
        let row = u32::try_from(row).expect("side tables are far below u32::MAX rows");
        let (Datum::Known(Scalar::Str(node)), Datum::Known(Scalar::Str(sel))) =
            (selectors.cell(row, "node"), selectors.cell(row, "selector"))
        else {
            continue;
        };
        let src = sel.trim_matches('"');
        Pattern::new(src, Dialect::Plain).map_err(|e| (src.to_owned(), e.to_string()))?;
        by_node.entry(node).or_default().push(src.to_owned());
    }
    Ok(by_node)
}

/// Compile each node's accumulated globs into a set.
fn build_sets(
    by_node: HashMap<String, Vec<String>>,
) -> Result<HashMap<String, PatternSet>, (String, String)> {
    let mut out = HashMap::new();
    for (node, globs) in by_node {
        let set =
            PatternSet::new(&globs, Dialect::Plain).map_err(|e| (node.clone(), e.to_string()))?;
        tracing::debug!(node = node.as_str(), "ownership globs compiled");
        out.insert(node, set);
    }
    Ok(out)
}
