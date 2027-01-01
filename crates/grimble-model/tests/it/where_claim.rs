//! The `where` claim (claim-compaction.md 4.1 to 4.3): parse, format, lowering to one `never X rel Y` member per
//! ordered pair, and the equivalence of the compact claim with its hand-written twins (Q1, Q2).

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;
use grimble_model::{ModelFiles, check_model};

const FENCE: &str = "never A depends on B where attr layer of A <= attr layer of B;";

/// A module of `nodes` (name, layer text) and `flows` (from, to) written as `writes` flows, then `claims`.
fn model(nodes: &[(&str, &str)], flows: &[(&str, &str)], claims: &str) -> String {
    let mut s = String::from("grimble = \"2\";\nmodule m;\n");
    for (n, layer) in nodes {
        s.push_str(&format!("node {n} : trusted {{\n  clearance Secret;\n"));
        if !layer.is_empty() {
            s.push_str(&format!("  attr layer = {layer};\n"));
        }
        s.push_str("}\n");
    }
    for (i, (a, b)) in flows.iter().enumerate() {
        s.push_str(&format!(
            "flow f{i} : {a} writes {b} {{\n  sends Public;\n}}\n"
        ));
    }
    s.push_str(claims);
    s
}

/// (rule, severity, message) of every finding whose rule starts with `prefix`.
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

/// A message without the `(attr K a <= b)` note a member adds.
fn without_note(m: &str) -> String {
    match (m.find(" (attr "), m.find(") ")) {
        (Some(i), Some(j)) if i < j => format!("{}{}", &m[..i], &m[j + 1..]),
        _ => m.to_owned(),
    }
}

/// The hand-written twins of the fence over numeric layers: one `never X depends on Y` per ordered pair with layer(X) <= layer(Y).
fn twins(nodes: &[(&str, &str)]) -> String {
    let mut s = String::new();
    for (x, lx) in nodes.iter().filter(|n| !n.1.is_empty()) {
        for (y, ly) in nodes.iter().filter(|n| !n.1.is_empty()) {
            let (a, b): (f64, f64) = (lx.parse().unwrap(), ly.parse().unwrap());
            if x != y && a <= b {
                s.push_str(&format!(
                    "claim t_{x}_{y} {{\n  never {x} depends on {y};\n}}\n"
                ));
            }
        }
    }
    s
}

