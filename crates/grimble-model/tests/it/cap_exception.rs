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
        .with_rule("CAP005")
        .with_rule("CAP006")
        .with_rule("CAP007")
        .with_rule("CAP009")
        .with_rule("SYS005")
        .with_rule("SYS013")
        .with_rule("CLAIM003")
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
    assert!(got[0].contains("for ATOM"), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn accept_cap001_without_an_expiry_is_an_error() {
    let got = exception_findings("accept CAP001 for clock owner=lognd because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("until="), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn accept_sys005_without_an_expiry_is_an_error() {
    let got = exception_findings("accept SYS005 owner=lognd because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("until="), "{got:?}");
}

// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn an_accept_with_only_a_ticket_is_well_formed() {
    let got = exception_findings(
        "accept CAP001 for clock owner=lognd ticket=\"01M9ZS7Y3X3FTAXK25GNHG4F3T\" because=\"x\";",
    );
    assert!(got.is_empty(), "{got:?}");
}

// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn an_accept_with_both_exits_is_well_formed() {
    let got = exception_findings(
        "accept CAP001 for clock owner=lognd until=2999-01-01 ticket=\"01M9ZS7Y3X3FTAXK25GNHG4F3T\" because=\"x\";",
    );
    assert!(got.is_empty(), "{got:?}");
}

// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn an_accept_with_neither_exit_is_a_permanent_acceptance_and_an_error() {
    let got = exception_findings("accept CAP001 for clock owner=lognd because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("exit"), "{got:?}");
}

// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_malformed_ticket_exit_is_an_error() {
    let got =
        exception_findings("accept CAP001 for clock owner=lognd ticket=\"T-12\" because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("ticket"), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn accept_without_an_owner_is_an_error() {
    let got = exception_findings("accept CAP001 for clock until=2999-01-01 because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("owner="), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_blank_because_is_an_error() {
    let got = exception_findings(
        "accept CAP001 for net.connect owner=lognd until=2999-01-01 because=\" \";",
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
            "accept CAP001 for clock owner={ok} until=2999-01-01 because=\"x\";"
        ));
        assert!(got.is_empty(), "{ok}: {got:?}");
    }
    for bad in ["\"\"", "\"two words\"", "\"@x.com\"", "\"a@b\"", "\"7up\""] {
        let got = exception_findings(&format!(
            "accept CAP001 for clock owner={bad} until=2999-01-01 because=\"x\";"
        ));
        assert_eq!(got.len(), 1, "{bad}: {got:?}");
    }
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn accept_cap001_with_the_full_shape_is_clean() {
    let got = exception_findings(&format!("accept CAP001 for clock {FULL};"));
    assert!(got.is_empty(), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn accept_cap001_needs_the_atom_and_an_owner_too() {
    let ticket = "01M3ZEH3S0PG61C2AEBM691F69";
    let got = exception_findings(&format!(
        "accept CAP001 ticket=\"{ticket}\" until=2999-01-01 because=\"x\";"
    ));
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got.iter().any(|m| m.contains("for ATOM")), "{got:?}");
    assert!(got.iter().any(|m| m.contains("owner=")), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn exempt_of_a_cap_rule_names_the_may_grant() {
    let got = exception_findings("exempt CAP001 owner=lognd because=\"x\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("may"), "{got:?}");
}

// frob:ticket 01M8MRTCNNMQX8XJKW2JPWCPHW
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn accept_with_a_ticket_of_a_cap_rule_obeys_owner_and_horizon() {
    let ticket = "01M3ZEH3S0PG61C2AEBM691F69";
    {
        let kw = "accept";
        let ok = format!(
            "{kw} CAP001 for clock ticket=\"{ticket}\" owner=lognd until=2027-02-26 because=\"x\";"
        );
        assert!(horizon_findings(&ok, "2026-11-29", 90).is_empty(), "{kw}");
        let far = ok.replace("2027-02-26", "2027-03-01");
        let got = horizon_findings(&far, "2026-11-29", 90);
        assert_eq!(got.len(), 1, "{kw}: {got:?}");
        assert!(got[0].contains("90 days") && got[0].contains(kw), "{got:?}");
        let anon = ok.replace("owner=lognd ", "");
        let got = horizon_findings(&anon, "2026-11-29", 90);
        assert_eq!(got.len(), 1, "{kw}: {got:?}");
        assert!(got[0].contains("owner="), "{got:?}");
    }
}

// frob:ticket 01M8MRTCNNMQX8XJKW2JPWCPHW
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_repeated_key_in_an_exception_clause_is_an_error() {
    let body = "accept CAP001 for clock owner=lognd owner=other until=2999-01-01 because=\"x\";";
    let got = exception_findings(body);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("twice"), "{got:?}");
}

/// How many "kind test" MDL008 findings a `kind test` node owning `owns` raises.
// frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
fn kind_test_findings(owns: &str) -> usize {
    let text = format!(
        "grimble = \"2\";
module m;
node t : trusted {{
  kind test;
  owns \"{owns}\";
}}
"
    );
    check_model(&with_rules(
        ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb"),
    ))
    .into_iter()
    .filter(|f| f.rule.to_string() == "MDL008" && f.message.contains("kind test"))
    .count()
}

// frob:ticket 01M8MRTCNNMQX8XJKW2JPWCPHW
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_kind_test_node_owning_production_code_is_an_error() {
    assert_eq!(kind_test_findings("src/**"), 1);
    assert_eq!(kind_test_findings("tests/**"), 0);
}

// frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_kind_test_node_may_own_any_test_convention() {
    for owns in [
        "**/*.spec.ts",
        "web/e2e/**",
        "crates/x/tests/**",
        "pkg/test_*.py",
        "a/mocks/**",
    ] {
        assert_eq!(kind_test_findings(owns), 0, "{owns}");
    }
}

// frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_test_word_inside_a_production_name_is_not_a_test_path() {
    assert_eq!(kind_test_findings("src/contest/**"), 1);
    assert_eq!(kind_test_findings("src/latest/**"), 1);
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn guard_rules_cannot_be_excepted_and_the_message_names_the_fix() {
    for rule in [
        "CAP005", "CAP006", "CAP007", "MDL008", "MDL013", "MDL016", "SYS003", "PLAN046",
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
    let got = exception_findings(&format!("accept SYS005 {FULL};"));
    assert!(got.is_empty(), "{got:?}");
}

// frob:ticket 01M8MYGK6VP15DVFY43D3DG495
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_capability_accept_inside_a_policy_is_an_error() {
    let text = format!(
        "grimble = \"2\";\nmodule m;\npolicy p {{\n  accept CAP001 for fs.write {FULL};\n}}\nnode a : trusted {{\n owns \"src/**\";\n use p;\n}}\n"
    );
    let got = findings_of(&with_rules(
        ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb"),
    ));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("inside a policy"), "{got:?}");
}

// frob:ticket 01M8MYGK6VP15DVFY43D3DG495
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_reserved_word_used_as_a_name_is_reported_once() {
    let text = "grimble = \"2\";\nmodule m;\nnode flow : trusted {\n  owns \"src/**\";\n}\nnode b : trusted {\n  owns \"x/**\";\n}\nclaim c {\n  never flow flows to b;\n  flow flows to b;\n}\n";
    let all = check_model(
        &ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb"),
    );
    let reserved = all
        .iter()
        .filter(|f| f.message.contains("reserved word"))
        .count();
    assert_eq!(
        reserved,
        1,
        "{:?}",
        all.iter().map(|f| &f.message).collect::<Vec<_>>()
    );
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn an_accept_past_the_horizon_is_an_error() {
    let body = "accept SYS005 owner=lognd until=2027-03-01 ticket=\"01MAF60DWFK002AVR9411QE91E\" because=\"x\";";
    let got = horizon_findings(body, "2026-11-29", 90);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("90 days"), "{got:?}");
    let ok = "accept SYS005 owner=lognd until=2027-02-26 ticket=\"01MAF60DWFK002AVR9411QE91E\" because=\"x\";";
    assert!(horizon_findings(ok, "2026-11-29", 90).is_empty());
    assert!(horizon_findings(body, "2026-11-29", 200).is_empty());
}

// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
// frob:tests crates/grimble-model/src/keywords.rs::renamed_message
#[test]
fn the_old_unknown_callee_atom_is_refused_with_its_new_name() {
    let got = exception_findings(&format!(
        "accept CAP001 for \"unknown-callee\" at \"src/a.sh\" reason=\"unresolved-edge\" {FULL};"
    ));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("`unknown-callee` was renamed to `unbounded-effect/<cause>`"),
        "{got:?}"
    );
}

// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn an_unbounded_effect_atom_names_a_known_cause() {
    let at = "at \"src/a.sh\" reason=\"unresolved-edge\"";
    for cause in ["bounded-candidates", "opaque-value", "unvouched-dependency"] {
        let got = exception_findings(&format!(
            "accept CAP001 for \"unbounded-effect/{cause}\" {at} {FULL};"
        ));
        assert!(got.is_empty(), "{cause}: {got:?}");
    }
    let bare = exception_findings(&format!(
        "accept CAP001 for \"unbounded-effect\" {at} {FULL};"
    ));
    assert!(
        bare.len() == 1 && bare[0].contains("needs its cause"),
        "{bare:?}"
    );
    let bad = exception_findings(&format!(
        "accept CAP001 for \"unbounded-effect/elsewhere\" {at} {FULL};"
    ));
    assert!(
        bad.len() == 1 && bad[0].contains("names no cause"),
        "{bad:?}"
    );
}

// frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn an_unmodelled_edge_rule_may_vouch_a_fitting_reason_and_a_site() {
    for reason in ["unresolved-edge", "may-only-owner"] {
        let got = exception_findings(&format!(
            "accept SYS013 at \"src/**\" owner=lognd ticket=\"01M9ZS7Y3X3FTAXK25GNHG4F3T\" because=\"x\" reason=\"{reason}\";"
        ));
        assert!(got.is_empty(), "{reason}: {got:?}");
    }
}

// frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_vouch_on_any_other_rule_is_refused_so_a_claim_never_passes_unseen() {
    for rule in ["CLAIM003", "SYS005"] {
        let got = exception_findings(&format!(
            "accept {rule} at \"src/**\" owner=lognd ticket=\"01M9ZS7Y3X3FTAXK25GNHG4F3T\" because=\"x\" reason=\"unresolved-edge\";"
        ));
        assert_eq!(got.len(), 1, "{rule}: {got:?}");
        assert!(got[0].contains("cannot carry `reason=`"), "{got:?}");
    }
}

// frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_reason_that_does_not_fit_the_rule_is_refused() {
    let got = exception_findings(
        "accept SYS013 at \"src/**\" owner=lognd ticket=\"01M9ZS7Y3X3FTAXK25GNHG4F3T\" because=\"x\" reason=\"no-detector\";",
    );
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("does not fit"), "{got:?}");
}

// frob:ticket 01MAF60DWFK002AVR9411QE91E
// frob:tests crates/grimble-model/src/check.rs::check_model
/// With the horizon in force (a real `grimble check`) an accept without a ticket is MDL013; with one it is clean.
#[test]
fn an_accept_without_a_ticket_is_mdl013_under_the_horizon() {
    let bare = "accept CAP001 for clock owner=lognd until=2026-12-30 because=\"x\";";
    let got = horizon_findings(bare, "2026-12-22", 90);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("no `ticket="), "{got:?}");
    let ticketed = "accept CAP001 for clock owner=lognd until=2026-12-30 ticket=\"01MAF60DWFK002AVR9411QE91E\" because=\"x\";";
    assert!(horizon_findings(ticketed, "2026-12-22", 90).is_empty());
    // Without the horizon (a bare model check) the ticket is not demanded.
    assert!(exception_findings(bare).is_empty());
}

// frob:ticket 01MAF60DWFK002AVR9411QE91E
// frob:tests crates/grimble-model/src/check.rs::check_model
/// A far-future `until` stays MDL013 even with a ticket.
#[test]
fn a_far_future_accept_with_a_ticket_is_still_mdl013() {
    let far = "accept CAP001 for clock owner=lognd until=2030-01-01 ticket=\"01MAF60DWFK002AVR9411QE91E\" because=\"x\";";
    let got = horizon_findings(far, "2026-12-22", 90);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("days out"), "{got:?}");
}
