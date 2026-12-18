//! `callback P bound ATOM | none at "PATH::FN" because="...";` parses, needs a reason and prints back.

// frob:ticket 01MA47BVQD5JWEAD49N429W1R8

use grimble_model::{ModelFiles, check_model};

fn findings(body: &str) -> Vec<(String, String)> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  clearance Secret;\n  owns \"src/**\";\n  {body}\n}}\n"
    );
    let model = ModelFiles::new()
        .with_file("design/model.grmb", text.as_bytes())
        .with_root("design/model.grmb");
    check_model(&model)
        .into_iter()
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_callback_bound_with_a_reason_is_clean() {
    for body in [
        "callback f bound none at \"src/x.rs::run\" because=\"pure\";",
        "callback f bound fs.read, fs.write at \"src/x.rs::run\" ticket=\"01MA47BVQD5JWEAD49N429W1R8\";",
    ] {
        let got = findings(body);
        assert!(got.is_empty(), "{body}: {got:?}");
    }
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_callback_bound_without_a_reason_asks_for_one() {
    let got = findings("callback f bound none at \"src/x.rs::run\";");
    assert!(
        got.iter()
            .any(|(r, m)| r == "MDL008" && m.contains("because")),
        "{got:?}"
    );
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_callback_bound_needs_a_selector() {
    let got = findings("callback f bound none because=\"x\";");
    assert!(!got.is_empty(), "a bound with no `at` is a parse error");
}
