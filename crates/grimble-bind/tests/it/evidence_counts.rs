//! An evidence item counts only when it asserts, and a property item only when its generated input
//! reaches a call (evidence-strength.md 4 rules 2 and 4, vmodel v2 slice 3). Undecided fails closed.

// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR

use gob_rules::Severity;
use grimble_bind::{BindFinding, BindInput, Binding};
use grimble_model::ModelFiles;

/// A scenario that cites `cited` as its evidence, over `files` written under a temp root.
fn bind(cited: &str, files: &[(&str, &str)]) -> Binding {
    let src = format!(
        "grimble = \"2\";\nmodule m;\n\nsystem s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy; }}\n  step customer.lands;\n  scenario sc satisfies customer.buy {{\n    customer.lands -> end ok;\n    verified_by \"{cited}\";\n  }}\n}}\n"
    );
    bind_src(src, files)
}

/// A boundary that cites `cited` as its evidence, over `files`.
fn bind_boundary(cited: &str, files: &[(&str, &str)]) -> Binding {
    let src = format!(
        "grimble = \"2\";\nmodule m;\n\nnode a : foreign {{\n  clearance Public;\n}}\nnode b : trusted {{\n  clearance Public;\n}}\nflow f : a writes b {{\n  sends Public;\n  rate 1[req/s];\n}}\n/// only signed-in users reach the ledger\nboundary b1 endorse f : foreign -> trusted {{\n  verified_by \"{cited}\";\n}}\n"
    );
    bind_src(src, files)
}

fn bind_src(src: String, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().expect("tempdir");
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new().with_file("model.grmb", src.into_bytes());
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

fn on<'b>(b: &'b Binding, rule: &str, anchor_end: &str) -> Vec<&'b BindFinding> {
    b.findings
        .iter()
        .filter(|f| f.rule == rule && f.anchor.ends_with(anchor_end))
        .collect()
}

const SC: &str = "scenario/s.sc";

/// The evidence items the plan graph carries for the scenario.
fn items(b: &Binding) -> Vec<serde_json::Value> {
    b.plan
        .fields
        .iter()
        .filter(|(a, _)| a.ends_with(SC))
        .filter_map(|(_, m)| m.get("plan")?.get("evidence"))
        .filter_map(|v| v.as_array())
        .flatten()
        .cloned()
        .collect()
}

