//! Cost class and width of a rule (docs/design/shared/grl-v2/03-core.md section 4.2).

use gob_plan::check::{CostClass, cost_of, over_width_cap};
use gob_plan::grl::parse;
use gob_text::FileInterner;

fn cost(body: &str) -> gob_plan::check::Cost {
    let src = format!(
        "rule NOPE999 \"t\" {{\n  lang rust\n{body}\n  explain \"\"\"\n    e\n\n    ## Remedy\n    r\n  \"\"\"\n}}\n"
    );
    let parsed = parse(FileInterner::new().intern("t.grl"), &src);
    assert!(parsed.is_ok(), "{:?}\n{src}", parsed.errors);
    cost_of(&parsed.file.rules[0])
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cost/mod.rs::cost_of
#[test]
fn one_subject_is_c0() {
    let c = cost("  find c: call\n  report c \"m\"");
    assert_eq!((c.class, c.width), (CostClass::C0, 1));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cost/mod.rs::cost_of
#[test]
fn containment_join_is_c1() {
    let c = cost("  find c: call\n  find f: function\n  where c inside f\n  report c \"m\"");
    assert_eq!((c.class, c.width), (CostClass::C1, 2));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cost/mod.rs::cost_of
#[test]
fn comparison_join_is_c2() {
    let c =
        cost("  find a: function\n  find b: function\n  where a.name == b.name\n  report a \"m\"");
    assert_eq!((c.class, c.width), (CostClass::C2, 2));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cost/mod.rs::cost_of
#[test]
fn a_triangle_is_c3_width_3() {
    let body = "  find a: function\n  find b: function\n  find c: function\n  where a.name == b.name\n  where b.name == c.name\n  where c.name == a.name\n  report a \"m\"";
    let c = cost(body);
    assert_eq!((c.class, c.width), (CostClass::C3, 3));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cost/mod.rs::cost_of
#[test]
fn a_closure_is_c4() {
    let body = "  find f: function\n  find g: function\n  where f reaches g via calls within 4\n  report f \"m\"";
    let c = cost(body);
    assert_eq!((c.class, c.closures), (CostClass::C4, 1));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cost/mod.rs::cost_of
#[test]
fn a_filter_naming_an_outer_variable_joins() {
    let body = "  find a: function\n  find b: function where b.name == a.name\n  report a \"m\"";
    assert_eq!(cost(body).class, CostClass::C2);
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cost/mod.rs::over_width_cap
#[test]
fn five_variables_in_a_clique_break_the_pack_cap() {
    let names = ["a", "b", "c", "d", "e"];
    let mut lines: Vec<String> = names
        .iter()
        .map(|n| ["  find ", n, ": function"].concat())
        .collect();
    for (i, x) in names.iter().enumerate() {
        for y in &names[i + 1..] {
            lines.push(["  where ", x, ".name == ", y, ".name"].concat());
        }
    }
    lines.push("  report a \"m\"".to_owned());
    let body = lines.join("\n");
    let c = cost(&body);
    assert_eq!((c.class, c.width), (CostClass::C4, 5));
    assert!(over_width_cap(&c, None));
    assert!(!over_width_cap(&c, Some(5)));
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
// frob:tests crates/gob-plan/src/check/cost/mod.rs::over_width_cap
#[test]
fn an_override_cannot_lower_the_cap() {
    let c = cost("  find c: call\n  report c \"m\"");
    assert!(!over_width_cap(&c, Some(0)));
}
