//! VMOD014: a `verified_by` clause counts only when it resolves to a test unit.

// frob:ticket 01M9WXZ80AX255ZB5S864DVW47

use grimble_bind::{BindInput, Binding};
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

fn count(b: &Binding, rule: &str, anchor_end: &str) -> usize {
    b.findings
        .iter()
        .filter(|f| f.rule == rule && f.anchor.ends_with(anchor_end))
        .count()
}

const LIB: (&str, &str) = ("src/lib.rs", "pub fn run() {}\n");

// frob:tests crates/grimble-bind/src/plan.rs::not_evidence_obs
#[test]
fn a_handler_cited_as_evidence_is_vmod014_and_the_entity_keeps_plan005() {
    let b = bind("src/lib.rs::run", &[LIB]);
    assert_eq!(count(&b, "VMOD014", "scenario/s.sc"), 1, "{:?}", b.findings);
    assert_eq!(count(&b, "PLAN005", "scenario/s.sc"), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::not_evidence_obs
#[test]
fn a_helper_under_tests_is_not_evidence() {
    let helper = ("tests/common.rs", "pub fn helper() {}\n");
    let b = bind("tests/common.rs::helper", &[LIB, helper]);
    assert_eq!(count(&b, "VMOD014", "scenario/s.sc"), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::not_evidence_obs
#[test]
fn a_rust_test_is_evidence() {
    let t = (
        "tests/t.rs",
        "#[test]\nfn it_works() {\n    assert!(true);\n}\n",
    );
    let b = bind("tests/t.rs::it_works", &[LIB, t]);
    assert_eq!(count(&b, "VMOD014", "scenario/s.sc"), 0, "{:?}", b.findings);
    assert_eq!(count(&b, "PLAN005", "scenario/s.sc"), 0, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::not_evidence_obs
#[test]
fn a_python_test_is_evidence() {
    let t = ("tests/test_a.py", "def test_a():\n    assert True\n");
    let b = bind("tests/test_a.py::test_a", &[t]);
    assert_eq!(count(&b, "VMOD014", "scenario/s.sc"), 0, "{:?}", b.findings);
    assert_eq!(count(&b, "PLAN005", "scenario/s.sc"), 0, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::not_evidence_obs
#[test]
fn a_typescript_test_is_evidence() {
    let t = (
        "src/a.test.ts",
        "import { describe, it, expect } from 'vitest';\n\ndescribe('a', () => {\n  it('works', () => {\n    expect(1).toBe(1);\n  });\n});\n",
    );
    let b = bind("src/a.test.ts::[a > works]", &[t]);
    assert_eq!(count(&b, "VMOD014", "scenario/s.sc"), 0, "{:?}", b.findings);
    assert_eq!(count(&b, "PLAN005", "scenario/s.sc"), 0, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/evidence.rs::classify
#[test]
fn a_non_stub_case_path_still_counts() {
    let expect = ("cases/c1/expect.toml", "status = \"pass\"\n");
    let input = ("cases/c1/input.txt", "x\n");
    let b = bind("cases/c1", &[expect, input]);
    assert_eq!(count(&b, "VMOD014", "scenario/s.sc"), 0, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::boundary_obligations
#[test]
fn a_boundary_citing_only_a_handler_fails_with_vmod014_and_plan005() {
    let b = bind_boundary("src/lib.rs::run", &[LIB]);
    assert_eq!(count(&b, "VMOD014", "b1"), 1, "{:?}", b.findings);
    assert_eq!(count(&b, "PLAN005", "b1"), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::boundary_obligations
#[test]
fn a_boundary_citing_a_real_test_passes() {
    let t = (
        "tests/t.rs",
        "#[test]\nfn it_works() {\n    assert!(true);\n}\n",
    );
    let b = bind_boundary("tests/t.rs::it_works", &[LIB, t]);
    assert_eq!(count(&b, "VMOD014", "b1"), 0, "{:?}", b.findings);
    assert_eq!(count(&b, "PLAN005", "b1"), 0, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::boundary_obligations
#[test]
fn a_boundary_citing_nothing_resolvable_is_never_vmod014_and_never_passes() {
    let b = bind_boundary("tests/gone.rs::nope", &[LIB]);
    assert_eq!(count(&b, "VMOD014", "b1"), 0, "{:?}", b.findings);
    assert_eq!(count(&b, "PLAN005", "b1"), 1, "{:?}", b.findings);
}

// frob:ticket 01MA5B1N5CF8BEX7Y01W22CQZ0
/// A system `on_fault` and a scenario override citing `sys` and `over` as their evidence.
fn bind_on_fault(sys: &str, over: &str, files: &[(&str, &str)]) -> Binding {
    let src = format!(
        "grimble = \"2\";\nmodule m;\n\nsystem s {{\n  on_fault propagate {{ verified_by \"{sys}\"; }}\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy; }}\n  step customer.lands;\n  scenario sc satisfies customer.buy {{\n    customer.lands -> end ok;\n    verified_by \"tests/t.rs::it_works\";\n    on_fault terminate {{ verified_by \"{over}\"; }}\n  }}\n}}\n"
    );
    bind_src(src, files)
}

const GOOD: (&str, &str) = (
    "tests/t.rs",
    "#[test]\nfn it_works() {\n    assert!(true);\n}\n",
);

// frob:tests crates/grimble-bind/src/plan.rs::not_evidence_obs
#[test]
fn a_handler_cited_in_an_on_fault_body_is_vmod014() {
    let b = bind_on_fault("src/lib.rs::run", "src/lib.rs::run", &[LIB, GOOD]);
    assert_eq!(count(&b, "VMOD014", "system/s"), 1, "{:?}", b.findings);
    assert_eq!(count(&b, "VMOD014", "scenario/s.sc"), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/plan.rs::not_evidence_obs
#[test]
fn a_test_cited_in_an_on_fault_body_is_clean() {
    let b = bind_on_fault("tests/t.rs::it_works", "tests/t.rs::it_works", &[LIB, GOOD]);
    assert_eq!(count(&b, "VMOD014", "system/s"), 0, "{:?}", b.findings);
    assert_eq!(count(&b, "VMOD014", "scenario/s.sc"), 0, "{:?}", b.findings);
}
