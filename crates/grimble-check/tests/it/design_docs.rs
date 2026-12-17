#![allow(
    clippy::disallowed_methods,
    reason = "a test reads a design page, not a walked snapshot"
)]
//! The design docs state the folded end-owner and MDL005 behaviour the code implements.

// frob:ticket 01M5MRKJQ8JA1EBR70QJ3C9H73

use std::path::{Path, PathBuf};

/// Read a design page, whitespace-flattened, from the repository root (two levels above this crate).
fn design_page(name: &str) -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/design")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// frob:tests crates/grimble-bind/src/rules/sys003.rs::Sys003
#[test]
fn binding_md_says_end_owner_reports_once_per_clause() {
    let flat = design_page("grimble/binding-sources.md");
    for needle in [
        "reports once",
        "count of units",
        "a sample of at most 3 units",
        "per-unit rows",
        "`bindings` of `grimble check --json`",
    ] {
        assert!(flat.contains(needle), "binding-sources.md lacks `{needle}`");
    }
}

// frob:tests crates/grimble-model/src/check.rs::Checker.selector
#[test]
fn grmb_spec_states_mdl005_is_a_warning_that_suppresses_sys001() {
    let flat = design_page("grimble/grmb-rules.md");
    assert!(
        flat.contains("| MDL005 | MDL-SELECTOR-NO-FILE | Warn |"),
        "MDL005 Warn row missing"
    );
    assert!(
        flat.contains(
            "It suppresses SYS001 for the same selector so one root cause is one finding"
        ),
        "one-root-cause folding missing"
    );
    assert!(
        flat.contains("a selector whose file matches but whose units do not is SYS001"),
        "SYS001 split missing"
    );
}

// frob:ticket 01M96BGW2BG0YA7XXF26YW8PKD
/// Read a repository file raw, from the repository root (two levels above this crate).
fn repo_file(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

// frob:ticket 01M96BGW2BG0YA7XXF26YW8PKD
/// The ids in the first cell of every `R-` table row.
fn requirement_row_ids(doc: &str) -> Vec<String> {
    doc.lines()
        .filter_map(|l| l.strip_prefix("| R-"))
        .filter_map(|l| l.split('|').next())
        .map(|id| format!("R-{}", id.trim()))
        .collect()
}

// frob:ticket 01M96BGW2BG0YA7XXF26YW8PKD
// frob:tests crates/grimble-model/src/kernel.rs::vmodel_findings
#[test]
fn every_requirement_row_has_a_vmodel() {
    let doc = repo_file("docs/design/grimble/system-requirements.md");
    let model = repo_file("design/requirements.grmb");
    let rows = requirement_row_ids(&doc);
    assert!(rows.len() >= 10, "too few R- rows read: {rows:?}");
    for id in &rows {
        let anchor = format!("system-requirements.md#{}\"", id.to_lowercase());
        assert!(
            model.contains(&anchor),
            "{id} has no vmodel in design/requirements.grmb"
        );
    }
}

// frob:ticket 01M96QZRZFV86E4CAGGVB1TGKD
/// The `R-` ids that `design/requirements.grmb` anchors its vmodels to.
fn vmodel_refs(model: &str) -> Vec<String> {
    model
        .lines()
        .filter_map(|l| l.split("system-requirements.md#r-").nth(1))
        .map(|t| format!("R-{}", t.trim_end_matches("\";").to_uppercase()))
        .collect()
}

// frob:ticket 01M96QZRZFV86E4CAGGVB1TGKD
// frob:tests crates/grimble-model/src/kernel.rs::vmodel_findings
#[test]
fn every_vmodel_has_a_row() {
    let doc = repo_file("docs/design/grimble/system-requirements.md");
    let model = repo_file("design/requirements.grmb");
    let rows = requirement_row_ids(&doc);
    for id in vmodel_refs(&model) {
        assert!(
            rows.contains(&id),
            "{id} is in requirements.grmb but has no row"
        );
    }
}
