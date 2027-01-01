//! `ticket usage add`: the act is the last word; the old `ticket usage TICKET` spelling is refused with a remedy.
// frob:ticket 01MB8SXVKNGK5VAP9081VF5S9W

use std::path::Path;

use serde_json::Value;

use crate::common;

fn frob(cwd: &Path, args: &[&str]) -> (Option<i32>, Value) {
    let out = common::frob_command()
        .current_dir(cwd)
        .env_remove("FROB_LOG")
        .args(args)
        .output()
        .expect("run frob");
    let json = serde_json::from_slice(&out.stdout).expect("stdout is JSON");
    (out.status.code(), json)
}

/// A repository with one ticket; returns (dir, ticket id).
fn fixture() -> (tempfile::TempDir, String) {
    let dir = common::git_repo();
    let p = dir.path();
    std::fs::write(p.join("frob.toml"), "[tickets]\nref_mode = \"orphan\"\n").expect("config");
    let (code, _) = frob(p, &["ticket", "branch", "init"]);
    assert_eq!(code, Some(0));
    let (code, v) = frob(p, &["ticket", "new", "--title", "Spend tokens"]);
    assert_eq!(code, Some(0), "{v}");
    let id = v["data"]["id"].as_str().expect("id").to_owned();
    (dir, id)
}

#[test]
fn usage_add_records_the_event() {
    let (dir, id) = fixture();
    let (code, v) = frob(
        dir.path(),
        &[
            "ticket", "usage", "add", &id, "--input", "12", "--output", "3",
        ],
    );
    assert_eq!((code, v["ok"].as_bool()), (Some(0), Some(true)), "{v}");
}

#[test]
fn the_old_spelling_is_refused() {
    let (dir, id) = fixture();
    let (code, _) = frob(
        dir.path(),
        &["ticket", "usage", &id, "--input", "12", "--output", "3"],
    );
    assert_eq!(code, Some(2));
}

#[test]
fn the_old_spelling_remedy_names_the_new_verb() {
    let (dir, id) = fixture();
    let (_, v) = frob(dir.path(), &["ticket", "usage", &id]);
    let remedy = v["error"]["remedy"].as_str().expect("remedy");
    assert!(remedy.contains("add"), "{remedy}");
}
