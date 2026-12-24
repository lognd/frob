//! `frob refactor move`: the plan leaves the tree alone, `--apply` rewrites the text pins through the shared engine,
//! a changed input is `E-REFACTOR-PLAN-STALE`, an existing destination is `E-MOVE-EXISTS`, and directory, markdown
//! and case-only moves work (docs/design/shared/refactoring.md, slice R2).
// frob:ticket 01MAE08QD24HNS913A3J604SVY

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::refactor_list::{fixture, frob, ok, write};
use crate::common;

// frob:ticket 01MAE9CRW6KEKGQ8QHZKWPMZQ6
/// Every file of the working tree except `.git` and the ledger cache, as path to text.
fn tree(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in gob_fs::dir_entries(&dir).expect("dir") {
            let path = entry.path();
            let rel_path = path.strip_prefix(root).expect("under root");
            if rel_path == Path::new(".git") || rel_path == Path::new(".frob") {
                continue;
            }
            let rel = gob_path::RelPath::from_host(root, &path)
                .expect("repo-relative utf-8 path")
                .as_str()
                .to_owned();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(text) = std::fs::read_to_string(&path) {
                out.insert(rel, text);
            }
        }
    }
    out
}

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn plan_json(dir: &Path, extra: &[&str], from: &str, to: &str) -> Value {
    let mut args = vec!["--json", "refactor", "move", from, to];
    args.extend_from_slice(extra);
    let text = ok(dir, &args);
    serde_json::from_str::<Value>(&text).expect("json")["data"].clone()
}

