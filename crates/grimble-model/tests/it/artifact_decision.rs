//! The `artifact NAME : LEVEL` and `decision NAME` item heads replace `vmodel` (evidence-strength.md 3).

// frob:ticket 01MA0FR9DTDBQ4PN7T8NW3GA4X

use grimble_model::check_model;
use grimble_model::fmt::format_file;
use grimble_model::model::ModelFiles;
use grimble_model::parse::parse_file;

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

/// Rule ids and messages of every finding for `body` after the module header.
fn findings(body: &str) -> Vec<(String, String)> {
    let mf = ModelFiles::new().with_file("design/m.grmb", format!("{HEAD}{body}"));
    check_model(&mf)
        .into_iter()
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

fn fmt(src: &str) -> String {
    format_file(&parse_file("design/m.grmb", src.as_bytes())).expect("formats")
}

#[test]
// frob:tests crates/grimble-model/src/parse.rs::entity
fn an_artifact_and_a_decision_load_clean() {
    let body = "artifact r : requirements {\n  ref \"docs/a.md#r\";\n}\nartifact d : system_design {\n  ref \"docs/a.md#d\";\n  satisfies r;\n}\ndecision x {\n  decides d;\n}\n";
    let found: Vec<_> = findings(body)
        .into_iter()
        .filter(|(r, _)| r.starts_with("MDL"))
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
// frob:tests crates/grimble-model/src/parse.rs::entity
fn the_vmodel_head_is_mdl000_naming_the_new_form() {
    let found = findings("vmodel t {\n  kind artifact;\n  level requirements;\n}\n");
    let hit = found
        .iter()
        .find(|(r, m)| r == "MDL000" && m.contains("artifact NAME : LEVEL"));
    assert!(hit.is_some(), "{found:?}");
    assert!(
        hit.is_some_and(|(_, m)| m.contains("decision NAME")),
        "{found:?}"
    );
}

#[test]
// frob:tests crates/grimble-model/src/parse.rs::clause
fn the_removed_level_runnable_verifies_and_manual_clauses_name_a_hint() {
    for (clause, needle) in [
        ("level unit;", "level"),
        ("runnable \"t.rs::x\";", "runnable"),
        ("verifies r;", "verifies"),
        ("manual because=\"by hand\";", "manual"),
    ] {
        let body =
            format!("artifact r : requirements {{\n  ref \"docs/a.md#r\";\n  {clause}\n}}\n");
        let found = findings(&body);
        assert!(
            found
                .iter()
                .any(|(r, m)| r == "MDL000" && m.contains(needle)),
            "{clause}: {found:?}"
        );
    }
}

#[test]
// frob:tests crates/grimble-model/src/parse.rs::entity
fn a_kind_clause_on_an_artifact_is_refused() {
    let found = findings("artifact r : requirements {\n  ref \"docs/a.md#r\";\n  kind test;\n}\n");
    assert!(
        found
            .iter()
            .any(|(r, _)| r == "MDL008" || r == "MDL009" || r == "MDL000"),
        "{found:?}"
    );
}

#[test]
// frob:tests crates/grimble-model/src/parse.rs::entity
fn an_unknown_level_is_mdl009_and_a_decision_takes_no_level() {
    let found = findings("artifact r : nonsense {\n  ref \"docs/a.md#r\";\n}\n");
    assert!(
        found
            .iter()
            .any(|(r, m)| r == "MDL009" && m.contains("level")),
        "{found:?}"
    );
    let found = findings("decision d : requirements {\n}\n");
    assert!(found.iter().any(|(r, _)| r.starts_with("MDL")), "{found:?}");
}

#[test]
// frob:tests crates/grimble-model/src/fmt.rs::format_file
fn heads_format_to_a_fixed_point_and_a_bare_artifact_prints_a_semicolon() {
    let src = "artifact b : acceptance { ref \"docs/a.md#b\"; }\ndecision d { decides b; }\nartifact bare : unit;\n";
    let once = fmt(&format!("{HEAD}{src}"));
    assert!(once.contains("artifact b : customer_test {"), "{once}");
    assert!(once.contains("decision d {"), "{once}");
    assert!(
        once.contains("artifact bare : component_unit_test;"),
        "{once}"
    );
    assert_eq!(fmt(&once), once);
}
