//! `crunk next` end to end: it lists only crunk's own adoption gaps, works with no config file and never fails.

// frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ

use serde_json::Value;

/// A repository with no config holding the facts of three design files, plus a CI workflow without `frob check`.
fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    for f in ["a.css", "b.css", "c.tsx"] {
        std::fs::write(root.join(f), "").expect("design file");
    }
    std::fs::create_dir_all(root.join(".github/workflows")).expect("mkdir");
    std::fs::write(root.join(".github/workflows/ci.yml"), "run: make\n").expect("workflow");
    dir
}

fn run(dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    assert_cmd::Command::cargo_bin("crunk")
        .expect("crunk binary")
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run crunk")
}

// frob:tests crates/gob-product/src/next_cmd.rs::only_product
#[test]
fn next_lists_only_this_products_gaps_and_works_without_a_config() {
    let dir = repo();
    let out = run(dir.path(), &["next", "--json"]);
    assert_eq!(out.status.code(), Some(0));
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    let ids: Vec<&str> = v["data"]["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .filter_map(|s| s["id"].as_str())
        .collect();
    assert_eq!(ids, ["ADOPT007"], "{v}");
    assert!(
        v["data"]["steps"][0]["run"]
            .as_str()
            .expect("run")
            .starts_with("crunk ")
    );
    assert!(!ids.contains(&"ADOPT004"));
    assert!(v["data"]["ci_step"].is_null());
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/gob-product/src/next_cmd.rs::rows
#[test]
fn next_text_names_the_product() {
    let dir = repo();
    let agent = run(dir.path(), &["next", "--for", "agent", "--text"]);
    let text = String::from_utf8_lossy(&agent.stdout);
    assert!(text.starts_with("ADOPT007, crunk "), "{text}");
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/gob-product/src/next_cmd.rs::rows
#[test]
fn an_empty_repository_has_nothing_to_do() {
    let empty = tempfile::tempdir().expect("tempdir");
    let out = run(empty.path(), &["next", "--for", "human", "--text"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("nothing to do"));
}
