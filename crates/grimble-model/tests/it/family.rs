//! The one-variable family (comptime.md 2.5, slice CT5): `never A: I uses ATOM [where EXPR]` and
//! `never A: I depends on REF [where EXPR]` lower to one member per implementer, each equal to its hand-written twin.

// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8

use std::fmt::Write as _;

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;
use grimble_model::{ModelFiles, check_model};

const NODES: &[(&str, &str)] = &[("a", "2"), ("b", "1"), ("c", "1"), ("d", "0"), ("u", "")];

fn model(flows: &[(&str, &str)], claims: &str) -> String {
    let mut s =
        String::from("grimble = \"2\";\nmodule m;\ninterface layered {\n  attr layer: int;\n}\n");
    for (n, layer) in NODES {
        writeln!(s, "node {n} : trusted {{\n  clearance Secret;").unwrap();
        if !layer.is_empty() {
            writeln!(s, "  implements layered;\n  attr layer = {layer};").unwrap();
        }
        s.push_str("}\n");
    }
    for (i, (a, b)) in flows.iter().enumerate() {
        write!(s, "flow f{i} : {a} writes {b} {{\n  sends Public;\n}}\n").unwrap();
    }
    s.push_str(claims);
    s
}

/// (rule, severity, message) of every finding whose rule starts with `prefix`, sorted.
fn findings(text: &str, prefix: &str) -> Vec<(String, String, String)> {
    let files = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    let mut out: Vec<_> = check_model(&files)
        .into_iter()
        .filter(|f| f.rule.to_string().starts_with(prefix))
        .map(|f| (f.rule.to_string(), format!("{:?}", f.severity), f.message))
        .collect();
    out.sort();
    out
}

/// Drop the `(attr K ...)` note a member adds.
fn without_note(m: &str) -> String {
    match (m.find(" (attr "), m.find(") ")) {
        (Some(i), Some(j)) if i < j => format!("{}{}", &m[..i], &m[j + 1..]),
        _ => m.to_owned(),
    }
}

// frob:tests crates/grimble-model/src/check/family.rs::family_members
#[test]
fn a_depends_family_has_the_findings_of_its_twins() {
    let fam = "claim fence {\n  never A: layered depends on a where attr layer of A <= 1;\n}\n";
    let twins = "claim t_a {\n  never a depends on a;\n}\nclaim t_b {\n  never b depends on a;\n}\nclaim t_c {\n  never c depends on a;\n}\n";
    for flows in [
        vec![("b", "a")],
        vec![("b", "c"), ("c", "a")],
        vec![("a", "d"), ("u", "a")],
        vec![],
    ] {
        let got: Vec<_> = findings(&model(&flows, fam), "CLAIM")
            .into_iter()
            .map(|(r, s, m)| (r, s, without_note(&m)))
            .collect();
        let want = findings(&model(&flows, twins), "CLAIM");
        assert_eq!(got, want, "flows {flows:?}");
    }
}

// frob:tests crates/grimble-model/src/family.rs::lower_family
#[test]
fn members_are_the_implementers_the_condition_admits() {
    let m = model(
        &[("b", "a")],
        "claim fence {\n  never A: layered depends on a where attr layer of A <= 1;\n}\n",
    );
    let f = findings(&m, "CLAIM");
    assert_eq!(f.len(), 1, "{f:?} {:?}", findings(&m, ""));
    let files = ModelFiles::new().with_file("design/model.grmb", m.as_bytes());
    let anchors: Vec<_> = check_model(&files)
        .iter()
        .filter_map(|f| f.member.clone())
        .collect();
    assert!(
        anchors.iter().all(|a| a.anchor.contains("fence[")),
        "{anchors:?}"
    );
}

// frob:tests crates/grimble-model/src/family.rs::lower_family
#[test]
fn a_family_with_no_member_is_vacuous() {
    let m = model(
        &[],
        "claim fence {\n  never A: layered depends on a where attr layer of A = 9;\n}\n",
    );
    let f = findings(&m, "MDL009");
    assert_eq!(f.len(), 1, "{f:?} {:?}", findings(&m, ""));
    assert!(f[0].2.contains("where-vacuous"), "{f:?}");
}

// frob:tests crates/grimble-model/src/check/family.rs::family_members
#[test]
fn an_unknown_interface_is_mdl006() {
    let m = model(&[], "claim k {\n  never A: layerd depends on a;\n}\n");
    let f = findings(&m, "MDL006");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].2.contains("layerd"), "{f:?}");
}

