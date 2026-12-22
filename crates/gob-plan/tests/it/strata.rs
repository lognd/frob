//! Stratification of derived relations (docs/design/shared/grl-v2/03-core.md section 4.4).

use gob_plan::check::{Edge, negative_cycle, stratify};

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/strata.rs::stratify
#[test]
fn a_negative_chain_raises_strata() {
    let edges = [
        Edge::negative("p", "q"),
        Edge::positive("q", "r"),
        Edge::negative("r", "s"),
    ];
    let s = stratify(&edges).unwrap();
    let at = |n: &str| s[n];
    assert_eq!([at("p"), at("q"), at("r"), at("s")], [2, 1, 1, 0]);
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/strata.rs::stratify
#[test]
fn a_negative_cycle_names_its_path() {
    let edges = [
        Edge::negative("p", "q"),
        Edge::positive("q", "r"),
        Edge::positive("r", "p"),
    ];
    let cycle = stratify(&edges).unwrap_err();
    let names: Vec<&str> = cycle.iter().map(|e| e.from.as_str()).collect();
    assert_eq!(names, ["p", "q", "r"]);
    assert_eq!(cycle.last().map(|e| e.to.as_str()), Some("p"));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/strata.rs::negative_cycle
#[test]
fn a_positive_only_cycle_is_not_negative() {
    let edges = [Edge::positive("p", "q"), Edge::positive("q", "p")];
    assert!(negative_cycle(&edges).is_none());
    assert_eq!(stratify(&edges).unwrap()["p"], 0);
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/strata.rs::negative_cycle
#[test]
fn a_negative_self_loop_is_a_cycle() {
    let cycle = negative_cycle(&[Edge::negative("p", "p")]).unwrap();
    assert_eq!(cycle.len(), 1);
}
