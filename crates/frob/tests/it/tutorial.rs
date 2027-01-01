//! `frob tutorial` end to end: the drift locks of docs/design/shared/tutorial.md section 4a
//! including the touch-a-word lock (TUT060, slice T12), run against the real tool.

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use frob_cli::tutorial_cmd::TOPICS;
use gob_cli::{fences, parse_page, run_for_test};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// frob:tests crates/gob-cli/src/tutorial_check.rs::check
#[test]
fn every_page_passes_the_checker_and_nothing_is_skipped() {
    let cli = frob_cli::cli();
    let known =
        gob_cli::tutorial_known(&cli, "frob", &root(), BTreeSet::new()).expect("registries");
    let files: Vec<(&str, &str)> = TOPICS.to_vec();
    let report = gob_cli::check_tutorial(&files, &known);
    assert!(report.problems.is_empty(), "{}", report.render());
    assert_eq!(report.no_run, gob_cli::NO_RUN_CEILING, "no-run fences grew");
    assert!(
        gob_cli::planned_words(&root()).expect("planned").is_empty(),
        "planned-words.txt only shrinks"
    );
}

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB
// frob:tests crates/frob-ack/src/pins.rs::collect_pins
#[test]
fn every_topic_of_every_product_has_a_live_frob_lock_row() {
    // Edit a topic and this fails until `frob ack docs/tutorial/<product>/<id>.md --reason ...`.
    let pins = frob_ack::pins::collect_pins(&root()).expect("pins");
    assert!(!pins.is_empty(), "the repository pins its tutorial topics");
    let bad: Vec<String> = pins
        .iter()
        .filter(|p| p.state != frob_ack::pins::PinState::Live)
        .map(|p| format!("{}: {:?}", p.path, p.state))
        .collect();
    assert!(
        bad.is_empty(),
        "unacked tutorial topics (read them, then `frob ack PATH --reason ...`): {bad:?}"
    );
}

// frob:tests crates/frob/src/tutorial_cmd.rs::TOPICS
#[test]
fn the_topic_directory_matches_the_embedded_table() {
    let dir = root().join("docs/tutorial/frob");
    let on_disk: BTreeSet<std::ffi::OsString> = gob_fs::dir_entries(&dir)
        .expect("dir")
        .iter()
        .map(std::fs::DirEntry::file_name)
        .collect();
    let table: BTreeSet<std::ffi::OsString> = TOPICS
        .iter()
        .map(|(id, _)| std::ffi::OsString::from(format!("{id}.md")))
        .collect();
    assert_eq!(on_disk, table);
}

// frob:ticket 01MA2PVT41V7W4YFDW6DNGVW4G
/// A fresh git repository with one commit and an identity, where the examples of a topic run.
fn tutorial_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tmp");
    for args in [
        &["init", "-q"][..],
        &["config", "user.name", "Tutorial"],
        &["config", "user.email", "tutorial@example.invalid"],
        &["commit", "-q", "--allow-empty", "-m", "start"],
    ] {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(dir.path())
            .output()
            .expect("git");
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }
    dir
}

// frob:ticket 01MA2PVT41V7W4YFDW6DNGVW4G
// frob:tests crates/frob/src/tutorial_cmd.rs::TOPICS
#[test]
fn the_story_type_is_never_taught_as_a_command() {
    for (id, text) in TOPICS {
        for (n, line) in text.lines().enumerate() {
            assert!(
                !line.contains("--type story") || line.contains("not taught"),
                "{id}:{}: `--type story` is only legal on a line saying it is not taught",
                n + 1
            );
        }
    }
}

// frob:tests crates/gob-cli/src/tutorial_run.rs::run_commands
#[test]
fn every_example_fence_runs_under_the_real_tool() {
    // frob:ticket 01MB87S00QYQADEKCSEGSAZ969
    // Every fence runs in its own temp repo, so the fences are independent; a bounded pool of
    // threads pulls them from one shared queue, and failures are reported in page order.
    let cli = frob_cli::cli();
    let mut jobs: Vec<(&str, usize, String)> = Vec::new();
    for (id, text) in TOPICS {
        let page = parse_page(text).expect("page");
        for fence in fences(&page).iter().filter(|f| f.runnable()) {
            assert_eq!(fence.lang, "sh", "{id}: only command fences are run here");
            jobs.push((id, fence.line, fence.source.clone()));
        }
    }
    assert!(
        !jobs.is_empty(),
        "the first topic teaches one checked example"
    );
    let workers = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .min(4);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failures = std::sync::Mutex::new(Vec::<(usize, String)>::new());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let Some((id, line, source)) = jobs.get(at) else {
                        break;
                    };
                    let dir = tutorial_repo();
                    if let Err(e) = gob_cli::run_tutorial_commands(&cli, "frob", source, dir.path())
                    {
                        failures
                            .lock()
                            .expect("failures")
                            .push((at, format!("{id}:{line}: {e}")));
                    }
                }
            });
        }
    });
    let mut failures = failures.into_inner().expect("failures");
    failures.sort();
    let lines: Vec<String> = failures.into_iter().map(|(_, m)| m).collect();
    assert!(lines.is_empty(), "{}", lines.join("\n"));
}

// frob:tests crates/gob-cli/src/tutorial_run.rs::run_commands
#[test]
fn a_drifted_example_command_fails_when_run() {
    let dir = tutorial_repo();
    let drifted = "frob explain NOSUCHRULE999 --text";
    let outcome = gob_cli::run_tutorial_commands(&frob_cli::cli(), "frob", drifted, dir.path());
    assert!(outcome.is_err(), "{outcome:?}");
}

// frob:tests crates/frob/src/tutorial_cmd.rs::TOPICS
#[test]
fn the_menu_the_topic_and_the_json_envelope_work_and_help_lists_the_verb() {
    let cli = frob_cli::cli();
    let cwd = std::env::temp_dir();
    let (code, menu, _) = run_for_test(&cli, &["tutorial", "--text"], &cwd);
    assert_eq!(code, 0, "{menu}");
    assert!(menu.contains("frob tutorial first"), "{menu}");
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

// frob:ticket 01MAH6NS15MCTS7AX4S055RNCZ
// frob:tests crates/frob/src/tutorial_cmd.rs::TOPICS
#[test]
fn the_drift_topic_is_in_the_menu_and_teaches_stale_and_both_drift_rules() {
    let cli = frob_cli::cli();
    let cwd = std::env::temp_dir();
    let (code, menu, _) = run_for_test(&cli, &["tutorial", "--text"], &cwd);
    assert_eq!(code, 0, "{menu}");
    assert!(menu.contains("frob tutorial drift"), "{menu}");
    let (code, page, _) = run_for_test(&cli, &["tutorial", "drift", "--for", "agent"], &cwd);
    assert_eq!(code, 0, "{page}");
    for word in ["frob stale", "DRIFT001", "DRIFT002"] {
        assert!(page.contains(word), "{word} missing from {page}");
    }
}