// frob:tests crates/grimble-model/src/check/family.rs::family_members
#[test]
fn an_unknown_end_is_mdl006() {
    let m = model(&[], "claim k {\n  never A: layered depends on ghost;\n}\n");
    assert_eq!(findings(&m, "MDL006").len(), 1);
}

// frob:tests crates/grimble-model/src/check/family.rs::family_members
#[test]
fn a_condition_that_is_not_a_bool_or_names_another_variable_is_refused() {
    let m = model(
        &[],
        "claim k {\n  never A: layered depends on a where attr layer of A;\n}\n",
    );
    assert_eq!(findings(&m, "DECL006").len(), 1);
    let m = model(
        &[],
        "claim k {\n  never A: layered depends on a where attr layer of A <= attr layer of B;\n}\n",
    );
    assert!(!findings(&m, "MDL009").is_empty());
}

// frob:tests crates/grimble-model/src/check/family.rs::family_members
#[test]
fn a_uses_family_defers_each_member_to_the_binding() {
    let m = model(
        &[],
        "claim k {\n  never A: layered uses net.connect where attr layer of A <= 1;\n}\n",
    );
    assert!(findings(&m, "MDL").is_empty(), "{:?}", findings(&m, "MDL"));
    assert!(findings(&m, "DECL").is_empty());
}

// frob:tests crates/grimble-model/src/text.rs::clause_text
#[test]
fn a_family_prints_and_reparses_to_itself() {
    for src in [
        "never A: layered uses net.connect;",
        "never A: layered uses net.connect where attr layer of A <= 1;",
        "never A: layered depends on a;",
        "never A: layered depends on a where attr layer of A <= 1;",
    ] {
        let text = format!("grimble = \"2\";\nmodule m;\nclaim k {{\n  {src}\n}}\n");
        let once = format_file(&parse_file("m.grmb", text.as_bytes())).unwrap();
        assert!(once.contains(src), "{once}");
        let twice = format_file(&parse_file("m.grmb", once.as_bytes())).unwrap();
        assert_eq!(once, twice);
    }
}

// frob:tests crates/grimble-model/src/parse/expr.rs::family_uses
#[test]
fn a_uses_family_refuses_arguments_and_except_via() {
    for src in [
        "never A: layered uses net.connect(\"h:1\");",
        "never A: layered uses net.connect except via \"src/a.rs::f\";",
    ] {
        let parsed = parse_file(
            "m.grmb",
            format!("grimble = \"2\";\nmodule m;\nclaim k {{\n  {src}\n}}\n").as_bytes(),
        );
        assert!(parsed.is_damaged() || !parsed.diags.is_empty(), "{src}");
        let text = format!("{:?}", parsed.diags);
        assert!(text.contains("wants") && text.contains("fix"), "{text}");
    }
}

const ACC: &str = "owner=\"me\" until=2099-01-01 because=\"legacy\"";

fn accept_findings(accepts: &str) -> Vec<(String, String, String)> {
    let m = model(
        &[],
        &format!(
            "claim fence {{\n  never A: layered depends on a where attr layer of A <= 1;\n}}\n{accepts}\n"
        ),
    );
    let mut all = findings(&m, "MDL006");
    all.extend(findings(&m, "MDL009"));
    all
}

// frob:tests crates/grimble-model/src/where_claim.rs::accept_target
#[test]
fn accept_names_one_member_of_a_family() {
    assert!(accept_findings(&format!("accept CLAIM003 on fence[b] {ACC};")).is_empty());
}

// frob:tests crates/grimble-model/src/where_claim.rs::accept_target
#[test]
fn accept_on_the_family_is_refused() {
    let parent = accept_findings(&format!("accept CLAIM003 on fence {ACC};"));
    assert_eq!(parent.len(), 1, "{parent:?}");
    assert_eq!(parent[0].0, "MDL009");
    assert!(
        parent[0].2.contains("fence[b]") || parent[0].2.contains("[X]"),
        "{parent:?}"
    );
}

// frob:tests crates/grimble-model/src/where_claim.rs::accept_target
#[test]
fn accept_on_a_non_member_is_refused() {
    let other = accept_findings(&format!("accept CLAIM003 on fence[u] {ACC};"));
    assert_eq!(other.len(), 1, "{other:?}");
    assert_eq!(other[0].0, "MDL006");
}
