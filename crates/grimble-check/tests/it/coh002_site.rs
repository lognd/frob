//! An Unresolved COH002 verdict is anchored at the call it is about, not at the top of the file.

// frob:ticket 01M9KTGKNPTY7V8G3FJ283V2TD

use gob_languages::Language;
use gob_rules::Severity;
use grimble_check::coh_pass::{CohPassOptions, analyze};
use grimble_lints::pass::{PathFile, PathFinding};

/// A branch on a computed value whose body calls `mystery`, which no classifier places.
const SOURCE: &str =
    "pub fn f(a: u32) {\n    let x = compute(a);\n    if x > 3 {\n        mystery(x);\n    }\n}\n";

/// COH002 findings of one Rust file under the default options.
fn coh002_of(text: &str) -> Vec<PathFinding> {
    let files = [PathFile {
        path: "src/lib.rs",
        language: Language::Rust,
        text,
    }];
    analyze(&files, &CohPassOptions::default())
        .findings
        .into_iter()
        .filter(|f| f.rule == "COH002")
        .collect()
}

// frob:tests crates/grimble-check/src/coh_pass.rs::judge_coh002
// frob:tests crates/grimble-check/src/coh002.rs::first_call_named
#[test]
fn the_unknown_callee_verdict_points_at_the_call() {
    let found = coh002_of(SOURCE);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, Severity::Unresolved);
    let at = SOURCE.find("mystery").unwrap();
    assert_eq!(found[0].range.0, at, "{found:?}");
}
