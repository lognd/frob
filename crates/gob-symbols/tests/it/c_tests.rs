use gob_symbols::{
    CTestFramework, FileSymbols, SymbolKind, c_test, c_test_scan, cmake_tests, extract_file,
    is_c_test_file, is_c_test_fn, is_c_test_text, is_cmake_path, is_test_path,
};
use gob_walk::{Digest, FileEntry, LanguageHint};

fn extract(path: &str, text: &str) -> FileSymbols {
    let entry = FileEntry {
        path: path.to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path(path),
    };
    extract_file(&entry, text)
}

const SRC: &str = "#include <gtest/gtest.h>\n\
TEST(Suite, Name) { EXPECT_EQ(1, 1); }\n\
TEST_F(Fix, Other) { ASSERT_TRUE(true); }\n\
int helper() { return 1; }\n";

// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
// frob:tests crates/gob-symbols/src/c_test.rs::is_c_test_file
#[test]
fn c_and_cpp_test_paths_are_recognised() {
    for p in [
        "tests/a.cpp",
        "test/a.c",
        "src/unittests/a.cc",
        "src/foo_test.cpp",
        "src/test_foo.c",
        "src/FooTest.cpp",
        "src/foo.test.cc",
    ] {
        assert!(is_c_test_file(p), "{p}");
        assert!(is_test_path(p), "{p}");
    }
    for p in [
        "src/foo.cpp",
        "src/latest.c",
        "tests/data.json",
        "src/contest.cpp",
    ] {
        assert!(!is_c_test_file(p), "{p}");
    }
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
// frob:tests crates/gob-symbols/src/c_test.rs::c_test_scan
#[test]
fn gtest_cases_and_fixtures_are_scanned() {
    let s = c_test_scan(SRC);
    assert_eq!(s.cases.len(), 2);
    assert_eq!(s.cases[0].name, "Suite.Name");
    assert_eq!(s.cases[0].framework, CTestFramework::GoogleTest);
    assert!(s.cases[1].fixture);
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
// frob:tests crates/gob-symbols/src/c_test.rs::c_test_scan
#[test]
fn catch2_cases_are_scanned_and_hidden_ones_skipped() {
    let s = c_test_scan(
        "#include <catch2/catch.hpp>\nTEST_CASE(\"adds\", \"[.]\") { SECTION(\"a\") { CHECK(1); } }\n",
    );
    assert_eq!(s.cases.len(), 1);
    assert_eq!(s.cases[0].framework, CTestFramework::Catch2);
    assert!(s.cases[0].skipped);
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
// frob:tests crates/gob-symbols/src/c_test.rs::c_test_scan
#[test]
fn doctest_cases_are_scanned() {
    let s = c_test_scan("#include <doctest/doctest.h>\nTEST_CASE(\"d\") { CHECK(1); }\n");
    assert_eq!(s.cases[0].framework, CTestFramework::Doctest);
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
// frob:tests crates/gob-symbols/src/c_test.rs::c_test_scan
#[test]
fn boost_cases_are_scanned() {
    let s = c_test_scan(
        "#include <boost/test/unit_test.hpp>\nBOOST_AUTO_TEST_CASE(b) { BOOST_CHECK(1); }\n",
    );
    assert_eq!(s.cases[0].framework, CTestFramework::Boost);
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
// frob:tests crates/gob-symbols/src/c_test.rs::c_test_scan
#[test]
fn unity_functions_are_scanned() {
    let s = c_test_scan(
        "#include \"unity.h\"\nvoid test_a(void) { TEST_ASSERT(1); }\nvoid helper(void) {}\n",
    );
    assert_eq!(s.cases.len(), 1);
    assert_eq!(s.cases[0].framework, CTestFramework::Unity);
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
// frob:tests crates/gob-symbols/src/c_test.rs::c_test_scan
#[test]
fn cmocka_registered_tests_are_scanned() {
    let s = c_test_scan(
        "#include <cmocka.h>\nstatic void t(void **s) {}\nstatic void u(void **s) {}\nint main(void) { const struct CMUnitTest ts[] = { cmocka_unit_test(t) }; return 0; }\n",
    );
    assert_eq!(s.cases.len(), 1);
    assert_eq!(s.cases[0].framework, CTestFramework::Cmocka);
}

// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
// frob:tests crates/gob-symbols/src/c_test.rs::c_test_scan
#[test]
fn an_unknown_test_macro_is_reported_not_dropped() {
    let s = c_test_scan(
        "MY_FANCY_TEST(a, b) { }\n// TEST(A, B) { }\nconst char *x = \"TEST(A, B) {\";\n",
    );
    assert!(s.cases.is_empty());
    assert_eq!(s.unknown.len(), 1);
    assert_eq!(s.unknown[0].macro_name, "MY_FANCY_TEST");
    assert!(!is_c_test_text("// TEST(A, B) { }\nint x;\n"));
    assert!(is_c_test_text(SRC));
}

// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
// frob:tests crates/gob-symbols/src/c_test.rs::c_test
// frob:tests crates/gob-symbols/src/c_test.rs::is_c_test_fn
#[test]
fn symbols_of_macro_tests_are_matched_in_cpp() {
    let f = extract("t.cpp", SRC);
    let tests: Vec<_> = f
        .symbols
        .iter()
        .filter(|s| s.kind == SymbolKind::Function && is_c_test_fn(s, SRC))
        .collect();
    assert!(!tests.is_empty(), "{:?}", f.symbols);
    assert!(tests.iter().all(|s| c_test(s, SRC).is_some()));
    let helper = f
        .symbols
        .iter()
        .find(|s| s.symref.to_string().contains("helper"));
    if let Some(h) = helper {
        assert!(!is_c_test_fn(h, SRC));
    }
}

// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
// frob:tests crates/gob-symbols/src/c_test.rs::cmake_tests
// frob:tests crates/gob-symbols/src/c_test.rs::is_cmake_path
#[test]
fn ctest_registrations_are_read() {
    assert!(is_cmake_path("CMakeLists.txt"));
    assert!(is_cmake_path("cmake/tests.cmake"));
    assert!(!is_cmake_path("main.cpp"));
    let t = cmake_tests(
        "add_test(NAME unit COMMAND runner)\nadd_test(legacy runner)\ngtest_discover_tests(runner)\n# add_test(NAME no COMMAND x)\n",
    );
    assert!(t.len() >= 3, "{t:?}");
}
