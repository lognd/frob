//! Slice L8 (language-v2.md 11): `satisfies` is accepted from a claim, a flow and a boundary to a
//! requirement artifact, and anywhere else it is MDL014 (never the old `L8` not-built refusal).

// frob:ticket 01MA5HBXZBJK5ZEJETHGRXQBD6

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;
use grimble_model::{ModelFiles, check_model};

fn model(extra: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ clearance Secret; }}\nnode b : trusted {{ clearance Secret; }}\nflow f : a writes b {{ sends Public; {extra} }}\nartifact req : requirement_spec {{ ref \"docs/a.md#req\"; }}\nartifact d : component_design {{ ref \"docs/a.md#d\"; }}\n"
    )
}

fn findings(src: &str) -> Vec<(String, String)> {
    let model = ModelFiles::new()
        .with_file("design/model.grmb", src.as_bytes())
        .with_root("design/model.grmb");
    check_model(&model)
        .into_iter()
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

fn has(src: &str, rule: &str) -> bool {
    findings(src).iter().any(|(r, _)| r == rule)
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_flow_a_claim_and_a_boundary_may_satisfy_an_artifact() {
    let src = format!(
        "{}claim c1 {{ never a flows to b; satisfies req; }}\nboundary bd endorse f : foreign -> trusted {{ satisfies req; }}\n",
        model("satisfies req;")
    );
    let f = findings(&src);
    for (rule, msg) in &f {
        assert!(
            !(rule == "MDL000" || rule == "MDL014" || rule == "MDL006"),
            "{rule}: {msg}"
        );
    }
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_proposition_satisfying_something_else_is_mdl014() {
    assert!(has(
        &format!(
            "{}claim c1 {{ never a flows to b; satisfies f; }}\n",
            model("")
        ),
        "MDL014"
    ));
    assert!(has(&model("satisfies a;"), "MDL014"));
    assert!(has(&model("satisfies nowhere;"), "MDL006"));
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_duplicate_satisfies_on_a_flow_is_mdl014() {
    assert!(has(&model("satisfies req; satisfies req;"), "MDL014"));
}

// frob:tests crates/grimble-model/src/fmt.rs::format_file
// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn satisfies_on_a_claim_round_trips() {
    let src = format!(
        "{}claim c1 {{ never a flows to b; satisfies req; }}\n",
        model("")
    );
    let parsed = parse_file("design/model.grmb", src.as_bytes());
    let once = format_file(&parsed).expect("formats");
    assert!(once.contains("satisfies req;"), "{once}");
    let again = format_file(&parse_file("design/model.grmb", once.as_bytes())).expect("formats");
    assert_eq!(once, again);
}
