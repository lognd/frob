//! The `where` claim (claim-compaction.md 4.1 to 4.3): parse, format, lowering to one `never X rel Y` member per
//! ordered pair, and the equivalence of the compact claim with its hand-written twins (Q1, Q2).

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9

use std::fmt::Write as _;

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;
use grimble_model::{ModelFiles, check_model};

const FENCE: &str =
    "never A: layered depends on B: layered where attr layer of A <= attr layer of B;";

/// A module of `nodes` (name, layer text) and `flows` (from, to) written as `writes` flows, then `claims`.
fn model(nodes: &[(&str, &str)], flows: &[(&str, &str)], claims: &str) -> String {
    let mut s = String::from("grimble = \"2\";\nmodule m;\ninterface layered {\n}\n");
    for (n, layer) in nodes {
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
                write!(s, "claim t_{x}_{y} {{\n  never {x} depends on {y};\n}}\n").unwrap();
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

// frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn the_bound_claim_equals_its_twins_over_random_models() {
    // A small deterministic generator; the domain is the implementers, so the unranked node stays outside.
    let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = move |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let names = ["a", "b", "c", "d", "e", "u"];
    for _ in 0..25 {
        let nodes: Vec<(&str, String)> = names
            .iter()
            .map(|n| {
                (
                    *n,
                    if *n == "u" {
                        String::new()
                    } else {
                        next(4).to_string()
                    },
                )
            })
            .collect();
        let nodes: Vec<(&str, &str)> = nodes.iter().map(|(n, l)| (*n, l.as_str())).collect();
        let flows: Vec<(&str, &str)> = (0..next(6))
            .map(|_| {
                (
                    names[usize::try_from(next(6)).unwrap()],
                    names[usize::try_from(next(6)).unwrap()],
                )
            })
            .filter(|(x, y)| x != y)
            .collect();
        let compact = findings(
            &model(&nodes, &flows, &format!("claim fence {{\n  {FENCE}\n}}\n")),
            "CLAIM",
        );
        let expanded = findings(&model(&nodes, &flows, &twins(&nodes)), "CLAIM");
        let got: Vec<_> = compact
            .iter()
            .map(|(r, s, m)| (r.clone(), s.clone(), without_note(m)))
            .collect();
        assert_eq!(got, expanded, "nodes {nodes:?} flows {flows:?}");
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
    let claim = "claim fence {\n  never A: layered depends on B: layered where attr layer of A < attr layer of B;\n}\n";
    assert!(findings(&model(NODES, &[("b", "c")], claim), "CLAIM").is_empty());
    assert_eq!(
        findings(&model(NODES, &[("d", "a")], claim), "CLAIM").len(),
        1
    );
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn equality_compares_printed_values() {
    let eq = "claim same {\n  never A: layered depends on B: layered where attr layer of A = attr layer of B;\n}\n";
    assert_eq!(findings(&model(NODES, &[("b", "c")], eq), "CLAIM").len(), 1);
    assert!(findings(&model(NODES, &[("a", "b")], eq), "CLAIM").is_empty());
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn inequality_compares_printed_values() {
    let ne = "claim diff {\n  never A: layered depends on B: layered where attr layer of A != attr layer of B;\n}\n";
    assert_eq!(findings(&model(NODES, &[("a", "b")], ne), "CLAIM").len(), 1);
}

// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn flows_to_members_use_the_data_graph() {
    let claim = "claim data {\n  never A: layered flows to B: layered where attr layer of A <= attr layer of B;\n}\n";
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
            "never A: layered depends on B: layered where attr layer of A <= attr layer of C;",
            "between the two variables",
        ),
        (
            "never A: layered depends on B: layered where A is layered and C is layered;",
            "is not a variable of this claim",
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
            "never A: layered depends on B: layered where attr layer of A > attr layer of B;",
            "swap the operands and write `<`",
        ),
        (
            "never A: layered depends on B: layered where attr layer of A >= attr layer of B;",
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
            "never A: layered depends on B: layered where attr layer of A <= attr layer of B except a;",
            "has no exceptions",
        ),
        (
            "never A: layered depends on B: layered where attr layer of A <= attr layer of B allow a;",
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
    let src = "grimble = \"2\";\nmodule m;\nclaim fence {\n  never   A : layered depends on B :layered\n    where attr layer of A<=attr layer of B;\n}\n".to_owned();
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
    assert_eq!(member.anchor, "claim/fence[b, c]");
}

// frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
// frob:tests crates/grimble-model/src/where_claim.rs::root_of
#[test]
fn a_hand_written_twin_has_no_parent_or_root() {
    let twin = model(
        NODES,
        &[("b", "c")],
        "claim t {\n  never b depends on c;\n}\n",
    );
    let files = ModelFiles::new().with_file("design/model.grmb", twin.as_bytes());
    assert!(check_model(&files).iter().all(|f| f.member.is_none()));
}

const ACC: &str = "owner=\"me\" until=2099-01-01 because=\"legacy\"";

/// The MDL006 and MDL009 findings of a model that writes `accept` lines after the fence.
fn accept_findings(accepts: &str) -> Vec<(String, String, String)> {
    let m = model(
        NODES,
        &[],
        &format!("claim fence {{\n  {FENCE}\n}}\n{accepts}\n"),
    );
    let mut all = findings(&m, "MDL006");
    all.extend(findings(&m, "MDL009"));
    all
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
// frob:tests crates/grimble-model/src/where_claim.rs::accept_target
#[test]
fn accept_names_one_member_of_a_where_claim() {
    assert!(accept_findings(&format!("accept CLAIM001 on fence[b, c] {ACC};")).is_empty());
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
// frob:tests crates/grimble-model/src/where_claim.rs::accept_target
#[test]
fn accept_on_the_claim_itself_asks_for_a_member() {
    let parent = accept_findings(&format!("accept CLAIM001 on fence {ACC};"));
    assert_eq!(parent.len(), 1, "{parent:?}");
    assert_eq!(parent[0].0, "MDL009");
    assert!(
        parent[0].2.contains("accept-names-member") && parent[0].2.contains("fence[X, Y]"),
        "{parent:?}"
    );
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
// frob:tests crates/grimble-model/src/where_claim.rs::accept_target
#[test]
fn accept_on_a_pair_the_comparison_does_not_admit_is_no_member() {
    // a is above b
    let none = accept_findings(&format!("accept CLAIM001 on fence[a, b] {ACC};"));
    assert_eq!(none.len(), 1, "{none:?}");
    assert_eq!(none[0].0, "MDL006");
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
// frob:tests crates/grimble-model/src/where_claim.rs::accept_target
#[test]
fn accept_on_a_node_that_does_not_exist_is_mdl006() {
    let unknown = accept_findings(&format!("accept CLAIM001 on fence[b, nope] {ACC};"));
    assert_eq!(unknown[0].0, "MDL006", "{unknown:?}");
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
// frob:tests crates/grimble-model/src/where_claim.rs::accept_target
#[test]
fn a_member_reference_on_an_ordinary_claim_is_mdl009() {
    let m = model(
        NODES,
        &[],
        &format!("claim t {{\n  never b depends on c;\n}}\naccept CLAIM001 on t[b, c] {ACC};\n"),
    );
    let got = findings(&m, "MDL009");
    assert_eq!(got.len(), 1, "{got:?}");
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
// frob:tests crates/grimble-model/src/ast.rs::on_written
#[test]
fn a_member_accept_formats_and_reparses() {
    let m = model(
        NODES,
        &[],
        &format!("claim fence {{\n  {FENCE}\n}}\naccept CLAIM001 on fence[b, c] {ACC};\n"),
    );
    let once = format_file(&parse_file("design/m.grmb", m.as_bytes())).expect("formats");
    assert!(once.contains("on fence[b, c]"), "{once}");
    let again = format_file(&parse_file("design/m.grmb", once.as_bytes())).expect("formats");
    assert_eq!(once, again);
}

/// The MDL009 message of a parent accept over `fence` when `refuted` pairs are refuted.
fn parent_accept_message(refuted: &[(&str, &str)]) -> String {
    let m = model(
        NODES,
        refuted,
        &format!("claim fence {{\n  {FENCE}\n}}\naccept CLAIM001 on fence {ACC};\n"),
    );
    let all = findings(&m, "MDL009");
    assert_eq!(all.len(), 1, "{all:?}");
    all[0].2.clone()
}

// frob:ticket 01MB9N5JXSFWQY6R0W4C93J93F
// frob:tests crates/grimble-model/src/check.rs::accept_member
#[test]
fn the_parent_accept_fix_line_lists_only_the_refuted_members() {
    let msg = parent_accept_message(&[("b", "c")]);
    assert!(msg.contains("refuted members: fence[b, c]"), "{msg}");
    assert!(!msg.contains("fence[a, b]"), "{msg}");
}

// frob:ticket 01MB9N5JXSFWQY6R0W4C93J93F
// frob:tests crates/grimble-model/src/check.rs::accept_member
#[test]
fn the_parent_accept_fix_line_says_when_no_member_is_refuted() {
    let msg = parent_accept_message(&[]);
    assert!(msg.contains("no member is refuted now"), "{msg}");
}

/// The claim `never A: layered depends on B: layered where attr layer of A CMP attr layer of B;` named `q`.
fn cmp_claim(cmp: &str) -> String {
    format!(
        "claim q {{\n  never A: layered depends on B: layered where attr layer of A {cmp} attr layer of B;\n}}\n"
    )
}

/// The CLAIM findings of the flow `a writes b` under the claim, for the layers of a and b.
fn pair(la: &str, lb: &str, cmp: &str) -> Vec<(String, String, String)> {
    let m = model(&[("a", la), ("b", lb)], &[("a", "b")], &cmp_claim(cmp));
    findings(&m, "CLAIM")
}

// frob:tests crates/grimble-model/src/where_claim.rs::compare
// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
#[test]
fn a_thousand_milliseconds_equal_one_second() {
    let got = pair("1000ms", "1s", "=");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].2.contains("attr layer 1000ms = 1s"), "{}", got[0].2);
    assert!(pair("1000ms", "1s", "!=").is_empty());
    assert!(pair("1000ms", "2s", "=").is_empty());
    assert_eq!(pair("1000ms", "2s", "!=").len(), 1);
}

// frob:tests crates/grimble-model/src/where_claim.rs::compare
// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
#[test]
fn orders_compare_quantities_exactly_in_mixed_units() {
    assert_eq!(pair("1s", "1500ms", "<").len(), 1);
    assert!(pair("2s", "1500ms", "<").is_empty());
    assert_eq!(pair("1000ms", "1s", "<=").len(), 1);
    assert!(pair("1000ms", "1s", "<").is_empty());
    assert_eq!(pair("1KiB", "1025B", "<").len(), 1);
    let m = model(&[("a", "1s"), ("b", "2s")], &[("a", "b")], &cmp_claim("<="));
    assert!(findings(&m, "MDL009").is_empty());
}

// frob:tests crates/grimble-model/src/where_claim.rs::compare
// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
#[test]
fn a_decimal_is_compared_exactly_and_kept_as_written() {
    let got = pair("99.9%", "99.90%", "=");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].2.contains("attr layer 99.9% = 99.90%"),
        "{}",
        got[0].2
    );
    assert_eq!(pair("0.1", "0.10", "=").len(), 1);
    assert!(pair("0.1", "0.2", "=").is_empty());
    assert_eq!(pair("1", "2", "<").len(), 1);
}

// frob:tests crates/grimble-model/src/where_claim.rs::compare
// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
#[test]
fn a_dimension_clash_keeps_the_member_undecided_in_here_wants_got_fix_see_form() {
    for cmp in ["=", "!=", "<", "<="] {
        let got = pair("5MiB", "1s", cmp);
        assert_eq!(got.len(), 2, "{cmp}: {got:?}");
        assert_eq!(got[0].0, "CLAIM003", "{cmp}");
        let text = &got[0].2;
        for part in [
            "attr-undecided",
            "  here:",
            "  wants:",
            "  got:",
            "  fix:",
            "  see:",
        ] {
            assert!(text.contains(part), "{cmp} {part}: {text}");
        }
        assert!(text.contains("Size") && text.contains("Time"), "{text}");
    }
}

// frob:tests crates/grimble-model/src/where_claim.rs::compare
// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
#[test]
fn a_bare_number_against_a_quantity_is_a_dimension_clash() {
    let got = pair("5", "5s", "=");
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got[0].2.contains("differ in dimension"), "{}", got[0].2);
}

// frob:tests crates/grimble-model/src/where_claim.rs::compare
// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
#[test]
fn a_string_against_a_quantity_is_unequal_and_an_order_over_it_is_not_a_number() {
    assert!(pair("\"1s\"", "1s", "=").is_empty());
    assert_eq!(pair("\"x\"", "1s", "!=").len(), 1);
    let m = model(
        &[("a", "\"x\""), ("b", "1s")],
        &[("a", "b")],
        &cmp_claim("<"),
    );
    assert_eq!(findings(&m, "MDL009").len(), 1);
}

// frob:tests crates/grimble-model/src/where_claim.rs::compare
// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
#[test]
fn a_value_beyond_exact_arithmetic_is_undecided_not_false() {
    let big = "1000000000000000000000000000000000000000s";
    let got = pair(big, "1s", "=");
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got[0].2.contains("does not fit exact arithmetic"),
        "{}",
        got[0].2
    );
}

// frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
// frob:tests crates/grimble-model/src/where_claim.rs::lower
#[test]
fn a_bound_claim_ranges_over_the_implementers_and_a_node_without_the_key_is_undecided() {
    // `u` implements `layered` but sets no layer; `z` sets a layer but does not implement it.
    let mut nodes = NODES.to_vec();
    nodes.push(("z", "9"));
    let mut m = model(&nodes, &[("u", "a")], "");
    m = m.replacen(
        "node u : trusted {\n",
        "node u : trusted {\n  implements layered;\n",
        1,
    );
    m = m.replacen(
        "node z : trusted {\n  clearance Secret;\n  implements layered;\n",
        "node z : trusted {\n  clearance Secret;\n",
        1,
    );
    m.push_str("claim fence {\n  never A: layered depends on B: layered where attr layer of A <= attr layer of B;\n}\n");
    let got = findings(&m, "CLAIM");
    assert!(
        got.iter()
            .any(|f| f.2.contains("never u") && f.2.contains("does not set `attr layer`")),
        "{got:?}"
    );
    assert!(
        got.iter().all(|f| !f.2.contains(" z ")
            && !f.2.contains("never z")
            && !f.2.contains("depends on z")),
        "{got:?}"
    );
}

// frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
// frob:tests crates/grimble-model/src/check/interface.rs::Checker.claim_binding
#[test]
fn an_unbound_variable_is_decl015_with_the_rewritten_claim() {
    let base = "interface crate_node {\n  attr layer: int;\n}\nnode n : trusted {\n  clearance Secret;\n  implements crate_node;\n  attr layer = 1;\n}\n";
    let text = format!(
        "grimble = \"2\";\nmodule m;\n{base}claim fence {{\n  never A depends on B where attr layer of A <= attr layer of B;\n}}\n"
    );
    let got = findings(&text, "DECL015");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].2.contains("`A` and `B` can be any node"),
        "{}",
        got[0].2
    );
    assert!(
        got[0].2.contains("fix     claim fence { never A: crate_node depends on B: crate_node where attr layer of A <= attr layer of B; }"),
        "{}",
        got[0].2
    );
}

// frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
// frob:tests crates/grimble-model/src/check/interface.rs::Checker.claim_binding
#[test]
fn a_variable_bound_to_an_interface_without_the_key_names_the_interfaces_that_declare_it() {
    let base = "interface crate_node {\n  attr layer: int;\n}\nnode n : trusted {\n  clearance Secret;\n  implements crate_node;\n  attr layer = 1;\n}\n";
    // Bound to an interface that does not declare the key: DECL015 names the interfaces that do.
    let text = format!(
        "grimble = \"2\";\nmodule m;\ninterface other {{\n  attr rank: int;\n}}\n{base}claim fence {{\n  never A: other depends on B: crate_node where attr layer of A <= attr layer of B;\n}}\n"
    );
    let got = findings(&text, "DECL015");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].2.contains("which does not declare `attr layer`") && got[0].2.contains("crate_node"),
        "{}",
        got[0].2
    );
}

// frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
// frob:tests crates/grimble-model/src/check/interface.rs::Checker.claims_reading
#[test]
fn decl010_names_the_claims_a_missing_key_blocks() {
    let text = "grimble = \"2\";\nmodule m;\ninterface crate_node {\n  attr layer: int;\n}\nnode n : trusted {\n  clearance Secret;\n  implements crate_node;\n}\nclaim fence {\n  never A: crate_node depends on B: crate_node where attr layer of A <= attr layer of B;\n}\n";
    let got = findings(text, "DECL010");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].2.contains("blocks  claim fence (design/model.grmb:"),
        "{}",
        got[0].2
    );
}

// frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
// frob:tests crates/grimble-model/src/check/interface.rs::Checker.claim_binding
#[test]
fn m16_golden_an_unbound_claim_variable() {
    let text = "grimble = \"2\";\nmodule m;\ninterface crate_node {\n  attr layer: int;\n}\nclaim crate_fence {\n  never A depends on B where attr layer of A <= attr layer of B;\n}\n";
    let got = findings(text, "DECL015");
    assert_eq!(got.len(), 1, "{got:?}");
    let want = "`A` and `B` can be any node, but `attr layer` exists only on nodes that implement crate_node\n  here    never A depends on B where attr layer of A <= attr layer of B;\n                ^\n  why     without an interface, nodes with no such attr would silently drop out of the claim\n  fix     claim crate_fence { never A: crate_node depends on B: crate_node where attr layer of A <= attr layer of B; }\n  see     frob explain DECL015";
    assert_eq!(got[0].2, want, "{}", got[0].2);
}
