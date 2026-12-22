//! `example ... fixed`: the runner applies the rule's machine fixes and compares byte for byte.

// frob:ticket 01MADYTJKVFXH33RCN8T2D1028

use gob_plan::examples::{ExampleResult, RunError, run_example};
use gob_plan::grl::parse;
use gob_text::FileInterner;

fn rule(fixes: &str, example: &str) -> String {
    format!(
        "rule TST001 \"t\" {{\n  lang rust\n  find c: `$X.unwrap()`\n  report c \"x\"\n  {fixes}\n  {example}\n  explain \"\"\"\n    Why.\n    ## Remedy\n    Fix.\n  \"\"\"\n}}\n"
    )
}

fn run(src: &str) -> Result<ExampleResult, RunError> {
    let parsed = parse(FileInterner::new().intern("rules/T.grl"), src);
    assert!(parsed.is_ok(), "{:?}\n{src}", parsed.errors);
    let r = &parsed.file.rules[0];
    run_example(r, &r.examples[0])
}

fn fixed_example(fixed: &str) -> String {
    format!(
        "example fire rust {{\n    file \"a.rs\" \"\"\"\n      fn main() {{\n          let a = x.unwrap(); //~ error\n      }}\n    \"\"\"\n    fixed \"\"\"\n{fixed}    \"\"\"\n  }}"
    )
}

const GOOD: &str = "      fn main() {\n          let a = x.expect(\"msg\"); //~ error\n      }\n";

// frob:tests crates/gob-plan/src/examples/runner.rs::run_example
#[test]
fn a_fixed_block_matching_the_machine_fix_output_passes() {
    let src = rule(
        "fix c -> `$X.expect(\"msg\")` [machine]",
        &fixed_example(GOOD),
    );
    let r = run(&src).unwrap();
    assert!(r.passed, "{} {}", r.message, r.diff);
}

// frob:tests crates/gob-plan/src/examples/runner.rs::run_example
#[test]
fn a_fixed_block_that_differs_fails_with_grl016_and_a_diff() {
    let src = rule(
        "fix c -> `$X.expect(\"other\")` [machine]",
        &fixed_example(GOOD),
    );
    let r = run(&src).unwrap();
    assert!(!r.passed);
    assert_eq!(r.code, Some("GRL016"));
    assert!(
        r.diff.contains("+ ") && r.diff.contains("other"),
        "{}",
        r.diff
    );
}

// frob:tests crates/gob-plan/src/exec/fix_batch.rs::apply_machine_fixes
#[test]
fn a_review_fix_is_shown_not_applied() {
    let unchanged = "      fn main() {\n          let a = x.unwrap(); //~ error\n      }\n";
    let src = rule(
        "fix c -> `$X.expect(\"msg\")` [maybe-incorrect]",
        &fixed_example(unchanged),
    );
    let r = run(&src).unwrap();
    assert!(r.passed, "{} {}", r.message, r.diff);
}

// frob:tests crates/gob-plan/src/exec/fix_batch.rs::apply_machine_fixes
#[test]
fn overlapping_machine_fixes_reject_the_later_one_and_say_so() {
    let src = rule(
        "fix c -> `$X.expect(\"msg\")` [machine]\n  fix delete c [machine]",
        &fixed_example(GOOD),
    );
    let r = run(&src).unwrap();
    assert!(!r.passed);
    assert!(r.message.contains("overlap"), "{}", r.message);
    assert!(r.message.contains("frob rule test"), "{}", r.message);
}

// frob:tests crates/gob-plan/src/examples/runner.rs::run_example
#[test]
fn a_fixed_block_with_two_files_is_refused_with_the_remedy() {
    let ex = "example fire rust {\n    file \"a.rs\" \"\"\"\n      fn a() { x.unwrap(); }\n    \"\"\"\n    file \"b.rs\" \"\"\"\n      fn b() {}\n    \"\"\"\n    fixed \"\"\"\n      z\n    \"\"\"\n  }";
    let src = rule("fix c -> `$X.expect(\"msg\")` [machine]", ex);
    let e = run(&src).unwrap_err();
    assert!(e.to_string().contains("exactly one `file`"), "{e}");
}

const FIX_RULE: &str = "rule TST001 \"t\" {\n  lang rust\n  find c: `$X.unwrap()`\n  report c \"x\"\n  fix c -> `$X.expect(\"msg\")` [machine]\n  explain \"\"\"\n    Why.\n    ## Remedy\n    Fix.\n  \"\"\"\n}\n";

// frob:tests crates/gob-plan/src/verbs/fix.rs::fix_source
#[test]
fn rule_fix_rewrites_the_file_text() {
    let src = "fn main() {\n    let a = x.unwrap();\n}\n";
    let r =
        gob_plan::verbs::fix::fix_source("rules/T.grl", FIX_RULE, "TST001", "rust", src).unwrap();
    assert!(r.changed && r.applied == 1 && r.rejected == 0, "{r:?}");
    assert!(r.text.contains("x.expect(\"msg\")"), "{}", r.text);
    let again =
        gob_plan::verbs::fix::fix_source("rules/T.grl", FIX_RULE, "TST001", "rust", &r.text)
            .unwrap();
    assert!(!again.changed, "second run is a no-op");
}

// frob:tests crates/gob-plan/src/verbs/fix.rs::fix_source
#[test]
fn rule_fix_names_an_unknown_rule() {
    let e =
        gob_plan::verbs::fix::fix_source("rules/T.grl", FIX_RULE, "NOPE", "rust", "fn a() {}\n")
            .unwrap_err();
    assert!(e.to_string().contains("no rule `NOPE`"), "{e}");
}

// frob:ticket 01MAEVA2CFMCDT6XF6RHG03QJ7
// frob:tests crates/gob-plan/src/verbs/fix.rs::fix_rounds
#[test]
fn fix_rounds_converges_and_is_not_stalled() {
    let src = "fn main() {\n    let a = x.unwrap();\n}\n";
    let r =
        gob_plan::verbs::fix::fix_rounds("rules/T.grl", FIX_RULE, "TST001", "rust", src).unwrap();
    assert!(r.changed && !r.stalled && r.rounds == 1, "{r:?}");
    assert!(r.text.contains("x.expect(\"msg\")"));
}

// frob:ticket 01MAEVA2CFMCDT6XF6RHG03QJ7
// frob:tests crates/gob-plan/src/verbs/fix.rs::fix_rounds
#[test]
fn fix_rounds_reports_fix_stalled_after_three_rounds() {
    // The fix re-introduces an `.unwrap()` call, so every round fires again.
    let rule = FIX_RULE.replace("`$X.expect(\"msg\")`", "`$X.a().unwrap()`");
    let src = "fn main() {\n    let a = x.unwrap();\n}\n";
    let r = gob_plan::verbs::fix::fix_rounds("rules/T.grl", &rule, "TST001", "rust", src).unwrap();
    assert!(r.stalled && r.rounds == 3 && r.applied == 3, "{r:?}");
    let note = r.note.unwrap();
    assert!(
        note.starts_with("fix-stalled") && note.contains("frob rule test TST001"),
        "{note}"
    );
}
