//! Comptime slice 7a: `fail` rules, `some`/`no` quantifiers, message terms, EVAL003 and DECL011 (comptime.md 2.4, 7, 11.7).

// frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W

use grimble_model::{ModelFiles, check_model};

const HEAD: &str = "grimble = \"2\";\nmodule m;\ninterface crate_node {\n  attr crate: str;\n  attr layer: int in 0..=8;\n}\n";

fn node(name: &str, layer: u8) -> String {
    format!(
        "node {name} : trusted {{\n  clearance Secret;\n  implements crate_node;\n  attr crate = \"{name}\";\n  attr layer = {layer};\n}}\n"
    )
}

fn run(body: &str) -> Vec<(String, String)> {
    let text = format!("{HEAD}{body}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| {
            let r = f.rule.to_string();
            r.starts_with("DECL")
                || r.starts_with("MDL")
                || r.starts_with("PARSE")
                || r.starts_with("EVAL")
        })
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

fn one(body: &str, code: &str) -> String {
    let got = run(body);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, code, "{got:?}");
    got.into_iter().next().unwrap().1
}

// frob:tests crates/grimble-model/src/check/fail_rule.rs::Checker.evaluate_fail
#[test]
fn m8_a_fail_rule_whose_condition_holds_quotes_the_authors_message_and_the_first_witness() {
    let body = format!(
        "{}{}{}fail \"{{n}} is too high\" when some n: crate_node where not attr layer of n <= 4;\n",
        node("zed", 6),
        node("alpha", 5),
        node("low", 1)
    );
    let m = one(&body, "EVAL003");
    println!("{m}");
    assert!(
        m.starts_with("fail rule says: \"alpha is too high\""),
        "{m}"
    );
    assert!(m.contains("see     frob explain EVAL003"), "{m}");
}

// frob:tests crates/grimble-model/src/check/fail_rule.rs::Checker.fail_rule
#[test]
fn a_fail_rule_whose_condition_does_not_hold_prints_nothing() {
    let body = format!(
        "{}{}fail \"too high\" when some n: crate_node where not attr layer of n <= 4;\n",
        node("a", 1),
        node("b", 2)
    );
    assert_eq!(run(&body), vec![]);
}

// frob:tests crates/grimble-model/src/check/fail_rule.rs::Checker.fail_rule
#[test]
fn no_holds_when_nothing_matches() {
    let body = format!(
        "{}fail \"needs a deep crate\" when no n: crate_node where attr layer of n = 0;\n",
        node("a", 1)
    );
    let m = one(&body, "EVAL003");
    assert!(
        m.starts_with("fail rule says: \"needs a deep crate\""),
        "{m}"
    );
}

// frob:tests crates/grimble-model/src/parse/fail_rule.rs::Parser.assert_near_miss
#[test]
fn assert_and_friends_are_refused_with_the_fail_form() {
    for w in ["assert", "static_assert", "require", "ensure"] {
        let got = run(&format!("{}{w} \"m\" when true;\n", node("a", 1)));
        assert_eq!(got.len(), 1, "{w}: {got:?}");
        assert!(got[0].1.contains("fail \"m\" when not"), "{w}: {got:?}");
    }
}

// frob:tests crates/grimble-model/src/check/where_expr.rs::Checker.ambiguous_name
#[test]
fn m5_a_short_name_for_two_nodes_is_ambiguous() {
    let body = format!(
        "{HEAD_NODES}fail \"io is too high\" when not attr layer of io <= 2;\n",
        HEAD_NODES = "system lithos {\n  node io : trusted {\n    clearance Secret;\n    implements crate_node;\n    attr crate = \"x\";\n    attr layer = 1;\n  }\n}\nsystem toolchain {\n  node io : trusted {\n    clearance Secret;\n    implements crate_node;\n    attr crate = \"y\";\n    attr layer = 1;\n  }\n}\n"
    );
    let got = run(&body);
    println!("{got:?}");
    assert!(
        got.iter()
            .any(|(r, m)| r == "DECL011" && m.contains("`lithos.io` and `toolchain.io`")),
        "{got:?}"
    );
}
