//! C and C++ test detection through the catalog: macro tests are tests, helpers are not.

// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ

use frob_tests::build_repo_graph;
use frob_tests::catalog::is_test_fn;
use gob_symbols::SymbolKind;

fn write(root: &std::path::Path, rel: &str, text: &str) {
    let full = root.join(rel);
    std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
    std::fs::write(full, text).expect("write");
}

const GTEST: &str = "#include <gtest/gtest.h>\nint helper() { return 1; }\nTEST(Suite, Name) { EXPECT_EQ(helper(), 1); }\n";
const UNITY: &str = "#include \"unity.h\"\nstatic int util(void) { return 1; }\nvoid test_util(void) { TEST_ASSERT_EQUAL(1, util()); }\n";

// frob:tests crates/frob-tests/src/catalog.rs::is_test_fn
#[test]
fn macro_and_unity_tests_are_tests_and_helpers_are_not() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "tests/suite_test.cpp", GTEST);
    write(dir.path(), "tests/unity_a.c", UNITY);
    let graph = build_repo_graph(dir.path()).expect("graph");
    let mut tests = Vec::new();
    let mut others = Vec::new();
    for rec in graph.records() {
        if rec.kind != SymbolKind::Function {
            continue;
        }
        let text = match rec.symref.path() {
            "tests/suite_test.cpp" => GTEST,
            "tests/unity_a.c" => UNITY,
            _ => continue,
        };
        if is_test_fn(rec, Some(text)) {
            tests.push(rec.symref.to_string());
        } else {
            others.push(rec.symref.to_string());
        }
    }
    assert!(
        tests.iter().any(|t| t.contains("test_util")),
        "{tests:?} / {others:?}"
    );
    assert!(tests.len() >= 2, "{tests:?} / {others:?}");
    assert!(
        others.iter().any(|t| t.contains("helper")),
        "{tests:?} / {others:?}"
    );
    assert!(
        others
            .iter()
            .any(|t| t.contains("util") && !t.contains("test_")),
        "{tests:?} / {others:?}"
    );
}
