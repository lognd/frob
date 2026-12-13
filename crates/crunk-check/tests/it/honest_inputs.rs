//! A run never reads as clean when it ignored something: a stylesheet that did not parse is a
//! finding, and a `--ticket-scope` crunk does not honour is noted.

// frob:ticket 01M9GN67379PBQS5TBPEXWM99B

use std::path::Path;

use crunk_check::{CheckOptions, run};

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, text).expect("write");
}

fn repo(css: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "crunk.toml",
        crunk_spec::presets::preset("default").expect("default preset"),
    );
    write(dir.path(), "styles/components/card.css", css);
    dir
}

// frob:tests crates/crunk-rules/src/rules/org006.rs::Org006
#[test]
fn a_broken_stylesheet_is_reported_not_read_as_clean() {
    let dir = repo(".card {\n  color: ;;; }}} {{{\n");
    let found = run(dir.path(), &CheckOptions::default()).expect("run");
    let org006: Vec<_> = found
        .report
        .findings
        .iter()
        .filter(|f| f.rule.as_str() == "ORG006")
        .collect();
    assert_eq!(org006.len(), 1, "{:?}", found.report.findings);
    assert!(
        org006[0].message.contains("card.css"),
        "{}",
        org006[0].message
    );
}

// frob:ticket 01M9GPE1GWNAP3S1A683ZH1993
// frob:tests crates/crunk-check/src/lib.rs::run_to_tier
#[test]
fn an_unhonoured_ticket_scope_is_noted_in_the_warnings() {
    let dir = repo(".card { margin: 0; }\n");
    let opts = CheckOptions {
        ticket_scope: Some(vec!["styles/components/card.css".to_owned()]),
        ..CheckOptions::default()
    };
    let scoped = run(dir.path(), &opts).expect("run");
    assert!(
        scoped
            .warnings
            .iter()
            .any(|w| w.contains("--ticket-scope") && w.contains("does not narrow")),
        "{:?}",
        scoped.warnings
    );
    let plain = run(dir.path(), &CheckOptions::default()).expect("run");
    assert!(plain.warnings.iter().all(|w| !w.contains("--ticket-scope")));
}

// frob:ticket 01M9PTHJKKE0H25QF8VY13BP97
// frob:tests crates/crunk-check/src/coverage.rs::notes
#[test]
fn a_lint_warn_severity_is_noted_as_read_as_error() {
    let dir = repo(".card { margin: 13px; }\n");
    let text = crunk_spec::presets::preset("default")
        .expect("default preset")
        .replace("[lint]", "[lint]\nCOLOR001 = \"warn\"");
    write(dir.path(), "crunk.toml", &text);
    let found = run(dir.path(), &CheckOptions::default()).expect("run");
    assert!(
        found
            .warnings
            .iter()
            .any(|w| w.contains("COLOR001") && w.contains("read as error")),
        "{:?}",
        found.warnings
    );
}

// frob:ticket 01M9PTHJKKE0H25QF8VY13BP97
// frob:tests crates/crunk-check/src/coverage.rs::notes
#[test]
fn the_shipped_preset_and_an_error_severity_draw_no_lint_note() {
    let dir = repo(".card { margin: 13px; }\n");
    let found = run(dir.path(), &CheckOptions::default()).expect("run");
    assert!(
        !found.warnings.iter().any(|w| w.contains("read as error")),
        "{:?}",
        found.warnings
    );
    let text = crunk_spec::presets::preset("default")
        .expect("default preset")
        .replace("[lint]", "[lint]\nCOLOR001 = \"error\"");
    write(dir.path(), "crunk.toml", &text);
    let found = run(dir.path(), &CheckOptions::default()).expect("run");
    assert!(
        !found.warnings.iter().any(|w| w.contains("read as error")),
        "{:?}",
        found.warnings
    );
}
