//! Success and empty-state breadcrumbs: `init`, `ticket new`, empty `ticket list`/`doable`/`board`,
//! `status`, `stats` and `refresh` each name a `next_command` that is a real frob verb with flags it
//! accepts (docs/design/shared/discoverability.md slice DS7).
// frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6

use std::path::Path;

use gob_diagnostics::RemedyCommand;
use serde_json::Value;

use crate::common;

/// Run frob in `dir` with `args`; the exit code and stdout, with stderr appended after a failure.
fn frob(dir: &Path, args: &[&str]) -> (i32, String) {
    let (code, out, err) = gob_cli::run_for_test(&frob_cli::cli(), args, dir);
    if code == 0 {
        (code, out)
    } else {
        (code, format!("{out}{err}"))
    }
}

/// The envelope of a successful `frob <args> --json` in `dir`.
fn envelope(dir: &Path, args: &[&str]) -> Value {
    let mut json_args = args.to_vec();
    json_args.push("--json");
    let (code, out) = frob(dir, &json_args);
    assert_eq!(code, 0, "frob {args:?}: {out}");
    serde_json::from_str(&out).expect("envelope")
}

/// The success `next_command` of `env`, checked against the frob CLI.
fn checked_next(env: &Value) -> RemedyCommand {
    let next: RemedyCommand =
        serde_json::from_value(env["next_command"].clone()).expect("next_command");
    assert_eq!(frob_cli::cli().check_remedy(&next), Ok(()), "{env}");
    next
}

/// The checked `next_command` of a successful `frob <args> --json` in `dir`.
fn next_of(dir: &Path, args: &[&str]) -> RemedyCommand {
    checked_next(&envelope(dir, args))
}

/// A repository after `frob init` and one commit, with no tickets.
fn initialised() -> tempfile::TempDir {
    let dir = common::git_repo();
    let (code, out) = frob(dir.path(), &["init", "--json"]);
    assert_eq!(code, 0, "{out}");
    common::commit_all(dir.path());
    dir
}

// frob:tests crates/frob/src/init.rs::Init
#[test]
fn init_names_check() {
    let dir = common::git_repo();
    assert_eq!(next_of(dir.path(), &["init"]).render(), "frob check");
}

// frob:tests crates/frob/src/ticket/write.rs::New
#[test]
fn ticket_new_names_work_on_the_new_ticket() {
    let dir = initialised();
    let args = [
        "ticket",
        "new",
        "--title",
        "One",
        "--type",
        "chore",
        "--standalone",
        "--reason",
        "fixture",
    ];
    let env = envelope(dir.path(), &args);
    let handle = env["data"]["handle"].as_str().expect("handle");
    assert_eq!(checked_next(&env).render(), format!("frob work {handle}"));
}

// frob:tests crates/frob/src/ticket/read.rs::List
#[test]
fn an_empty_ticket_list_names_ticket_new() {
    let dir = initialised();
    let next = next_of(dir.path(), &["ticket", "list"]);
    assert_eq!(next.verb_path(), "ticket new");
}

// frob:tests crates/frob/src/ticket/read.rs::Doable
#[test]
fn an_empty_doable_list_names_ticket_new() {
    let dir = initialised();
    let next = next_of(dir.path(), &["ticket", "list", "--doable"]);
    assert_eq!(next.verb_path(), "ticket new");
}

// frob:tests crates/frob/src/board_cmd.rs::BoardVerb
#[test]
fn an_empty_board_names_ticket_new() {
    let dir = initialised();
    let next = next_of(dir.path(), &["board", "show"]);
    assert_eq!(next.verb_path(), "ticket new");
}

// frob:tests crates/frob/src/status_cmd.rs::Status
#[test]
fn status_names_next() {
    let dir = initialised();
    assert_eq!(next_of(dir.path(), &["status"]).render(), "frob next");
}

// frob:tests crates/frob/src/stats_cmd.rs::stats_view
#[test]
fn stats_without_a_cycle_names_cycle_new() {
    let dir = initialised();
    assert_eq!(
        next_of(dir.path(), &["status", "--view", "stats"]).verb_path(),
        "cycle new"
    );
}

// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn refresh_names_status() {
    let dir = initialised();
    assert_eq!(
        next_of(dir.path(), &["remote", "refresh"]).render(),
        "frob status"
    );
}

// frob:tests crates/frob/src/ticket/read.rs::List
#[test]
fn the_empty_list_text_view_ends_with_the_next_line() {
    let dir = initialised();
    let (code, out) = frob(dir.path(), &["ticket", "list", "--text"]);
    assert_eq!(code, 0, "{out}");
    let last = out.trim_end().lines().last().unwrap_or_default();
    assert!(last.starts_with("next: frob ticket new --title"), "{out}");
}
