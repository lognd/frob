#![allow(
    clippy::disallowed_methods,
    reason = "a test reads fixtures and outputs, not a walked snapshot"
)]
//! The project's own `rules/**/*.grl` files run under `grimble check`, the files `grimble rule new`
//! scaffolds: a firing line is reported once, a clean file is silent, a rule of another language is
//! not judged, and a file that does not compile is a warning rather than a silent skip.

// frob:ticket 01M9BTVAA4YFN5S2XWYNGP7R16
// frob:ticket 01M9BTVAN493G71AHQ24HQF6AF

use std::path::Path;

use grimble_check::{CheckOptions, run, sibling_document};

const NO_PRINT: &str = "rule NOPE001 \"no-print\" {\n  lang python\n\n  find d: `print($$$ARGS)`\n  report d \"remove print before committing\"\n\n  example fire \"\"\"\n    print(1)        #~ error\n  \"\"\"\n  example clean \"\"\"\n    x = 1\n  \"\"\"\n\n  explain \"\"\"\n    Prints are for debugging.\n\n    ## Remedy\n    Delete the call.\n  \"\"\"\n}\n";
const PRINTS: &str = "def f(x):\n    print(x)\n";
const QUIET: &str = "def f(x):\n    return x\n";

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn check(files: &[(&str, &str)]) -> serde_json::Value {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "grimble.toml", "");
    for (rel, text) in files {
        write(dir.path(), rel, text);
    }
    sibling_document(&run(dir.path(), &CheckOptions::default()).unwrap())
}

fn rows<'a>(doc: &'a serde_json::Value, rule: &str) -> Vec<&'a serde_json::Value> {
    doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["rule"] == rule)
        .collect()
}

// frob:tests crates/grimble-check/src/project_rules.rs::external
// frob:tests crates/gob-plan/src/exec/outcome/mod.rs::site_key
#[test]
fn a_scaffolded_project_rule_fires_once_through_grimble_check() {
    let doc = check(&[("rules/NOPE001.grl", NO_PRINT), ("src/a.py", PRINTS)]);
    let found = rows(&doc, "NOPE001");
    assert_eq!(found.len(), 1, "{}", doc["findings"]);
    assert_eq!(found[0]["file"], "src/a.py", "{}", found[0]);
}

// frob:tests crates/grimble-check/src/project_rules.rs::external
#[test]
fn a_clean_file_is_not_reported_by_a_project_rule() {
    let doc = check(&[("rules/NOPE001.grl", NO_PRINT), ("src/a.py", QUIET)]);
    assert!(rows(&doc, "NOPE001").is_empty(), "{}", doc["findings"]);
}

// frob:tests crates/grimble-check/src/project_rules.rs::external
#[test]
fn a_rule_of_another_language_is_not_judged_and_not_unresolved() {
    let doc = check(&[
        ("rules/NOPE001.grl", NO_PRINT),
        ("web/a.ts", "export const a = 1;\n"),
    ]);
    assert!(rows(&doc, "NOPE001").is_empty(), "{}", doc["findings"]);
}

// frob:tests crates/grimble-check/src/project_rules.rs::load
#[test]
fn a_rule_file_that_does_not_compile_is_a_warning_naming_it() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "grimble.toml", "");
    write(
        dir.path(),
        "rules/BAD001.grl",
        "rule BAD001 \"x\" {\n  severty error\n}\n",
    );
    write(dir.path(), "src/a.py", PRINTS);
    let run = run(dir.path(), &CheckOptions::default()).unwrap();
    let text = run.warnings.join("\n");
    assert!(text.contains("rules/BAD001.grl"), "{text}");
}

// frob:tests crates/grimble-check/src/project_rules.rs::is_rule_file
#[test]
fn a_grl_file_outside_the_rules_directory_is_not_a_project_rule() {
    let doc = check(&[("elsewhere/NOPE001.grl", NO_PRINT), ("src/a.py", PRINTS)]);
    assert!(rows(&doc, "NOPE001").is_empty(), "{}", doc["findings"]);
}

// frob:ticket 01M9QFJY82D6M52RMP6WZB5TPA
// frob:tests crates/grimble-check/src/project_rules.rs::join
#[test]
fn project_rule_findings_and_warnings_join_the_run_together() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "grimble.toml", "");
    write(dir.path(), "rules/NOPE001.grl", NO_PRINT);
    write(
        dir.path(),
        "rules/BAD001.grl",
        "rule BAD001 \"x\" {\n  severty error\n}\n",
    );
    write(dir.path(), "src/a.py", PRINTS);
    let run = run(dir.path(), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&run);
    assert_eq!(rows(&doc, "NOPE001").len(), 1, "{}", doc["findings"]);
    assert!(run.warnings.join("\n").contains("rules/BAD001.grl"));
}
