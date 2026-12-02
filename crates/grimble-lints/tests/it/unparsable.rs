//! A file a scanner cannot parse is Unresolved for every rule of the pass, never silently clean.

use gob_languages::Language;
use gob_rules::Severity;
use grimble_lints::pass::{PathFile, PathReport};
use grimble_lints::{err_pass, pair_pass, pass, res_pass, time_pass, typing_pass, unity_pass};

/// An expression nested far past the parse depth cap.
fn too_deep() -> String {
    format!("{}1{}", "(".repeat(600), ")".repeat(600))
}

/// Rust, Python or script source whose body is [`too_deep`].
fn deep_source(language: Language) -> String {
    let e = too_deep();
    match language {
        Language::Python => format!("x = {e}\n"),
        Language::CSharp => format!(
            "using UnityEngine;\nclass A : MonoBehaviour {{ void Update() {{ var x = {e}; }} }}\n"
        ),
        Language::Rust => format!("fn f() {{ let x = {e}; }}\n"),
        _ => format!("function f() {{ const x = {e}; }}\n"),
    }
}

/// The rules of `report` that carry an Unresolved finding for `path`.
fn unresolved_rules(report: &PathReport, path: &str) -> Vec<&'static str> {
    let mut rules: Vec<&'static str> = report
        .findings
        .iter()
        .filter(|f| f.file == path && f.severity == Severity::Unresolved)
        .map(|f| f.rule)
        .collect();
    rules.sort_unstable();
    rules
}

/// Analyze one file of `language` named `path` with `run`.
fn run(path: &str, language: Language, run: impl Fn(&[PathFile<'_>]) -> PathReport) -> PathReport {
    let text = deep_source(language);
    run(&[PathFile {
        path,
        language,
        text: &text,
    }])
}

// frob:tests crates/grimble-lints/src/pass.rs::analyze
#[test]
fn path_rules_are_unresolved_for_an_unparsable_file() {
    let r = run("a.rs", Language::Rust, |f| {
        pass::analyze(f, &grimble_lints::path::Options::default())
    });
    assert_eq!(
        unresolved_rules(&r, "a.rs"),
        ["PATH001", "PATH002", "PATH003"]
    );
}

// frob:tests crates/grimble-lints/src/err_pass.rs::analyze
#[test]
fn err_rules_are_unresolved_for_an_unparsable_file() {
    let r = run("a.rs", Language::Rust, err_pass::analyze);
    assert_eq!(unresolved_rules(&r, "a.rs"), ["ERR001", "ERR002", "ERR003"]);
}

// frob:tests crates/grimble-lints/src/time_pass.rs::analyze
#[test]
fn time_rules_are_unresolved_for_an_unparsable_file() {
    let r = run("a.py", Language::Python, time_pass::analyze);
    assert_eq!(unresolved_rules(&r, "a.py"), ["TIME001", "TIME002"]);
}

// frob:tests crates/grimble-lints/src/res_pass.rs::analyze
#[test]
fn res_rule_is_unresolved_for_an_unparsable_file() {
    let r = run("a.ts", Language::TypeScript, res_pass::analyze);
    assert_eq!(unresolved_rules(&r, "a.ts"), ["RES001"]);
}

// frob:tests crates/grimble-lints/src/typing_pass.rs::analyze
#[test]
fn typing_rule_is_unresolved_for_an_unparsable_file() {
    let r = run("a.ts", Language::TypeScript, typing_pass::analyze);
    assert_eq!(unresolved_rules(&r, "a.ts"), ["TYPING004"]);
}

// frob:tests crates/grimble-lints/src/pair_pass.rs::analyze
#[test]
fn pair_rule_is_unresolved_for_an_unparsable_file() {
    let r = run("a.ts", Language::TypeScript, pair_pass::analyze);
    assert_eq!(unresolved_rules(&r, "a.ts"), ["PAIR001"]);
}

// frob:tests crates/grimble-lints/src/unity_pass.rs::analyze
#[test]
fn unity_hot_rules_are_unresolved_for_an_unparsable_file() {
    let r = run("A.cs", Language::CSharp, unity_pass::analyze);
    assert_eq!(unresolved_rules(&r, "A.cs"), ["UNITY201", "UNITY202"]);
}

// frob:tests crates/grimble-lints/src/unity_pass.rs::analyze_project
#[test]
fn unity_physics_rule_is_unresolved_for_an_unparsable_file() {
    let r = run("A.cs", Language::CSharp, |f| {
        unity_pass::analyze_project(f, &[])
    });
    assert_eq!(unresolved_rules(&r, "A.cs"), ["UNITY302"]);
}
