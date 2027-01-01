//! `grimble tutorial` end to end: the six drift locks of docs/design/shared/tutorial.md section 4a
//! (except the touch-a-word rule, slice T12), run against the real tool.

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use gob_cli::{Cli, fences, parse_page, run_for_test};
use grimble::tutorial_cmd::TOPICS;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn vocabulary() -> BTreeSet<String> {
    use grimble_model::keywords::{KEYWORDS, PLANNING_BODY_WORDS, PLANNING_ITEM_WORDS};
    KEYWORDS
        .iter()
        .chain(PLANNING_ITEM_WORDS)
        .chain(PLANNING_BODY_WORDS)
        .map(|w| (*w).to_owned())
        .collect()
}

fn known(cli: &Cli) -> gob_cli::Known {
    gob_cli::tutorial_known(cli, "grimble", &root(), vocabulary()).expect("registries")
}

// frob:tests crates/gob-cli/src/tutorial_check.rs::check
#[test]
fn every_page_passes_the_checker_and_nothing_is_skipped() {
    let cli = grimble::cli();
    let files: Vec<(&str, &str)> = TOPICS.to_vec();
    let report = gob_cli::check_tutorial(&files, &known(&cli));
    assert!(report.problems.is_empty(), "{}", report.render());
    assert_eq!(report.no_run, gob_cli::NO_RUN_CEILING, "no-run fences grew");
    assert!(
        gob_cli::planned_words(&root()).expect("planned").is_empty(),
        "planned-words.txt only shrinks"
    );
}

