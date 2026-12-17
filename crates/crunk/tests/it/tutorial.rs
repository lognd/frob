//! `crunk tutorial` end to end: the drift locks of docs/design/shared/tutorial.md section 4a
//! (except the touch-a-word rule, slice T12), run against the real tool.

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use gob_cli::{fences, parse_page, run_for_test};
use crunk::tutorial_cmd::TOPICS;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// frob:tests crates/gob-cli/src/tutorial_check.rs::check
#[test]
fn every_page_passes_the_checker_and_nothing_is_skipped() {
    let cli = crunk::cli();
    let known = gob_cli::tutorial_known(&cli, "crunk", &root(), BTreeSet::new()).expect("registries");
    let files: Vec<(&str, &str)> = TOPICS.to_vec();
    let report = gob_cli::check_tutorial(&files, &known);
    assert!(report.problems.is_empty(), "{}", report.render());
    assert_eq!(report.no_run, gob_cli::NO_RUN_CEILING, "no-run fences grew");
    assert!(
        gob_cli::planned_words(&root()).expect("planned").is_empty(),
        "planned-words.txt only shrinks"
    );
}

// frob:tests crates/gob-cli/src/tutorial_known.rs::verify_digest
#[test]
fn the_embedded_topics_hash_to_the_pinned_digest() {
    gob_cli::verify_tutorial_digest(&root(), "crunk", TOPICS).expect("pinned");
}

// frob:tests crates/crunk/src/tutorial_cmd.rs::Tutorial
#[test]
fn the_topic_directory_matches_the_embedded_table() {
    let dir = root().join("docs/tutorial/crunk");
    let on_disk: BTreeSet<std::ffi::OsString> = std::fs::read_dir(dir)
        .expect("dir")
        .map(|e| e.expect("entry").file_name())
        .collect();
    let table: BTreeSet<std::ffi::OsString> = TOPICS
        .iter()
        .map(|(id, _)| std::ffi::OsString::from(format!("{id}.md")))
        .collect();
    assert_eq!(on_disk, table);
}

// frob:tests crates/gob-cli/src/tutorial_run.rs::run_commands
#[test]
fn every_example_fence_runs_under_the_real_tool() {
    let cli = crunk::cli();
    let mut ran = 0;
    for (id, text) in TOPICS {
        let page = parse_page(text).expect("page");
        for fence in fences(&page).iter().filter(|f| f.runnable()) {
            assert_eq!(fence.lang, "sh", "{id}: only command fences are run here");
            let dir = tempfile::tempdir().expect("tmp");
            gob_cli::run_tutorial_commands(&cli, "crunk", &fence.source, dir.path())
                .unwrap_or_else(|e| panic!("{id}:{}: {e}", fence.line));
            ran += 1;
        }
    }
    assert!(ran >= 1, "the first topic teaches one checked example");
}

// frob:tests crates/gob-cli/src/tutorial_run.rs::run_commands
#[test]
fn a_drifted_example_command_fails_when_run() {
    let dir = tempfile::tempdir().expect("tmp");
    let drifted = "crunk explain NOSUCHRULE999 --text";
    let outcome = gob_cli::run_tutorial_commands(&crunk::cli(), "crunk", drifted, dir.path());
    assert!(outcome.is_err(), "{outcome:?}");
}

// frob:tests crates/crunk/src/tutorial_cmd.rs::Tutorial
#[test]
fn the_menu_the_topic_and_the_json_envelope_work_and_help_lists_the_verb() {
    let cli = crunk::cli();
    let project = tempfile::tempdir().expect("tmp");
    let cwd = project.path().to_path_buf();
    let (code, menu, _) = run_for_test(&cli, &["tutorial", "--text"], &cwd);
    assert_eq!(code, 0, "{menu}");
    assert!(menu.contains("crunk tutorial first"), "{menu}");
    let (code, json, _) = run_for_test(&cli, &["tutorial", "first", "--json"], &cwd);
    assert_eq!(code, 0, "{json}");
    let doc: serde_json::Value = serde_json::from_str(&json).expect("json");
    assert_eq!(doc["data"]["schema"], gob_cli::SCHEMA_ID);
    assert_eq!(doc["data"]["id"], "first");
    assert_eq!(doc["data"]["status"], "built");
    assert!(doc["data"]["examples"][0]["source"].is_string(), "{json}");
    let (code, _, err) = run_for_test(&cli, &["tutorial", "frist", "--text"], &cwd);
    assert_eq!(code, 2, "{err}");
    let (_, help, _) = run_for_test(&cli, &["--help"], &cwd);
    assert!(help.contains("tutorial"), "{help}");
}
