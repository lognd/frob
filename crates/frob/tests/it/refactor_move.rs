//! `frob refactor move`: the plan leaves the tree alone, `--apply` rewrites the text pins through the shared engine,
//! a changed input is `E-REFACTOR-PLAN-STALE`, an existing destination is `E-MOVE-EXISTS`, and directory, markdown
//! and case-only moves work (docs/design/shared/refactoring.md, slice R2).
// frob:ticket 01MAE08QD24HNS913A3J604SVY

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::refactor_list::{fixture, frob, ok, write};

/// Every file of the working tree except `.git` and the ledger cache, as path to text.
fn tree(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("dir").flatten() {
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

// frob:tests crates/frob/src/refactor_move.rs::move_path
#[test]
fn a_case_only_rename_works() {
    let dir = fixture();
    let r = dir.path();
    plan_json(r, &["--apply"], "src/util_test.rs", "src/Util_test.rs");
    let names: Vec<String> = std::fs::read_dir(r.join("src"))
        .expect("src")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.contains(&"Util_test.rs".to_owned()), "{names:?}");
    assert!(!names.contains(&"util_test.rs".to_owned()), "{names:?}");
}
