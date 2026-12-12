//! Fixes reported downstream by lithos: formatting and planning-rule behaviour.

use grimble_model::fmt::format_file;
use grimble_model::{ModelFiles, check_model};
use grimble_model::parse::parse_file;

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
    let planned = mdl005(
        "node a : trusted {\n  owns \"src/**\";\n  verified_by \"tests/later.rs::t\";\n}\n",
    );
    assert!(planned.is_empty(), "{planned:?}");
    let owns = mdl005("node a : trusted {\n  owns \"nowhere/**\";\n}\n");
    assert_eq!(owns.len(), 1, "other selectors still report: {owns:?}");
}
