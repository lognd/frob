//! The GRL lint pack (GRL v2 S16): the parsed pack as `model.grl_*` relations and the policy lints over them.

// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE

use gob_plan::check::check_file;
use gob_plan::examples::run_example;
use gob_plan::exec::outcome::{Kind, outcomes};
use gob_plan::exec::relations::Relations;
use gob_plan::exec::{Input, relations::SideData};
use gob_plan::grl::ast::File;
use gob_plan::grl::parse;
use gob_plan::lintpack::{fill, tables};
use gob_plan::lower::lower_rule;
use gob_plan::plan::Provenance;
use gob_text::FileInterner;

const LINTS: [(&str, &str); 4] = [
    (
        "GRL101",
        include_str!("../../../../packs/std/lint/GRL101.grl"),
    ),
    (
        "GRL102",
        include_str!("../../../../packs/std/lint/GRL102.grl"),
    ),
    (
        "GRL104",
        include_str!("../../../../packs/std/lint/GRL104.grl"),
    ),
    (
        "GRL105",
        include_str!("../../../../packs/std/lint/GRL105.grl"),
    ),
];

const SHIPPED: [&str; 7] = [
    include_str!("../../../../packs/std/rules/TODO001.grl"),
    include_str!("../../../../packs/std/ported/CI001.grl"),
    include_str!("../../../../packs/std/ported/CI003.grl"),
    include_str!("../../../../packs/std/ported/CLAIM001.grl"),
    include_str!("../../../../packs/std/ported/SCOPE001.grl"),
    include_str!("../../../../packs/std/ported/VMOD001.grl"),
    include_str!("../../../../packs/std/ported/VMOD002.grl"),
];

// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
fn parsed(src: &str) -> File {
    let p = parse(FileInterner::new().intern("p.grl"), src);
    assert!(p.is_ok(), "{:?}", p.errors);
    p.file
}

/// How many Fire findings the lint `id` reports over `side`.
// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
fn fires(id: &str, side: SideData) -> usize {
    let (_, text) = LINTS.iter().find(|(i, _)| *i == id).expect("lint");
    let file = parsed(text);
    let plan = lower_rule(&file.rules[0], Provenance::Std).expect("lowers");
    let model = gob_symbols::model_of_source("markdown", "").expect("model");
    let input = Input {
        model: &model,
        source: None,
    };
    let rels = Relations::new().with_side(side);
    let out = outcomes(&plan, &input, &rels).expect("runs");
    out.findings.iter().filter(|f| f.kind == Kind::Fire).count()
}

/// A pack with one rule missing everything, and one complete rule.
const MIXED: &str = r#"rule BAD001 "bad" {
  lang *
  find c: comment where c.code ~ /danger/
  explain """
    e
  """
}
rule OK001 "ok" {
  lang *
  find c: comment
  report c "m"
  example fire { diff ["a"] }
  example clean { diff ["a"] }
  explain """
    e
    ## Remedy
    r
  """
}
"#;

// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
// frob:tests crates/gob-plan/src/lintpack.rs::tables
#[test]
fn tables_hold_a_row_per_rule_clause_and_example() {
    let side = tables(MIXED, &parsed(MIXED)).expect("tables");
    let rules = side.get("model.grl_rules").expect("rules");
    assert_eq!(rules.len(), 2);
    assert_eq!(side.get("model.grl_clauses").expect("clauses").len(), 3);
    assert_eq!(side.get("model.grl_examples").expect("examples").len(), 2);
}

// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
// frob:tests crates/gob-plan/src/lintpack.rs::fill
#[test]
fn each_lint_fires_on_the_bad_rule_and_not_on_the_good_one() {
    let file = parsed(MIXED);
    for id in ["GRL101", "GRL102", "GRL104"] {
        let mut side = SideData::new();
        fill(&mut side, MIXED, &file).expect("fill");
        assert_eq!(fires(id, side), 1, "{id}");
    }
    let mut side = SideData::new();
    fill(&mut side, MIXED, &file).expect("fill");
    assert_eq!(fires("GRL105", side), 1, "GRL105");
}

// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
// frob:tests crates/gob-plan/src/lintpack.rs::tables
#[test]
fn the_shipped_std_and_ported_rules_pass_every_lint() {
    for src in SHIPPED {
        let file = parsed(src);
        for (id, _) in LINTS {
            let mut side = SideData::new();
            fill(&mut side, src, &file).expect("fill");
            assert_eq!(fires(id, side), 0, "{id} fires on a shipped rule:\n{src}");
        }
    }
}

// frob:ticket 01MADZH6NJDYA4EM1XC2H83MBE
#[test]
fn the_lint_rules_check_clean_and_their_examples_pass() {
    for (id, text) in LINTS {
        let file = parsed(text);
        assert_eq!(file.rules.len(), 1, "{id}");
        let diags = check_file(&file);
        assert!(diags.is_empty(), "{id}: {diags:?}");
        let rule = &file.rules[0];
        assert!(!rule.examples.is_empty(), "{id}");
        for e in &rule.examples {
            let r = run_example(rule, e).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert!(r.passed, "{id}: {} {}", r.message, r.diff);
        }
    }
}
