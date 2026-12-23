//! `PM051`: a critical obligation whose counting test has no passing recorded run at the release commit.

// frob:ticket 01M9X0DSEJ3WPQASHJCPFDVV8E

use std::collections::BTreeSet;

use frob_ledger::design::DesignGraph;
use gob_rules::{Finding, Severity};

use crate::eval::id_of;

use crate::rules::pm051::Pm051;

/// The test names of the passing runs frob recorded for the commit being released.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PassingRuns {
    /// The commit the runs were recorded at.
    pub head: String,
    /// Every executed test name of every measured, passing, clean-tree record at `head`.
    pub names: BTreeSet<String>,
    /// Records at `head` whose test names could not be read (a missing or corrupt artifact).
    pub unreadable: usize,
}

// frob:ticket 01M9X0DSEJ3WPQASHJCPFDVV8E
/// True when the recorded test `name` is the grimble unit `unit` (`path/to/file.rs::fn_name`).
///
/// The last path segment must be the unit's function. A name with module segments before it must also name
/// the unit's file stem (or its directory for `mod.rs`), so `a::tests::x` does not answer `b/other.rs::x`.
pub fn name_matches(name: &str, unit: &str) -> bool {
    let (path, func) = unit.rsplit_once("::").unwrap_or(("", unit));
    let mut segs: Vec<&str> = name.split("::").collect();
    let Some(last) = segs.pop() else {
        return false;
    };
    // A parameterised test is recorded as `fn[case]` or `fn (case)`.
    let last = last.split(['[', ' ', '(']).next().unwrap_or(last);
    if last != func {
        return false;
    }
    if segs.is_empty() {
        return true;
    }
    let mut parts: Vec<&str> = path.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
    let file = parts.pop().unwrap_or("");
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    // `mod.rs`, `lib.rs` and `main.rs` name no module: the directory does.
    let module = if matches!(stem, "mod" | "lib" | "main") {
        parts.pop().unwrap_or(stem)
    } else {
        stem
    };
    segs.contains(&module)
}

// frob:ticket 01M9X0DSEJ3WPQASHJCPFDVV8E
/// One finding per critical entity whose counting evidence has no passing recorded run at the release commit.
///
/// `runs` is `None` when the host cannot read the evidence store: every critical entity with counting evidence is
/// then Unresolved, never silently passing. A critical entity that cites no counting evidence is owned by the
/// grimble rules (PLAN005, PLAN006, VMOD021) and is silent here.
pub fn pm051(graph: &DesignGraph, runs: Option<&PassingRuns>) -> Vec<Finding> {
    let mut out = Vec::new();
    for e in graph.entities() {
        let Some(why) = e.critical.as_deref() else {
            continue;
        };
        let counting: Vec<_> = e.evidence.iter().filter(|i| i.counts == "yes").collect();
        if counting.is_empty() {
            continue;
        }
        let Some(runs) = runs else {
            out.push(finding(
                Severity::Unresolved,
                &e.anchor,
                format!(
                    "critical `{}` ({why}) needs a recorded passing run, and the evidence store cannot be read; run `frob doctor` and `frob test run` at the release commit",
                    e.anchor
                ),
            ));
            continue;
        };
        let mut unmet: Vec<String> = Vec::new();
        let mut unknown = false;
        for item in counting {
            match item.unit.as_deref() {
                Some(unit) => {
                    if !runs.names.iter().any(|n| name_matches(n, unit)) {
                        unmet.push(unit.to_owned());
                    }
                }
                // A case path names no single test: no recorded name can answer it.
                None => unknown = true,
            }
        }
        if !unmet.is_empty() {
            let severity = if runs.unreadable > 0 {
                Severity::Unresolved
            } else {
                Severity::Error
            };
            out.push(finding(
                severity,
                &e.anchor,
                format!(
                    "critical `{}` ({why}) has no passing recorded run at {} for {}; run `frob test run` on a clean tree at the release commit{}",
                    e.anchor,
                    short(&runs.head),
                    unmet.join(", "),
                    if runs.unreadable > 0 {
                        format!(" ({} record(s) at this commit have unreadable test names)", runs.unreadable)
                    } else {
                        String::new()
                    }
                ),
            ));
        } else if unknown {
            out.push(finding(
                Severity::Unresolved,
                &e.anchor,
                format!(
                    "critical `{}` ({why}) is counted by a case path, which names no single test; cite the runner test as `verified_by` so a recorded run can answer it",
                    e.anchor
                ),
            ));
        }
    }
    tracing::debug!(findings = out.len(), "PM051 evaluated");
    out
}

