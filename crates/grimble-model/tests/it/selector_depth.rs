//! A selector nested past `MAX_SELECTOR_NESTING` is a parse diagnostic, never a stack overflow.

use grimble_model::fmt::format_file;
use grimble_model::fold::fold_file;
use grimble_model::parse::{MAX_SELECTOR_NESTING, parse_file};

fn model(selector: &str) -> String {
    format!("grimble = \"2\";\nmodule m;\nnode a : trusted {{ owns {selector}; }}\n")
}

fn depth_diags(selector: &str) -> usize {
    let file = parse_file("a.grmb", model(selector).as_bytes());
    file.diags
        .iter()
        .filter(|d| d.rule == "MDL009" && d.message.contains("nest at most"))
        .count()
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn deeply_nested_parentheses_are_one_diagnostic() {
    let n = 20_000;
    let sel = format!("{}\"x\"{}", "(".repeat(n), ")".repeat(n));
    assert_eq!(depth_diags(&sel), 1);
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn a_long_run_of_negations_is_one_diagnostic() {
    let sel = format!("{}\"x\"", "!".repeat(20_000));
    assert_eq!(depth_diags(&sel), 1);
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn nesting_at_the_limit_is_accepted() {
    let n = MAX_SELECTOR_NESTING;
    let sel = format!("{}\"x\"{}", "(".repeat(n), ")".repeat(n));
    assert_eq!(depth_diags(&sel), 0);
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn a_too_deep_selector_still_formats_and_folds() {
    let sel = format!("{}\"x\"", "!".repeat(20_000));
    let file = parse_file("a.grmb", model(&sel).as_bytes());
    assert!(
        format_file(&file).is_ok(),
        "a depth diagnostic is not damage, so the file formats"
    );
    drop(fold_file(&file, ""));
}