// frob:tests crates/grimble/src/tutorial_cmd.rs::TOPICS
#[test]
fn the_topic_directory_matches_the_embedded_table() {
    let dir = root().join("docs/tutorial/grimble");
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

/// A throwaway repository with `grimble init` done, `model` as the model and one function to examine.
fn project(model: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tmp");
    let git = |args: &[&str]| {
        let ok = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(args)
            .current_dir(dir.path())
            .output()
            .expect("git")
            .status
            .success();
        assert!(ok, "git {args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(dir.path().join("src")).expect("src");
    std::fs::write(
        dir.path().join("src/lib.rs"),
        "/// Read the notes file.\npub fn run() -> String {\n    std::fs::read_to_string(\"notes.txt\").unwrap_or_default()\n}\n",
    )
    .expect("lib");
    let (code, out, err) = run_for_test(&grimble::cli(), &["init"], dir.path());
    assert_eq!(code, 0, "{out}{err}");
    std::fs::write(dir.path().join("design/model.grmb"), model).expect("model");
    dir
}

// frob:ticket 01MAP70PQPAE142317S0H7YXF5
/// Commit everything, so the model is the base ref and its flows are not new (an unapproved flow is judged absent).
fn commit_all(root: &Path) {
    for args in [&["add", "-A"][..], &["commit", "-q", "-m", "base"]] {
        let ok = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(args)
            .current_dir(root)
            .output()
            .expect("git")
            .status
            .success();
        assert!(ok, "git {args:?}");
    }
}

// frob:ticket 01MA5Z1600T0ZBZGRNV9S5901M
/// A one-package `Cargo.lock`, so the `vet` topic has a lockfile to read.
fn write_lockfile(root: &Path) {
    std::fs::write(
        root.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.200\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"aa\"\n",
    )
    .expect("lockfile");
}

// frob:tests crates/gob-cli/src/tutorial_run.rs::run_commands
#[test]
fn every_example_fence_runs_under_the_real_tool() {
    let cli = grimble::cli();
    let mut ran = 0;
    for (id, text) in TOPICS {
        let page = parse_page(text).expect("page");
        for fence in fences(&page).iter().filter(|f| f.runnable()) {
            match fence.lang.as_str() {
                "grmb" => {
                    let dir = project(&fence.source);
                    commit_all(dir.path());
                    let (code, out, err) = run_for_test(&cli, &["check", "--text"], dir.path());
                    match fence.attr("expect") {
                        Some("clean") => assert_eq!(code, 0, "{id}:{}\n{out}{err}", fence.line),
                        Some("fire") => {
                            let rule = fence.attr("rule").expect("rule");
                            assert!(out.contains(rule), "{id}:{}\n{out}{err}", fence.line);
                        }
                        other => panic!("{id}:{}: expect={other:?}", fence.line),
                    }
                }
                "sh" => {
                    let dir = project("grimble = \"2\";\nmodule model;\n");
                    write_lockfile(dir.path());
                    gob_cli::run_tutorial_commands(&cli, "grimble", &fence.source, dir.path())
                        .unwrap_or_else(|e| panic!("{id}:{}: {e}", fence.line));
                }
                other => panic!("{id}: unrunnable fence language {other}"),
            }
            ran += 1;
        }
    }
    assert!(ran >= 1, "the first topic teaches one checked example");
}

// frob:tests crates/gob-cli/src/tutorial_check.rs::check
#[test]
fn a_drifted_grmb_example_fails_the_real_tool() {
    let dir = project("grimble = \"2\";\nmodule model;\nnode;;;\n");
    let (code, _, _) = run_for_test(&grimble::cli(), &["check", "--text"], dir.path());
    assert_ne!(
        code, 0,
        "a model that does not parse must fail the check an example relies on"
    );
}

// frob:tests crates/grimble/src/tutorial_cmd.rs::TOPICS
#[test]
fn the_menu_the_topic_and_the_json_envelope_work_and_help_lists_the_verb() {
    let cli = grimble::cli();
    let cwd = std::env::temp_dir();
    let (code, menu, _) = run_for_test(&cli, &["tutorial", "--text"], &cwd);
    assert_eq!(code, 0, "{menu}");
    assert!(
        menu.contains("first") && menu.contains("grimble tutorial first"),
        "{menu}"
    );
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

// frob:ticket 01MAP70PQPAE142317S0H7YXF5
// frob:tests crates/grimble-bind/src/wire.rs::flow014_inapplicable
#[test]
fn a_committed_wire_flow_without_a_contract_fires_flow014_through_the_cli() {
    let model = "grimble = \"2\";\nmodule model;\n\
node a : trusted { clearance Internal; kind component; owns \"src/**\"; }\n\
node db : trusted { clearance Internal; kind store; }\n\
node d : trusted { clearance Internal; owns \"design/**\"; owns \"grimble.toml\"; owns \".gitignore\"; }\n\
flow f : a writes db { sends Internal; }\n";
    let dir = project(model);
    commit_all(dir.path());
    let (_, out, err) = run_for_test(&grimble::cli(), &["check", "--text"], dir.path());
    assert!(out.contains("FLOW014"), "{out}{err}");
}

// frob:ticket 01MAP8ZKC0SYBHRRCYCEK7SKWA
// frob:tests crates/grimble-bind/src/flow_approval.rs::base_fingerprint
#[test]
fn a_check_before_the_first_commit_does_not_hide_flow014_after_it() {
    let model = "grimble = \"2\";\nmodule model;\n\
node a : trusted { clearance Internal; kind component; owns \"src/**\"; }\n\
node db : trusted { clearance Internal; kind store; }\n\
node d : trusted { clearance Internal; owns \"design/**\"; owns \"grimble.toml\"; owns \".gitignore\"; }\n\
flow f : a writes db { sends Internal; }\n";
    let dir = project(model);
    let (_, first, first_err) = run_for_test(&grimble::cli(), &["check", "--text"], dir.path());
    assert!(
        !first.is_empty() || !first_err.is_empty(),
        "the check before the first commit printed nothing"
    );
    commit_all(dir.path());
    let (_, out, err) = run_for_test(&grimble::cli(), &["check", "--text"], dir.path());
    assert!(out.contains("FLOW014"), "{out}{err}");
}