fn finding(severity: Severity, anchor: &str, message: String) -> Finding {
    Finding::new(
        id_of::<Pm051>(),
        severity,
        None,
        message,
        &format!("design:{anchor}"),
    )
}

fn short(head: &str) -> &str {
    head.get(..10).unwrap_or(head)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRAPH: &str = r#"{"entities":[
{"anchor":"impl/a.pay","kind":"impl","name":"pay","plan":{"critical":"retry","evidence":[{"clause":"c","unit":"crates/x/tests/it/pay.rs::charges_once","kind":"test","counts":"yes"}]}},
{"anchor":"impl/a.lone","kind":"impl","name":"lone","plan":{"evidence":[{"clause":"c","unit":"crates/x/tests/it/lone.rs::t","counts":"yes"}]}},
{"anchor":"impl/a.nocount","kind":"impl","name":"n","plan":{"critical":"retry","evidence":[{"clause":"c","unit":"crates/x/tests/it/n.rs::t","counts":"no"}]}},
{"anchor":"impl/a.case","kind":"impl","name":"c","plan":{"critical":"retry","evidence":[{"clause":"c","case":true,"kind":"test"}]}}
],"obligations":[],"edges":[]}"#;

    fn runs(names: &[&str], unreadable: usize) -> PassingRuns {
        PassingRuns {
            head: "0123456789abcdef".to_owned(),
            names: names.iter().map(|s| (*s).to_owned()).collect(),
            unreadable,
        }
    }

    // frob:tests crates/frob-pm/src/eval/critical.rs::name_matches
    #[test]
    fn a_recorded_name_answers_only_its_own_unit() {
        let unit = "crates/x/tests/it/pay.rs::charges_once";
        assert!(name_matches("charges_once", unit));
        assert!(name_matches("it::pay::charges_once", unit));
        assert!(name_matches("pay::charges_once[case 1]", unit));
        assert!(!name_matches("it::other::charges_once", unit));
        assert!(!name_matches("it::pay::charges_twice", unit));
    }

    // frob:tests crates/frob-pm/src/eval/critical.rs::pm051
    #[test]
    fn a_critical_unit_with_a_passing_run_is_silent_and_without_one_is_an_error() {
        let graph = DesignGraph::from_json(GRAPH).expect("graph");
        let found = pm051(&graph, Some(&runs(&["it::pay::charges_once"], 0)));
        // the case-path entity is Unresolved, the other critical ones are silent or not counting
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::Unresolved);
        let found = pm051(&graph, Some(&runs(&[], 0)));
        let errors: Vec<_> = found
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .collect();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("frob test run"));
    }

    // frob:tests crates/frob-pm/src/eval/critical.rs::pm051
    #[test]
    fn an_unreadable_store_or_unreadable_names_is_unresolved_never_a_pass() {
        let graph = DesignGraph::from_json(GRAPH).expect("graph");
        let none = pm051(&graph, None);
        assert_eq!(none.len(), 2);
        assert!(none.iter().all(|f| f.severity == Severity::Unresolved));
        let found = pm051(&graph, Some(&runs(&[], 1)));
        assert!(found.iter().all(|f| f.severity == Severity::Unresolved));
        assert_eq!(found.len(), 2);
    }
}
