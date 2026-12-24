//! `frob refactor move SYMREF TO_FILE`: the plan leaves the tree alone, `--apply` rewrites the `frob:tests` and
//! accept-at pins, lock rows are `reapprove`, owner and Cargo changes are `manual`, `--source-done` judges pins by the
//! new spelling, and every mismatch is a refusal with a breadcrumb (docs/design/shared/refactoring.md, slice R5).
// frob:ticket 01MAJWJH9NY23V3F13HVAKG1VN

use std::path::Path;

use serde_json::Value;

use super::refactor_list::{fixture, frob, ok, write};

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn plan_json(dir: &Path, extra: &[&str], from: &str, to: &str) -> Value {
    let mut args = vec!["--json", "refactor", "move", from, to];
    args.extend_from_slice(extra);
    serde_json::from_str::<Value>(&ok(dir, &args)).expect("json")["data"].clone()
}

fn steps<'a>(data: &'a Value, class: &str) -> Vec<&'a Value> {
    data["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .filter(|s| s["class"] == class)
        .collect()
}

fn refused(dir: &Path, args: &[&str], want: &str) {
    refused_with(dir, args, want, 2);
}

fn refused_with(dir: &Path, args: &[&str], want: &str, code: i32) {
    let mut a = vec!["refactor", "move"];
    a.extend_from_slice(args);
    let (got, text) = frob(dir, &a);
    assert_eq!(got, code, "{args:?}: {text}");
    assert!(text.contains(want), "{args:?} wants {want}: {text}");
    assert!(text.contains("frob refactor"), "breadcrumb missing: {text}");
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::run
#[test]
fn the_plan_lists_rewrites_reapprove_and_manual_steps_and_writes_nothing() {
    let dir = fixture();
    let r = dir.path();
    let (util, test, model) = (
        read(r, "src/util.rs"),
        read(r, "src/util_test.rs"),
        read(r, "design/model.grmb"),
    );
    write(r, "other/Cargo.toml", "[package]\nname = \"other\"\n");
    let data = plan_json(r, &[], "src/util.rs::helper", "other/lib.rs");
    assert_eq!(data["kind"], "symbol", "{data:#}");
    assert_eq!(data["to"], "other/lib.rs::helper", "{data:#}");
    assert_eq!(data["applied"], false, "{data:#}");
    let files: Vec<&str> = steps(&data, "rewrite")
        .iter()
        .map(|s| s["file"].as_str().expect("file"))
        .collect();
    assert!(files.contains(&"src/util_test.rs"), "{files:?}");
    assert!(files.contains(&"design/model.grmb"), "{files:?}");
    assert!(
        steps(&data, "reapprove")
            .iter()
            .any(|s| s["kind"] == "lock"),
        "{data:#}"
    );
    let manual: Vec<&str> = steps(&data, "manual")
        .iter()
        .filter_map(|s| s["kind"].as_str())
        .collect();
    assert!(
        manual.contains(&"capability") && manual.contains(&"cargo"),
        "{manual:?}"
    );
    assert_eq!(read(r, "src/util.rs"), util);
    assert_eq!(read(r, "src/util_test.rs"), test);
    assert_eq!(read(r, "design/model.grmb"), model);
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::apply
#[test]
fn apply_rewrites_pins_never_the_lock_or_the_source_and_a_stale_digest_is_refused() {
    let dir = fixture();
    let r = dir.path();
    let lock = read(r, "frob.lock");
    let util = read(r, "src/util.rs");
    refused_with(
        r,
        &[
            "src/util.rs::helper",
            "src/dest.rs",
            "--plan-digest",
            "nope",
        ],
        "E-REFACTOR-PLAN-STALE",
        3,
    );
    assert_eq!(
        read(r, "src/util_test.rs")
            .matches("util.rs::helper")
            .count(),
        1
    );
    let data = plan_json(r, &["--apply"], "src/util.rs::helper", "src/dest.rs");
    assert_eq!(data["applied"], true, "{data:#}");
    assert!(read(r, "src/util_test.rs").contains("frob:tests src/dest.rs::helper"));
    let model = read(r, "design/model.grmb");
    assert!(model.contains("at \"src/dest.rs::helper\""), "{model}");
    assert!(model.contains("may env.read at \"src/util.rs\""), "{model}");
    assert_eq!(read(r, "frob.lock"), lock);
    assert_eq!(read(r, "src/util.rs"), util, "the editor moves code");
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::check_symbols
#[test]
fn bad_symbols_and_destinations_are_refused_with_a_breadcrumb() {
    let dir = fixture();
    let r = dir.path();
    refused(
        r,
        &["src/util.rs::nope", "src/dest.rs"],
        "E-MOVE-SYMBOL-MISSING",
    );
    refused(
        r,
        &["src/util.rs::helper", "src/util.rs"],
        "E-MOVE-SYMBOL-TARGET",
    );
    refused(r, &["src/util.rs::helper", "src/"], "E-MOVE-SYMBOL-TARGET");
    refused(
        r,
        &["src/util.rs::helper", "src/dest.rs", "--source-done"],
        "E-MOVE-SYMBOL-SOURCE",
    );
    refused(
        r,
        &["src/util.rs", "src/dest.rs", "--source-done"],
        "E-REFACTOR-TARGET",
    );
    write(r, "src/dest.rs", "pub fn helper() {}\n");
    refused(
        r,
        &["src/util.rs::helper", "src/dest.rs"],
        "E-MOVE-SYMBOL-EXISTS",
    );
}

// frob:tests crates/frob/src/refactor_move_symbol.rs::run
#[test]
fn source_done_judges_pins_by_the_new_file() {
    let dir = fixture();
    let r = dir.path();
    write(
        r,
        "src/dest.rs",
        "pub fn helper(x: u32) -> u32 {\n    x + 1\n}\n",
    );
    write(
        r,
        "src/util.rs",
        "// frob:doc docs/guide.md#greeting\npub fn other() {}\n",
    );
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::helper",
        "src/dest.rs",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    assert!(read(r, "src/util_test.rs").contains("frob:tests src/dest.rs::helper"));
    assert!(
        steps(&data, "reapprove")
            .iter()
            .any(|s| s["kind"] == "lock"),
        "{data:#}"
    );
}

// frob:tests crates/frob/src/refactor_errors.rs::MOVE_SYMBOL_TARGET
#[test]
fn explain_knows_every_symbol_move_error_and_points_at_the_verb() {
    let dir = fixture();
    for code in [
        "E-MOVE-SYMBOL-TARGET",
        "E-MOVE-SYMBOL-MISSING",
        "E-MOVE-SYMBOL-EXISTS",
        "E-MOVE-SYMBOL-SOURCE",
        "E-MOVE-SYMBOL-AMBIGUOUS",
    ] {
        let (status, text) = frob(dir.path(), &["explain", code]);
        assert_eq!(status, 0, "{code}: {text}");
        assert!(text.contains("refactor move"), "{code}: {text}");
    }
}

// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
/// Add a copy of the fixture's file approval keyed by the symref `SUBJECT_SYMREF` (what an accept at that symbol approves).
fn add_symbol_approval(r: &Path, symref: &str) -> String {
    let lock = read(r, "frob.lock");
    let start = lock.find("[[approval]]").expect("fixture approval");
    let block = &lock[start..];
    let end = block[1..].find("[[").map_or(block.len(), |i| i + 1);
    let copy = block[..end].replace(
        "accept:src/util.rs:DOC001",
        &format!("accept:{symref}:DOC001"),
    );
    write(r, "frob.lock", &format!("{lock}\n{copy}"));
    copy
}

/// The approval blocks of a lock text, each without its subject line.
fn approval_bodies(lock: &str) -> Vec<String> {
    lock.split("[[approval]]")
        .skip(1)
        .map(|b| b.lines().filter(|l| !l.starts_with("subject")).collect())
        .collect()
}

// frob:tests crates/frob/src/refactor_accept_rekey.rs::collect
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
#[test]
fn source_done_rekeys_an_approval_of_the_moved_symbol_and_keeps_every_other_field() {
    let dir = fixture();
    let r = dir.path();
    add_symbol_approval(r, "src/util.rs::helper");
    let before = read(r, "frob.lock");
    write(
        r,
        "src/dest.rs",
        "// frob:accept DOC001 fixture\n// frob:doc docs/guide.md#greeting\npub fn helper(x: u32) -> u32 {\n    x + 1\n}\n",
    );
    write(r, "src/util.rs", "pub fn other() {}\n");
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::helper",
        "src/dest.rs",
    );
    assert_eq!(data["applied"], true, "{data:#}");
    let after = read(r, "frob.lock");
    assert!(after.contains("accept:src/dest.rs::helper:DOC001"), "{after}");
    assert!(!after.contains("accept:src/util.rs::helper:DOC001"), "{after}");
    let (mut want, mut got) = (approval_bodies(&before), approval_bodies(&after));
    want.sort();
    got.sort();
    assert_eq!(got, want, "only the subject changes");
}

// frob:tests crates/frob/src/refactor_accept_rekey.rs::verify
// frob:ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z
#[test]
fn a_moved_symbol_whose_digest_changed_keeps_its_old_approval_row_and_says_reapprove() {
    let dir = fixture();
    let r = dir.path();
    add_symbol_approval(r, "src/util.rs::helper");
    let before = read(r, "frob.lock");
    write(
        r,
        "src/dest.rs",
        "pub fn helper(x: u32) -> u32 {\n    x + 2\n}\n",
    );
    write(r, "src/util.rs", "pub fn other() {}\n");
    let data = plan_json(
        r,
        &["--apply", "--source-done"],
        "src/util.rs::helper",
        "src/dest.rs",
    );
    assert_eq!(read(r, "frob.lock"), before, "{data:#}");
    assert!(
        steps(&data, "reapprove").iter().any(|s| s["kind"] == "approval"
            && s["command"] == "frob approve accept:src/dest.rs::helper:DOC001"),
        "{data:#}"
    );
}
