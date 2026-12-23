//! The C and C++ coverage provider: gcov text and JSON, llvm-cov export and lcov readers, fail-closed on malformed input.

// frob:ticket 01MAF11P8B6QB96FGKJQP3G580

use std::path::Path;

use frob_evidence::Workspace;
use frob_evidence::coverage::cpp::{
    CppCoverage, gcov_json_to_lcov, gcov_text_to_lcov, lcov_checked, llvm_cov_to_lcov, to_lcov_text,
};
use frob_evidence::coverage::lcov::Lcov;
use frob_evidence::coverage::{CoverageError, CoverageProvider, registered, run_coverage};
use frob_evidence::record::{CoverageStatus, Provider};

const GCOV_TEXT: &str = "\
        -:    0:Source:src/a.c
        -:    0:Graph:a.gcno
        -:    1:// header
        5:    2:int f(int x) {
function f called 5 returned 100% blocks executed 80%
        5:    3:  if (x) {
branch  0 taken 3
branch  1 taken 2 (fallthrough)
        3:    4:    return 1;
    #####:    5:  return 2;
        1*:   6:  return 3;
";

const GCOV_JSON: &str = r#"{"format_version":"2","files":[{"file":"src/a.c","lines":[
{"line_number":2,"count":5,"branches":[{"count":3},{"count":0}]},
{"line_number":4,"count":0},{"line_number":4,"count":2}]}]}"#;

const LLVM: &str = r#"{"type":"llvm.coverage.json.export","version":"2.0.1","data":[{"files":[
{"filename":"src/a.cpp","segments":[[1,1,3,true,true,false],[3,2,0,false,false,false],[5,1,0,true,true,false],[5,20,0,false,false,false]],
"branches":[[2,3,2,4,3,1,0,0,4]]}]}]}"#;

fn workspace() -> (tempfile::TempDir, Workspace) {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().to_path_buf();
    gob_git::Repo::init(&p).expect("init");
    std::fs::write(p.join("frob.toml"), "").expect("toml");
    let ws = Workspace::open(&p, std::sync::Arc::new(gob_time::SystemClock)).expect("workspace");
    (dir, ws)
}

fn touch(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
    std::fs::write(path, body).expect("write");
}

fn lcov(text: &str) -> Lcov {
    Lcov::parse(text, Path::new("/repo"))
}

