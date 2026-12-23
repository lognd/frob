//! Language v2 slice L3 (language-v2.md 8): every production parses and prints, the unbuilt ones
//! are refused by check as MDL000 `not-built` naming the slice, and the old spellings of 3.7 are
//! refused with a fix line.

// frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;
use grimble_model::{ModelFiles, check_model};

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

fn node(body: &str) -> String {
    format!(
        "{HEAD}node a : trusted {{\n  owns \"src/**\";\n  {body}\n}}\nnode b : trusted {{\n  owns \"lib/**\";\n}}\n"
    )
}

fn refusals(src: &str) -> String {
    let model = ModelFiles::new()
        .with_file("design/model.grmb", src.as_bytes())
        .with_root("design/model.grmb");
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "MDL000")
        .map(|f| f.message)
        .collect::<Vec<_>>()
        .join("\n")
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
// frob:tests crates/grimble-model/src/fmt.rs::format_file
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn every_unbuilt_production_round_trips_and_is_refused_naming_its_slice() {
    let cases = [
        ("key \"k1\";", "L10"),
        ("offers latency = 5;", "DS"),
        ("needs latency <= 5;", "DS"),
        ("needs latency >= 5;", "DS"),
        ("may fs.write via \"src/a.rs::f\";", "L10"),
    ];
    for (body, slice) in cases {
        let src = node(body);
        let parsed = parse_file("design/model.grmb", src.as_bytes());
        assert!(!parsed.is_damaged(), "{body}: {:?}", parsed.diags);
        let once = format_file(&parsed).expect("formats");
        let twice =
            format_file(&parse_file("design/model.grmb", once.as_bytes())).expect("formats");
        assert_eq!(once, twice, "{body} is not a fmt fixed point");
        let msg = refusals(&src);
        assert!(
            msg.contains("not-built")
                && msg.contains(if slice == "DS" {
                    "distributed-stacks"
                } else {
                    slice
                }),
            "{body}: expected a not-built refusal naming {slice}: {msg}"
        );
    }
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn every_old_spelling_is_refused_with_a_fix_line() {
    let cases = [
        ("forbid fs.write;", "never uses"),
        ("provides fs.write via \"src/a.rs::f\";", "offers"),
        ("exports a;", "exports"),
        ("retention 5;", "retention"),
        ("a reaches b;", "flows to"),
        (
            "accept CAP001 atom=\"clock\" owner=lognd until=2999-01-01 because=\"x\";",
            "for ATOM",
        ),
        ("bound width 3 <= 5;", "width"),
        ("versioning scheme=semver;", "versioning("),
        ("deletes x;", "erases"),
        ("waive CAP001;", "exempt"),
    ];
    for (body, fix) in cases {
        let parsed = parse_file("design/model.grmb", node(body).as_bytes());
        assert!(parsed.is_damaged(), "{body} must be refused");
        let msg = format!("{:?}", parsed.diags);
        assert!(
            msg.contains(fix),
            "{body}: fix line should mention {fix}: {msg}"
        );
    }
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn plan_respellings_and_unbuilt_plan_forms() {
    let ok = format!(
        "{HEAD}system s {{\n  actor u : human;\n  goal u {{ attr dimension = action; buy; }}\n  step u.go;\n  step system.pay;\n  scenario sc satisfies u.buy {{\n    erases pii everywhere within 30d;\n    u.go -> system.pay via f -> end ok;\n  }}\n  impl system.pay for sc {{ handler \"src/p.rs::pay\"; cli check \"src/c.rs::run\"; }}\n}}\n"
    );
    let parsed = parse_file("design/model.grmb", ok.as_bytes());
    assert!(!parsed.is_damaged(), "{:?}", parsed.diags);
    let once = format_file(&parsed).expect("formats");
    assert!(
        once.contains("satisfies u.buy") && once.contains("handler \"src/p.rs::pay\""),
        "{once}"
    );
    let twice = format_file(&parse_file("design/model.grmb", once.as_bytes())).expect("formats");
    assert_eq!(once, twice);
    for (bad, fix) in [
        (
            "scenario sc realizes u.buy { u.go -> end ok; }",
            "satisfies",
        ),
        (
            "impl system.pay for sc { handler = \"x.rs::f\"; }",
            "no `=`",
        ),
    ] {
        let src = format!(
            "{HEAD}system s {{\n  actor u : human;\n  goal u {{ attr dimension = action; buy; }}\n  step u.go;\n  step system.pay;\n  scenario sc satisfies u.buy {{ u.go -> end ok; }}\n  {bad}\n}}\n"
        );
        let msg = format!(
            "{:?}",
            parse_file("design/model.grmb", src.as_bytes()).diags
        );
        assert!(msg.contains(fix), "{bad}: {msg}");
    }
}

// frob:ticket 01MA5DR08428SVB225X3K8SCFH
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn bound_fan_out_is_read_not_refused() {
    let src = format!(
        "{HEAD}node b : trusted {{\n  owns \"lib/**\";\n}}\nclaim k {{\n  bound fan_out b <= 5;\n}}\n"
    );
    assert!(refusals(&src).is_empty(), "{}", refusals(&src));
}

// frob:ticket 01M7EXWGBSCZVX1GTJYFJDDGRC
// frob:tests crates/grimble-model/src/plan_check/path.rs::via_findings
#[test]
fn hop_via_is_read_and_an_unknown_flow_is_mdl006() {
    let src = format!(
        "{HEAD}system s {{\n  actor u : human;\n  goal u {{ attr dimension = action; buy; }}\n  step u.go;\n  step system.pay;\n  scenario sc satisfies u.buy {{ u.go -> system.pay via f -> end ok; }}\n}}\n"
    );
    assert!(!refusals(&src).contains("L7"), "{}", refusals(&src));
    let model = ModelFiles::new()
        .with_file("design/model.grmb", src.as_bytes())
        .with_root("design/model.grmb");
    let found = check_model(&model);
    assert!(
        found.iter().any(|f| f.rule.to_string() == "MDL006"
            && f.message.contains("`f` does not resolve to a flow")),
        "{found:?}"
    );
}

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
// frob:tests crates/grimble-model/src/parse/plan.rs::erases_clause
#[test]
fn erases_in_a_scenario_is_read_not_refused() {
    let src = format!(
        "{HEAD}system s {{\n  actor u : human;\n  goal u {{ attr dimension = action; buy; }}\n  step u.go;\n  scenario sc satisfies u.buy {{\n    erases Pii everywhere within 30d;\n    u.go -> end ok;\n  }}\n}}\n"
    );
    assert!(!refusals(&src).contains("not-built"), "{}", refusals(&src));
}

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
// frob:tests crates/grimble-model/src/fmt/plan.rs::pclause_text
#[test]
fn erases_prints_in_one_spelling() {
    let src = format!(
        "{HEAD}system s {{\n  actor u : human;\n  goal u {{ attr dimension = action; buy; }}\n  step u.go;\n  scenario sc satisfies u.buy {{\n    erases   Pii everywhere within 30d;\n    u.go -> end ok;\n  }}\n}}\n"
    );
    let once = format_file(&parse_file("design/model.grmb", src.as_bytes())).expect("formats");
    assert!(
        once.contains("erases Pii everywhere within 30 d;"),
        "{once}"
    );
}

// frob:ticket 01MA567N6YHPAX0DQZJ7AZX5KH
// frob:tests crates/grimble-model/src/parse/unbuilt.rs::misplaced_survives
#[test]
fn survives_outside_a_node_or_variant_is_a_not_built_refusal() {
    let top = format!("{HEAD}node b : trusted {{\n  owns \"lib/**\";\n}}\ng survives b;\n");
    let goal = format!("{HEAD}system s {{\n  goal g {{\n    survives f.a;\n    v;\n  }}\n}}\n");
    for src in [top, goal] {
        let parsed = parse_file("design/model.grmb", src.as_bytes());
        let msg = format!("{:?}", parsed.diags);
        assert!(
            parsed.is_damaged() && msg.contains("misplaced") && !msg.contains("expected an item"),
            "{msg}"
        );
    }
}

/// The findings of `src` as `RULE: message` lines.
fn all_findings(src: &str) -> String {
    let model = ModelFiles::new()
        .with_file("design/model.grmb", src.as_bytes())
        .with_root("design/model.grmb");
    check_model(&model)
        .into_iter()
        .map(|f| format!("{}: {}", f.rule, f.message))
        .collect::<Vec<_>>()
        .join("\n")
}

fn flow(body: &str) -> String {
    format!(
        "{HEAD}node a : trusted {{\n  owns \"src/**\";\n  clearance Secret;\n}}\nnode b : trusted {{\n  owns \"lib/**\";\n  clearance Secret;\n}}\nflow f : a calls b {{\n  sends Public;\n  returns Public;\n  {body}\n}}\n"
    )
}

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:tests crates/grimble-model/src/check.rs::flow_grant_within_only
// frob:tests crates/grimble-model/src/parse/unbuilt.rs::only_clause
#[test]
fn a_flow_may_carry_grants_and_a_slot_only_that_round_trips() {
    let src = flow("only (table=\"orders\");\n  may db.query(table=\"orders\") because=\"r\";");
    let parsed = parse_file("design/model.grmb", src.as_bytes());
    assert!(!parsed.is_damaged(), "{:?}", parsed.diags);
    let once = format_file(&parsed).expect("formats");
    assert!(once.contains("only (table=\"orders\")"), "{once}");
    let twice = format_file(&parse_file("design/model.grmb", once.as_bytes())).expect("formats");
    assert_eq!(once, twice);
    let found = all_findings(&src);
    assert!(
        !found.contains("not-built") && !found.contains("MDL008"),
        "{found}"
    );
}

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
// frob:tests crates/grimble-model/src/check.rs::flow_grant_within_only
#[test]
fn a_flow_grant_outside_the_slot_only_is_refused_and_a_bad_slot_is_refused() {
    let found = all_findings(&flow(
        "only (table=\"orders\");\n  may db.query(table=\"users\") because=\"r\";",
    ));
    assert!(found.contains("wider than the `only"), "{found}");
    let found = all_findings(&flow("only (nonsense=\"x\");"));
    assert!(found.contains("MDL008: `only (nonsense"), "{found}");
}

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
// frob:tests crates/grimble-model/src/parse.rs::clause_kind
// frob:tests crates/grimble-model/src/check.rs::ships_with
#[test]
fn ships_with_is_read_prints_back_and_names_real_nodes() {
    let src = node("ships with b;");
    let parsed = parse_file("design/model.grmb", src.as_bytes());
    assert!(!parsed.is_damaged(), "{:?}", parsed.diags);
    let once = format_file(&parsed).expect("formats");
    assert!(once.contains("ships with b;"), "{once}");
    let twice = format_file(&parse_file("design/model.grmb", once.as_bytes())).expect("formats");
    assert_eq!(once, twice);
    let found = all_findings(&src);
    assert!(
        !found.contains("not-built") && !found.contains("MDL006") && !found.contains("MDL009"),
        "{found}"
    );
}

// frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
// frob:tests crates/grimble-model/src/check.rs::ships_with
#[test]
fn ships_with_an_unknown_node_or_itself_or_outside_a_node_is_refused() {
    assert!(all_findings(&node("ships with nope;")).contains("MDL006"));
    assert!(all_findings(&node("ships with a;")).contains("MDL009"));
    let outside = format!("{HEAD}system s {{\n  ships with b;\n}}\n");
    assert!(
        !parse_file("design/model.grmb", outside.as_bytes())
            .diags
            .is_empty()
            || all_findings(&outside).contains("not valid"),
        "{}",
        all_findings(&outside)
    );
}

// frob:tests crates/grimble-model/src/parse.rs::offers
// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
#[test]
fn offers_retention_parses_prints_and_checks_while_other_dimensions_stay_refused() {
    let src = node("offers retention = 7 d;\n  offers retention(backup) = 30 d;");
    let parsed = parse_file("design/model.grmb", src.as_bytes());
    assert!(!parsed.is_damaged(), "{:?}", parsed.diags);
    let once = format_file(&parsed).expect("formats");
    assert!(
        once.contains("offers retention = 7 d;")
            && once.contains("offers retention(backup) = 30 d;"),
        "{once}"
    );
    let twice = format_file(&parse_file("design/model.grmb", once.as_bytes())).expect("formats");
    assert_eq!(once, twice);
    assert_eq!(refusals(&src), "", "{src}");
    let bad = refusals(&node("offers rpo = 5 min;"));
    assert!(
        bad.contains("not built"),
        "other dimensions stay refused: {bad}"
    );
}
