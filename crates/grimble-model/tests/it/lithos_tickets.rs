//! Fixes reported downstream by lithos: formatting and planning-rule behaviour.

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;
use grimble_model::{ModelFiles, check_model};

const H: &str = "grimble = \"2\";\nmodule m;\n";

// frob:ticket 01M9P4MVCR90A7QNZCWMS9JRK8
// frob:tests crates/grimble-model/src/fmt/plan.rs::pclause_text
#[test]
fn fmt_keeps_verified_by_manual_on_a_scenario_and_a_step_parseable() {
    let src = format!(
        "{H}system s {{\n  actor u : human;\n  step u.go {{\n    verified_by manual because=\"by eye\";\n  }}\n  scenario t {{\n    verified_by manual because=\"by hand\";\n    u.go -> end ok;\n  }}\n}}\n"
    );
    let f = parse_file("m.grmb", src.as_bytes());
    assert!(f.diags.is_empty(), "{:?}", f.diags);
    let out = format_file(&f).expect("formats");
    assert!(
        out.contains("verified_by manual because=\"by hand\";"),
        "{out}"
    );
    let again = parse_file("m.grmb", out.as_bytes());
    assert!(again.diags.is_empty(), "{:?}\n{out}", again.diags);
    assert_eq!(format_file(&again).expect("formats"), out);
}

fn rules_of(body: &str) -> Vec<(String, String)> {
    let text = format!("{H}{body}");
    let model = ModelFiles::new()
        .with_file("m.grmb", text.as_bytes())
        .with_root("m.grmb");
    check_model(&model)
        .into_iter()
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

// frob:ticket 01M9P4MZDB3YVBN0AA9TF34XYZ
// frob:tests crates/grimble-model/src/check.rs::names_planning_entity
#[test]
fn a_vmodel_link_to_a_goal_or_scenario_is_not_mdl006() {
    let sys = "system s {\n  actor u : human;\n  goal u { buy; }\n  step u.go;\n  scenario sc realizes u.buy { u.go -> end ok; }\n}\n";
    let vm = |target: &str| {
        format!(
            "{sys}vmodel req {{\n  kind artifact;\n  level requirements;\n  ref \"README.md#top\";\n  satisfies {target};\n}}\n"
        )
    };
    for target in ["s.sc", "s.u.buy"] {
        let got = rules_of(&vm(target));
        assert!(got.iter().all(|(r, _)| r != "MDL006"), "{target}: {got:?}");
    }
    let got = rules_of(&vm("s.nowhere"));
    assert!(got.iter().any(|(r, _)| r == "MDL006"), "{got:?}");
}

fn mdl005(body: &str) -> Vec<String> {
    let text = format!("{H}{body}");
    let model = ModelFiles::new()
        .with_file("m.grmb", text.as_bytes())
        .with_root("m.grmb")
        .with_walk(vec!["src/a.rs".to_owned()]);
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "MDL005")
        .map(|f| f.message)
        .collect()
}

// frob:ticket 01M9P4MYK7XDNM6TYX4JMHVA75
// frob:tests crates/grimble-model/src/check.rs::selector_planned
#[test]
fn a_verified_by_naming_no_file_is_planned_not_mdl005() {
    let planned =
        mdl005("node a : trusted {\n  owns \"src/**\";\n  verified_by \"tests/later.rs::t\";\n}\n");
    assert!(planned.is_empty(), "{planned:?}");
    let owns = mdl005("node a : trusted {\n  owns \"nowhere/**\";\n}\n");
    assert_eq!(owns.len(), 1, "other selectors still report: {owns:?}");
}

fn mdl035(verified: &str) -> Vec<String> {
    let text = format!(
        "{H}system s {{\n  actor u : human;\n  step u.go;\n  scenario t {{\n    {verified}\n    u.go -> end ok;\n  }}\n}}\n"
    );
    let model = ModelFiles::new()
        .with_file("m.grmb", text.as_bytes())
        .with_root("m.grmb")
        .with_walk(vec!["src/a.rs".to_owned()]);
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "MDL035")
        .map(|f| f.message)
        .collect()
}

// frob:ticket 01M9PNSY1RAXAV8K2MM9C2EJE2
// frob:tests crates/grimble-model/src/check.rs::planned_landed
#[test]
fn a_planned_verified_by_errors_once_its_file_exists() {
    let landed = mdl035("verified_by planned \"src/a.rs::t\";");
    assert_eq!(landed.len(), 1, "{landed:?}");
    let ahead = mdl035("verified_by planned \"tests/later.rs::t\";");
    assert!(
        ahead.is_empty(),
        "a file not written yet stays planned: {ahead:?}"
    );
}

// frob:ticket 01M9PNSY1RAXAV8K2MM9C2EJE2
// frob:tests crates/grimble-model/src/check.rs::planned_landed
#[test]
fn a_verified_by_without_planned_is_never_mdl035() {
    let plain = mdl035("verified_by \"src/a.rs::t\";");
    assert!(plain.is_empty(), "{plain:?}");
}

// frob:ticket 01M9PNSY1RAXAV8K2MM9C2EJE2
// frob:tests crates/grimble-model/src/fmt/plan.rs::pclause_text
#[test]
fn fmt_keeps_planned_on_a_verified_by() {
    let src = format!(
        "{H}system s {{\n  actor u : human;\n  step u.go;\n  scenario t {{\n    verified_by planned \"tests/later.rs::t\";\n    u.go -> end ok;\n  }}\n}}\n"
    );
    let out = format_file(&parse_file("m.grmb", src.as_bytes())).expect("formats");
    assert!(
        out.contains("verified_by planned \"tests/later.rs::t\";"),
        "{out}"
    );
    let again = parse_file("m.grmb", out.as_bytes());
    assert!(again.diags.is_empty(), "{:?}\n{out}", again.diags);
}
