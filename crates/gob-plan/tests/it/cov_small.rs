//! Small spellings of the plan crate: the cost class print and the side-relation names.

use gob_plan::check::CostClass;
use gob_plan::plan::Read;

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/gob-plan/src/check/cost/mod.rs::CostClass.as_str
#[test]
fn each_cost_class_prints_its_name() {
    let all = [
        CostClass::C0,
        CostClass::C1,
        CostClass::C2,
        CostClass::C3,
        CostClass::C4,
    ];
    let words: Vec<&str> = all.into_iter().map(CostClass::as_str).collect();
    assert_eq!(words, ["C0", "C1", "C2", "C3", "C4"]);
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/gob-plan/src/plan/ir.rs::Read.name
#[test]
fn each_side_relation_has_its_grl_name() {
    let names: Vec<&str> = Read::ALL.into_iter().map(Read::name).collect();
    assert_eq!(
        names,
        [
            "config", "diff", "lease", "model", "digest", "fs", "stage", "tool"
        ]
    );
}
