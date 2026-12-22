//! The one answer to "is this repository path a test file or test support".
//!
//! Every checker that skips, scans or exempts test code asks this question of a path, and the
//! answer must not depend on which checker asks. [`is_test_path`] is the union of the universal
//! conventions below and the per-language predicates of this crate
//! ([`is_python_test_file`], [`is_typescript_test_file`], [`is_csharp_test_file`], [`is_c_test_file`]).
//!
//! | Convention | Matches | Source |
//! | --- | --- | --- |
//! | Directory component | `tests`, `test`, `__tests__`, `fixtures` | any language |
//! | Test-support crate | a component `testsupport` or ending `-testsupport` | Cargo workspaces |
//! | File name | `test_*`, `*_test.*`, `*.test.*`, `*.spec.*` | pytest, Go, vitest, jest |
//! | Python | `test*.py`, `*_test.py`, `*_tests.py`, `conftest.py`, any `.py` under `tests` or `test` | pytest, unittest |
//! | TypeScript and JavaScript | `*.test.*`, `*.spec.*`, `*.setup.*`; anything under `__tests__`, `tests`, `test`, `e2e`, `__mocks__` | vitest, jest, playwright |
//! | C# | `*Test.cs`, `*Tests.cs`; anything under `Tests`, `Test`, `EditMode`, `PlayMode` | `NUnit`, `xUnit`, Unity |
//! | C and C++ | a `.c`, `.h`, `.cc`, `.cpp`, `.cxx`, `.hpp`, `.hh` or `.hxx` file named `test_*`, `*_test`, `*_tests`, `*_unittest`, `*Test`, `*Tests`, or under `tests`, `test`, `unittest(s)`, `unit_tests` | `GoogleTest`, Catch2, doctest, Boost.Test, Unity, cmocka |
//!
//! A directory or file name outside the table is not a test path: `src/tests.rs` (a Rust test
//! module), `src/contest.rs` and `crates/gob-testsupporter/` are all ordinary source.
//! A backslash counts as a separator, so a Windows-spelled path answers like its `/` form.

// frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB

use crate::{is_c_test_file, is_csharp_test_file, is_python_test_file, is_typescript_test_file};

/// True when a path component names a test-support crate.
// frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
fn is_support_crate(component: &str) -> bool {
    component == "testsupport" || component.ends_with("-testsupport")
}

/// True when `norm` (a `/`-separated path) matches a language-independent test convention.
// frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
fn is_universal_test_path(norm: &str) -> bool {
    let name = norm.rsplit('/').next().unwrap_or(norm);
    norm.split('/')
        .any(|c| matches!(c, "tests" | "test" | "fixtures" | "__tests__") || is_support_crate(c))
        || name.starts_with("test_")
        || name.contains("_test.")
        || name.contains(".test.")
        || name.contains(".spec.")
}

/// True when the repository-relative `path` names a test or fixture file, or lies in a test-support
/// crate, by the union of the conventions in the module table.
///
/// This is the single predicate behind COH, LOG and TESTQ file skipping, the test selection and the
/// changelog tests-only exemption. A caller that needs a narrower or wider notion (a runner's own
/// discovery patterns, a Cargo auto-discovered target directory) says so in its own name.
// frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
pub fn is_test_path(path: &str) -> bool {
    let norm = path.replace('\\', "/");
    is_universal_test_path(&norm)
        || is_python_test_file(&norm)
        || is_typescript_test_file(&norm)
        || is_csharp_test_file(&norm)
        || is_c_test_file(&norm)
}

/// True when a symref qualifier segment names a Rust test module (`mod tests`, `mod test`).
///
/// A symref qualifier (`path::seg.seg`) is a module path, not a file path, so [`is_test_path`] does
/// not apply to it; this is the module-path counterpart, shared by every caller that asks whether
/// a symbol lives in a test module.
// frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
pub fn is_test_module_segment(segment: &str) -> bool {
    matches!(segment, "tests" | "test")
}

