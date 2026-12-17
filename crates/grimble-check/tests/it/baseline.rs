//! `grimble check` reads `grimble-baseline.toml`: a baselined Error is muted, an unlisted one still fails.

// frob:ticket 01M5XMJJHNP9GEX18NSBZF44PC

use std::path::Path;

use grimble_check::{CheckOptions, run};

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A repo whose one source file fires PATH001.
fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "grimble.toml", "[check]\n");
    write(
        dir.path(),
        "src/lib.rs",
        "fn f() -> &'static str {\n    \"/home/ann/data.txt\"\n}\n",
    );
    dir
}

/// Baseline text listing `keys` under PATH001.
fn baseline_text(keys: &[String]) -> String {
    let list = keys
        .iter()
        .map(|k| format!("\"{k}\""))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "version = 2\n\n[grimble.PATH001]\nreason = \"legacy\"\nticket = \"~ZX7DH32\"\nfindings = [{list}]\n"
    )
}

// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn a_baselined_finding_is_muted_and_reported_suppressed() {
    let dir = repo();
    let first = run(dir.path(), &CheckOptions::default()).unwrap();
    let keys: Vec<String> = first
        .report
        .findings
        .iter()
        .filter(|f| f.rule.as_str() == "PATH001")
        .map(|f| f.fingerprint.to_hex())
        .collect();
    assert!(!keys.is_empty(), "fixture must fire PATH001");
    write(dir.path(), "grimble-baseline.toml", &baseline_text(&keys));
    let second = run(dir.path(), &CheckOptions::default()).unwrap();
    assert!(
        second
            .report
            .findings
            .iter()
            .all(|f| f.rule.as_str() != "PATH001"),
        "{:?}",
        second.report.findings
    );
    assert_eq!(
        second
            .report
            .suppressed
            .iter()
            .filter(|(f, _)| f.rule.as_str() == "PATH001")
            .count(),
        keys.len()
    );
}

// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn an_unlisted_key_does_not_mute() {
    let dir = repo();
    write(
        dir.path(),
        "grimble-baseline.toml",
        &baseline_text(&["0".repeat(64)]),
    );
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    assert!(
        r.report
            .findings
            .iter()
            .any(|f| f.rule.as_str() == "PATH001")
    );
}

// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn a_conflicted_baseline_is_a_config_error() {
    let dir = repo();
    write(dir.path(), "grimble-baseline.toml", "<<<<<<< HEAD\n");
    assert!(run(dir.path(), &CheckOptions::default()).is_err());
}

// frob:tests crates/grimble-check/src/config.rs::GrimbleTable
#[test]
fn the_deprecated_strict_knob_is_still_accepted_and_changes_nothing() {
    let dir = repo();
    let plain = run(dir.path(), &CheckOptions::default()).unwrap();
    write(dir.path(), "grimble.toml", "[grimble]\nstrict = true\n");
    let strict = run(dir.path(), &CheckOptions::default()).unwrap();
    let ids = |r: &grimble_check::GrimbleRun| {
        r.report
            .findings
            .iter()
            .map(|f| (f.rule.as_str().to_owned(), f.severity))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&plain), ids(&strict));
}

/// A repo whose model marks an impl `critical;` and cites one example test only: VMOD021 fires.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn critical_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    );
    write(
        dir.path(),
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\n\nsystem s {\n  actor customer : human;\n  goal customer { attr dimension = action; buy; }\n  step customer.lands;\n  scenario sc realizes customer.buy {\n    customer.lands -> end ok;\n    verified_by \"tests/test_a.py::test_a\";\n  }\n  impl customer.lands for sc {\n    ui = \"app.py::run\";\n    critical;\n    verified_by \"tests/test_a.py::test_a\";\n  }\n}\n",
    );
    write(dir.path(), "app.py", "def run(n):\n    return n\n");
    write(
        dir.path(),
        "tests/test_a.py",
        "from app import run\n\n\ndef test_a():\n    assert run(1) == 1\n",
    );
    dir
}

// frob:tests crates/grimble-check/src/product.rs::never_baselined
#[test]
fn a_baselined_critical_shortfall_still_fails() {
    let dir = critical_repo();
    let first = run(dir.path(), &CheckOptions::default()).unwrap();
    let keys: Vec<String> = first
        .report
        .findings
        .iter()
        .filter(|f| f.rule.as_str() == "VMOD021")
        .map(|f| f.fingerprint.to_hex())
        .collect();
    assert_eq!(keys.len(), 1, "{:?}", first.report.findings);
    let list = keys
        .iter()
        .map(|k| format!("\"{k}\""))
        .collect::<Vec<_>>()
        .join(", ");
    write(
        dir.path(),
        "grimble-baseline.toml",
        &format!(
            "version = 2\n\n[grimble.VMOD021]\nreason = \"legacy\"\nticket = \"~ZX7DH32\"\nfindings = [{list}]\n"
        ),
    );
    let second = run(dir.path(), &CheckOptions::default()).unwrap();
    assert!(
        second
            .report
            .findings
            .iter()
            .any(|f| f.rule.as_str() == "VMOD021"),
        "a baseline is an adoption aid, not a waiver: {:?}",
        second.report.suppressed
    );
}

// frob:tests crates/grimble-check/src/product.rs::never_baselined
#[test]
fn only_the_critical_shortfall_refuses_the_baseline() {
    assert!(grimble_check::never_baselined("VMOD021"));
    assert!(!grimble_check::never_baselined("PATH001"));
    assert!(!grimble_check::never_baselined("PLAN005"));
}
