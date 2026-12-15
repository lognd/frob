//! Debt forms (debt-forms.md D1, D2): `defer`, `hotfix` and `excuses` are gone, an `accept` always
//! ends, and the rule form of `exempt` is permanent.

// frob:ticket 01M9X5TD5K7VFWMPW7SMPGPH7X

use grimble_model::{ModelFiles, check_model};

const TICKET: &str = "01J9QKX3M8Z4T7N2V5B6C0D1E2";

/// The `(rule, message)` pairs of MDL000 and MDL013 for a node whose body is `body`.
fn findings(body: &str) -> Vec<(String, String)> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  clearance Secret;\n  owns \"src/**\";\n  {body}\n}}\n"
    );
    check_model(
        &ModelFiles::new()
            .with_rule("SYS004")
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb"),
    )
    .into_iter()
    .filter(|f| matches!(f.rule.to_string().as_str(), "MDL000" | "MDL013"))
    .map(|f| (f.rule.to_string(), f.message))
    .collect()
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn an_accept_without_until_is_refused_and_names_exempt() {
    let got = findings("accept SYS004 owner=lognd because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].1.contains("until=") && got[0].1.contains("exempt"),
        "{got:?}"
    );
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn an_accept_may_carry_a_ticket_beside_its_date() {
    let got = findings(&format!(
        "accept SYS004 owner=lognd until=2999-01-01 ticket=\"{TICKET}\" because=\"x\";"
    ));
    assert!(got.is_empty(), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_rule_form_exempt_with_owner_and_because_is_clean() {
    let got = findings("exempt SYS004 owner=lognd because=\"one-way import by design\";");
    assert!(got.is_empty(), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_rule_form_exempt_refuses_until() {
    let got = findings("exempt SYS004 owner=lognd because=\"x\" until=2999-01-01;");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].1.contains("permanent") && got[0].1.contains("until="),
        "{got:?}"
    );
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_rule_form_exempt_refuses_ticket() {
    let got = findings(&format!(
        "exempt SYS004 owner=lognd because=\"x\" ticket=\"{TICKET}\";"
    ));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].1.contains("ticket="), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_rule_form_exempt_needs_an_owner_and_a_reason() {
    let got = findings("exempt SYS004;");
    assert_eq!(got.len(), 2, "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn the_atom_form_of_exempt_is_not_valid_in_a_node() {
    let got = findings("exempt net.listen for \"src/**\" because=\"x\";");
    assert!(got.iter().any(|(r, _)| r == "MDL000"), "{got:?}");
}

// frob:tests crates/grimble-model/src/keywords.rs::renamed_message
#[test]
fn defer_and_hotfix_are_refused_naming_accept() {
    for kw in ["defer", "hotfix"] {
        let got = findings(&format!("{kw} SYS004 ticket=\"{TICKET}\" because=\"x\";"));
        assert!(
            got.iter()
                .any(|(r, m)| r == "MDL000" && m.contains(kw) && m.contains("accept")),
            "{kw}: {got:?}"
        );
    }
}

// frob:tests crates/grimble-model/src/keywords.rs::renamed_message
#[test]
fn a_top_level_defer_is_refused_naming_accept() {
    let text = "grimble = \"2\";\nmodule m;\ndefer SYS004 on a ticket=\"x\";\n";
    let got: Vec<String> = check_model(
        &ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb"),
    )
    .into_iter()
    .map(|f| f.message)
    .collect();
    assert!(
        got.iter().any(|m| m.contains("`defer` was removed")),
        "{got:?}"
    );
}

// frob:tests crates/grimble-model/src/keywords.rs::renamed_message
#[test]
fn node_excuses_is_refused_naming_exempt() {
    let got = findings("excuses net.listen because=\"x\";");
    assert!(
        got.iter()
            .any(|(r, m)| r == "MDL000" && m.contains("`excuses`") && m.contains("exempt")),
        "{got:?}"
    );
}
