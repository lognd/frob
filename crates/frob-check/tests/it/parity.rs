//! Parity of the native `TODO001` with the shipped GRL `packs/std/rules/TODO001.grl` over the same
//! fixture files, through the reusable harness `frob_check::parity` (GRL v2 slice S7).

// frob:ticket 01MADZH1J3NCN4NEJT4YQPMRNQ
// frob:ticket 01MADZH23Z9J7S0QC18494G0KM

use frob_check::parity::{Divergence, Observed, diff, grl_observed, observe};
use frob_check::parity_ledger::Ledger;
use frob_obligations::{InvariantsConfig, collect, evaluate_file};

pub(crate) const GRL_TODO001: &str = include_str!("../../../../packs/std/rules/TODO001.grl");

/// The native `TODO001` findings over `files`, written to a scratch repository first.
// frob:ticket 01MADZH1J3NCN4NEJT4YQPMRNQ
pub(crate) fn native_todo001(files: &[(&str, &str)]) -> Vec<Observed> {
    let dir = tempfile::tempdir().expect("tempdir");
    for (path, text) in files {
        let full = dir.path().join(path);
        std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
        std::fs::write(full, text).expect("write");
    }
    let mut collected = collect(dir.path()).expect("collect");
    let config = InvariantsConfig::load(dir.path()).expect("config");
    let mut found = Vec::new();
    for (path, text) in files {
        let id = collected.files.intern(path);
        let inputs = collected.inputs(dir.path(), None, &config);
        found.extend(
            evaluate_file(&inputs, id, path, text)
                .into_iter()
                .filter(|f| f.rule.as_str() == "TODO001"),
        );
    }
    observe(&found, &collected.files, files)
}

/// The GRL `TODO001` findings over `files`.
// frob:ticket 01MADZH1J3NCN4NEJT4YQPMRNQ
pub(crate) fn grl_todo001(files: &[(&str, &str)]) -> Vec<Observed> {
    grl_observed("TODO001", "TODO001.grl", GRL_TODO001, files).expect("GRL TODO001 runs")
}

/// The shipped ledger's entries that apply to `rule` over `files`.
// frob:ticket 01MADZH23Z9J7S0QC18494G0KM
pub(crate) fn ledger_for(rule: &str, files: &[(&str, &str)]) -> Vec<Divergence> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let paths: Vec<&str> = files.iter().map(|(p, _)| *p).collect();
    Ledger::load(&root)
        .expect("shipped parity-divergences.toml loads")
        .applicable(rule, &paths)
}

// frob:tests crates/frob-check/src/parity.rs::diff
#[test]
fn native_and_grl_todo001_agree_on_markers_owned_and_unowned() {
    let files = [(
        "src/lib.rs",
        "// TODO tidy this\nfn a() {}\n// FIXME later\n// TODO(01J9QKX3M8Z4T7N2V5B6C0D1E2) owned inline\nfn b() -> &'static str { \"TODO in a string\" }\n/* HACK around */\nfn c() {}\n",
    )];
    let native = native_todo001(&files);
    let grl = grl_todo001(&files);
    assert!(!native.is_empty(), "the fixture must make the rule fire");
    diff(&native, &grl).assert_agrees(&ledger_for("TODO001", &files));
}

// frob:ticket 01MAEJB8BZZ2ZWC21R1RCMNEEQ
// frob:tests crates/frob-check/src/parity.rs::grl_observed
#[test]
fn native_and_grl_todo001_agree_on_a_clean_file() {
    let clean = [("src/lib.rs", "fn a() {}\n// nothing to do\n")];
    assert!(native_todo001(&clean).is_empty());
    diff(&native_todo001(&clean), &grl_todo001(&clean))
        .assert_agrees(&ledger_for("TODO001", &clean));
}

// frob:ticket 01MAEJB8BZZ2ZWC21R1RCMNEEQ
// frob:tests crates/frob-check/src/parity.rs::grl_observed
#[test]
fn native_and_grl_todo001_agree_on_a_directive_owned_marker() {
    let owned = [(
        "src/lib.rs",
        "// frob:todo 01J9QKX3M8Z4T7N2V5B6C0D1E2 later\n// TODO owned by the line above\nfn a() {}\n",
    )];
    diff(&native_todo001(&owned), &grl_todo001(&owned))
        .assert_agrees(&ledger_for("TODO001", &owned));
}