fn unparseable<T: std::fmt::Debug>(r: Result<T, CoverageError>) -> String {
    match r {
        Err(CoverageError::Unparseable(m)) => m,
        other => panic!("expected Unparseable, got {other:?}"),
    }
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::CppCoverage.provider
// frob:tests crates/frob-evidence/src/coverage/cpp.rs::CppCoverage.language
// frob:tests crates/frob-evidence/src/coverage/cpp.rs::CppCoverage.required_tool
#[test]
fn cpp_is_registered_under_the_command_provider() {
    assert_eq!(CppCoverage.provider(), Provider::Command);
    assert_eq!(CppCoverage.language(), "cpp");
    assert_eq!(CppCoverage.required_tool(), "gcov");
    assert!(registered(Provider::Command).is_some());
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::gcov_text_to_lcov
#[test]
fn gcov_text_gives_line_and_branch_hits() {
    let l = lcov(&gcov_text_to_lcov(GCOV_TEXT).expect("gcov"));
    let f = &l.files["src/a.c"];
    assert_eq!(f.lines.get(&2), Some(&5));
    assert_eq!(f.lines.get(&5), Some(&0));
    assert_eq!(f.lines.get(&6), Some(&1));
    assert!(!f.lines.contains_key(&1), "`-` lines are not measured");
    assert_eq!(f.branches.len(), 2);
    assert!(f.branches.values().all(|t| *t));
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::gcov_text_to_lcov
#[test]
fn gcov_text_malformed_is_an_error_never_zero() {
    assert!(
        unparseable(gcov_text_to_lcov(
            "        -:    0:Source:a.c\n        x:    2:int f;\n"
        ))
        .contains("not a number")
    );
    assert!(unparseable(gcov_text_to_lcov("        1:    2:int f;\n")).contains("Source"));
    assert!(
        unparseable(gcov_text_to_lcov(
            "        -:    0:Source:a.c\n        -:    1:x\n"
        ))
        .contains("no measured line")
    );
    assert!(
        unparseable(gcov_text_to_lcov(
            "        -:    0:Source:a.c\n        1k:    2:x\n"
        ))
        .contains("not a number")
    );
    assert!(
        unparseable(gcov_text_to_lcov(
            "        -:    0:Source:a.c\nbranch  0 maybe 3\n"
        ))
        .contains("branch")
    );
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::gcov_json_to_lcov
#[test]
fn gcov_json_takes_the_highest_count_of_a_repeated_line() {
    let v: serde_json::Value = serde_json::from_str(GCOV_JSON).expect("json");
    let l = lcov(&gcov_json_to_lcov(&v).expect("gcov json"));
    let f = &l.files["src/a.c"];
    assert_eq!(f.lines.get(&4), Some(&2));
    assert_eq!(f.branches.values().filter(|t| **t).count(), 1);
    assert_eq!(f.branches.len(), 2);
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::gcov_json_to_lcov
#[test]
fn gcov_json_malformed_is_an_error() {
    for bad in [
        r#"{"files":[]}"#,
        r#"{"files":[{"lines":[]}]}"#,
        r#"{"files":[{"file":"a.c","lines":[{"line_number":1,"count":-1}]}]}"#,
        r#"{"files":[{"file":"a.c","lines":[{"line_number":1.5,"count":1}]}]}"#,
        r#"{"files":[{"file":"a.c"}]}"#,
    ] {
        let v: serde_json::Value = serde_json::from_str(bad).expect("json");
        unparseable(gcov_json_to_lcov(&v));
    }
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::llvm_cov_to_lcov
#[test]
fn llvm_cov_export_segments_become_line_counts_and_branches() {
    let v: serde_json::Value = serde_json::from_str(LLVM).expect("json");
    let l = lcov(&llvm_cov_to_lcov(&v).expect("llvm"));
    let f = &l.files["src/a.cpp"];
    assert_eq!(f.lines.get(&1), Some(&3));
    assert_eq!(f.lines.get(&2), Some(&3), "inside the region");
    assert_eq!(f.lines.get(&3), Some(&3), "region ends mid-line");
    assert_eq!(f.lines.get(&4), None, "gap without a count is unmapped");
    assert_eq!(f.lines.get(&5), Some(&0));
    assert_eq!(f.lines.get(&6), None);
    assert_eq!(f.branches.len(), 2);
    assert_eq!(f.branches.values().filter(|t| **t).count(), 2);
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::llvm_cov_to_lcov
#[test]
fn llvm_cov_export_wrong_type_version_or_shape_is_an_error() {
    for bad in [
        r#"{"type":"other","version":"2.0.1","data":[]}"#,
        r#"{"type":"llvm.coverage.json.export","version":"3.0.0","data":[]}"#,
        r#"{"type":"llvm.coverage.json.export","data":[]}"#,
        r#"{"type":"llvm.coverage.json.export","version":"2.0.1","data":[{"files":[{"filename":"a.c","segments":[[1,1]]}]}]}"#,
        r#"{"type":"llvm.coverage.json.export","version":"2.0.1","data":[{"files":[{"filename":"a.c","segments":[[1,1,-3,true,true,false]]}]}]}"#,
        r#"{"type":"llvm.coverage.json.export","version":"2.0.1","data":[{"files":[{"filename":"a.c","segments":[]}]}]}"#,
    ] {
        let v: serde_json::Value = serde_json::from_str(bad).expect("json");
        unparseable(llvm_cov_to_lcov(&v));
    }
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::lcov_checked
#[test]
fn lcov_is_checked_strictly_and_dash_branches_become_zero() {
    let ok = "TN:\nSF:a.c\nDA:1,2\nBRDA:1,0,0,-\nBRDA:1,0,1,4\nLF:1\nLH:1\nend_of_record\n";
    let text = lcov_checked(ok).expect("lcov");
    let l = lcov(&text);
    assert_eq!(l.files["a.c"].branches.len(), 2, "the `-` branch is kept");
    for bad in [
        "SF:a.c\nDA:x,1\nend_of_record\n",
        "SF:a.c\nDA:1,1\n",
        "DA:1,1\nend_of_record\n",
        "SF:a.c\nWHAT:1\nend_of_record\n",
        "SF:a.c\nBRDA:1,2\nDA:1,1\nend_of_record\n",
        "SF:a.c\nLF:0\nend_of_record\n",
        "",
    ] {
        unparseable(lcov_checked(bad));
    }
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::to_lcov_text
#[test]
fn format_detection_routes_each_report_and_refuses_the_ambiguous() {
    assert!(to_lcov_text(GCOV_TEXT.as_bytes()).is_ok());
    assert!(to_lcov_text(GCOV_JSON.as_bytes()).is_ok());
    assert!(to_lcov_text(LLVM.as_bytes()).is_ok());
    assert!(to_lcov_text(b"SF:a.c\nDA:1,1\nend_of_record\n").is_ok());
    assert!(unparseable(to_lcov_text(&[0x1f, 0x8b, 8, 0])).contains("gzip"));
    assert!(unparseable(to_lcov_text(b"hello")).contains("not gcov"));
    assert!(unparseable(to_lcov_text(br#"{"data":[],"files":[]}"#)).contains("both"));
    assert!(unparseable(to_lcov_text(b"{}")).contains("neither"));
    assert!(unparseable(to_lcov_text(b"{ not json")).contains("JSON"));
    unparseable(to_lcov_text(&[0xff, 0xfe, 0x00]));
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
// frob:tests crates/frob-evidence/src/coverage/cpp.rs::CppCoverage.has_tests
#[test]
fn has_tests_needs_a_test_framework_or_cmake_test() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    assert!(!CppCoverage.has_tests(root));
    touch(root, "src/a.cpp", "int f();\n");
    touch(root, "CMakeLists.txt", "add_library(a a.cpp)\n");
    assert!(!CppCoverage.has_tests(root));
    touch(root, "t/a_test.cpp", "#include <gtest/gtest.h>\n");
    assert!(CppCoverage.has_tests(root));
}

// frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
// frob:tests crates/frob-evidence/src/coverage/cpp.rs::CppCoverage.has_tests
#[test]
fn has_tests_accepts_a_cmake_add_test() {
    let other = tempfile::tempdir().expect("tempdir");
    touch(
        other.path(),
        "CMakeLists.txt",
        "enable_testing()\nadd_test(NAME t COMMAND t)\n",
    );
    assert!(CppCoverage.has_tests(other.path()));
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::CppCoverage.plan
#[test]
fn plan_runs_gcov_over_gcda_files_or_needs_an_import() {
    let (_dir, ws) = workspace();
    let out = ws.root.join(".frob/coverage/raw/cpp");
    assert!(matches!(
        CppCoverage.plan(&ws, "ctest", &out),
        Err(CoverageError::NoReport(_))
    ));
    touch(&ws.root, ".frob/coverage/import/cpp/r.info", "x");
    let p = CppCoverage.plan(&ws, "ctest", &out).expect("import plan");
    assert_eq!(p.args, ["--version"]);
    touch(&ws.root, "build/a.gcda", "x");
    let p = CppCoverage.plan(&ws, "ctest", &out).expect("gcda plan");
    assert_eq!(p.args[..3], ["-b", "-c", "-p"]);
    assert!(p.args[3].ends_with("a.gcda"));
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::CppCoverage.to_lcov
#[test]
fn to_lcov_joins_reports_drops_outside_files_and_fails_on_any_bad_one() {
    let (_dir, ws) = workspace();
    let out = ws.root.join(".frob/coverage/raw/cpp");
    touch(&ws.root, "build/a.gcda", "x");
    let plan = CppCoverage.plan(&ws, "", &out).expect("plan");
    assert!(matches!(
        CppCoverage.to_lcov(&ws, &plan),
        Err(CoverageError::NoReport(_))
    ));
    touch(&out, "a.c.gcov", GCOV_TEXT);
    touch(
        &out,
        "sys.c.gcov",
        "        -:    0:Source:/usr/include/x.h\n        1:    1:x\n",
    );
    touch(&ws.root, ".frob/coverage/import/cpp/l.json", LLVM);
    let text = CppCoverage.to_lcov(&ws, &plan).expect("lcov");
    assert!(text.contains("SF:src/a.c") && text.contains("SF:src/a.cpp"));
    assert!(!text.contains("/usr/include"));
    touch(
        &out,
        "bad.gcov",
        "        -:    0:Source:b.c\n        z:    1:x\n",
    );
    let msg = unparseable(CppCoverage.to_lcov(&ws, &plan));
    assert!(msg.contains("bad.gcov"), "{msg}");
}

// frob:tests crates/frob-evidence/src/coverage/cpp.rs::CppCoverage.to_lcov
#[test]
fn a_report_of_only_outside_files_is_an_error_not_empty_coverage() {
    let (_dir, ws) = workspace();
    let out = ws.root.join("raw");
    touch(&ws.root, "build/a.gcda", "x");
    let plan = CppCoverage.plan(&ws, "", &out).expect("plan");
    touch(
        &out,
        "s.gcov",
        "        -:    0:Source:/usr/include/x.h\n        1:    1:x\n",
    );
    unparseable(CppCoverage.to_lcov(&ws, &plan));
}

// frob:tests run_coverage
#[test]
fn run_coverage_without_gcda_or_imports_is_missing_report_never_measured() {
    let (_dir, ws) = workspace();
    let s = run_coverage(&ws, Provider::Command, "ctest");
    assert_ne!(s.status, CoverageStatus::Measured, "{s:?}");
    assert_eq!(s.lines_found, 0);
}

// frob:tests CppCoverage.tool_found
#[test]
fn an_imported_report_counts_as_the_tool_found() {
    let dir = tempfile::tempdir().expect("tempdir");
    touch(dir.path(), ".frob/coverage/import/cpp/l.json", LLVM);
    assert!(CppCoverage.tool_found(dir.path(), ""));
}
