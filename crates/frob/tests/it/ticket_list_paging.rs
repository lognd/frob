//! `ticket list --limit/--offset/--search`: a page of rows with the match total, and a title-or-body text filter.
// frob:ticket 01M9Q0TW0G10PXAJMP474Y3RQA

use std::path::Path;

use serde_json::Value;

use crate::common;

/// Run `frob --json <args>` in `dir`, returning the exit code and the parsed envelope.
fn run(dir: &Path, args: &[&str]) -> (i32, Value) {
    let out = common::frob_command()
        .current_dir(dir)
        .env_remove("FROB_LOG")
        .arg("--json")
        .args(args)
        .output()
        .expect("run frob");
    let code = out.status.code().expect("exit code");
    let v = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
    (code, v)
}

/// A repo with five tickets; only the second carries "zebra" in its title and only the fourth in its body.
fn fixture() -> tempfile::TempDir {
    let dir = common::git_repo();
    run(dir.path(), &["init"]);
    let titles = ["alpha", "Zebra crossing", "gamma", "delta", "epsilon"];
    for (i, title) in titles.iter().enumerate() {
        let body = if i == 3 {
            "see the ZEBRA notes"
        } else {
            "plain"
        };
        let (code, _) = run(
            dir.path(),
            &["ticket", "new", "--title", title, "--body", body],
        );
        assert_eq!(code, 0, "ticket new {title}");
    }
    dir
}

fn titles(v: &Value) -> Vec<String> {
    v["data"]["tickets"]
        .as_array()
        .expect("tickets")
        .iter()
        .map(|t| t["title"].as_str().expect("title").to_owned())
        .collect()
}

// frob:tests crates/frob/src/ticket/read.rs::List
#[test]
fn limit_and_offset_cut_a_page_and_total_counts_every_match() {
    let dir = fixture();
    let (code, v) = run(dir.path(), &["ticket", "list", "--limit", "2"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["count"], 2);
    assert_eq!(v["data"]["total"], 5);
    let first = titles(&v);
    let (_, v) = run(
        dir.path(),
        &["ticket", "list", "--limit", "2", "--offset", "2"],
    );
    assert_eq!(v["data"]["count"], 2);
    assert_eq!(v["data"]["total"], 5);
    assert!(
        titles(&v).iter().all(|t| !first.contains(t)),
        "disjoint pages"
    );
    let (_, v) = run(dir.path(), &["ticket", "list", "--offset", "4"]);
    assert_eq!(v["data"]["count"], 1);
    assert_eq!(v["data"]["total"], 5);
}

// frob:tests crates/frob/src/ticket/read.rs::List
#[test]
fn search_matches_title_or_body_ignoring_case() {
    let dir = fixture();
    let (code, v) = run(dir.path(), &["ticket", "list", "--search", "zebra"]);
    assert_eq!(code, 0, "{v}");
    let mut found = titles(&v);
    found.sort();
    assert_eq!(found, ["Zebra crossing", "delta"]);
    assert_eq!(v["data"]["total"], 2);
    let (_, v) = run(
        dir.path(),
        &["ticket", "list", "--search", "zebra", "--limit", "1"],
    );
    assert_eq!(v["data"]["count"], 1);
    assert_eq!(v["data"]["total"], 2);
}

// frob:tests crates/frob/src/ticket/read.rs::List
#[test]
fn a_bad_limit_is_a_usage_error() {
    let dir = fixture();
    let (code, _) = run(dir.path(), &["ticket", "list", "--limit", "many"]);
    assert_eq!(code, 2);
}
