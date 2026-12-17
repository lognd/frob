//! The baseline adopt and prune helpers every product's `baseline` verbs call.
// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD

use gob_check::CheckReport;
use gob_check::{FidelityReport, Stats, Timing};
use gob_diagnostics::UnresolvedPolicy;
use gob_product::baseline_cmd::{adopt, adopt_text, prune};
use gob_rules::{Finding, RuleId, Severity};
use gob_text::FileInterner;
use std::collections::{BTreeMap, HashMap};

fn rule() -> RuleId {
    "PM009".parse().unwrap()
}

/// A report with no findings, to add findings to.
fn report_in(_root: &std::path::Path) -> CheckReport {
    CheckReport {
        findings: Vec::new(),
        suppressed: Vec::new(),
        files: FileInterner::default(),
        digests: HashMap::default(),
        timing: Timing::default(),
        stats: Stats::default(),
        fix: None,
        warnings: Vec::new(),
        scope: None,
        fail_on: gob_check::FailOn::Error,
        fail_on_unresolved: UnresolvedPolicy::default(),
        subjects_examined: BTreeMap::default(),
        fidelity: FidelityReport::default(),
        fix_blocked: BTreeMap::default(),
        namespaces: HashMap::default(),
        siblings: Vec::new(),
        precision_history: None,
    }
}

fn with_finding(mut report: CheckReport) -> CheckReport {
    report
        .findings
        .push(Finding::new(rule(), Severity::Error, None, "msg", "anchor"));
    report
}

// frob:tests crates/gob-product/src/baseline_cmd.rs::adopt_text
#[test]
fn adopting_a_rule_writes_its_table_and_counts_the_keys() {
    let dir = tempfile::tempdir().unwrap();
    let report = with_finding(report_in(dir.path()));
    let (text, keys) = adopt_text(None, "frob", &rule(), "why", "~ABCD", &report).unwrap();
    assert_eq!(keys, 1);
    assert!(text.contains("PM009"), "{text}");
    // the same rule twice is refused
    assert!(adopt_text(Some(&text), "frob", &rule(), "why", "~ABCD", &report).is_err());
}

// frob:tests crates/gob-product/src/baseline_cmd.rs::adopt
#[test]
fn adopt_writes_the_baseline_file_and_refuses_a_bad_ticket_handle() {
    let dir = tempfile::tempdir().unwrap();
    let report = with_finding(report_in(dir.path()));
    assert!(adopt(dir.path(), "frob", "PM009", "why", "not-a-handle", &report).is_err());
    let data = adopt(dir.path(), "frob", "PM009", "why", "~ABCD", &report).unwrap();
    assert_eq!(data.keys, 1);
    assert_eq!(data.path, "frob-baseline.toml");
    let text = std::fs::read_to_string(dir.path().join(&data.path)).unwrap();
    assert!(text.contains("PM009"), "{text}");
}

// frob:tests crates/gob-product/src/baseline_cmd.rs::prune
#[test]
fn prune_writes_nothing_without_a_baseline_and_drops_a_table_that_no_longer_fires() {
    let dir = tempfile::tempdir().unwrap();
    let report = with_finding(report_in(dir.path()));
    let none = prune(dir.path(), "frob", &report).unwrap();
    assert!(!none.written);
    adopt(dir.path(), "frob", "PM009", "why", "~ABCD", &report).unwrap();
    // the rule now examines subjects and finds none: its table goes
    let mut clean = report_in(dir.path());
    clean.subjects_examined.insert("PM009".to_owned(), 1);
    let done = prune(dir.path(), "frob", &clean).unwrap();
    assert!(done.written);
    assert_eq!(done.tables_deleted, ["PM009".to_owned()]);
}
