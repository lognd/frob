//! Cost classes and compiled strategies (grl-v2 03-core.md section 4.2, 06-parity.md section 7).

// frob:ticket 01MADZH6318A3GJQQ393GVDBC9

use gob_plan::codegen::class::{RuleClass, classify};
use gob_plan::codegen::compiled::{Compiled, Strategy};
use gob_plan::exec::Input;
use gob_plan::exec::outcome::outcomes;
use gob_plan::exec::prefilter::Filtered;
use gob_plan::exec::relations::Relations;
use gob_plan::lower::lower_rule;
use gob_plan::plan::{Plan, Provenance};

const C0: &str = r#"rule TST000 "one-subject" {
  lang typescript
  severity error
  find c: call where c.callee == "danger"
  report c "danger"
  explain """
    Text.

    ## Remedy
    Fix it.
  """
}

"#;

const C1: &str = r#"rule TST001 "per-file-join" {
  lang typescript
  severity error
  find f: function
  find c: call where c in unit f and c.callee == "danger"
  report c "danger in {f.name}"
  explain """
    Text.

    ## Remedy
    Fix it.
  """
}

"#;

const C4: &str = include_str!("../ten_rules/cases/COV001.grl");

const TARGET: &str = "function a() {\n  danger();\n  safe();\n}\n";

fn plan_of(src: &str) -> Plan {
    let parsed = gob_plan::grl::parse(gob_text::FileInterner::new().intern("r.grl"), src);
    lower_rule(&parsed.file.rules[0], Provenance::Std).unwrap()
}

fn rule_files(dir: &str) -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let mut out = Vec::new();
    for e in gob_fs::dir_entries(&root).unwrap() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "grl") {
            let name = format!("rule{}", out.len());
            out.push((name, std::fs::read_to_string(&p).unwrap()));
        }
    }
    out.sort();
    out
}

// frob:tests crates/gob-plan/src/codegen/class.rs::classify
#[test]
fn a_single_subject_rule_is_c0() {
    assert_eq!(classify(&plan_of(C0)), RuleClass::C0);
}

// frob:tests crates/gob-plan/src/codegen/class.rs::classify
#[test]
fn a_rule_joining_two_subjects_within_a_file_is_c1() {
    assert_eq!(classify(&plan_of(C1)), RuleClass::C1);
}

// frob:tests crates/gob-plan/src/codegen/class.rs::classify
#[test]
fn a_reaches_rule_is_c4() {
    assert_eq!(classify(&plan_of(C4)), RuleClass::C4);
}

// frob:tests crates/gob-plan/src/codegen/compiled.rs::Strategy.of
#[test]
fn classes_pick_their_strategy() {
    assert_eq!(Strategy::of(RuleClass::C0), Strategy::PerSubjectLoop);
    assert_eq!(Strategy::of(RuleClass::C1), Strategy::PerSubjectLoop);
    assert_eq!(Strategy::of(RuleClass::C2), Strategy::HashJoin);
    assert_eq!(Strategy::of(RuleClass::C3), Strategy::Interpreted);
    assert_eq!(Strategy::of(RuleClass::C4), Strategy::Interpreted);
}

// frob:tests crates/gob-plan/src/codegen/compiled.rs::Compiled.run
#[test]
fn a_compiled_plan_finds_what_the_plan_finds() {
    let model = gob_symbols::model_of_source("typescript", TARGET).unwrap();
    let source = gob_text::SourceText::new(TARGET.to_owned()).unwrap();
    let input = Input {
        model: &model,
        source: Some(&source),
    };
    let rels = Relations::new();
    for src in [C0, C1] {
        let plan = plan_of(src);
        let want = outcomes(&plan, &input, &rels).unwrap();
        let c = Compiled::new(plan);
        assert_eq!(c.strategy(), Strategy::PerSubjectLoop);
        assert_eq!(c.run(&input, &rels).unwrap(), Filtered::Ran(want.clone()));
        assert_eq!(want.findings.len(), 1);
    }
}

// frob:tests crates/gob-plan/src/codegen/compiled.rs::Compiled.run
#[test]
fn a_compiled_plan_skips_a_file_lacking_its_subject_kind() {
    let model = gob_symbols::model_of_source("typescript", "const x = 1;\n").unwrap();
    let input = Input {
        model: &model,
        source: None,
    };
    let got = Compiled::new(plan_of(C0))
        .run(&input, &Relations::new())
        .unwrap();
    assert!(matches!(got, Filtered::Skipped { .. }), "{got:?}");
}

// frob:tests crates/gob-plan/src/codegen/class.rs::classify
#[test]
fn shipped_rules_classify_and_report_the_distribution() {
    let mut counts = [0usize; 5];
    for dir in [
        "../../packs/std/rules",
        "../../packs/std/ported",
        "tests/ten_rules/cases",
    ] {
        for (name, src) in rule_files(dir) {
            let parsed = gob_plan::grl::parse(gob_text::FileInterner::new().intern(&name), &src);
            for rule in &parsed.file.rules {
                let Ok(plan) = lower_rule(rule, Provenance::Std) else {
                    continue;
                };
                let class = classify(&plan);
                eprintln!("{dir}/{name}: {}", class.name());
                counts[RuleClass::ALL.iter().position(|c| *c == class).unwrap()] += 1;
            }
        }
    }
    eprintln!("class distribution C0..C4: {counts:?}");
    assert!(counts.iter().sum::<usize>() >= 10);
}

// frob:ticket 01MAESSC4ZKSVBE332MBTZK6CA
// frob:tests crates/gob-plan/src/codegen/compiled.rs::Compiled.class
#[test]
fn a_compiled_plan_reports_its_class() {
    assert_eq!(Compiled::new(plan_of(C0)).class(), RuleClass::C0);
    assert_eq!(Compiled::new(plan_of(C4)).class(), RuleClass::C4);
}
