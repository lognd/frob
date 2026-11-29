//! Grants with expiry, profile scope and policy composition (ticket 01M5XNNJTK08K3CB98MCT14W34):
//! an expired `may` fails naming the date, a `profile=test` grant does not cover non-test code,
//! and a `policy` applied by `use` puts its grants on each node.

// frob:ticket 01M5XNNJTK08K3CB98MCT14W34

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const WRITE: &str = "pub fn go(p: &str) {\n    let _ = std::fs::write(p, \"x\");\n}\n";

fn bind_with(model_text: &str, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    std::fs::write(dir.path().join("design/model.grmb"), model_text).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let model = ModelFiles::new().with_file("design/model.grmb", model_text.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

fn model(grant: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  owns \"tests/**\";\n  {grant}\n}}\n"
    )
}

fn fired(b: &Binding, rule: &str) -> Vec<String> {
    b.findings
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| f.message.clone())
        .collect()
}

// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn an_expired_grant_fails_naming_the_date_and_stops_covering() {
    let b = bind_with(
        &model("may fs.write at \"src/**\" until=2020-01-01;"),
        &[("src/w.rs", WRITE)],
    );
    let msgs = fired(&b, "CAP007");
    assert_eq!(msgs.len(), 1, "{:?}", b.findings);
    assert!(msgs[0].contains("2020-01-01"), "{}", msgs[0]);
    assert!(
        !fired(&b, "CAP001").is_empty(),
        "expired grant must not cover"
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn a_future_dated_grant_is_clean_and_covers() {
    let b = bind_with(
        &model("may fs.write at \"src/**\" until=2999-01-01;"),
        &[("src/w.rs", WRITE)],
    );
    assert!(fired(&b, "CAP007").is_empty(), "{:?}", b.findings);
    assert!(fired(&b, "CAP001").is_empty(), "{:?}", b.findings);
}

// frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
// frob:tests crates/grimble-bind/src/caps.rs::node_profile
#[test]
fn a_test_profile_grant_covers_only_a_node_the_model_declares_kind_test() {
    if std::env::var_os("GRIMBLE_PROFILE").is_some() {
        return;
    }
    let g = "may fs.write profile=test;";
    let text = format!(
        "grimble = \"2\";
module m;
node a : trusted {{
  owns \"src/**\";
  {g}
}}
node t : trusted {{
  kind test;
  owns \"tests/**\";
  {g}
}}
"
    );
    let prod = bind_with(&text, &[("src/w.rs", WRITE)]);
    assert!(!fired(&prod, "CAP001").is_empty(), "{:?}", prod.findings);
    let tested = bind_with(&text, &[("tests/w.rs", WRITE)]);
    assert!(fired(&tested, "CAP001").is_empty(), "{:?}", tested.findings);
}

// frob:ticket 01M8MA2ZJGJEFR9XCXJD2HPPJ0
// frob:tests crates/grimble-bind/src/caps.rs::profile_of
#[test]
fn a_test_looking_file_name_does_not_select_the_test_profile() {
    if std::env::var_os("GRIMBLE_PROFILE").is_some() {
        return;
    }
    let g = "may fs.write profile=test;";
    for path in ["src/test_w.rs", "src/tests/w.rs", "src/w_test.rs"] {
        let b = bind_with(&model(g), &[(path, WRITE)]);
        assert!(!fired(&b, "CAP001").is_empty(), "{path}: {:?}", b.findings);
    }
}

// frob:tests crates/grimble-bind/src/model.rs::apply_policies
#[test]
fn a_policy_puts_its_grants_on_every_node_that_uses_it() {
    let text = "grimble = \"2\";\nmodule m;\npolicy io {\n  may fs.read until=2999-01-01;\n}\n\
node a : trusted {\n  owns \"src/a/**\";\n  use io;\n}\nnode b : trusted {\n  owns \"src/b/**\";\n  use io;\n}\n";
    let files = ModelFiles::new().with_file("design/model.grmb", text.as_bytes().to_vec());
    let model = grimble_bind::model::load(&files);
    let nodes: Vec<_> = model
        .entities
        .values()
        .filter(|e| e.kind == grimble_model::ast::EntityKind::Node)
        .collect();
    assert_eq!(nodes.len(), 2);
    for n in nodes {
        assert_eq!(n.grants.len(), 1, "{}", n.anchor);
        assert_eq!(n.grants[0].via_policy.as_deref(), Some("io"));
        assert_eq!(n.grants[0].until.as_deref(), Some("2999-01-01"));
    }
}
