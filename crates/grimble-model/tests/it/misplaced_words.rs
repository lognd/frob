//! A `verified_by` directly in a goal body is one finding that says where evidence belongs.

// frob:ticket 01M97F8YKWXXJG09PB9BZSPNXT

use grimble_model::{ModelFiles, check_model};

fn messages(text: &str) -> Vec<String> {
    check_model(
        &ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb"),
    )
    .into_iter()
    .map(|f| f.message)
    .collect()
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.misplaced_evidence
#[test]
fn a_bare_verified_by_in_a_goal_body_names_the_variant_it_belongs_in() {
    let all = messages(
        "grimble = \"2\";\nmodule m;\nsystem s;\nactor dev : human;\ngoal dev {\n  verified_by \"x.rs::t\";\n  check;\n}\n",
    );
    let hits: Vec<&String> = all.iter().filter(|m| m.contains("verified_by")).collect();
    assert_eq!(hits.len(), 1, "{all:?}");
    assert!(hits[0].contains("inside the variant"), "{hits:?}");
    assert!(!all.iter().any(|m| m.contains("expected `{`")), "{all:?}");
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.misplaced_evidence
#[test]
fn a_bare_verified_by_in_a_one_of_body_is_reported_the_same_way() {
    let all = messages(
        "grimble = \"2\";\nmodule m;\nsystem s;\nactor dev : human;\ngoal dev { check; }\ngoal dev.check {\n  one_of {\n    verified_by manual because=\"r\";\n    a;\n    b;\n  }\n}\n",
    );
    let hits = all
        .iter()
        .filter(|m| m.contains("inside the variant"))
        .count();
    assert_eq!(hits, 1, "{all:?}");
}

// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.misplaced_evidence
#[test]
fn a_verified_by_inside_a_variant_is_not_reported() {
    let all = messages(
        "grimble = \"2\";\nmodule m;\nsystem s;\nactor dev : human;\ngoal dev {\n  check { verified_by \"x.rs::t\"; }\n}\n",
    );
    assert!(
        !all.iter().any(|m| m.contains("inside the variant")),
        "{all:?}"
    );
}