// frob:tests crates/grimble-bind/src/evidence.rs::counts
// frob:tests crates/grimble-bind/src/plan.rs::unverified
#[test]
fn a_rust_test_that_asserts_nothing_does_not_count() {
    let t = (
        "tests/t.rs",
        "#[test]\nfn it_works() {\n    let _ = 1 + 1;\n}\n",
    );
    let b = bind("tests/t.rs::it_works", &[t]);
    let p = on(&b, "PLAN005", SC);
    assert_eq!(p.len(), 1, "{:?}", b.findings);
    assert_eq!(p[0].severity, Severity::Error, "decided: {:?}", p[0]);
    assert!(p[0].message.contains("asserts nothing"), "{}", p[0].message);
    assert!(
        on(&b, "VMOD014", SC).is_empty(),
        "it is a test: {:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/evidence.rs::counts
#[test]
fn a_rust_test_that_asserts_counts() {
    let t = (
        "tests/t.rs",
        "#[test]\nfn it_works() {\n    assert_eq!(1 + 1, 2);\n}\n",
    );
    let b = bind("tests/t.rs::it_works", &[t]);
    assert!(on(&b, "PLAN005", SC).is_empty(), "{:?}", b.findings);
    let it = items(&b);
    assert_eq!(it[0]["counts"], "yes", "{it:?}");
    assert!(it[0]["why"].is_null(), "{it:?}");
}

// frob:tests crates/grimble-bind/src/evidence.rs::counts
#[test]
fn an_assertion_helper_out_of_sight_is_unresolved_never_a_pass() {
    let t = (
        "tests/t.rs",
        "mod common;\n#[test]\nfn it_works() {\n    common::assert_ok(1);\n}\n",
    );
    let b = bind("tests/t.rs::it_works", &[t]);
    let p = on(&b, "PLAN005", SC);
    assert_eq!(p.len(), 1, "{:?}", b.findings);
    assert_eq!(p[0].severity, Severity::Unresolved, "{:?}", p[0]);
    assert!(p[0].message.contains("cannot be read"), "{}", p[0].message);
    assert_eq!(items(&b)[0]["counts"], "unknown");
}

// frob:tests crates/grimble-bind/src/evidence.rs::counts
#[test]
fn a_same_file_helper_that_asserts_counts() {
    let t = (
        "tests/t.rs",
        "fn check(x: i32) {\n    assert!(x > 0);\n}\n#[test]\nfn it_works() {\n    check(1);\n}\n",
    );
    let b = bind("tests/t.rs::it_works", &[t]);
    assert!(on(&b, "PLAN005", SC).is_empty(), "{:?}", b.findings);
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/grimble-bind/src/evidence.rs::counts
#[test]
fn a_python_test_without_an_assertion_does_not_count() {
    let none = ("tests/test_a.py", "def test_a():\n    run()\n");
    let b = bind("tests/test_a.py::test_a", &[none]);
    assert_eq!(on(&b, "PLAN005", SC).len(), 1, "{:?}", b.findings);
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/grimble-bind/src/evidence.rs::counts
#[test]
fn a_python_test_with_an_assertion_counts() {
    let some = ("tests/test_a.py", "def test_a():\n    assert run() == 1\n");
    let b = bind("tests/test_a.py::test_a", &[some]);
    assert!(on(&b, "PLAN005", SC).is_empty(), "{:?}", b.findings);
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/grimble-bind/src/evidence.rs::generated_input_counts
#[test]
fn a_hypothesis_property_must_feed_its_generated_value_to_a_call() {
    let unused = (
        "tests/test_a.py",
        "from hypothesis import given, strategies as st\n\n@given(st.integers())\ndef test_a(n):\n    assert run() == 1\n",
    );
    let b = bind("tests/test_a.py::test_a", &[unused]);
    let p = on(&b, "PLAN005", SC);
    assert_eq!(p.len(), 1, "{:?}", b.findings);
    assert!(
        p[0].message.contains("generated-input-unused"),
        "{}",
        p[0].message
    );
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/grimble-bind/src/evidence.rs::generated_input_counts
#[test]
fn a_hypothesis_property_that_feeds_its_generated_value_to_a_call_counts() {
    let fed = (
        "tests/test_a.py",
        "from hypothesis import given, strategies as st\n\n@given(st.integers())\ndef test_a(n):\n    assert run(n) == n\n",
    );
    let b = bind("tests/test_a.py::test_a", &[fed]);
    assert!(on(&b, "PLAN005", SC).is_empty(), "{:?}", b.findings);
    let it = items(&b);
    assert_eq!(it[0]["kind"], "property", "{it:?}");
    assert_eq!(it[0]["counts"], "yes", "{it:?}");
}

// frob:tests crates/grimble-bind/src/evidence.rs::generated_input_counts
#[test]
fn a_property_with_a_constant_strategy_does_not_count() {
    let t = (
        "tests/test_a.py",
        "from hypothesis import given, strategies as st\n\n@given(st.just(1))\ndef test_a(n):\n    assert run(n) == n\n",
    );
    let b = bind("tests/test_a.py::test_a", &[t]);
    let p = on(&b, "PLAN005", SC);
    assert_eq!(p.len(), 1, "{:?}", b.findings);
    assert!(
        p[0].message.contains("constant-strategy"),
        "{}",
        p[0].message
    );
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/grimble-bind/src/evidence.rs::title_unit
#[test]
fn a_typescript_title_test_that_expects_counts() {
    let with = (
        "src/a.test.ts",
        "import { describe, it, expect } from 'vitest';\n\ndescribe('a', () => {\n  it('works', () => {\n    expect(run()).toBe(1);\n  });\n});\n",
    );
    let b = bind("src/a.test.ts::[a > works]", &[with]);
    assert!(on(&b, "PLAN005", SC).is_empty(), "{:?}", b.findings);
}

// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/grimble-bind/src/evidence.rs::title_unit
#[test]
fn a_typescript_title_test_that_does_not_expect_does_not_count() {
    let without = (
        "src/a.test.ts",
        "import { describe, it } from 'vitest';\n\ndescribe('a', () => {\n  it('works', () => {\n    run();\n  });\n});\n",
    );
    let b = bind("src/a.test.ts::[a > works]", &[without]);
    let p = on(&b, "PLAN005", SC);
    assert_eq!(p.len(), 1, "{:?}", b.findings);
    assert_eq!(p[0].severity, Severity::Error, "{:?}", p[0]);
}

// frob:tests crates/grimble-bind/src/plan.rs::boundary_obligations
#[test]
fn a_boundary_citing_a_test_that_asserts_nothing_keeps_plan005() {
    let t = ("tests/t.rs", "#[test]\nfn it_works() {}\n");
    let b = bind_boundary("tests/t.rs::it_works", &[t]);
    let p = on(&b, "PLAN005", "b1");
    assert_eq!(p.len(), 1, "{:?}", b.findings);
    assert!(p[0].message.contains("asserts nothing"), "{}", p[0].message);
    assert!(on(&b, "VMOD014", "b1").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/evidence.rs::counts
#[test]
fn a_kani_proof_that_asserts_is_static_and_counts() {
    let t = (
        "tests/proofs.rs",
        "#[test]\n#[kani::proof]\nfn holds() {\n    kani::assert(run() == 1, \"one\");\n}\n",
    );
    let b = bind("tests/proofs.rs::holds", &[t]);
    assert!(on(&b, "PLAN005", SC).is_empty(), "{:?}", b.findings);
    let it = items(&b);
    assert_eq!(it[0]["kind"], "static", "{it:?}");
    assert_eq!(it[0]["counts"], "yes", "{it:?}");
}

// frob:ticket 01MA4ZBEFHG1ZM6MNFZQBTQ4QY
// frob:tests crates/grimble-bind/src/assertions.rs::direct_assertions
#[test]
fn a_one_line_rust_test_with_an_assert_counts() {
    let t = (
        "tests/t.rs",
        "#[test]\nfn it_works() { assert_eq!(1 + 1, 2); }\n",
    );
    let b = bind("tests/t.rs::it_works", &[t]);
    assert!(on(&b, "PLAN005", SC).is_empty(), "{:?}", b.findings);
    assert_eq!(items(&b)[0]["counts"], "yes");
}

// frob:ticket 01MA4ZBEFHG1ZM6MNFZQBTQ4QY
// frob:tests crates/grimble-bind/src/assertions.rs::direct_assertions
#[test]
fn a_one_line_rust_test_without_an_assert_still_does_not_count() {
    let t = ("tests/t.rs", "#[test]\nfn it_works() { let _ = 1 + 1; }\n");
    let b = bind("tests/t.rs::it_works", &[t]);
    let p = on(&b, "PLAN005", SC);
    assert_eq!(p.len(), 1, "{:?}", b.findings);
    assert!(p[0].message.contains("asserts nothing"), "{}", p[0].message);
}

// frob:ticket 01MA4ZBEFHG1ZM6MNFZQBTQ4QY
// frob:tests crates/grimble-bind/src/assertions.rs::direct_assertions
#[test]
fn a_test_named_for_assert_with_an_empty_one_line_body_does_not_count() {
    let t = ("tests/t.rs", "#[test]\nfn assert_it() {}\n");
    let b = bind("tests/t.rs::assert_it", &[t]);
    assert_eq!(on(&b, "PLAN005", SC).len(), 1, "{:?}", b.findings);
}
