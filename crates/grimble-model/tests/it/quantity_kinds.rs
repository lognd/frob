//! QZ6: UNIT010 (a dimension that differs only in count bases) and UNIT011 (a declared kind that the
//! value's unit does not have), in here/wants/got/fix/see form (types-quartzite.md 7).

// frob:ticket 01MBB1R48WJMPXHWKA3TKQC9J0

use grimble_model::{ModelFiles, check_model};

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

/// The (rule, message) pairs of every UNIT and DECL finding of `body` under the module header.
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

fn one(body: &str, code: &str) -> String {
    let got = run(body);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, code, "{got:?}");
    got.into_iter().next().unwrap().1
}

// frob:tests crates/grimble-model/src/check/decl/count_base.rs::Checker.count_base_error
#[test]
fn qz6_msg_per_s_against_req_per_s_is_unit010_and_a_size_against_a_duration_stays_unit002() {
    let m = one(
        &format!(
            "declare attr load: [req/s];\n{}",
            node("  attr load = 200[msg/s];\n")
        ),
        "UNIT010",
    );
    for label in ["wants", "got", "why", "fix", "or", "see"] {
        assert!(m.contains(label), "{label} in {m}");
    }
    assert!(m.contains("attr load = 5[req/s];"), "{m}");
    assert!(m.contains("declare a flow with"), "no flow yet: {m}");
    one(
        &format!("declare attr d: [s];\n{}", node("  attr d = 5MiB;\n")),
        "UNIT002",
    );
    one(
        &format!("declare attr d: [s];\n{}", node("  attr d = 5req;\n")),
        "UNIT002",
    );
}

// frob:tests crates/grimble-model/src/check/decl/count_base.rs::Checker.flow_of_dimension
#[test]
fn qz6_the_or_line_names_a_flow_of_the_same_dimension() {
    let body = format!(
        "declare attr load: [req/s];\n{}flow out_f : n writes n {{\n  sends Public;\n  rate 50[msg/s];\n}}\n",
        node("  attr load = 200[msg/s];\n")
    );
    let m = one(&body, "UNIT010");
    assert!(m.contains("`m.out_f`") || m.contains("`out_f`"), "{m}");
    assert!(m.contains("design/model.grmb:"), "{m}");
}

// frob:tests crates/grimble-model/src/quantity_check.rs::quantity_issue
#[test]
fn qz6_a_count_base_clash_at_a_metric_slot_is_unit010() {
    let body = format!("{}claim k {{\n  bound fan_out n <= 5req;\n}}\n", node(""));
    let got = run(&body);
    let m = &got.iter().find(|r| r.0 == "UNIT010").expect("UNIT010").1;
    assert!(m.contains("wants") && m.contains("see"), "{m}");
    assert!(m.contains("fix: write `5`"), "{m}");
    assert!(m.contains("\n  or: "), "{m}");
    let unit2 = run(&format!(
        "{}claim k {{\n  bound fan_out n <= 2s;\n}}\n",
        node("")
    ));
    assert!(unit2.iter().any(|r| r.0 == "UNIT002"), "{unit2:?}");
}

// frob:tests crates/grimble-model/src/check/decl/kind_mismatch.rs::Checker.kind_error
#[test]
fn qz6_a_value_of_another_kind_than_declared_is_unit011() {
    let m = one(
        &format!(
            "declare attr at: [s]<instant>;\n{}",
            node("  attr at = 5s;\n")
        ),
        "UNIT011",
    );
    for label in ["wants", "got", "why", "fix", "or", "see"] {
        assert!(m.contains(label), "{label} in {m}");
    }
    assert!(m.contains("an instant") && m.contains("a duration"), "{m}");
    assert!(m.contains("[s]<duration>"), "{m}");
}

// frob:tests crates/grimble-model/src/check/decl/kind_mismatch.rs::kind_clash
#[test]
fn qz6_a_matching_kind_is_clean_and_an_unknown_kind_is_only_decl001() {
    for ty in ["[s]<duration>", "[ms]<duration>", "[s]"] {
        let body = format!("declare attr at: {ty};\n{}", node("  attr at = 5s;\n"));
        assert!(run(&body).is_empty(), "{ty}: {:?}", run(&body));
    }
    let got = run(&format!(
        "declare attr at: [s]<wobble>;\n{}",
        node("  attr at = 5s;\n")
    ));
    assert!(got.iter().all(|r| r.0 != "UNIT011"), "{got:?}");
}
