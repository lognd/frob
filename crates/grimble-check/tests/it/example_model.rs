//! The example `model` reader: model text becomes node rows, and the SYSDESIGN101 corpus rule
//! runs its model examples through the installed reader.

// frob:ticket 01M5FRCMBS9DHQ223JWGN6RNW7
// frob:ticket 01M8NH6S464BB5HKFBRFKEJJS6
use grimble_check::example_model::read_example_model;

// frob:tests crates/grimble-check/src/example_model.rs::read_example_model
#[test]
fn model_text_yields_node_rows() {
    let rows = read_example_model(r#"node a : trusted { kind artifact; owns "src/**"; }"#)
        .expect("parses");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, "artifact");
    assert_eq!(rows[0].selectors, [r#""src/**""#]);
}

// frob:tests crates/grimble-check/src/example_model.rs::read_example_model
#[test]
fn may_clauses_yield_grants() {
    let rows = read_example_model(
        r#"node a { owns "src/**";
may net.listen;
may fs.write at "x/**"; excuses net.connect because="legacy"; }"#,
    )
    .expect("parses");
    assert_eq!(rows[0].grants, ["net.listen"]);
    assert_eq!(rows[0].excuses, ["net.connect"]);
    assert_eq!(rows[0].scoped_grants.len(), 1);
    assert_eq!(rows[0].scoped_grants[0].atom, "fs.write");
}

// frob:tests crates/grimble-check/src/example_model.rs::read_example_model
#[test]
fn broken_model_text_is_refused() {
    assert!(read_example_model("node {{{").is_err());
}

// frob:tests crates/grimble-check/src/example_model.rs::read_example_model
#[test]
fn sysdesign101_model_examples_pass() {
    gob_plan::examples::install_model_reader(read_example_model);
    let src = include_str!("../../../gob-plan/src/examples/corpus/SYSDESIGN101.grl");
    let t = gob_plan::verbs::test::test_file("SYSDESIGN101.grl", src);
    assert!(!t.examples.is_empty());
    for e in &t.examples {
        assert_eq!(e.status, "ok", "{}: {}", e.rule, e.detail);
    }
}

// frob:tests crates/grimble-check/src/example_model.rs::grant_in_force
#[test]
fn an_expired_or_other_profile_grant_is_no_grant() {
    let rows = read_example_model(
        r#"node a { owns "src/**";
may net.listen until=2020-01-01;
may net.connect profile=test;
may fs.read until="soon";
may fs.write until=2999-01-01 profile=[test, prod]; }"#,
    )
    .expect("parses");
    assert_eq!(rows[0].grants, ["fs.write"], "{:?}", rows[0]);
}
