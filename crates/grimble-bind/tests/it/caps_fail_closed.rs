//! An undecidable capability use fails closed (ticket 01M9X0DX1SX4THQS1FKY9WYNG1): required at every
//! trust level by default, parked only by an `accept` naming its `reason=` (ticket
//! 01M9X0DXEKKWG38QJS3PHSRJW8); `unknowns = "warn"` and `"trusted-exempt"` are migration values.

// frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1

use grimble_bind::{BindInput, Binding};
use grimble_model::{ModelFiles, Unknowns};

fn bind(unknowns: Unknowns, trust: &str, accept: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("src/run.zsh"), "echo a\n").unwrap();
    let model = format!(
        "grimble = \"2\";\nmodule m;\nnode a : {trust} {{\n  owns \"src/**\";\n  {accept}\n}}\n"
    );
    std::fs::write(dir.path().join("design/model.grmb"), &model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new()
        .with_file("design/model.grmb", model.into_bytes())
        .with_unknowns(unknowns);
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &mf,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

/// `(severity is Unresolved, required)` of each no-detector finding.
fn nodet(b: &Binding) -> Vec<bool> {
    b.findings
        .iter()
        .filter(|f| f.rule == "CAP001" && f.anchor.contains("no-detector"))
        .map(|f| f.required)
        .collect()
}

// frob:tests crates/grimble-bind/src/caps.rs::cap_no_detector
#[test]
fn the_default_gates_a_trusted_node() {
    assert_eq!(nodet(&bind(Unknowns::Error, "trusted", "")), vec![true]);
}

// frob:tests crates/grimble-bind/src/caps.rs::cap_no_detector
#[test]
fn warn_does_not_gate() {
    assert_eq!(nodet(&bind(Unknowns::Warn, "foreign", "")), vec![false]);
}

// frob:tests crates/grimble-bind/src/eval.rs::unknown_gates
#[test]
fn trusted_exempt_still_gates_an_unscanned_language() {
    assert_eq!(
        nodet(&bind(Unknowns::TrustedExempt, "trusted", "")),
        vec![true]
    );
}

// frob:ticket 01M9X0DXEKKWG38QJS3PHSRJW8
// frob:tests crates/grimble-bind/src/model.rs::silenced_undecided
#[test]
fn an_accept_needs_its_reason_code() {
    let with = "accept CAP001 atom=\"*\" owner=lognd until=2999-01-01 because=\"x\" reason=\"no-detector\";";
    assert!(nodet(&bind(Unknowns::Error, "trusted", with)).is_empty());
    let without = "accept CAP001 atom=\"*\" owner=lognd until=2999-01-01 because=\"x\";";
    assert_eq!(
        nodet(&bind(Unknowns::Error, "trusted", without)),
        vec![true]
    );
}
