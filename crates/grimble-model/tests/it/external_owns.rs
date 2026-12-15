//! A node with `kind external` owns nothing: `owns` beside it is an MDL008 error (audit 16 F2).

// frob:ticket 01M8MA2XBXMHP0RQ4VVX5HAS9X

use grimble_model::{ModelFiles, check_model};

fn findings(body: &str) -> Vec<String> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  clearance Secret;\n  {body}\n}}\n"
    );
    let model = ModelFiles::new()
        .with_file("design/model.grmb", text.as_bytes())
        .with_root("design/model.grmb");
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "MDL008")
        .map(|f| f.message)
        .collect()
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn external_with_owns_is_an_error() {
    let got = findings("kind external;\n  owns \"src/**\";");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("external"), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn external_owning_nothing_is_clean() {
    assert!(findings("kind external;").is_empty());
    assert!(findings("kind component;\n  owns \"src/**\";").is_empty());
}
