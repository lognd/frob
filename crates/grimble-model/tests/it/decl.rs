//! CT1: `declare attr` and the DECL002-004/014 checks (comptime.md 3, 6, 11).

// frob:ticket 01MBAH824487KEMWJR9PFTD2RV

use grimble_model::{ModelFiles, check_model, explain_view};

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

/// The (rule, message) pairs of every finding of `body` under the module header.
fn run(body: &str) -> Vec<(String, String)> {
    let text = format!("{HEAD}{body}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| {
            let r = f.rule.to_string();
            r.starts_with("DECL") || r.starts_with("UNIT")
        })
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

fn node(attrs: &str) -> String {
    format!("node n : trusted {{\n  clearance Secret;\n{attrs}}}\n")
}

fn codes(body: &str) -> Vec<String> {
    run(body).into_iter().map(|r| r.0).collect()
}

fn one(body: &str, code: &str) -> String {
    let got = run(body);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, code, "{got:?}");
    got.into_iter().next().unwrap().1
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.declared_attr
#[test]
fn a_declared_key_with_a_fitting_value_is_clean() {
    let body = format!(
        "declare attr layer: int in 0..=8;\n{}",
        node("  attr layer = 3;\n")
    );
    assert!(run(&body).is_empty());
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.undeclared
#[test]
fn m17_a_typo_is_decl002_with_the_closest_declared_key() {
    let body = format!(
        "declare attr layer: int in 0..=8;\n{}",
        node("  attr layre = 3;\n")
    );
    let m = one(&body, "DECL002");
    assert!(m.contains("layre"), "{m}");
    assert!(m.contains("closest"), "{m}");
    assert!(m.contains("layer"), "{m}");
    assert!(m.contains("frob explain DECL002"), "{m}");
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.undeclared
#[test]
fn u6_an_undeclared_key_with_no_neighbour_says_how_to_declare_it() {
    let m = one(&node("  attr zzzzzzzz = 3;\n"), "DECL002");
    assert!(m.contains("declare attr zzzzzzzz"), "{m}");
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.declared_attr
#[test]
fn m1_and_u4_a_string_for_an_int_is_decl003_with_the_fix() {
    let body = format!(
        "declare attr layer: int in 0..=8;\n{}",
        node("  attr layer = \"3\";\n")
    );
    let m = one(&body, "DECL003");
    assert!(m.contains("wants"), "{m}");
    assert!(m.contains("int in 0..=8"), "{m}");
    assert!(m.contains("declared at design/model.grmb:3:"), "{m}");
    assert!(m.contains("attr layer = 3;"), "{m}");
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.declared_attr
#[test]
fn u5_a_fraction_for_an_int_is_decl003() {
    let body = format!("declare attr n: int;\n{}", node("  attr n = 3.5;\n"));
    one(&body, "DECL003");
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.declared_attr
#[test]
fn u3_a_bare_word_for_a_str_is_decl003() {
    let body = format!("declare attr s: str;\n{}", node("  attr s = hello;\n"));
    one(&body, "DECL003");
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.declared_attr
#[test]
fn u2_a_marker_under_a_non_flag_is_decl003() {
    let body = format!("declare attr s: str;\n{}", node("  attr s;\n"));
    one(&body, "DECL003");
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.declared_attr
#[test]
fn a_flag_takes_no_value_and_a_flag_marker_is_clean() {
    let ok = format!("declare attr f: flag;\n{}", node("  attr f;\n"));
    assert!(run(&ok).is_empty());
    let bad = format!("declare attr f: flag;\n{}", node("  attr f = 1;\n"));
    one(&bad, "DECL003");
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.declared_attr
#[test]
fn m9_a_value_outside_the_range_is_decl004() {
    let body = format!(
        "declare attr layer: int in 0..=8;\n{}",
        node("  attr layer = 9;\n")
    );
    let m = one(&body, "DECL004");
    assert!(m.contains("0..=8"), "{m}");
    assert!(m.contains('9'), "{m}");
}

// frob:tests crates/grimble-model/src/check/decl.rs::judge
#[test]
fn each_range_shape_bounds_its_own_side() {
    let half = "declare attr h: int in 0..8;\n";
    assert!(run(&format!("{half}{}", node("  attr h = 7;\n"))).is_empty());
    one(&format!("{half}{}", node("  attr h = 8;\n")), "DECL004");
    let from = "declare attr f: int in 2..;\n";
    assert!(run(&format!("{from}{}", node("  attr f = 99;\n"))).is_empty());
    one(&format!("{from}{}", node("  attr f = 1;\n")), "DECL004");
    let upto = "declare attr u: int in ..=4;\n";
    assert!(run(&format!("{upto}{}", node("  attr u = -3;\n"))).is_empty());
    one(&format!("{upto}{}", node("  attr u = 5;\n")), "DECL004");
}

// frob:tests crates/grimble-model/src/check/decl.rs::judge
#[test]
fn a_string_set_admits_its_members_only() {
    let set = "declare attr tier: \"a\" | \"b\";\n";
    assert!(run(&format!("{set}{}", node("  attr tier = \"a\";\n"))).is_empty());
    let m = one(
        &format!("{set}{}", node("  attr tier = \"c\";\n")),
        "DECL004",
    );
    assert!(m.contains("\"a\" | \"b\""), "{m}");
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.collect_declarations
#[test]
fn m3_a_quantity_of_the_wrong_dimension_is_unit002_with_its_declaration() {
    let body = format!(
        "declare attr timeout: [s];\n{}",
        node("  attr timeout = 5KiB;\n")
    );
    let m = one(&body, "UNIT002");
    assert!(m.contains("declared at design/model.grmb:3:"), "{m}");
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.declared_attr
#[test]
fn a_std_metric_key_keeps_its_dimension_and_unit002_fires() {
    let m = one(&node("  attr delay = 5MiB;\n"), "UNIT002");
    assert!(m.contains("std"), "{m}");
    assert!(run(&node("  attr delay = 5s;\n")).is_empty());
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.collect_declarations
#[test]
fn a_quantity_bound_of_another_dimension_is_unit002() {
    assert_eq!(
        codes("declare attr t: [s] in 1KiB..=2KiB;\n"),
        ["UNIT002", "UNIT002"]
    );
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.collect_declarations
#[test]
fn m15_a_key_declared_twice_is_decl014_naming_the_first() {
    let m = one("declare attr k: int;\ndeclare attr k: str;\n", "DECL014");
    assert!(m.contains("design/model.grmb:3:"), "{m}");
    one("declare attr k: int;\ndeclare attr k: int;\n", "DECL014");
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.collect_declarations
#[test]
fn redeclaring_a_std_key_is_decl014() {
    let c = codes("declare attr delay: [s];\n");
    assert_eq!(c, ["DECL014"]);
}

// frob:tests crates/grimble-model/src/check/decl.rs::Checker.plan_attrs
#[test]
fn an_attr_in_a_plan_clause_is_checked_too() {
    let body = "system s {\n  attr nope = 1;\n}\n";
    assert_eq!(codes(body), ["DECL002"]);
}

// frob:tests crates/grimble-model/src/fmt.rs::format_file
#[test]
fn declare_attr_round_trips_through_fmt() {
    let src = format!(
        "{HEAD}\ndeclare attr a: int in 0..=8;\n\ndeclare attr b: [s] in 1s..=2s;\n\ndeclare attr c: list<str>;\n\ndeclare attr d: \"x\" | \"y\";\n\ndeclare attr e: flag;\n"
    );
    let out = grimble_model::fmt::format_file(&grimble_model::parse::parse_file(
        "design/m.grmb",
        src.as_bytes(),
    ))
    .expect("formats");
    assert_eq!(out, src);
}

// frob:tests crates/grimble-model/src/parse/declare.rs::declare_attr
#[test]
fn malformed_declarations_are_parse_errors() {
    for bad in [
        "declare attr k: int in 5..1;\n",
        "declare attr k: int in 0.5..=2;\n",
        "declare attr k: number in 0..5;\n",
        "declare attr k: str in 0..=5;\n",
        "declare attr k: list<list<int>>;\n",
        "declare attr k;\n",
    ] {
        let text = format!("{HEAD}{bad}");
        let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
        let errs: Vec<_> = check_model(&model)
            .into_iter()
            .filter(|f| f.rule.to_string() == "MDL000")
            .collect();
        assert!(!errs.is_empty(), "{bad} parsed");
    }
}

// frob:tests crates/grimble-model/src/check/decl.rs::attrs_page
#[test]
fn explain_attrs_lists_declared_keys_and_suggests_the_missing_ones() {
    let text = format!(
        "{HEAD}declare attr layer: int in 0..=8;\n{}",
        node("  attr tmo = 5s;\n  attr layer = 1;\n")
    );
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    let plain = explain_view::attrs(&model, false).join("\n");
    assert!(plain.contains("layer"), "{plain}");
    assert!(plain.contains("tmo"), "{plain}");
    assert!(plain.contains("delay"), "{plain}");
    assert!(!plain.contains("declare attr tmo"), "{plain}");
    let sug = explain_view::attrs(&model, true).join("\n");
    assert!(sug.contains("declare attr tmo: [s];"), "{sug}");
}

// frob:ticket 01MBAVT30616ZRD5Y13CF0NG4X
// frob:tests crates/grimble-model/src/check/decl/range.rs::Checker.half_open
#[test]
fn qz4_a_half_open_quantity_range_is_unit014_with_the_closed_fix() {
    let m = one("declare attr d: [s] in 0ms..500ms;\n", "UNIT014");
    assert!(m.contains("0ms..=500ms"), "{m}");
    assert!(
        m.contains("wants") && m.contains("got") && m.contains("fix"),
        "{m}"
    );
}

// frob:tests crates/grimble-model/src/check/decl/range.rs::Checker.bare_bound
#[test]
fn qz4_a_bare_bound_on_a_quantity_range_is_unit003_at_the_number() {
    let m = one("declare attr d: [s] in 0..=500ms;\n", "UNIT003");
    assert!(m.contains("write `0s`"), "{m}");
    assert_eq!(
        codes("declare attr d: [s] in 1..=2;\n"),
        ["UNIT003", "UNIT003"]
    );
}

// frob:tests crates/grimble-model/src/check/decl/range.rs::Checker.prefix_case
#[test]
fn qz4_ends_differing_only_in_prefix_case_are_unit012_with_three_readings() {
    let m = one("declare attr d: [s] in 1ms..=5Ms;\n", "UNIT012");
    assert!(m.contains("0.001s") && m.contains("5000000s"), "{m}");
    assert!(
        m.contains("`1ms..=5ms`") && m.contains("`1Ms..=5Ms`"),
        "{m}"
    );
    assert!(run("declare attr d: [s] in 1ms..=5ms;\n").is_empty());
}

// frob:tests crates/grimble-model/src/check/decl.rs::judge
#[test]
fn qz4_the_one_sided_quantity_forms_and_the_int_half_open_range_stay_legal() {
    for ok in [
        "declare attr a: [s] in 0ms..;\n",
        "declare attr b: [s] in ..=500ms;\n",
        "declare attr c: int in 0..8;\n",
    ] {
        assert!(run(ok).is_empty(), "{ok}");
    }
    let half = "declare attr h: int in 0..8;\n";
    assert!(run(&format!("{half}{}", node("  attr h = 7;\n"))).is_empty());
    one(&format!("{half}{}", node("  attr h = 8;\n")), "DECL004");
}

// frob:tests crates/grimble-model/src/parse/declare.rs::attr_range
#[test]
fn qz4_a_half_open_number_range_is_still_a_parse_error() {
    let text = format!("{HEAD}declare attr n: number in 0..5;\n");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    assert!(
        check_model(&model)
            .iter()
            .any(|f| f.rule.to_string() == "MDL000")
    );
}

/// The MDL000 messages of `body` under the module header.
fn parse_errors(body: &str) -> Vec<String> {
    let text = format!("{HEAD}{body}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "MDL000")
        .map(|f| f.message)
        .collect()
}

// frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
// frob:tests crates/grimble-model/src/check/decl/quantity_type.rs::Checker.representation
#[test]
fn qz5_a_representation_on_a_quantity_type_is_unit016_with_the_unit_alone_as_the_fix() {
    let m = one("declare attr d: [s]<u32>;\n", "UNIT016");
    assert!(m.contains("write `[s]`"), "{m}");
    assert!(
        m.contains("wants") && m.contains("got") && m.contains("fix") && m.contains("see"),
        "{m}"
    );
    assert_eq!(codes("declare attr d: [s]<f64>;\n"), ["UNIT016"]);
    assert_eq!(codes("declare attr d: [s]<duration><u8>;\n"), ["UNIT016"]);
    assert_eq!(parse_errors("declare attr d: list<[s]<u32>>;\n").len(), 1);
}

// frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
// frob:tests crates/grimble-model/src/check/decl.rs::judge
#[test]
fn qz5_s_and_ms_are_one_type_and_a_kind_word_is_allowed() {
    for ty in ["[s]", "[ms]", "[s]<duration>"] {
        let body = format!("declare attr d: {ty};\n{}", node("  attr d = 2s;\n"));
        assert!(run(&body).is_empty(), "{ty}");
        let body = format!("declare attr d: {ty};\n{}", node("  attr d = 250ms;\n"));
        assert!(run(&body).is_empty(), "{ty}");
    }
    one(
        &format!("declare attr d: [ms];\n{}", node("  attr d = 5MiB;\n")),
        "UNIT002",
    );
}

// frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
// frob:tests crates/grimble-model/src/check/decl/quantity_type.rs::Checker.kind_word
#[test]
fn qz5_an_unknown_kind_is_decl001_and_a_second_kind_is_a_parse_error() {
    let m = one("declare attr d: [s]<nope>;\n", "DECL001");
    assert!(m.contains("duration"), "{m}");
    assert_eq!(
        parse_errors("declare attr d: [s]<duration><instant>;\n").len(),
        1
    );
}

// frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
// frob:tests crates/grimble-model/src/parse/declare.rs::not_a_type
#[test]
fn qz5_a_unit_written_without_brackets_is_mdl000_naming_the_bracketed_type() {
    let m = parse_errors("declare attr d: s;\n");
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].contains("`[s]`"), "{m:?}");
}

// frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
// frob:tests crates/grimble-model/src/check/decl.rs::DeclTable.std_metric
#[test]
fn qz5_the_std_pack_declares_delay_and_period_as_seconds() {
    let ok = node("  attr delay = 5ms;\n  attr period = 2h;\n");
    assert!(run(&ok).is_empty());
    let bad = node("  attr delay = 5MiB;\n");
    assert!(codes(&bad).contains(&"UNIT002".to_owned()));
}

// frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
// frob:tests crates/grimble-model/src/fmt.rs::format_file
#[test]
fn qz5_a_kinded_quantity_type_round_trips_through_fmt() {
    let src = format!("{HEAD}\ndeclare attr a: [s]<duration> in 1s..=2s;\n");
    let out = grimble_model::fmt::format_file(&grimble_model::parse::parse_file(
        "design/m.grmb",
        src.as_bytes(),
    ))
    .expect("formats");
    assert_eq!(out, src);
}
