//! CT2: `interface`, `implements` and the I1 to I7 checks (comptime.md 4, 11).

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use grimble_model::{ModelFiles, check_model, format_file, parse_file};

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

/// The (rule, message) pairs of every finding of `body` under the module header.
fn run(body: &str) -> Vec<(String, String)> {
    let text = format!("{HEAD}{body}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| {
            let r = f.rule.to_string();
            r.starts_with("DECL") || r.starts_with("UNIT") || r == "MDL006"
        })
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

fn fmt(src: &str) -> String {
    let p = parse_file("m.grmb", src.as_bytes());
    assert!(p.diags.is_empty(), "{:?}", p.diags);
    format_file(&p).expect("formats")
}

fn one(body: &str, code: &str) -> String {
    let got = run(body);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, code, "{got:?}");
    got.into_iter().next().unwrap().1
}

const CRATE: &str = "interface crate_node {\n  attr crate: str;\n  attr layer: int in 0..=8;\n  optional attr note: str;\n}\n";

fn node(name: &str, body: &str) -> String {
    format!("node {name} : trusted {{\n  clearance Secret;\n{body}}}\n")
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.collect_interfaces
#[test]
fn a_node_that_implements_and_sets_every_member_is_clean() {
    let body = format!(
        "{CRATE}{}",
        node(
            "n",
            "  implements crate_node;\n  attr crate = \"a\";\n  attr layer = 3;\n"
        )
    );
    assert!(run(&body).is_empty(), "{:?}", run(&body));
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.member_missing
#[test]
fn m2_a_node_lacking_members_lists_every_one_of_them() {
    let body = format!("{CRATE}{}", node("n", "  implements crate_node;\n"));
    let m = one(&body, "DECL010");
    assert!(
        m.contains("node `n` implements crate_node but is missing 2 of its 3 attrs"),
        "{m}"
    );
    assert!(
        m.contains("attr crate: str; attr layer: int in 0..=8"),
        "{m}"
    );
    assert!(
        m.contains("(interface crate_node, design/model.grmb:"),
        "{m}"
    );
    assert!(
        m.contains("add to n:  attr crate = \"...\";  attr layer = N;"),
        "{m}"
    );
    assert!(m.contains("never read as 0"), "{m}");
    assert!(m.contains("frob explain DECL010"), "{m}");
    assert!(
        !m.contains("note: "),
        "an optional member is not missing: {m}"
    );
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.member_missing
#[test]
fn the_has_line_names_the_members_the_node_does_set() {
    let body = format!(
        "{CRATE}{}",
        node("n", "  implements crate_node;\n  attr crate = \"a\";\n")
    );
    let m = one(&body, "DECL010");
    assert!(m.contains("missing 1 of its 3 attrs"), "{m}");
    assert!(m.contains("has     attr crate"), "{m}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.member_missing
#[test]
fn an_optional_member_may_be_left_out() {
    let body = format!(
        "{CRATE}{}",
        node(
            "n",
            "  implements crate_node;\n  attr crate = \"a\";\n  attr layer = 1;\n"
        )
    );
    assert!(run(&body).is_empty());
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.outside_interface
#[test]
fn m14_an_interface_key_on_a_non_implementer_is_decl013() {
    let body = format!("{CRATE}{}", node("n", "  attr layer = 0;\n"));
    let m = one(&body, "DECL013");
    assert!(
        m.contains("node `n` sets `attr layer`, but only nodes that implement crate_node may"),
        "{m}"
    );
    assert!(
        m.contains("if n should implement crate_node: add `implements crate_node;`"),
        "{m}"
    );
    assert!(m.contains("and also set attr crate"), "{m}");
    assert!(
        m.contains("if it should not: delete `attr layer = 0;`"),
        "{m}"
    );
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.outside_interface
#[test]
fn a_non_node_setting_an_interface_key_is_decl013_too() {
    let body = format!(
        "{CRATE}{}flow f : n calls n {{ attr layer = 0; }}\n",
        node("n", "")
    );
    let got = run(&body);
    assert!(got.iter().any(|g| g.0 == "DECL013"), "{got:?}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.super_unlisted
#[test]
fn m19_a_super_not_listed_is_decl016() {
    let body = format!(
        "{CRATE}interface rc : crate_node {{\n  attr extra: str;\n}}\n{}",
        node(
            "n",
            "  implements rc;\n  attr extra = \"x\";\n  attr crate = \"a\";\n  attr layer = 1;\n"
        )
    );
    let m = one(&body, "DECL016");
    assert!(m.contains("node `n` implements rc, which extends crate_node, but does not say `implements crate_node;`"), "{m}");
    assert!(m.contains("add `implements crate_node;` to n"), "{m}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.super_unlisted
#[test]
fn listing_the_super_too_is_clean_and_supers_are_transitive() {
    let body = format!(
        "{CRATE}interface rc : crate_node {{\n  attr extra: str;\n}}\ninterface rr : rc {{\n}}\n{}",
        node(
            "n",
            "  implements rr;\n  implements rc;\n  implements crate_node;\n  attr extra = \"x\";\n  attr crate = \"a\";\n  attr layer = 1;\n"
        )
    );
    assert!(run(&body).is_empty(), "{:?}", run(&body));
    let body = format!(
        "{CRATE}interface rc : crate_node {{\n  attr extra: str;\n}}\ninterface rr : rc {{\n}}\n{}",
        node(
            "n",
            "  implements rr;\n  implements rc;\n  attr extra = \"x\";\n  attr crate = \"a\";\n  attr layer = 1;\n"
        )
    );
    let got = run(&body);
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got[0].1.contains("implements rr, which extends crate_node"),
        "{got:?}"
    );
    assert!(
        got[1].1.contains("implements rc, which extends crate_node"),
        "{got:?}"
    );
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.implements_twice
#[test]
fn listing_an_interface_twice_is_decl018() {
    let body = format!(
        "{CRATE}{}",
        node(
            "n",
            "  implements crate_node;\n  implements crate_node;\n  attr crate = \"a\";\n  attr layer = 1;\n"
        )
    );
    let m = one(&body, "DECL018");
    assert!(
        m.contains("node `n` says `implements crate_node;` twice"),
        "{m}"
    );
    assert!(m.contains("delete this line"), "{m}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.check_supers
#[test]
fn an_interface_cycle_is_decl007_once() {
    let body = "interface a : b {\n}\ninterface b : c {\n}\ninterface c : a {\n}\n";
    let m = one(body, "DECL007");
    assert!(m.contains("a -> b -> c -> a"), "{m}");
    assert!(m.contains("frob explain DECL007"), "{m}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.cycle_error
#[test]
fn an_interface_extending_itself_is_decl007() {
    let m = one("interface a : a {\n}\n", "DECL007");
    assert!(m.contains("extends itself"), "{m}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.unknown_interface
#[test]
fn an_unknown_interface_is_mdl006_with_the_closest_name() {
    let body = format!("{CRATE}{}", node("n", "  implements crate_nod;\n"));
    let m = one(&body, "MDL006");
    assert!(m.contains("which is not an interface"), "{m}");
    assert!(m.contains("closest"), "{m}");
    assert!(m.contains("`crate_node`"), "{m}");
    assert!(m.contains("frob explain MDL006"), "{m}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.unknown_interface
#[test]
fn an_unknown_super_is_mdl006() {
    let m = one("interface a : nothing {\n}\n", "MDL006");
    assert!(m.contains("interface `a` extends `nothing`"), "{m}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.collect_interfaces
#[test]
fn i5_a_key_in_two_interfaces_is_decl014() {
    let body = "interface a {\n  attr stage: int;\n}\ninterface b {\n  attr stage: str;\n}\n";
    let m = one(body, "DECL014");
    assert!(m.contains("`stage`"), "{m}");
    assert!(m.contains("(interface a)"), "{m}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.interface_twice
#[test]
fn an_interface_named_twice_is_decl014() {
    let m = one("interface a {\n}\ninterface a {\n}\n", "DECL014");
    assert!(m.contains("interface `a` is declared twice"), "{m}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.collect_interfaces
#[test]
fn an_interface_key_is_judged_like_any_declared_key() {
    let body = format!(
        "{CRATE}{}",
        node(
            "n",
            "  implements crate_node;\n  attr crate = \"a\";\n  attr layer = 9;\n"
        )
    );
    let m = one(&body, "DECL004");
    assert!(m.contains("layer"), "{m}");
}

// frob:tests crates/grimble-model/src/check/interface.rs::Checker.node_facts
#[test]
fn extend_node_unions_implements_and_attrs_with_the_declaration() {
    let body = format!(
        "{CRATE}{}extend node n {{\n  implements crate_node;\n  attr layer = 2;\n}}\n",
        node("n", "  attr crate = \"a\";\n")
    );
    assert!(run(&body).is_empty(), "{:?}", run(&body));
}

// frob:tests crates/grimble-model/src/check/interface.rs::is_pack_file
#[test]
fn i7_implements_in_a_pack_file_is_decl019() {
    let text = format!(
        "{HEAD}{CRATE}{}",
        node(
            "n",
            "  implements crate_node;\n  attr crate = \"a\";\n  attr layer = 1;\n"
        )
    );
    let model = ModelFiles::new().with_file("packs/p/model.grmb", text.as_bytes());
    let got: Vec<_> = check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "DECL019")
        .collect();
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0]
            .message
            .contains("not by the model that owns the node"),
        "{}",
        got[0].message
    );
}

// frob:tests crates/grimble-model/src/fmt.rs::format_file
#[test]
fn interfaces_and_implements_round_trip_through_fmt() {
    let src = format!(
        "{HEAD}interface a : b {{\n  attr k: int in 0..=8;\n  optional attr o: [s];\n}}\n{}",
        node("n", "  implements a;\n")
    );
    let once = fmt(&src);
    let twice = fmt(&once);
    assert_eq!(once, twice);
    assert!(once.contains("interface a : b {"), "{once}");
    assert!(once.contains("optional attr o: [s];"), "{once}");
}

// frob:tests crates/grimble-model/src/parse/interface.rs::Parser.interface_member
#[test]
fn a_default_in_an_interface_member_is_refused() {
    let text = format!("{HEAD}interface a {{\n  attr k: int = 3;\n}}\n");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    let got = check_model(&model);
    assert!(got.iter().any(|f| f.message.contains("default")), "{got:?}");
}

// U1: a node that sets no member while claiming the interface must fail loudly, never pass silently.
// frob:tests crates/grimble-model/src/check/interface.rs::Checker.check_implements
#[test]
fn u1_an_implementer_with_no_members_fails_loudly() {
    let body = format!("{CRATE}{}", node("n", "  implements crate_node;\n"));
    let got = run(&body);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "DECL010");
    assert!(
        got[0].1.contains("crate: str") && got[0].1.contains("layer: int"),
        "{}",
        got[0].1
    );
}

// frob:tests crates/grimble-model/src/explain_view.rs::interface
#[test]
fn explain_interface_lists_members_implementers_and_offenders() {
    let body = format!(
        "{CRATE}{}{}",
        node(
            "good",
            "  implements crate_node;\n  attr crate = \"a\";\n  attr layer = 1;\n"
        ),
        node("bad", "  attr layer = 2;\n")
    );
    let text = format!("{HEAD}{body}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    let all = grimble_model::explain_view::interface(&model, None).join("\n");
    assert!(
        all.contains("interfaces (1):") && all.contains("crate_node"),
        "{all}"
    );
    assert!(all.contains("3 attrs, 1 implemented"), "{all}");
    let one = grimble_model::explain_view::interface(&model, Some("crate_node")).join("\n");
    assert!(one.contains("optional attr note: str"), "{one}");
    assert!(one.contains("implemented by (1):\n  good"), "{one}");
    assert!(one.contains("bad   sets layer (DECL013)"), "{one}");
    let none = grimble_model::explain_view::interface(&model, Some("nope")).join("\n");
    assert!(none.contains("no interface `nope`"), "{none}");
}
