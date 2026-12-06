//! `grimble check --json` gives the same bytes cold and warm (apart from timings).

// frob:ticket 01M963DEXFYQX4GFHRQSK0P9FS

use std::path::Path;

use gob_cli::run_for_test;
use serde_json::Value;

const MODEL: &str = "grimble = \"2\";\nmodule model;\n\nnode app : trusted {\n  owns \"src/**\";\n  may fs.read because=\"reads notes\";\n}\n\nnode store : trusted {\n  owns \"design/**\";\n  owns \"grimble.toml\";\n}\n";
const CODE: &str =
    "pub fn run() -> String {\n    std::fs::read_to_string(\"notes.txt\").unwrap_or_default()\n}\n";

fn check(dir: &Path) -> Value {
    let cli = grimble::cli();
    let (_, out, err) = run_for_test(&cli, &["check", "--json"], dir);
    let mut v: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out} {err}"));
    // Wall-clock fields are the only legitimate difference between two runs.
    v["data"]["timing"] = Value::Null;
    v
}

// frob:tests crates/gob-check/src/store.rs::encode
#[test]
fn a_warm_check_reports_exactly_what_a_cold_one_did() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    std::fs::write(
        root.join("grimble.toml"),
        "[grimble]\nmodels = [\"design/model.grmb\"]\n\n[rules.SYS004]\nseverity = \"off\"\nreason = \"no flow yet\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("design")).unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("design/model.grmb"), MODEL).unwrap();
    std::fs::write(root.join("src/lib.rs"), CODE).unwrap();
    let cold = check(root);
    let warm = check(root);
    let mut diffs = Vec::new();
    diff("", &cold, &warm, &mut diffs);
    assert!(diffs.is_empty(), "cold and warm runs differ: {diffs:#?}");
}

/// Every JSON pointer at which `cold` and `warm` differ, with both values.
fn diff(at: &str, cold: &Value, warm: &Value, out: &mut Vec<String>) {
    match (cold, warm) {
        (Value::Object(first), Value::Object(second)) => {
            for key in first.keys().chain(second.keys()) {
                let (before, after) = (
                    first.get(key).unwrap_or(&Value::Null),
                    second.get(key).unwrap_or(&Value::Null),
                );
                diff(&format!("{at}/{key}"), before, after, out);
            }
        }
        (Value::Array(first), Value::Array(second)) if first.len() == second.len() => {
            for (n, (before, after)) in first.iter().zip(second).enumerate() {
                diff(&format!("{at}/{n}"), before, after, out);
            }
        }
        _ if cold != warm => out.push(format!("{at}: {cold} | {warm}")),
        _ => {}
    }
}
