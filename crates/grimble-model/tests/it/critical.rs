//! `critical;` (evidence-strength.md 3, 5): a clause of a goal variant, scenario, impl or page, and of an artifact,
//! claim, flow or contract; refused anywhere else. It formats as written and is indexed on the planning node.

// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ

use grimble_model::check_model;
use grimble_model::fmt::format_file;
use grimble_model::model::{ModelFiles, load_roots};
use grimble_model::parse::parse_file;
use grimble_model::plan_index::PlanModel;

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

const PLANNING: &str = "system s {\n  actor customer : human;\n  goal customer { attr dimension = action; buy { critical; } }\n  step customer.lands;\n  step system.pay idempotent;\n  scenario sc satisfies customer.buy {\n    critical;\n    customer.lands -> system.pay -> end ok;\n  }\n  impl customer.lands for sc {\n    ui \"app.py::run\";\n    critical;\n  }\n  page home {\n    entry;\n    critical;\n  }\n}\n";

/// Rule ids and messages of every MDL finding for `body` after the module header.
fn mdl(body: &str) -> Vec<(String, String)> {
    let mf = ModelFiles::new().with_file("design/m.grmb", format!("{HEAD}{body}"));
    check_model(&mf)
        .into_iter()
        .map(|f| (f.rule.to_string(), f.message))
        .filter(|(r, _)| r.starts_with("MDL"))
        .collect()
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.pclause
#[test]
fn critical_parses_on_every_planning_owner() {
    let parsed = parse_file("m.grmb", format!("{HEAD}{PLANNING}").as_bytes());
    assert!(parsed.diags.is_empty(), "{:?}", parsed.diags);
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.pclause
#[test]
fn critical_is_refused_on_a_step_and_an_actor() {
    let step = parse_file(
        "m.grmb",
        format!("{HEAD}system s {{\n  step system.pay {{ critical; }}\n}}\n").as_bytes(),
    );
    assert!(!step.diags.is_empty(), "a step has no level, so no tier");
}

// frob:tests crates/grimble-model/src/check.rs::allowed
#[test]
fn critical_is_an_entity_clause_of_artifact_claim_flow_and_contract_only() {
    let ok = "node a : trusted {\n  owns \"src/**\";\n}\nnode b : trusted {\n  owns \"lib/**\";\n}\ncontract c {\n  critical;\n}\nflow f : a writes b {\n  sends Pii contract c;\n  \n  critical;\n}\nclaim k {\n  never b flows to a;\n  critical;\n}\nartifact r : requirements {\n  ref \"docs/a.md#r\";\n  critical;\n}\n";
    let found: Vec<_> = mdl(ok)
        .into_iter()
        .filter(|(_, m)| m.contains("critical"))
        .collect();
    assert!(found.is_empty(), "{found:?}");
    let bad = mdl("node a : trusted {\n  owns \"src/**\";\n  critical;\n}\n");
    assert!(
        bad.iter()
            .any(|(r, m)| r == "MDL000" && m.contains("clause `critical` is not valid in a node")),
        "{bad:?}"
    );
}

// frob:tests crates/grimble-model/src/fmt/plan.rs::pclause_text
#[test]
fn critical_is_a_fixed_point_of_fmt() {
    let src = format!("{HEAD}{PLANNING}claim k {{\n  never a flows to b;\n  critical;\n}}\n");
    let once = format_file(&parse_file("m.grmb", src.as_bytes())).expect("formats");
    assert_eq!(once.matches("critical;").count(), 5, "{once}");
    assert_eq!(
        format_file(&parse_file("m.grmb", once.as_bytes())).expect("formats"),
        once
    );
}

// frob:tests crates/grimble-model/src/plan_index.rs::PlanNode.set_clauses
#[test]
fn the_planning_index_marks_each_written_owner_and_no_other() {
    let mf = ModelFiles::new().with_file("design/m.grmb", format!("{HEAD}{PLANNING}"));
    let root = load_roots(&mf).remove(0);
    let idx = grimble_model::model::Index::build(&root);
    let plan = PlanModel::build(&idx);
    let marked: Vec<&str> = plan
        .nodes
        .iter()
        .filter(|n| n.critical)
        .map(|n| n.anchor.as_str())
        .collect();
    assert_eq!(
        marked,
        [
            "goal/s.customer.buy",
            "impl/s.sc.customer.lands",
            "page/s.home",
            "scenario/s.sc"
        ]
    );
}

// frob:tests crates/grimble-model/src/plan_check.rs::plan_facts
#[test]
fn a_restart_alone_marks_nothing() {
    let src = format!(
        "{HEAD}system s {{\n  on_fault restart max 2 else propagate;\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy; }}\n  step customer.lands;\n  step system.pay idempotent;\n  scenario sc satisfies customer.buy {{\n    customer.lands -> system.pay -> end ok;\n  }}\n}}\n"
    );
    let mf = ModelFiles::new().with_file("design/m.grmb", src);
    let root = load_roots(&mf).remove(0);
    let idx = grimble_model::model::Index::build(&root);
    let facts = grimble_model::plan_check::plan_facts(&idx);
    assert!(facts.repeated.is_empty(), "{:?}", facts.repeated);
}

// frob:tests crates/grimble-model/src/plan_check.rs::plan_facts
#[test]
fn a_retry_marks_the_steps_it_repeats() {
    let src = format!(
        "{HEAD}system s {{\n  on_fault retry max 2 else propagate;\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy; }}\n  step customer.lands;\n  step system.pay idempotent;\n  scenario sc satisfies customer.buy {{\n    customer.lands -> system.pay -> end ok;\n  }}\n}}\n"
    );
    let mf = ModelFiles::new().with_file("design/m.grmb", src);
    let root = load_roots(&mf).remove(0);
    let idx = grimble_model::model::Index::build(&root);
    let facts = grimble_model::plan_check::plan_facts(&idx);
    assert!(
        facts.repeated.contains("s.system.pay"),
        "{:?}",
        facts.repeated
    );
    assert!(
        !facts.repeated.contains("s.customer.lands"),
        "an on_fault retry repeats system steps only: {:?}",
        facts.repeated
    );
}

// frob:tests crates/grimble-model/src/plan_check.rs::scenario_errors
#[test]
fn a_typed_scenario_is_keyed_by_its_anchor_with_its_error_set() {
    let src = format!(
        "{HEAD}system s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy; }}\n  step customer.lands;\n  step system.pay idempotent;\n  scenario sc satisfies customer.buy {{\n    customer.lands -> system.pay -> end ok;\n  }}\n}}\n"
    );
    let mf = ModelFiles::new().with_file("design/m.grmb", src);
    let root = load_roots(&mf).remove(0);
    let idx = grimble_model::model::Index::build(&root);
    let errors = grimble_model::plan_check::scenario_errors(&idx);
    let facts = grimble_model::plan_check::plan_facts(&idx);
    assert_eq!(
        errors.keys().collect::<Vec<_>>(),
        facts.errors.keys().collect::<Vec<_>>()
    );
    assert!(
        errors.values().all(|e| e.error_set.is_empty()),
        "a scenario that only ends ok has an empty error set: {errors:?}"
    );
}