const NODES: &[(&str, &str)] = &[("a", "2"), ("b", "1"), ("c", "1"), ("d", "0"), ("u", "")];

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn compact_claim_has_the_findings_of_its_twins() {
    for flows in [
        vec![("a", "b"), ("b", "d")],
        vec![("b", "c"), ("c", "a")],
        vec![("d", "a"), ("b", "u"), ("u", "c")],
        vec![],
    ] {
        let compact = findings(
            &model(NODES, &flows, &format!("claim fence {{\n  {FENCE}\n}}\n")),
            "CLAIM",
        );
        let expanded = findings(&model(NODES, &flows, &twins(NODES)), "CLAIM");
        let got: Vec<_> = compact
            .iter()
            .map(|(r, s, m)| (r.clone(), s.clone(), without_note(m)))
            .collect();
        assert_eq!(got, expanded, "flows {flows:?}");
    }
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn a_member_names_its_pair_and_the_values_it_read() {
    let m = model(
        NODES,
        &[("b", "c")],
        &format!("claim fence {{\n  {FENCE}\n}}\n"),
    );
    let got = findings(&m, "CLAIM001");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].2.starts_with(
            "`never b depends on c` (attr layer 1 <= 1) is refuted by the declared flow path f0"
        ),
        "{}",
        got[0].2
    );
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn a_strict_comparison_leaves_same_layer_nodes_unfenced() {
    let claim =
        "claim fence {\n  never A depends on B where attr layer of A < attr layer of B;\n}\n";
    assert!(findings(&model(NODES, &[("b", "c")], claim), "CLAIM").is_empty());
    assert_eq!(
        findings(&model(NODES, &[("d", "a")], claim), "CLAIM").len(),
        1
    );
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn equality_and_inequality_compare_printed_values() {
    let eq = "claim same {\n  never A depends on B where attr layer of A = attr layer of B;\n}\n";
    let ne = "claim diff {\n  never A depends on B where attr layer of A != attr layer of B;\n}\n";
    assert_eq!(findings(&model(NODES, &[("b", "c")], eq), "CLAIM").len(), 1);
    assert_eq!(findings(&model(NODES, &[("a", "b")], ne), "CLAIM").len(), 1);
    assert!(findings(&model(NODES, &[("a", "b")], eq), "CLAIM").is_empty());
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn flows_to_members_use_the_data_graph() {
    let claim = "claim data {\n  never A flows to B where attr layer of A <= attr layer of B;\n}\n";
    let got = findings(&model(NODES, &[("b", "c")], claim), "CLAIM");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].2.contains("`never b flows to c`"), "{}", got[0].2);
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn an_unranked_node_is_outside_the_domain() {
    let got = findings(
        &model(
            NODES,
            &[("u", "a"), ("a", "u")],
            &format!("claim fence {{\n  {FENCE}\n}}\n"),
        ),
        "CLAIM",
    );
    assert!(got.is_empty(), "{got:?}");
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn a_non_number_under_an_order_is_mdl009_and_its_members_are_undecided() {
    let nodes = [("a", "1"), ("b", "\"high\"")];
    let m = model(&nodes, &[], &format!("claim fence {{\n  {FENCE}\n}}\n"));
    let mdl = findings(&m, "MDL009");
    assert_eq!(mdl.len(), 1, "{mdl:?}");
    assert!(mdl[0].2.contains("where-not-number"), "{}", mdl[0].2);
    let claim = findings(&m, "CLAIM");
    assert_eq!(claim.len(), 2, "{claim:?}");
    assert!(
        claim
            .iter()
            .all(|f| f.0 == "CLAIM003" && f.2.contains("attr-undecided")),
        "{claim:?}"
    );
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn a_claim_with_no_members_is_vacuous() {
    let m = model(
        &[("a", ""), ("b", "")],
        &[],
        &format!("claim fence {{\n  {FENCE}\n}}\n"),
    );
    let mdl = findings(&m, "MDL009");
    assert_eq!(mdl.len(), 1, "{mdl:?}");
    assert!(mdl[0].2.contains("where-vacuous"), "{}", mdl[0].2);
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn shape_mistakes_are_mdl009() {
    for (claim, reason) in [
        (
            "never A depends on A where attr layer of A <= attr layer of A;",
            "the two variables must differ",
        ),
        (
            "never a depends on b where attr layer of a <= attr layer of b;",
            "is not a variable",
        ),
        (
            "never A depends on B where attr layer of A <= attr layer of C;",
            "between the two variables",
        ),
        (
            "never A depends on B where attr layer of A <= attr rank of B;",
            "one key on both sides",
        ),
        (
            "never A depends on B where attr layer of A <= attr layer of B and attr layer of B <= attr layer of A;",
            "exactly one comparison",
        ),
    ] {
        let m = model(NODES, &[], &format!("claim fence {{\n  {claim}\n}}\n"));
        let mdl = findings(&m, "MDL009");
        assert!(mdl.iter().any(|f| f.2.contains(reason)), "{claim}: {mdl:?}");
    }
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn a_kind_test_node_carrying_the_key_is_mdl009() {
    let text = model(NODES, &[], &format!("claim fence {{\n  {FENCE}\n}}\n")).replace(
        "node d : trusted {\n",
        "node d : trusted {\n  kind test;\n  owns \"tests/**\";\n",
    );
    let mdl = findings(&text, "MDL009");
    assert!(
        mdl.iter().any(|f| f.2.contains("where-test-node")),
        "{mdl:?}"
    );
}

/// The MDL000 messages of the hole clauses of a one-claim file.
fn refusals(clause: &str) -> Vec<String> {
    let text = model(NODES, &[], &format!("claim fence {{\n  {clause}\n}}\n"));
    findings(&text, "MDL000").into_iter().map(|f| f.2).collect()
}

// frob:tests crates/grimble-model/src/parse.rs::where_claim
#[test]
fn near_misses_are_refused_with_the_canonical_form() {
    for (written, fix) in [
        ("layered by layer;", "where attr K of A <= attr K of B"),
        ("layers a > b > c;", "give each node `attr layer = N;`"),
        ("tiers a b c;", "give each node `attr layer = N;`"),
        (
            "depends only on lower layer;",
            "where attr K of A <= attr K of B",
        ),
        ("strictly downward;", "where attr K of A <= attr K of B"),
        (
            "no upward dependencies;",
            "where attr K of A <= attr K of B",
        ),
        (
            "forall a b;",
            "quantifies over the nodes that carry the attr",
        ),
        (
            "never A depends on B where attr layer of A > attr layer of B;",
            "swap the operands and write `<`",
        ),
        (
            "never A depends on B where attr layer of A >= attr layer of B;",
            "swap the operands and write `<=`",
        ),
        (
            "never A depends on B where A.layer <= B.layer;",
            "attr KEY of VAR",
        ),
        (
            "never A depends on B where layer(A) <= layer(B);",
            "attr KEY of VAR",
        ),
        (
            "never A depends on B where attr(A, layer) <= attr(B, layer);",
            "attr KEY of VAR",
        ),
        (
            "never A depends on B where attr layer of A <= attr layer of B except a;",
            "has no exceptions",
        ),
        (
            "never A depends on B where attr layer of A <= attr layer of B allow a;",
            "has no exceptions",
        ),
    ] {
        let got = refusals(written);
        assert!(
            got.iter()
                .any(|m| m.contains(fix) && m.contains("grimble explain where")),
            "{written}: {got:?}"
        );
    }
}

// frob:tests crates/grimble-model/src/text.rs::clause_text
#[test]
fn the_formatter_prints_the_claim_on_one_line_and_is_a_fixed_point() {
    let src = format!(
        "grimble = \"2\";\nmodule m;\nclaim fence {{\n  never   A depends on B\n    where attr layer of A<=attr layer of B;\n}}\n"
    );
    let once = format_file(&parse_file("design/m.grmb", src.as_bytes())).expect("formats");
    assert!(once.contains(&format!("  {FENCE}\n")), "{once}");
    let twice = format_file(&parse_file("design/m.grmb", once.as_bytes())).expect("formats");
    assert_eq!(once, twice);
}

// frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
// frob:tests crates/grimble-model/src/where_claim.rs::root_of
#[test]
fn a_refuted_member_carries_its_parent_and_the_root_edge() {
    let m = model(
        NODES,
        &[("b", "c")],
        &format!("claim fence {{\n  {FENCE}\n}}\n"),
    );
    let files = ModelFiles::new().with_file("design/model.grmb", m.as_bytes());
    let all = check_model(&files);
    let f = all
        .iter()
        .find(|f| f.rule.to_string() == "CLAIM001")
        .expect("a CLAIM001 finding");
    let member = f.member.as_ref().expect("a member finding has a parent");
    assert_eq!(member.parent, "claim/fence");
    assert_eq!(member.root.as_deref(), Some("flow/f0"));
    // a hand-written twin has neither
    let twin = model(
        NODES,
        &[("b", "c")],
        "claim t {\n  never b depends on c;\n}\n",
    );
    let files = ModelFiles::new().with_file("design/model.grmb", twin.as_bytes());
    assert!(check_model(&files).iter().all(|f| f.member.is_none()));
}
