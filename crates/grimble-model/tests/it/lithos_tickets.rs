//! Fixes reported downstream by lithos: formatting and planning-rule behaviour.

use grimble_model::fmt::format_file;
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
