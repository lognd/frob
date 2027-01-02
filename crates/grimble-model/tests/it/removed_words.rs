//! Words deleted because they map to no meaning (reserved-words.md RW1 to RW3): a model that
//! still writes one gets an error, not a silent attribute.

// frob:ticket 01M9XFK6WXJPFRWZAFFQFSQZ9J

use grimble_model::keywords::is_keyword;
use grimble_model::{ModelFiles, check_model};

/// The `(rule, message)` of every finding for `text`.
fn rules(text: &str) -> Vec<(String, String)> {
    check_model(
        &ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb"),
    )
    .into_iter()
    .map(|f| (f.rule.to_string(), f.message))
    .collect()
}

fn flow_with(clause: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ clearance Secret; }}\nnode b : trusted {{ clearance Secret; }}\nflow f : a writes b {{\n  sends Internal;\n  {clause}\n}}\n"
    )
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.clause
#[test]
fn a_flow_clause_with_a_deleted_word_is_an_error() {
    for clause in ["fanout 3;", "condition on_ok;", "growth 15[%/d];"] {
        let found = rules(&flow_with(clause));
        assert!(
            found.iter().any(|(r, _)| r == "MDL000"),
            "`{clause}`: {found:?}"
        );
    }
}

// frob:tests crates/grimble-model/src/check.rs::Checker.what
#[test]
fn the_utilization_metric_is_not_a_metric() {
    let found = rules(
        "grimble = \"2\";\nmodule m;\nnode a : trusted { clearance Secret; }\nnode b : trusted { clearance Secret; }\nflow f : a writes b { sends Internal; }\nclaim c {\n  bound utilization f <= 80%;\n}\n",
    );
    assert!(
        found
            .iter()
            .any(|(r, m)| r == "UNIT007" && m.contains("not a registered metric")),
        "{found:?}"
    );
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.clause_kind
#[test]
fn a_vmodel_clause_with_a_deleted_verb_is_an_error() {
    for clause in ["refines req;", "allocates req;", "blocked_by req;"] {
        let found = rules(&format!(
            "grimble = \"2\";\nmodule m;\nartifact req : requirements {{\n  ref \"docs/a.md#r\";\n}}\nartifact d : system_design {{\n  ref \"docs/a.md#d\";\n  {clause}\n}}\n"
        ));
        assert!(
            found.iter().any(|(r, _)| r == "MDL000"),
            "`{clause}`: {found:?}"
        );
    }
}

// frob:tests crates/grimble-model/src/keywords.rs::is_keyword
#[test]
fn the_deleted_words_are_no_longer_reserved() {
    for w in ["refines", "allocates", "blocked_by"] {
        assert!(!is_keyword(w), "{w}");
    }
    for w in ["fanout", "condition", "growth", "utilization", "proof"] {
        assert!(!is_keyword(w), "{w}");
    }
}

// frob:ticket 01MAN76VDAR02EM75NCR67PVHD
// frob:tests crates/grimble-model/src/parse.rs::Parser.item
#[test]
fn a_namespace_item_is_refused_with_the_replacement() {
    let found = rules(
        "grimble = \"2\";\nmodule m;\nnamespace api {\n  node a : trusted { clearance Secret; }\n}\n",
    );
    assert!(
        found.iter().any(|(r, m)| r == "MDL000"
            && m.contains("`namespace` was removed")
            && m.contains("system NAME")),
        "{found:?}"
    );
}

// frob:ticket 01MAN76VDAR02EM75NCR67PVHD
// frob:tests crates/grimble-model/src/keywords.rs::KEYWORDS
#[test]
fn namespace_is_not_reserved() {
    assert!(!is_keyword("namespace"));
}

// frob:ticket 01MAN76VDAR02EM75NCR67PVHD
// frob:tests crates/grimble-model/src/keywords.rs::KEYWORDS
#[test]
fn namespace_is_free_as_a_name() {
    let found =
        rules("grimble = \"2\";\nmodule m;\nnode namespace : trusted { clearance Secret; }\n");
    assert!(found.iter().all(|(r, _)| r != "MDL000"), "{found:?}");
}

// frob:ticket 01MB96J9FHX1171H98636V9TEN
// frob:tests crates/grimble-model/src/parse.rs::Parser.header_of
#[test]
fn a_boundary_when_is_refused_with_the_replacement() {
    let found = rules(
        "grimble = \"2\";\nmodule m;\nnode a : foreign { clearance Public; }\nnode b : trusted { clearance Public; }\nflow f : a writes b { sends Public; }\nboundary b1 endorse f : foreign -> trusted when \"checked\";\n",
    );
    assert!(
        found
            .iter()
            .any(|(r, m)| r == "MDL000" && m.contains("`when` was removed") && m.contains("`///`")),
        "{found:?}"
    );
}

// frob:ticket 01MB96J9FHX1171H98636V9TEN
// frob:tests crates/grimble-model/src/keywords.rs::KEYWORDS
#[test]
fn when_is_not_reserved_and_is_free_as_a_name() {
    assert!(!is_keyword("when"));
    let found = rules("grimble = \"2\";\nmodule m;\nnode when : trusted { clearance Secret; }\n");
    assert!(found.iter().all(|(r, _)| r != "MDL000"), "{found:?}");
}
