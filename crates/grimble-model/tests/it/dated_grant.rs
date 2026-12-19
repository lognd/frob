//! MDL013 `dated-grant` (language-v2 L9, l9-l12.md D8, fixture 7): a `may ... until=` is a
//! temporary widening, which is an `accept`; the message prints the accept line, the accept twin
//! loads, and an undated `may` is unchanged.

// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B

use grimble_model::ModelFiles;
use grimble_model::check::check_model;

fn findings(rule: &str, body: &str) -> Vec<String> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  clearance Secret;\n  owns \"src/**\";\n  {body}\n}}\n"
    );
    let mut model = ModelFiles::new()
        .with_file("design/model.grmb", text.as_bytes())
        .with_root("design/model.grmb");
    // The CAP rules are registered by grimble-bind; the model check learns them from its caller.
    model.extra_rules.insert("CAP001".to_owned());
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == rule)
        .map(|f| f.message)
        .collect()
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_dated_grant_is_mdl013_with_the_accept_fix_line() {
    let got = findings(
        "MDL013",
        "may net.connect(\"*\") at \"x.rs::f\" until=2027-01-01 because=\"host built at run time\";",
    );
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].starts_with("dated-grant:"), "{got:?}");
    assert!(
        got[0].contains("accept CAP001 for net.connect at \"x.rs::f\" until=2027-01-01"),
        "{got:?}"
    );
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn the_accept_twin_and_an_undated_grant_are_clean() {
    let accept = "accept CAP001 for net.connect at \"src/x.rs::f\" owner=lognd ticket=\"01MA5VEXCR9BQPCNGZMXKKZE1B\" because=\"host built at run time\";";
    assert!(
        findings("MDL013", accept).is_empty(),
        "{:?}",
        findings("MDL013", accept)
    );
    for undated in [
        "may net.connect(\"*\") at \"src/x.rs::f\" because=\"host built at run time\";",
        "may fs.read at \"src/**\" because=\"reads its inputs\";",
    ] {
        assert!(findings("MDL013", undated).is_empty(), "{undated}");
        assert!(
            findings("MDL008", undated).is_empty(),
            "{undated}: {:?}",
            findings("MDL008", undated)
        );
    }
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_dated_grant_of_any_atom_is_refused() {
    let got = findings(
        "MDL013",
        "may fs.read at \"src/**\" until=2027-01-01 because=\"x\";",
    );
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("accept CAP001 for fs.read at \"src/**\""),
        "{got:?}"
    );
}
