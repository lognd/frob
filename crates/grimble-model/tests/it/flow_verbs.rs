//! Flow verb heads (language-v2.md 3.1): `calls`, `reads` and `writes` with `sends` and `returns`,
//! and the fix line each old spelling gets.

// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P

use grimble_model::{ModelFiles, check_model};

/// The `(rule, message)` of every finding for the body of a two-node model.
fn found(body: &str) -> Vec<(String, String)> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ clearance Secret; }}\nnode b : trusted {{ clearance Secret; }}\n{body}\n"
    );
    check_model(
        &ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb"),
    )
    .into_iter()
    .map(|f| (f.rule.to_string(), f.message))
    .collect()
}

fn has(found: &[(String, String)], rule: &str, needle: &str) -> bool {
    found.iter().any(|(r, m)| r == rule && m.contains(needle))
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.flow_verb
#[test]
fn the_three_verbs_with_their_clauses_are_clean() {
    for body in [
        "flow f : a calls b { sends Public; returns Public; }",
        "flow f : a reads b { returns Public; }",
        "flow f : a writes b { sends Public; }",
    ] {
        let f = found(body);
        assert!(f.is_empty(), "`{body}`: {f:?}");
    }
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.flow_verb
#[test]
fn an_arrow_in_a_flow_head_is_refused_with_a_fix_line() {
    let f = found("flow f : a -> b { sends Public; }");
    assert!(has(&f, "MDL000", "calls"), "{f:?}");
}

// frob:tests crates/grimble-model/src/keywords.rs::renamed_message
#[test]
fn the_old_flow_and_claim_spellings_are_refused_with_a_fix_line() {
    for (body, needle) in [
        ("flow f : a writes b { label Public; }", "sends"),
        (
            "flow f : a writes b { sends Public; producer \"x\"; }",
            "derived",
        ),
        (
            "flow f : a writes b { sends Public; consumer \"x\"; }",
            "derived",
        ),
        ("claim c { noflow a -> b; }", "never a flows to b"),
        ("claim c { reach a -> b; }", "flows to"),
        ("flow f : a depends b { sends Public; }", "calls"),
        ("flow f : a reads from b { returns Public; }", "reads"),
    ] {
        let f = found(body);
        assert!(
            f.iter()
                .any(|(r, m)| r == "MDL000" && m.to_lowercase().contains(needle)),
            "`{body}`: {f:?}"
        );
    }
}

// frob:tests crates/grimble-model/src/check.rs::Checker.flow_label
#[test]
fn a_clause_the_verb_does_not_carry_is_mdl009() {
    let f = found("flow f : a reads b { returns Public; sends Public; }");
    assert!(has(&f, "MDL009", "sends"), "{f:?}");
    let f = found("flow f : a writes b { sends Public; returns Public; }");
    assert!(has(&f, "MDL009", "returns"), "{f:?}");
}

// frob:tests crates/grimble-model/src/check.rs::Checker.required
#[test]
fn a_missing_direction_clause_is_mdl008() {
    let f = found("flow f : a calls b { sends Public; }");
    assert!(has(&f, "MDL008", "returns"), "{f:?}");
    let f = found("flow f : a writes b { rate 1[req/s]; }");
    assert!(has(&f, "MDL008", "sends"), "{f:?}");
}

// frob:tests crates/grimble-model/src/kernel.rs::flow_findings
#[test]
fn reversing_a_flow_that_moves_a_secret_up_changes_the_verdict() {
    let model = |body: &str| {
        let text = format!(
            "grimble = \"2\";\nmodule m;\nnode hi : trusted {{ clearance Secret; }}\nnode lo : trusted {{ clearance Public; }}\n{body}\n"
        );
        check_model(
            &ModelFiles::new()
                .with_file("design/model.grmb", text.as_bytes())
                .with_root("design/model.grmb"),
        )
        .into_iter()
        .map(|f| f.rule.to_string())
        .collect::<Vec<_>>()
    };
    let down = model("flow f : hi writes lo { sends Secret; }");
    let up = model("flow f : lo writes hi { sends Secret; }");
    assert!(down.iter().any(|r| r == "FLOW001"), "{down:?}");
    assert!(!up.iter().any(|r| r == "FLOW001"), "{up:?}");
}

// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
// frob:tests crates/grimble-model/src/keywords.rs::flow_verb_message
#[test]
fn every_natural_language_near_miss_of_a_flow_head_names_its_verb() {
    for (head, verb) in [
        ("a depends on b", "calls"),
        ("a uses b", "calls"),
        ("a imports b", "calls"),
        ("a above b", "calls"),
        ("a below b", "calls"),
        ("a reads from b", "reads"),
        ("a subscribes to b", "reads"),
        ("a pulls from b", "reads"),
        ("a writes to b", "writes"),
        ("a publishes to b", "writes"),
        ("a pushes to b", "writes"),
    ] {
        let f = found(&format!("flow f : {head} {{ sends Public; }}"));
        assert!(
            f.iter().any(|(r, m)| r == "MDL000" && m.contains(verb)),
            "`{head}`: {f:?}"
        );
    }
}
