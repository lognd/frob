#![allow(
    clippy::disallowed_methods,
    reason = "a test writes fixtures into a temporary repository"
)]
//! `frob_check::adoption::detect` reads the repository root and honours `frob.toml` switches.

// frob:ticket 01MB70B006HKQDTQ9NW9RRJ8WG

use std::path::Path;

fn rules(root: &Path) -> Vec<String> {
    frob_check::adoption::detect(root)
        .into_iter()
        .map(|g| g.rule)
        .collect()
}

// frob:tests crates/frob-check/src/adoption.rs::detect
#[test]
fn detect_reports_a_modelless_project_and_frob_toml_can_switch_the_gap_off() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    assert!(rules(root).is_empty(), "an empty repository is not nagged");

    std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"x\"\n").expect("manifest");
    let gaps = frob_check::adoption::detect(root);
    assert_eq!(gaps.len(), 1, "{gaps:?}");
    assert_eq!(gaps[0].rule, "ADOPT001");
    assert_eq!(gaps[0].class, frob_check::adoption::GAP_CLASS);
    assert!(gaps[0].fact.contains("Cargo.toml"), "{}", gaps[0].fact);

    std::fs::write(
        root.join("frob.toml"),
        "[rules.ADOPT001]\nseverity = \"off\"\n",
    )
    .expect("config");
    assert!(rules(root).is_empty(), "frob.toml switched ADOPT001 off");
}

// frob:ticket 01MB8VE73VJFRH6WVGGMVSF1RF
// frob:tests crates/frob-check/src/adoption.rs::record_check
#[test]
fn a_recorded_check_with_errors_and_no_baseline_raises_adopt008() {
    let dir = tempfile::tempdir().expect("tempdir");
    let error = |rule: &str| {
        gob_rules::Finding::new(
            rule.parse().expect("rule id"),
            gob_rules::Severity::Error,
            None,
            "standing",
            "a.rs",
        )
    };
    frob_check::adoption::record_check(dir.path(), &[error("DOC001"), error("DOC001")]);
    let gaps = frob_check::adoption::detect(dir.path());
    assert_eq!(gaps.len(), 1, "{gaps:?}");
    assert_eq!(
        gaps[0].run,
        "frob baseline adopt DOC001 --reason <why> --ticket <ticket>"
    );
}
