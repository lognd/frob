//! Documentation and contract text that still spells the old path or name is listed as `manual` steps by `refactor
//! list`, `move` and `rename`, never rewritten, and part of the plan digest (docs/design/shared/refactoring.md, row 17).
// frob:ticket 01MAKA8XZA1X8J3EDM8DATBMRE

use std::path::Path;

use serde_json::Value;

use super::refactor_list::{fixture, frob, ok, write};

fn json(dir: &Path, args: &[&str]) -> Value {
    let mut a = vec!["--json", "refactor"];
    a.extend_from_slice(args);
    serde_json::from_str::<Value>(&ok(dir, &a)).expect("json")["data"].clone()
}

/// The `(file, line)` of every prose step of a plan.
fn prose(data: &Value) -> Vec<(String, u64)> {
    data["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .filter(|s| s["kind"] == "prose")
        .map(|s| {
            assert_eq!(s["class"], "manual", "{s:#}");
            assert_eq!(s["status"], "manual", "{s:#}");
            (
                s["file"].as_str().expect("file").to_owned(),
                s["line"].as_u64().expect("line"),
            )
        })
        .collect()
}

fn with_prose() -> tempfile::TempDir {
    let dir = fixture();
    let r = dir.path();
    write(
        r,
        "docs/notes.md",
        "# Notes\n\nThe code lives in `src/util.rs`.\nNot src/util.rs.bak, nor xsrc/util.rs.\nCall helper() twice.\n",
    );
    write(
        r,
        "src/other.rs",
        "//! Calls `helper` from the util module.\n/// Unrelated helper_two.\npub fn other() {}\n",
    );
    write(r, "target/doc/x.md", "src/util.rs and helper\n");
    dir
}

// frob:tests crates/frob/src/refactor_prose.rs::prose_pins
#[test]
fn a_move_lists_each_doc_mention_as_a_manual_step_and_rewrites_no_prose() {
    let dir = with_prose();
    let r = dir.path();
    let before = std::fs::read_to_string(r.join("docs/notes.md")).expect("read");
    let data = json(r, &["move", "src/util.rs", "src/tools.rs"]);
    let hits = prose(&data);
    assert_eq!(hits, [("docs/notes.md".to_owned(), 3)], "{data:#}");
    let step = data["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .find(|s| s["kind"] == "prose")
        .expect("step");
    assert!(
        step["note"].as_str().expect("note").contains("by hand"),
        "{step:#}"
    );
    assert_eq!(
        std::fs::read_to_string(r.join("docs/notes.md")).expect("read"),
        before
    );
}

// frob:tests crates/frob/src/refactor_prose.rs::prose_pins
#[test]
fn a_rename_lists_doc_comments_and_pages_naming_the_symbol_but_not_longer_names_or_target() {
    let dir = with_prose();
    let data = json(dir.path(), &["rename", "src/util.rs::helper", "assist"]);
    let hits = prose(&data);
    assert!(hits.contains(&("docs/notes.md".to_owned(), 5)), "{hits:?}");
    assert!(hits.contains(&("src/other.rs".to_owned(), 1)), "{hits:?}");
    assert!(
        !hits.iter().any(|(f, l)| f == "src/other.rs" && *l == 2),
        "{hits:?}"
    );
    assert!(
        !hits.iter().any(|(f, _)| f.starts_with("target/")),
        "{hits:?}"
    );
}

// frob:tests crates/frob/src/refactor_prose.rs::prose_pins
#[test]
fn a_symbol_move_keeps_its_name_so_only_the_old_symref_spelling_counts() {
    let dir = with_prose();
    let r = dir.path();
    write(
        r,
        "docs/notes.md",
        "Call helper() twice.\nSee src/util.rs::helper here.\n",
    );
    let data = json(r, &["move", "src/util.rs::helper", "src/tools.rs"]);
    assert_eq!(prose(&data), [("docs/notes.md".to_owned(), 2)], "{data:#}");
}

// frob:tests crates/frob/src/refactor_prose.rs::prose_pins
#[test]
fn the_plan_digest_covers_the_prose_hits_so_an_edited_page_makes_the_plan_stale() {
    let dir = with_prose();
    let r = dir.path();
    let digest = json(r, &["move", "src/util.rs", "src/tools.rs"])["plan_digest"]
        .as_str()
        .expect("digest")
        .to_owned();
    write(
        r,
        "docs/notes.md",
        "# Notes\n\nSee `src/util.rs` and `src/util.rs` again.\n",
    );
    super::refactor_list::lease_everything(r);
    let (code, text) = frob(
        r,
        &[
            "refactor",
            "move",
            "src/util.rs",
            "src/tools.rs",
            "--apply",
            "--plan-digest",
            &digest,
        ],
    );
    assert_eq!(code, 3, "{text}");
    assert!(text.contains("E-REFACTOR-PLAN-STALE"), "{text}");
}

// frob:tests crates/frob/src/refactor_prose.rs::prose_pins
#[test]
fn list_reports_the_mentions_as_row_17_pins() {
    let dir = with_prose();
    let data = json(dir.path(), &["list", "src/util.rs"]);
    let pins: Vec<&Value> = data["pins"]
        .as_array()
        .expect("pins")
        .iter()
        .filter(|p| p["kind"] == "prose")
        .collect();
    assert_eq!(pins.len(), 1, "{data:#}");
    assert_eq!(pins[0]["row"], 17);
    assert_eq!(pins[0]["effect"], "manual");
    assert!(
        pins[0]["key"]
            .as_str()
            .expect("key")
            .contains("src/util.rs")
    );
}
