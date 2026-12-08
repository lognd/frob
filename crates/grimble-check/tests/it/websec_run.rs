#![allow(
    clippy::disallowed_methods,
    reason = "a test reads fixtures and outputs, not a walked snapshot"
)]
//! The grimble-websec pack runs under `grimble check` when `[packs] enabled` lists it: a
//! vulnerable python snippet fires SQL101, a clean one does not, and a file of another project
//! language reports one Unresolved per rule and language.

// frob:ticket 01M99T2VGWB685GGBF3FC71CX0

use std::path::Path;

use grimble_check::{CheckOptions, run, sibling_document};

const VULNERABLE: &str = "def q(c, x):\n    c.execute(f\"select * from t where a={x}\")\n";
const CLEAN: &str = "def q(c, x):\n    c.execute(\"select * from t where a=%s\", (x,))\n";

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn check(enabled: bool, files: &[(&str, &str)]) -> serde_json::Value {
    let dir = tempfile::tempdir().unwrap();
    let list = if enabled { "\"grimble-websec\"" } else { "" };
    write(
        dir.path(),
        "grimble.toml",
        &format!("[packs]\nenabled = [{list}]\n"),
    );
    for (rel, text) in files {
        write(dir.path(), rel, text);
    }
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    sibling_document(&r)
}

fn rows<'a>(doc: &'a serde_json::Value, rule: &str) -> Vec<&'a serde_json::Value> {
    doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["rule"] == rule)
        .collect()
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn a_vulnerable_python_snippet_fires_sql101_through_grimble_check() {
    let doc = check(true, &[("src/a.py", VULNERABLE)]);
    let found = rows(&doc, "SQL101");
    assert_eq!(found.len(), 1, "{}", doc["findings"]);
    assert_eq!(found[0]["file"], "src/a.py", "{}", found[0]);
    assert!(rows(&doc, "PACK006").is_empty(), "{}", doc["findings"]);
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn a_parameterised_python_query_is_clean() {
    let doc = check(true, &[("src/a.py", CLEAN)]);
    assert!(rows(&doc, "SQL101").is_empty(), "{}", doc["findings"]);
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn the_pack_is_silent_when_it_is_not_enabled() {
    let doc = check(false, &[("src/a.py", VULNERABLE)]);
    assert!(rows(&doc, "SQL101").is_empty(), "{}", doc["findings"]);
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn a_typescript_file_gets_one_unresolved_per_rule_not_one_per_file() {
    let doc = check(
        true,
        &[
            ("web/a.ts", "export const a = 1;\n"),
            ("web/b.ts", "export const b = 2;\n"),
        ],
    );
    let found = rows(&doc, "SQL101");
    assert_eq!(found.len(), 1, "{}", doc["findings"]);
    let text = found[0]["message"].as_str().unwrap();
    assert!(text.contains("no adapter for typescript"), "{text}");
    assert!(text.contains("2 typescript file(s)"), "{text}");
}

// frob:ticket 01M9B9QV597XT3NT4BD9GSE3V7
// frob:tests crates/grimble-check/src/websec_run.rs::fold
#[test]
fn a_python_file_that_does_not_parse_is_unresolved_parse_failed_not_clean() {
    let deep = format!("x = {}1{}\n", "(".repeat(300), ")".repeat(300));
    let doc = check(true, &[("src/deep.py", &deep)]);
    let found = rows(&doc, "SQL101");
    assert_eq!(found.len(), 1, "{}", doc["findings"]);
    assert_eq!(found[0]["severity"], "unresolved", "{}", found[0]);
    let text = found[0]["message"].as_str().unwrap();
    assert!(text.contains("cannot judge src/deep.py"), "{text}");
}