fn step_files(data: &Value, class: &str) -> Vec<String> {
    data["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .filter(|s| s["class"] == class)
        .map(|s| s["file"].as_str().expect("file").to_owned())
        .collect()
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
#[test]
fn the_plan_names_every_rewrite_and_leaves_the_tree_alone() {
    let dir = fixture();
    let before = tree(dir.path());
    let data = plan_json(dir.path(), &[], "src/util.rs", "src/helpers.rs");
    assert_eq!(data["schema"], "frob.refactor.plan/1", "{data:#}");
    assert_eq!(data["applied"], false, "{data:#}");
    assert!(
        data["plan_digest"].as_str().is_some_and(|d| d.len() == 64),
        "{data:#}"
    );
    let rewrites = step_files(&data, "rewrite");
    assert!(
        rewrites.contains(&"src/util_test.rs".to_owned()),
        "{rewrites:?}"
    );
    assert!(
        rewrites.contains(&"design/model.grmb".to_owned()),
        "{rewrites:?}"
    );
    assert_eq!(tree(dir.path()), before, "a plan must not write");
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
#[test]
fn apply_moves_the_file_and_rewrites_the_tests_and_accept_pins() {
    let dir = fixture();
    let r = dir.path();
    let data = plan_json(r, &["--apply"], "src/util.rs", "src/helpers.rs");
    assert_eq!(data["applied"], true, "{data:#}");
    assert!(!r.join("src/util.rs").exists());
    assert!(r.join("src/helpers.rs").exists());
    assert!(read(r, "src/util_test.rs").contains("frob:tests src/helpers.rs::helper"));
    let model = read(r, "design/model.grmb");
    assert!(model.contains("at \"src/helpers.rs::helper\""), "{model}");
    assert!(
        model.contains("owns \"src/**\""),
        "an owns glob is never edited: {model}"
    );
    assert!(
        model.contains("may env.read at \"src/util.rs\""),
        "a grant is manual, never edited: {model}"
    );
    let deferred = step_files(&data, "rekey");
    assert!(deferred.contains(&"frob.lock".to_owned()), "{deferred:?}");
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
#[test]
fn a_changed_input_is_refused_as_a_stale_plan_and_writes_nothing() {
    let dir = fixture();
    let r = dir.path();
    let digest = plan_json(r, &[], "src/util.rs", "src/helpers.rs")["plan_digest"]
        .as_str()
        .expect("digest")
        .to_owned();
    write(
        r,
        "src/util_test.rs",
        "// frob:tests src/util.rs::helper\n#[test]\nfn t() { /* edited */ }\n",
    );
    super::refactor_list::lease_everything(r);
    let before = tree(r);
    let (code, text) = frob(
        r,
        &[
            "refactor",
            "move",
            "src/util.rs",
            "src/helpers.rs",
            "--apply",
            "--plan-digest",
            &digest,
        ],
    );
    assert_eq!(code, 3, "{text}");
    assert!(text.contains("E-REFACTOR-PLAN-STALE"), "{text}");
    assert_eq!(tree(r), before);
}

// frob:tests crates/frob/src/refactor_move.rs::check_paths
#[test]
fn an_existing_destination_is_refused_with_the_preview_command() {
    let dir = fixture();
    super::refactor_list::lease_everything(dir.path());
    let before = tree(dir.path());
    let (code, text) = frob(
        dir.path(),
        &[
            "refactor",
            "move",
            "src/util.rs",
            "src/util_test.rs",
            "--apply",
        ],
    );
    assert_eq!(code, 3, "{text}");
    assert!(
        text.contains("E-MOVE-EXISTS") && text.contains("frob refactor move"),
        "{text}"
    );
    assert_eq!(tree(dir.path()), before);
}

// frob:tests crates/frob/src/refactor_move.rs::check_paths
#[test]
fn a_missing_source_is_a_usage_refusal() {
    let dir = fixture();
    let (code, text) = frob(dir.path(), &["refactor", "move", "src/nope.rs", "src/x.rs"]);
    assert_eq!(code, 2, "{text}");
    assert!(text.contains("E-MOVE-MISSING"), "{text}");
}

// frob:tests crates/frob/src/refactor_move.rs::plan_edits
#[test]
fn a_directory_move_rewrites_each_symref_under_it() {
    let dir = fixture();
    let r = dir.path();
    plan_json(r, &["--apply"], "src", "lib");
    assert!(!r.join("src").exists());
    assert!(read(r, "lib/util_test.rs").contains("frob:tests lib/util.rs::helper"));
    assert!(read(r, "design/model.grmb").contains("at \"lib/util.rs::helper\""));
}

// frob:tests crates/frob/src/refactor_move.rs::md_edits
#[test]
fn a_markdown_move_rewrites_the_frob_doc_pin_and_the_links() {
    let dir = fixture();
    let r = dir.path();
    plan_json(r, &["--apply"], "docs/guide.md", "docs/manual.md");
    assert!(r.join("docs/manual.md").exists());
    assert!(read(r, "src/util.rs").contains("frob:doc docs/manual.md#greeting"));
    assert!(
        read(r, "docs/other.md").contains("(manual.md)"),
        "{}",
        read(r, "docs/other.md")
    );
}

// frob:ticket 01MAE9CRW6KEKGQ8QHZKWPMZQ6
// frob:tests crates/frob/src/refactor_move.rs::move_path
#[test]
fn a_case_only_rename_works() {
    let dir = fixture();
    let r = dir.path();
    plan_json(r, &["--apply"], "src/util_test.rs", "src/Util_test.rs");
    let names: Vec<std::ffi::OsString> = gob_fs::dir_entries(&r.join("src"))
        .expect("src")
        .iter()
        .map(std::fs::DirEntry::file_name)
        .collect();
    assert!(names.contains(&"Util_test.rs".into()), "{names:?}");
    assert!(!names.contains(&"util_test.rs".into()), "{names:?}");
}

// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
/// The lock text with every `src/util.rs` key replaced, to compare rows before and after a move.
fn lock_rows_at(root: &Path, path: &str) -> Vec<String> {
    read(root, "frob.lock")
        .lines()
        .filter(|l| l.contains(path))
        .map(str::to_owned)
        .collect()
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
#[test]
fn a_pure_move_rekeys_the_lock_rows_and_keeps_their_digests_and_attester() {
    let dir = fixture();
    let r = dir.path();
    let before = read(r, "frob.lock");
    assert!(before.contains("src/util.rs::helper"), "{before}");
    let data = plan_json(r, &["--apply"], "src/util.rs", "src/helpers.rs");
    assert_eq!(data["applied"], true, "{data:#}");
    let after = read(r, "frob.lock");
    assert!(after.contains("src/helpers.rs::helper"), "{after}");
    assert!(lock_rows_at(r, "src/util.rs::helper").is_empty() || after.contains("renamed"));
    for digest in before.lines().filter(|l| l.contains("digest")) {
        assert!(
            after.contains(digest),
            "digest line kept: {digest}\n{after}"
        );
    }
    for who in before.lines().filter(|l| l.contains("acked_by")) {
        assert!(after.contains(who), "attester kept: {who}\n{after}");
    }
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
#[test]
fn the_dry_run_lists_the_lock_rekeys_and_writes_nothing() {
    let dir = fixture();
    let r = dir.path();
    let snapshot = tree(r);
    let data = plan_json(r, &[], "src/util.rs", "src/helpers.rs");
    assert_eq!(data["applied"], false);
    assert!(data["steps"].as_array().expect("steps").iter().any(|s| {
        s["kind"] == "lock"
            && s["class"] == "rekey"
            && s["status"] == "planned"
            && s["note"]
                .as_str()
                .is_some_and(|n| n.contains("src/helpers.rs::helper"))
    }));
    assert_eq!(tree(r), snapshot, "a dry run writes nothing");
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
#[test]
fn a_directory_move_rekeys_every_row_under_it() {
    let dir = fixture();
    let r = dir.path();
    let data = plan_json(r, &["--apply"], "src", "lib");
    assert_eq!(data["applied"], true, "{data:#}");
    let after = read(r, "frob.lock");
    assert!(after.contains("lib/util.rs::helper"), "{after}");
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
#[test]
fn a_markdown_move_rekeys_the_doc_target_refs() {
    let dir = fixture();
    let r = dir.path();
    let data = plan_json(r, &["--apply"], "docs/guide.md", "docs/manual.md");
    assert_eq!(data["applied"], true, "{data:#}");
    let after = read(r, "frob.lock");
    assert!(after.contains("docs/manual.md#greeting"), "{after}");
    assert!(!after.contains("docs/guide.md#greeting"), "{after}");
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
// frob:ticket 01MAE6WB9Q2NH6E6AWH8634YZV
#[test]
fn a_fake_baseline_key_is_left_and_named_manual() {
    let dir = fixture();
    let r = dir.path();
    let data = plan_json(r, &["--apply"], "src/util.rs", "src/helpers.rs");
    assert!(
        data["steps"]
            .as_array()
            .expect("steps")
            .iter()
            .any(|s| s["kind"] == "baseline"
                && s["class"] == "manual"
                && s["command"] == "frob baseline prune"),
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_carry.rs::rekeyed_approvals
// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
#[test]
fn a_pure_move_rekeys_the_approval_and_keeps_the_original_approver() {
    let dir = fixture();
    let r = dir.path();
    let before = read(r, "frob.lock");
    let rows = |text: &str| -> Vec<String> {
        text.split("[[approval]]")
            .skip(1)
            .map(|b| b.lines().filter(|l| !l.starts_with("subject")).collect())
            .collect()
    };
    assert!(before.contains("accept:src/util.rs:DOC001"), "{before}");
    let data = plan_json(r, &["--apply"], "src/util.rs", "src/helpers.rs");
    assert_eq!(data["applied"], true, "{data:#}");
    let after = read(r, "frob.lock");
    assert!(after.contains("accept:src/helpers.rs:DOC001"), "{after}");
    assert!(!after.contains("accept:src/util.rs:DOC001"), "{after}");
    assert_eq!(rows(&after), rows(&before), "only the subject changes");
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
#[test]
fn the_plan_lists_the_approval_rekey_instead_of_deferring_it() {
    let dir = fixture();
    let data = plan_json(dir.path(), &[], "src/util.rs", "src/helpers.rs");
    let steps = data["steps"].as_array().expect("steps");
    assert!(
        steps
            .iter()
            .any(|s| s["kind"] == "approval" && s["class"] == "rekey" && s["status"] == "planned"),
        "{data:#}"
    );
    assert!(
        !steps
            .iter()
            .any(|s| s["kind"] == "approval" && s["status"] == "deferred"),
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
#[test]
fn a_move_that_would_change_a_digest_is_refused_and_leaves_the_tree_as_it_was() {
    let dir = fixture();
    let r = dir.path();
    // A pin in the approved file names a sibling under `src`, so moving `src` rewrites the bytes the approval fingerprints.
    let util = read(r, "src/util.rs");
    write(
        r,
        "src/util.rs",
        &format!("// frob:tests src/util_test.rs::t\n{util}"),
    );
    common::commit_all(r);
    super::refactor_list::lease_everything(r);
    let snapshot = tree(r);
    let (code, text) = frob(r, &["--json", "refactor", "move", "src", "lib", "--apply"]);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("E-REKEY-DIGEST"), "{text}");
    assert_eq!(tree(r), snapshot, "the undo leaves the tree as before");
    assert!(r.join("src/util.rs").exists() && !r.join("lib").exists());
}

// frob:tests crates/frob/src/refactor_move.rs::RefactorMove
// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
#[test]
fn a_real_baseline_key_is_carried_to_the_new_path() {
    let dir = fixture();
    let r = dir.path();
    std::fs::remove_file(r.join("frob-baseline.toml")).expect("drop the fixture's fake key");
    write(r, "src/bare.rs", "pub fn bare() {}\n");
    common::commit_all(r);
    let made = ok(
        r,
        &[
            "ticket",
            "new",
            "--title",
            "debt",
            "--scope",
            "src/**",
            "--type",
            "chore",
            "--standalone",
            "--reason",
            "fixture",
        ],
    );
    let made: serde_json::Value = serde_json::from_str(&made).expect("json");
    let id = made["data"]["id"].as_str().expect("ticket id").to_owned();
    ok(
        r,
        &[
            "baseline", "adopt", "DOC001", "--reason", "fixture", "--ticket", &id,
        ],
    );
    let before = read(r, "frob-baseline.toml");
    assert!(
        before.contains("src/bare.rs"),
        "the finding was adopted: {before}"
    );
    common::commit_all(r);
    let data = plan_json(r, &["--apply"], "src/bare.rs", "src/plain.rs");
    let after = read(r, "frob-baseline.toml");
    assert!(
        after.contains("src/plain.rs") && !after.contains("src/bare.rs"),
        "{after}\n{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_errors.rs::doc
// frob:ticket 01MAECVN1QC1N2DKZFSMVVVAMW
#[test]
fn explain_knows_every_refactor_error_and_points_at_the_next_command() {
    let dir = fixture();
    for code in [
        "E-REFACTOR-TARGET",
        "E-REFACTOR-PLAN-STALE",
        "E-MOVE-MISSING",
        "E-MOVE-EXISTS",
        "E-REKEY-DIGEST",
        "E-REKEY-FAILED",
    ] {
        let (status, text) = frob(dir.path(), &["explain", code]);
        assert_eq!(status, 0, "{code}: {text}");
        assert!(text.contains("refactor move"), "{code}: {text}");
    }
}
