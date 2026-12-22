//! GRL021-GRL025: scope, negative cycles and width (docs/design/shared/grl-v2/04-surface-syntax.md section 5).

use gob_plan::check::{Code, check_file};
use gob_plan::grl::{parse, print};
use gob_text::FileInterner;

fn source(header: &str, body: &str) -> String {
    format!(
        "rule NOPE999 \"t\" {{\n  lang rust\n  {header}\n{body}\n  example fire \"\"\"\n    x\n  \"\"\"\n  example clean \"\"\"\n    y\n  \"\"\"\n  explain \"\"\"\n    e\n\n    ## Remedy\n    r\n  \"\"\"\n}}\n"
    )
}

fn codes_with(header: &str, body: &str) -> Vec<Code> {
    let src = source(header, body);
    let parsed = parse(FileInterner::new().intern("t.grl"), &src);
    assert!(parsed.is_ok(), "{:?}\n{src}", parsed.errors);
    check_file(&parsed.file)
        .iter()
        .filter_map(|d| d.code)
        .collect()
}

fn has(body: &str, code: Code) -> bool {
    codes_with("", body).contains(&code)
}

const V2: [Code; 5] = [
    Code::Grl021,
    Code::Grl022,
    Code::Grl023,
    Code::Grl024,
    Code::Grl025,
];

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/scope.rs::check_rule
#[test]
fn an_unrelated_some_in_a_for_rule_is_grl021() {
    let body = "  for c: call\n  require some d: comment\n  report c \"m\"";
    assert!(has(body, Code::Grl021));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/scope.rs::check_rule
#[test]
fn a_related_some_is_anchored() {
    let body = "  for c: call\n  require some d: comment where d inside c\n  report c \"m\"";
    assert!(!has(body, Code::Grl021));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/scope.rs::check_rule
#[test]
fn a_v1_rule_may_ask_a_global_question() {
    let body = "  find c: call\n  no d: comment\n  report c \"m\"";
    assert!(!codes_with("", body).iter().any(|c| V2.contains(c)));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/scope.rs::check_rule
#[test]
fn or_sides_with_different_variables_are_grl022() {
    let body = "  for c: call\n  require (some a: comment where a inside c) or (some b: comment where b inside c)\n  report c \"m\"";
    assert!(has(body, Code::Grl022));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/scope.rs::check_rule
#[test]
fn or_sides_with_the_same_shape_are_fine() {
    let body = "  for c: call\n  require c.name == \"a\" or c.name == \"b\"\n  report c \"m\"";
    assert!(!has(body, Code::Grl022));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/scope.rs::check_rule
#[test]
fn a_variable_used_before_its_clause_is_grl023() {
    let body = "  for c: call\n  forbid d.name == \"x\"\n  find d: function\n  report c \"m\"";
    assert!(has(body, Code::Grl023));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/scope.rs::check_rule
#[test]
fn a_variable_used_after_its_clause_is_fine() {
    let body = "  for c: call\n  find d: function\n  forbid d.name == \"x\"\n  report c \"m\"";
    assert!(!has(body, Code::Grl023));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cycles.rs::check_rule
#[test]
fn helpers_reading_each_other_through_not_are_grl024() {
    let body =
        "  def a(x) = not b(x)\n  def b(x) = a(x)\n  find c: call\n  where a(c)\n  report c \"m\"";
    assert!(has(body, Code::Grl024));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cycles.rs::check_rule
#[test]
fn the_cycle_diagnostic_names_the_path() {
    let body =
        "  def a(x) = not b(x)\n  def b(x) = a(x)\n  find c: call\n  where a(c)\n  report c \"m\"";
    let src = source("", body);
    let out = gob_plan::check::compile_report("t.grl", &src);
    assert!(
        out.contains("`a` reads `b` (negated); `b` reads `a`"),
        "{out}"
    );
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cycles.rs::check_rule
#[test]
fn a_positive_cycle_or_a_negative_chain_is_not_grl024() {
    let body = "  def a(x) = x.name == \"a\"\n  def b(x) = not a(x)\n  find c: call\n  where b(c)\n  report c \"m\"";
    assert!(!has(body, Code::Grl024));
}

fn wide_body() -> String {
    let vars = ["a", "b", "c", "d", "e"];
    let mut lines: Vec<String> = vars
        .iter()
        .map(|v| format!("  find {v}: function"))
        .collect();
    for (i, x) in vars.iter().enumerate() {
        for y in &vars[i + 1..] {
            lines.push(format!("  where {x}.name == {y}.name"));
        }
    }
    lines.push("  report a \"m\"".to_owned());
    lines.join("\n")
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/width.rs::check_rule
#[test]
fn a_rule_wider_than_the_cap_is_grl025() {
    assert!(has(&wide_body(), Code::Grl025));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/width.rs::check_rule
#[test]
fn allow_width_lifts_the_cap() {
    let codes = codes_with("allow_width 5", &wide_body());
    assert!(!codes.contains(&Code::Grl025), "{codes:?}");
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/width.rs::check_rule
#[test]
fn allow_width_below_the_need_still_fails() {
    assert!(codes_with("allow_width 4", &wide_body()).contains(&Code::Grl025));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/grl/print.rs::print
#[test]
fn allow_width_prints_back() {
    let src = source("allow_width 5", &wide_body());
    let parsed = parse(FileInterner::new().intern("t.grl"), &src);
    assert!(parsed.is_ok(), "{:?}", parsed.errors);
    assert!(print(&parsed.file).contains("allow_width 5"));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/mod.rs::Code.page
#[test]
fn every_new_code_has_an_explain_page() {
    for c in V2 {
        assert!(Code::page(c.as_str()).is_some(), "{}", c.as_str());
    }
}

fn lattice_codes(decls: &str) -> Vec<Code> {
    codes_with(
        decls,
        "  for c: call\n  require some d: comment where d inside c\n  report c \"m\"",
    )
}

// frob:ticket 01MADZGZTK6ZQRERW096ZBD4Y8
// frob:tests crates/gob-plan/src/check/lattice.rs::check_rule
#[test]
fn a_chain_lattice_is_accepted() {
    let codes = lattice_codes("lattice label { public < internal < secret }");
    assert!(!codes.contains(&Code::Grl026), "{codes:?}");
}

// frob:ticket 01MADZGZTK6ZQRERW096ZBD4Y8
// frob:tests crates/gob-plan/src/check/lattice.rs::check_rule
#[test]
fn a_one_member_lattice_is_grl026() {
    assert!(lattice_codes("lattice label { public }").contains(&Code::Grl026));
}

// frob:ticket 01MADZGZTK6ZQRERW096ZBD4Y8
// frob:tests crates/gob-plan/src/check/lattice.rs::check_rule
#[test]
fn a_repeated_member_is_grl026() {
    assert!(lattice_codes("lattice label { a < b < a }").contains(&Code::Grl026));
}

// frob:ticket 01MADZGZTK6ZQRERW096ZBD4Y8
// frob:tests crates/gob-plan/src/check/lattice.rs::check_rule
#[test]
fn a_name_declared_twice_is_grl026() {
    let decls = "lattice l { a < b }\n  lattice l { c < d }";
    assert!(lattice_codes(decls).contains(&Code::Grl026));
}

// frob:ticket 01MADZGZTK6ZQRERW096ZBD4Y8
// frob:tests crates/gob-plan/src/check/lattice.rs::LatticeSort.join
#[test]
fn join_and_meet_follow_the_written_order() {
    let src = source("lattice label { public < internal < secret }", "");
    let parsed = parse(FileInterner::new().intern("t.grl"), &src);
    let sorts = gob_plan::check::sorts_of(&parsed.file.rules[0]);
    let label = &sorts[0];
    assert_eq!(label.join("public", "secret"), Some("secret"));
    assert_eq!(label.meet("internal", "secret"), Some("internal"));
    assert_eq!(label.leq("secret", "public"), Some(false));
    assert_eq!(label.join("public", "nope"), None);
}

// frob:ticket 01MAED4DHQB57YN0YJZWB7HT0H
// frob:tests crates/gob-plan/src/check/lattice.rs::LatticeSort.bottom
#[test]
fn bottom_is_the_first_written_member() {
    let src = source("lattice label { public < internal < secret }", "");
    let parsed = parse(FileInterner::new().intern("t.grl"), &src);
    let sorts = gob_plan::check::sorts_of(&parsed.file.rules[0]);
    assert_eq!(sorts[0].bottom(), Some("public"));
}

// frob:ticket 01MADZGZTK6ZQRERW096ZBD4Y8
// frob:tests crates/gob-plan/src/grl/print.rs::header
#[test]
fn a_lattice_header_prints_and_reparses() {
    let src = source("lattice label { public < secret }", "");
    let parsed = parse(FileInterner::new().intern("t.grl"), &src);
    let printed = print(&parsed.file);
    assert!(
        printed.contains("lattice label { public < secret }"),
        "{printed}"
    );
    let again = parse(FileInterner::new().intern("t.grl"), &printed);
    assert!(again.is_ok(), "{:?}", again.errors);
}