/// True when the repository-relative `path` lies under a `benches/` directory (a Cargo bench
/// target). Narrower than [`is_test_path`], which does not treat `benches` as test code.
// frob:ticket 01MA27749WD501BV151ERMNYX4
pub fn is_bench_path(path: &str) -> bool {
    let norm = path.replace('\\', "/");
    norm.split('/').rev().skip(1).any(|seg| seg == "benches")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every path of `paths` must answer `want`.
    fn all_answer(paths: &[&str], want: bool) {
        for p in paths {
            assert_eq!(is_test_path(p), want, "{p}");
        }
    }

    // frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
    // frob:tests crates/gob-symbols/src/test_path.rs::is_test_path
    #[test]
    fn a_test_directory_of_any_language_is_a_test_path() {
        all_answer(
            &[
                "tests/a.rs",
                "crates/x/tests/it/a.rs",
                "pkg/test/helper.go",
                "web/__tests__/a.js",
                "crates/x/tests/fixtures/f.txt",
                "data/fixtures/case.json",
            ],
            true,
        );
    }

    // frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
    // frob:tests crates/gob-symbols/src/test_path.rs::is_test_path
    #[test]
    fn a_test_support_crate_is_a_test_path() {
        all_answer(
            &[
                "crates/testsupport/src/lib.rs",
                "crates/gob-testsupport/src/lib.rs",
            ],
            true,
        );
    }

    // frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
    // frob:tests crates/gob-symbols/src/test_path.rs::is_test_path
    #[test]
    fn a_test_file_name_of_any_language_is_a_test_path() {
        all_answer(
            &[
                "src/test_a.rs",
                "src/a_test.go",
                "web/a.test.ts",
                "web/a.spec.js",
                "pkg/test_a.sh",
            ],
            true,
        );
    }

    // frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
    // frob:tests crates/gob-symbols/src/test_path.rs::is_test_path
    #[test]
    fn a_python_test_module_or_conftest_is_a_test_path() {
        all_answer(
            &[
                "pkg/testing.py",
                "pkg/a_tests.py",
                "pkg/conftest.py",
                "pkg/sub/test/helper.py",
            ],
            true,
        );
    }

    // frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
    // frob:tests crates/gob-symbols/src/test_path.rs::is_test_path
    #[test]
    fn a_typescript_support_file_is_a_test_path() {
        all_answer(
            &[
                "web/e2e/home.ts",
                "web/__mocks__/api.ts",
                "web/vitest.setup.ts",
            ],
            true,
        );
    }

    // frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
    // frob:tests crates/gob-symbols/src/test_path.rs::is_test_path
    #[test]
    fn a_csharp_test_file_or_directory_is_a_test_path() {
        all_answer(
            &[
                "Assets/Scripts/PlayerTests.cs",
                "Assets/Scripts/PlayerTest.cs",
                "Assets/Tests/Helper.cs",
                "Assets/EditMode/Helper.cs",
            ],
            true,
        );
    }

    // frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
    // frob:tests crates/gob-symbols/src/test_path.rs::is_test_path
    #[test]
    fn a_windows_spelled_path_answers_like_its_slash_form() {
        all_answer(&["pkg\\test_a.py", "crates\\x\\tests\\a.rs"], true);
    }

    // frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
    // frob:tests crates/gob-symbols/src/test_path.rs::is_test_path
    #[test]
    fn ordinary_source_is_not_a_test_path() {
        all_answer(
            &[
                "crates/x/src/lib.rs",
                "crates/x/src/tests.rs",
                "crates/gob-testsupporter/src/lib.rs",
                "src/contest.rs",
                "web/src/a.ts",
                "pkg/a.py",
                "Assets/Scripts/Player.cs",
                "web/src/e2e_helper.rs",
            ],
            false,
        );
    }

    // frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
    // frob:tests crates/gob-symbols/src/test_path.rs::is_test_module_segment
    #[test]
    fn a_tests_or_test_module_segment_is_a_test_module() {
        assert!(is_test_module_segment("tests"));
        assert!(is_test_module_segment("test"));
    }

    // frob:ticket 01M9B3YTYGK7CCZXMZ5B286FFV
    // frob:tests crates/gob-symbols/src/test_path.rs::is_test_module_segment
    #[test]
    fn other_segments_are_not_test_modules() {
        assert!(!is_test_module_segment("contest"));
        assert!(!is_test_module_segment("fixtures"));
    }

    // frob:ticket 01MA27749WD501BV151ERMNYX4
    #[test]
    fn bench_path_is_a_directory_not_a_file_name() {
        assert!(is_bench_path("crates/a/benches/b.rs"));
        assert!(is_bench_path("crates\\a\\benches\\b.rs"));
        assert!(!is_bench_path("crates/a/src/benches"));
        assert!(!is_bench_path("crates/a/src/lib.rs"));
        assert!(!is_test_path("crates/a/benches/b.rs"));
    }
}
