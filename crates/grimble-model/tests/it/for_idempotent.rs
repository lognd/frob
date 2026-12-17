//! `verified_by SEL for idempotent;` parses, formats and indexes as a fact clause, not a pair.

// frob:ticket 01M9WXZ80AX255ZB5S864DVW47

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;

const SRC: &str = "grimble = \"2\";\nmodule m;\n\nsystem s {\n  step system.charge idempotent;\n  impl system.charge for * {\n    handler \"pay.py::charge\";\n    verified_by \"test_pay.py::test_a\" for idempotent;\n  }\n}\n";

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.step_item
#[test]
fn for_idempotent_parses_without_a_diagnostic() {
    let parsed = parse_file("m.grmb", SRC.as_bytes());
    assert!(parsed.diags.is_empty(), "{:?}", parsed.diags);
}

// frob:tests crates/grimble-model/src/fmt/plan.rs::pclause_text
#[test]
fn for_idempotent_is_a_fixed_point_of_fmt() {
    let once = format_file(&parse_file("m.grmb", SRC.as_bytes())).expect("formats");
    // language v3 folds the impl into the step and writes the property first
    assert!(
        once.contains("idempotent verified_by \"test_pay.py::test_a\";"),
        "{once}"
    );
    assert!(!once.contains("impl "), "{once}");
    assert_eq!(
        format_file(&parse_file("m.grmb", once.as_bytes())).expect("formats"),
        once
    );
}
