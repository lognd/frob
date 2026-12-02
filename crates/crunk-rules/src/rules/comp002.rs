//! COMP002: a component whose variant matrix does not render every combination of its enum axis props (each combination is enumerated and resolved to a cell) exactly once, or names an unknown axis or value. Off when the project has no component files.

// frob:ticket 01M4CXR7CHD30VMWHMRD6TTN3F

use crunk_spec::component_file::{ComponentConfig, Prop, PropKind};
use gob_rules::{Measured, Out, RepoRule, rule};
use std::collections::BTreeSet;

use crate::host::{CrunkHost, component_files, component_subjects, missing_component_inputs};

/// A component variant matrix with holes, repeats or unknown cells.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "COMP002",
    slug = "variants-incomplete",
    severity = Error,
    polarity = Pplus,
    must_measure = true,
    scope = Repo,
    fix = Manual,
    applies = universal(needs = [Style], min_fidelity = F1),
    host = CrunkHost,
    version = 1,
    since = "0.532.0",
)]
pub struct Comp002;

/// Cap on unrendered combinations named in one finding.
const MAX_NAMED: usize = 8;

/// Each axis's distinct values, sorted: the variant matrix is "rendered" combination by
/// combination against their product, which is never materialised (it grows exponentially).
fn axis_values<'a>(axes: &[&'a Prop]) -> Vec<Vec<&'a str>> {
    axes.iter()
        .map(|axis| {
            let distinct: BTreeSet<&str> = axis.values.iter().map(String::as_str).collect();
            distinct.into_iter().collect()
        })
        .collect()
}

/// The first `limit` combinations of `values` (first axis outermost, values sorted) that
/// `covered` lacks. Stops after `covered.len() + limit` steps, however large the product is.
fn first_unrendered<'a>(
    values: &[Vec<&'a str>],
    covered: &BTreeSet<Vec<&str>>,
    limit: usize,
) -> Vec<Vec<&'a str>> {
    let mut out = Vec::new();
    let mut at = vec![0_usize; values.len()];
    loop {
        let combo: Vec<&str> = at.iter().zip(values).map(|(&i, v)| v[i]).collect();
        if !covered.contains(&combo) {
            out.push(combo);
            if out.len() >= limit {
                return out;
            }
        }
        let Some(axis) = (0..at.len()).rev().find(|&k| at[k] + 1 < values[k].len()) else {
            return out;
        };
        at[axis] += 1;
        at[axis + 1..].fill(0);
    }
}

/// The cells `c`'s variants cover plus a message per malformed or repeated cell.
fn cover_cells<'a>(
    c: &'a ComponentConfig,
    axes: &[&Prop],
) -> (BTreeSet<Vec<&'a str>>, Vec<String>) {
    let mut covered: BTreeSet<Vec<&str>> = BTreeSet::new();
    let mut problems = Vec::new();
    for (i, variant) in c.variants.iter().enumerate() {
        let n = i + 1;
        let mut cell: Vec<&str> = Vec::new();
        let mut valid = true;
        for key in variant.axes.keys() {
            if !axes.iter().any(|a| a.name == *key) {
                valid = false;
                problems.push(format!(
                    "component '{}' variant {n} names unknown axis '{key}'",
                    c.name
                ));
            }
        }
        for axis in axes {
            match variant.axes.get(&axis.name) {
                None => {
                    valid = false;
                    problems.push(format!(
                        "component '{}' variant {n} sets no value for axis '{}'",
                        c.name, axis.name
                    ));
                }
                Some(v) if !axis.values.contains(v) => {
                    valid = false;
                    problems.push(format!(
                        "component '{}' variant {n} gives axis '{}' the unknown value '{v}'",
                        c.name, axis.name
                    ));
                }
                Some(v) => cell.push(v.as_str()),
            }
        }
        if valid && !covered.insert(cell.clone()) {
            problems.push(format!(
                "component '{}' variant {n} repeats the cell {}",
                c.name,
                cell.join("/")
            ));
        }
    }
    (covered, problems)
}

/// The finding text naming combinations of `axes` that no covered cell renders, none when all do.
fn unrendered_message(name: &str, axes: &[&Prop], covered: &BTreeSet<Vec<&str>>) -> Option<String> {
    let values = axis_values(axes);
    let total = values
        .iter()
        .fold(1_usize, |n, v| n.saturating_mul(v.len()));
    // Every covered cell is a valid combination, so the unrendered ones are the rest.
    let missing = total.saturating_sub(covered.len());
    if missing == 0 {
        return None;
    }
    let named = first_unrendered(&values, covered, MAX_NAMED)
        .iter()
        .map(|combo| combo.join("/"))
        .collect::<Vec<_>>()
        .join(", ");
    let more = missing.saturating_sub(MAX_NAMED);
    let tail = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    Some(format!(
        "component '{name}' covers {} of {total} variant combinations; no cell renders {named}{tail}",
        total - missing
    ))
}

impl<P: ?Sized + CrunkHost> RepoRule<P> for Comp002 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        for file in component_files(host) {
            let c = &file.component;
            let axes: Vec<_> = c
                .props
                .iter()
                .filter(|p| p.axis && p.kind == PropKind::Enum && !p.values.is_empty())
                .collect();
            let at = file.offset_of("[[variants]]");
            if axes.is_empty() {
                if !c.variants.is_empty() {
                    out.fire_in(
                        &file.path,
                        at,
                        format!(
                            "component '{}' declares variants but no enum prop is an `axis`",
                            c.name
                        ),
                    );
                }
                continue;
            }
            let (covered, problems) = cover_cells(c, &axes);
            for message in problems {
                out.fire_in(&file.path, at, message);
            }
            tracing::debug!(path = %file.path, covered = covered.len(), "COMP002: rendering every variant combination");
            if let Some(message) = unrendered_message(&c.name, &axes, &covered) {
                out.fire_in(&file.path, at, message);
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_component_inputs(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for Comp002 {
    fn subjects(&self, host: &P) -> usize {
        component_subjects(host)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axis(name: &str, count: usize) -> Prop {
        Prop {
            name: name.to_owned(),
            kind: PropKind::Enum,
            values: (0..count).map(|i| format!("v{i}")).collect(),
            default: None,
            axis: true,
            min: None,
            max: None,
        }
    }

    // frob:tests crates/crunk-rules/src/rules/comp002.rs::unrendered_message
    #[test]
    fn a_huge_variant_product_is_counted_and_named_without_materialising_it() {
        let props: Vec<Prop> = (0..12).map(|i| axis(&format!("a{i}"), 10)).collect();
        let axes: Vec<&Prop> = props.iter().collect();
        let covered: BTreeSet<Vec<&str>> = BTreeSet::new();
        let message = unrendered_message("big", &axes, &covered).expect("holes");
        assert!(message.contains("covers 0 of 1000000000000 variant combinations"));
        assert!(message.contains("v0/v0/v0/v0/v0/v0/v0/v0/v0/v0/v0/v0, "));
        assert!(message.ends_with("and 999999999992 more"));
    }

    // frob:tests crates/crunk-rules/src/rules/comp002.rs::unrendered_message
    #[test]
    fn covered_cells_are_skipped_in_order() {
        let props = [axis("a", 2), axis("b", 2)];
        let axes: Vec<&Prop> = props.iter().collect();
        let covered: BTreeSet<Vec<&str>> = [vec!["v0", "v0"], vec!["v1", "v1"]].into();
        let message = unrendered_message("c", &axes, &covered).expect("holes");
        assert_eq!(
            message,
            "component 'c' covers 2 of 4 variant combinations; no cell renders v0/v1, v1/v0"
        );
    }
}
