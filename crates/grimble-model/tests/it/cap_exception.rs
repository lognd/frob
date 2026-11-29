//! Exceptions have one shape: `accept RULE [atom=..] [at=..] owner=ID until=DATE because="..."`.
//! A capability exception also names its atom; guard rules cannot be excepted; a horizon caps `until=`
//! (MDL013; tickets ~YCMSS and audit 16 F3 ~39CKVKD).

// frob:ticket 01M5XNNHN8RQ6486GS073YMCSS
// frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD

use grimble_model::{ModelFiles, check_model};

fn with_rules(model: ModelFiles) -> ModelFiles {
    model
        .with_rule("CAP001")
        .with_rule("CAP002")
        .with_rule("CAP003")
        .with_rule("CAP005")
        .with_rule("CAP006")
        .with_rule("CAP007")
        .with_rule("CAP009")
}

fn findings_of(model: &ModelFiles) -> Vec<String> {
    check_model(model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "MDL013")
        .map(|f| f.message)
        .collect()
}

/// The MDL013 messages `check_model` yields for a node whose body is `body`.
fn exception_findings(body: &str) -> Vec<String> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  {body}\n}}\n"
    );
    findings_of(&with_rules(
        ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb"),
    ))
}

/// As [`exception_findings`], with the accept horizon of `today` and `max` days.
fn horizon_findings(body: &str, today: &str, max: u32) -> Vec<String> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  {body}\n}}\n"
    );
    findings_of(&with_rules(
        ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb")
            .with_accept_horizon(today, max),
    ))
}

const FULL: &str = "owner=lognd until=2999-01-01 because=\"x\"";

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn accept_cap001_without_an_atom_is_an_error() {
    let got = exception_findings(&format!("accept CAP001 {FULL};"));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("atom="), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn accept_without_an_expiry_is_an_error() {
    let got = exception_findings("accept CAP001 atom=\"process.spawn\" owner=lognd because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("until="), "{got:?}");
    let got = exception_findings("accept CAP003 owner=lognd because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("until="), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn accept_without_an_owner_is_an_error() {
    let got =
        exception_findings("accept CAP001 atom=\"process.spawn\" until=2999-01-01 because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("owner="), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_blank_because_is_an_error() {
    let got = exception_findings(
        "accept CAP001 atom=\"net.connect\" owner=lognd until=2999-01-01 because=\" \";",
    );
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("because"), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn an_owner_is_an_identifier_or_an_email() {
    for ok in [
        "lognd",
        "team-sec",
        "a.b@example.com",
        "\"a.b@example.com\"",
    ] {
        let got = exception_findings(&format!(
            "accept CAP001 atom=\"process.spawn\" owner={ok} until=2999-01-01 because=\"x\";"
        ));
        assert!(got.is_empty(), "{ok}: {got:?}");
    }
    for bad in ["\"\"", "\"two words\"", "\"@x.com\"", "\"a@b\"", "\"7up\""] {
        let got = exception_findings(&format!(
            "accept CAP001 atom=\"process.spawn\" owner={bad} until=2999-01-01 because=\"x\";"
        ));
        assert_eq!(got.len(), 1, "{bad}: {got:?}");
    }
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn accept_cap001_with_the_full_shape_is_clean() {
    let got = exception_findings(&format!("accept CAP001 atom=\"process.spawn\" {FULL};"));
    assert!(got.is_empty(), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn defer_cap001_needs_the_atom_too() {
    let ticket = "01M3ZEH3S0PG61C2AEBM691F69";
    let got = exception_findings(&format!(
        "defer CAP001 ticket=\"{ticket}\" until=2999-01-01 because=\"x\";"
    ));
    assert_eq!(got.len(), 1, "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn guard_rules_cannot_be_excepted_and_the_message_names_the_fix() {
    for rule in [
        "CAP005", "CAP006", "CAP007", "MDL008", "MDL013", "MDL016", "SYS003",
    ] {
        let got = exception_findings(&format!("accept {rule} {FULL};"));
        let guard: Vec<_> = got.iter().filter(|m| m.contains("guard rule")).collect();
        assert_eq!(guard.len(), 1, "{rule}: {got:?}");
        assert!(guard[0].contains("instead"), "{rule}: {got:?}");
    }
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn other_rules_take_the_same_shape() {
    let got = exception_findings(&format!("accept CAP003 {FULL};"));
    assert!(got.is_empty(), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn an_accept_past_the_horizon_is_an_error() {
    let body = "accept CAP003 owner=lognd until=2027-03-01 because=\"x\";";
    let got = horizon_findings(body, "2026-11-29", 90);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("90 days"), "{got:?}");
    let ok = "accept CAP003 owner=lognd until=2027-02-26 because=\"x\";";
    assert!(horizon_findings(ok, "2026-11-29", 90).is_empty());
    assert!(horizon_findings(body, "2026-11-29", 200).is_empty());
}
