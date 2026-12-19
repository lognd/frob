//! A failing `frob check` leads on: `E-NEGATIVE` carries `next_command`, and the text view lists a
//! fix or `explain` command per rule instead of the generic newcomer line
//! (docs/design/shared/discoverability.md slice DS15).
// frob:ticket 01MA5Z1BXFPVAFCVBA1BM34T31

use std::path::Path;

use gob_diagnostics::RemedyCommand;
use serde_json::Value;

use crate::common;

/// A committed repository whose one file holds a marker comment, so `TODO001` fails the gate.
fn failing() -> tempfile::TempDir {
    let dir = common::git_repo();
    std::fs::write(dir.path().join("frob.toml"), "").expect("frob.toml");
    std::fs::write(dir.path().join(".gitignore"), ".frob/\n").expect("gitignore");
    let marker = ["TO", "DO"].concat();
    std::fs::write(
        dir.path().join("a.py"),
        format!("# {marker} later\nx = 1\n"),
    )
    .expect("a.py");
    common::commit_all(dir.path());
    dir
}

/// `frob check --skip-tools --only TODO001` plus `extra` in `dir`: the exit code, stdout and stderr.
fn check(dir: &Path, extra: &[&str]) -> (i32, String, String) {
    let mut args = vec!["check", "--skip-tools", "--only", "TODO001"];
    args.extend_from_slice(extra);
    gob_cli::run_for_test(&frob_cli::cli(), &args, dir)
}

// frob:tests crates/frob-check/src/hints.rs::first_command
#[test]
fn a_failing_check_names_a_real_command_for_its_first_rule_in_the_envelope() {
    let dir = failing();
    let (code, out, err) = check(dir.path(), &["--json"]);
    assert_eq!(code, 1, "{out}{err}");
    let env: Value = serde_json::from_str(&out).expect("envelope");
    assert_eq!(env["error"]["code"], "E-NEGATIVE", "{env}");
    let next: RemedyCommand =
        serde_json::from_value(env["error"]["next_command"].clone()).expect("next_command");
    assert_eq!(frob_cli::cli().check_remedy(&next), Ok(()), "{env}");
    assert!(next.render().contains("TODO001"), "{}", next.render());
}

// frob:tests crates/frob-check/src/hints.rs::footer
#[test]
fn the_text_view_lists_a_command_per_rule_and_drops_the_newcomer_line() {
    let dir = failing();
    let (code, out, err) = check(dir.path(), &["--text"]);
    assert_eq!(code, 1, "{out}{err}");
    let text = format!("{out}{err}");
    assert!(text.contains("fix or learn, per rule:"), "{text}");
    assert!(text.contains("TODO001: frob "), "{text}");
    assert!(text.contains("next: frob "), "{text}");
    assert!(!text.contains("likely next commands"), "{text}");
}
