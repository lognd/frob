//! COH002 reads a callee's body when the name classifier cannot place the callee.

// frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW

use gob_languages::Language;
use gob_rules::Severity;
use grimble_check::coh_pass::{CohPassOptions, analyze};
use grimble_lints::pass::{PathFile, PathFinding};

/// COH002 findings of one Rust file under `opts`.
fn coh002_with(text: &str, opts: &CohPassOptions) -> Vec<PathFinding> {
    let files = [PathFile {
        path: "src/lib.rs",
        language: Language::Rust,
        text,
    }];
    analyze(&files, opts)
        .findings
        .into_iter()
        .filter(|f| f.rule == "COH002")
        .collect()
}

/// COH002 findings of one Rust file under the default options.
fn coh002_of(text: &str) -> Vec<PathFinding> {
    coh002_with(text, &CohPassOptions::default())
}

/// A caller that branches on a computed value and calls `helper` in the branch.
const CALLER: &str = "pub fn f(a: u32) -> u32 {\n    let x = compute(a);\n    if x > 3 {\n        helper(x);\n    }\n    x\n}\n";

/// A helper that does file IO through a name the classifier places.
const IO_HELPER: &str = "fn helper(x: u32) {\n    std::fs::write(\"out\", x.to_string());\n}\n";

// frob:tests crates/grimble-check/src/callee_effects.rs::infer_callee_effects
#[test]
fn a_callee_that_does_fs_io_fires_not_unresolved() {
    let found = coh002_of(&format!("{IO_HELPER}{CALLER}"));
    let sev: Vec<_> = found.iter().map(|f| f.severity).collect();
    assert_eq!(sev, [Severity::Error], "{found:?}");
    assert!(found[0].message.contains("helper"), "{found:?}");
}

// frob:tests crates/grimble-check/src/callee_effects.rs::infer_callee_effects
#[test]
fn a_callee_reaching_io_through_another_helper_fires() {
    let deep =
        "fn inner() {\n    std::fs::remove_file(\"x\");\n}\nfn helper(x: u32) {\n    inner();\n}\n";
    let found = coh002_of(&format!("{deep}{CALLER}"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, Severity::Error);
}

// frob:tests crates/grimble-check/src/callee_effects.rs::infer_callee_effects
#[test]
fn a_pure_helper_is_clean() {
    let pure = "fn helper(x: u32) -> u32 {\n    x * 2\n}\n";
    let found = coh002_of(&format!("{pure}{CALLER}"));
    assert!(found.is_empty(), "{found:?}");
}

// frob:tests crates/grimble-check/src/callee_effects.rs::infer_callee_effects
#[test]
fn an_ambiguous_callee_stays_unresolved() {
    let two = "mod a {\n    pub fn helper(x: u32) {\n        std::fs::write(\"o\", \"\");\n    }\n}\nmod b {\n    pub fn helper(x: u32) -> u32 {\n        x\n    }\n}\n";
    let found = coh002_of(&format!("{two}{CALLER}"));
    assert!(!found.is_empty(), "{found:?}");
    assert!(
        found.iter().all(|f| f.severity == Severity::Unresolved),
        "{found:?}"
    );
}

// frob:tests crates/grimble-check/src/callee_effects.rs::infer_callee_effects
#[test]
fn a_recursive_helper_with_an_unknown_call_stays_unresolved() {
    let rec = "fn helper(x: u32) {\n    helper(x - 1);\n    mystery(x);\n}\n";
    let found = coh002_of(&format!("{rec}{CALLER}"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, Severity::Unresolved);
}

// frob:tests crates/grimble-check/src/coh002.rs::judge
#[test]
fn the_coh_override_beats_the_body_of_the_callee() {
    let mut opts = CohPassOptions::default();
    opts.coh002.trivial.push("helper".to_owned());
    let found = coh002_with(&format!("{IO_HELPER}{CALLER}"), &opts);
    assert!(found.is_empty(), "{found:?}");
}

/// A fn that branches on a computed value and writes a fixture file in the branch.
const WRITER: &str = "fn f(a: u32) {\n    let x = compute(a);\n    if x > 3 {\n        std::fs::write(\"o\", \"\");\n    }\n}\n";

// frob:tests crates/grimble-check/src/coh_pass.rs::judge_coh002
#[test]
fn a_test_fn_that_branches_then_writes_is_clean() {
    let text = format!("#[test]\n{WRITER}");
    assert!(coh002_of(&text).is_empty(), "{:?}", coh002_of(&text));
    let in_mod = format!("#[cfg(test)]\nmod t {{\n{WRITER}}}\n");
    assert!(coh002_of(&in_mod).is_empty());
}

// frob:tests crates/grimble-check/src/coh_pass.rs::judge_coh002
#[test]
fn the_same_fn_outside_a_test_fires() {
    let found = coh002_of(WRITER);
    assert!(
        found.iter().any(|f| f.severity == Severity::Error),
        "{found:?}"
    );
}

// frob:tests crates/grimble-check/src/coh_pass.rs::judge_coh002
#[test]
fn a_file_under_tests_is_skipped() {
    let files = [PathFile {
        path: "crates/x/tests/it/support.rs",
        language: Language::Rust,
        text: WRITER,
    }];
    let found = analyze(&files, &CohPassOptions::default());
    assert!(found.findings.iter().all(|f| f.rule != "COH002"));
}

// frob:tests crates/grimble-check/src/callee_effects.rs::infer_callee_effects
#[test]
fn a_self_recursive_walker_is_not_a_decision_with_effect() {
    let walk = "fn walk(n: u32, out: &mut Vec<u32>) {\n    let more = compute(n);\n    let _ = std::fs::read_dir(\"d\");\n    if more > 0 {\n        walk(n - 1, out);\n    }\n}\n";
    let found = coh002_of(walk);
    assert!(
        found.iter().all(|f| f.severity != Severity::Error),
        "{found:?}"
    );
}

// frob:tests crates/grimble-check/src/callee_effects.rs::infer_callee_effects
#[test]
fn a_pure_recursive_helper_is_clean() {
    let rec = "fn helper(x: u32) -> u32 {\n    if x == 0 { 0 } else { helper(x - 1) }\n}\n";
    let found = coh002_of(&format!("{rec}{CALLER}"));
    assert!(found.is_empty(), "{found:?}");
}

// frob:tests crates/grimble-check/src/callee_effects.rs::infer_callee_effects
#[test]
fn a_recursive_helper_with_io_still_fires_in_its_caller() {
    let rec = "fn helper(x: u32) {\n    std::fs::write(\"o\", \"\");\n    helper(x - 1);\n}\n";
    let found = coh002_of(&format!("{rec}{CALLER}"));
    let sev: Vec<_> = found.iter().map(|f| f.severity).collect();
    assert_eq!(sev, [Severity::Error], "{found:?}");
}
