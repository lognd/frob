//! `[pm] done_requires` enforced at close: criteria, children, docs, objective and fragment, plus the default frob tool.
// frob:ticket 01M40WS6200M99J09D5XGAS05X

use std::path::Path;
use std::process::Output;
use std::time::Duration;

use gob_exec::{Limits, Outcome, Program, Runner, Spec};
use serde_json::Value;

use crate::common;

fn git(dir: &Path, args: &[&str]) {
    let spec = Spec {
        program: Program::Git,
        args: args.iter().map(|a| (*a).to_owned()).collect(),
        cwd: Some(dir.to_path_buf()),
        env: Vec::new(),
        timeout: Duration::from_secs(30),
        capture: true,
    };
    let out = Runner::new(Limits { jobs: 1 }).run(&spec).expect("run git");
    assert_eq!(
        out.status,
        Outcome::Exited(0),
        "git {args:?}: {}",
        out.stderr
    );
}

/// A trunk-mode repository with `frob init` run, `done_requires` set to `requires`, and one commit.
fn repo(requires: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    git(dir.path(), &["init", "-q"]);
    git(dir.path(), &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(dir.path(), &["config", "user.name", "Test User"]);
    git(dir.path(), &["config", "user.email", "test@example.com"]);
    git(dir.path(), &["config", "core.autocrlf", "false"]);
    assert_eq!(code(&frob(dir.path(), &["init"])), 0);
    common::set_done_requires(dir.path(), requires);
    common::set_waiver_review(dir.path(), &[]);
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-q", "-m", "base"]);
    dir
}

fn frob(dir: &Path, args: &[&str]) -> Output {
    common::frob_command()
        .current_dir(dir)
        .env_remove("FROB_LOG")
        .arg("--json")
        .args(args)
        .output()
        .expect("run frob")
}

fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("not JSON ({e}): {}", String::from_utf8_lossy(&out.stdout)))
}

fn code(out: &Output) -> i32 {
    out.status.code().expect("exit code")
}

fn ok(dir: &Path, args: &[&str]) -> Value {
    let out = frob(dir, args);
    assert_eq!(
        code(&out),
        0,
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    json(&out)
}

fn chore(dir: &Path, extra: &[&str]) -> String {
    let mut args = vec!["ticket", "new", "--title", "t", "--type", "chore"];
    args.extend_from_slice(extra);
    ok(dir, &args)["data"]["id"]
        .as_str()
        .expect("id")
        .to_owned()
}

fn close(dir: &Path, id: &str, extra: &[&str]) -> Output {
    let mut args = vec!["ticket", "close", id, "--outcome", "done"];
    args.extend_from_slice(extra);
    frob(dir, &args)
}

fn refusal_text(out: &Output) -> String {
    let v = json(out);
    format!("{} {}", v["error"]["message"], v["error"]["remedy"])
}

// frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
#[test]
fn a_chore_with_an_unbound_criterion_is_refused_naming_the_criterion_and_the_bypass() {
    let dir = repo(&["criteria_evidenced"]);
    let id = chore(dir.path(), &["--acceptance", "the widget works"]);
    let out = close(dir.path(), &id, &[]);
    assert_eq!(code(&out), 3);
    assert_eq!(json(&out)["error"]["code"], "E-DONE-CRITERIA-UNBOUND");
    let text = refusal_text(&out);
    assert!(text.contains("the widget works"), "{text}");
    assert!(text.contains("--no-evidence --reason"), "{text}");
}

#[test]
fn the_bypass_closes_and_records_the_event() {
    let dir = repo(&["criteria_evidenced"]);
    let id = chore(dir.path(), &["--acceptance", "the widget works"]);
    let closed = ok(
        dir.path(),
        &[
            "ticket",
            "close",
            &id,
            "--outcome",
            "done",
            "--no-evidence",
            "--reason",
            "measured by hand",
        ],
    );
    assert_eq!(closed["data"]["category"], "done");
    let shown = ok(dir.path(), &["ticket", "show", &id, "--events"]);
    let kinds: Vec<_> = shown["data"]["events"]
        .as_array()
        .expect("events")
        .iter()
        .map(|e| e["kind"].as_str().expect("kind"))
        .collect();
    assert!(kinds.contains(&"evidence-bypass"), "{kinds:?}");
}

#[test]
fn all_criteria_bound_closes_and_a_ticket_without_criteria_warns() {
    let dir = repo(&["criteria_evidenced"]);
    let id = chore(dir.path(), &["--acceptance", "one", "--acceptance", "two"]);
    for n in ["1", "2"] {
        ok(
            dir.path(),
            &[
                "ticket",
                "evidence",
                "add",
                &id,
                "--provider",
                "file",
                "--ref",
                "frob.toml",
                "--accepts",
                n,
            ],
        );
    }
    // Both criteria bind through the same file reference (one record per criterion).
    let closed = ok(dir.path(), &["ticket", "close", &id, "--outcome", "done"]);
    assert_eq!(closed["data"]["category"], "done");

    let bare = chore(dir.path(), &[]);
    let closed = ok(dir.path(), &["ticket", "close", &bare, "--outcome", "done"]);
    let warnings = closed["warnings"].as_array().expect("warnings");
    assert!(
        warnings.iter().any(|w| w
            .as_str()
            .is_some_and(|w| w.contains("no acceptance criteria"))),
        "{warnings:?}"
    );
}

// frob:ticket 01M9GB7B3HWS0A4KYVA6XFR1MB
// frob:tests crates/frob-evidence/src/verbs.rs::EvidenceAdd.run
#[test]
fn accepts_all_binds_one_record_to_every_criterion_and_the_ticket_closes() {
    let dir = repo(&["criteria_evidenced"]);
    let id = chore(dir.path(), &["--acceptance", "one", "--acceptance", "two"]);
    let added = ok(
        dir.path(),
        &[
            "ticket",
            "evidence",
            "add",
            &id,
            "--provider",
            "file",
            "--ref",
            "frob.toml",
            "--accepts-all",
        ],
    );
    assert_eq!(
        added["data"]["record"]["accepts"],
        serde_json::json!([1, 2])
    );
    let closed = ok(dir.path(), &["ticket", "close", &id, "--outcome", "done"]);
    assert_eq!(closed["data"]["category"], "done");
}

// frob:ticket 01M9GB7B3HWS0A4KYVA6XFR1MB
// frob:tests crates/frob-evidence/src/verbs.rs::EvidenceAdd.run
#[test]
fn accepts_all_on_a_ticket_without_criteria_is_refused() {
    let dir = repo(&["criteria_evidenced"]);
    let id = chore(dir.path(), &[]);
    let out = frob(
        dir.path(),
        &[
            "ticket",
            "evidence",
            "add",
            &id,
            "--provider",
            "file",
            "--ref",
            "frob.toml",
            "--accepts-all",
        ],
    );
    assert_ne!(code(&out), 0);
}

#[test]
fn an_open_child_refuses_the_parent_close_and_is_named() {
    let dir = repo(&["no_open_children"]);
    let parent = chore(dir.path(), &[]);
    let child = chore(dir.path(), &["--parent", &parent]);
    let out = close(dir.path(), &parent, &[]);
    assert_eq!(code(&out), 3);
    assert_eq!(json(&out)["error"]["code"], "E-DONE-OPEN-CHILDREN");
    let handle = ok(dir.path(), &["ticket", "show", &child])["data"]["summary"]["handle"]
        .as_str()
        .expect("handle")
        .to_owned();
    assert!(
        refusal_text(&out).contains(&handle),
        "{}",
        refusal_text(&out)
    );
    ok(
        dir.path(),
        &["ticket", "close", &child, "--outcome", "done"],
    );
    ok(
        dir.path(),
        &["ticket", "close", &parent, "--outcome", "done"],
    );
}

#[test]
fn the_running_frob_is_an_allowed_command_tool_without_listing_it() {
    let dir = repo(&[]);
    let id = chore(dir.path(), &["--acceptance", "frob answers"]);
    let exe = assert_cmd::cargo::cargo_bin("frob");
    // References are POSIX-quoted (`split_args`); build the line with the one quoting function so a
    // Windows path's backslashes are not eaten as escapes.
    let reference = gob_exec::command_line(
        gob_exec::Shell::Posix,
        &[gob_exec::Arg::from(exe), gob_exec::Arg::from("--version")],
    );
    // The allow-list names the running binary, so this one call must be the real `frob`, not the test process.
    let out = common::frob_command()
        .real_process()
        .current_dir(dir.path())
        .args([
            "--json",
            "ticket",
            "evidence",
            "add",
            &id,
            "--provider",
            "command",
            "--ref",
            &reference,
            "--accepts",
            "1",
        ])
        .output()
        .expect("run frob");
    assert_eq!(json(&out)["ok"], true);
    let denied = frob(
        dir.path(),
        &[
            "ticket",
            "evidence",
            "add",
            &id,
            "--provider",
            "command",
            "--ref",
            "/bin/echo hi",
        ],
    );
    assert_ne!(code(&denied), 0, "an unlisted tool stays refused");
}

#[test]
fn a_missing_fragment_refuses_with_the_remedy_and_a_present_one_closes() {
    // frob:ticket 01M4069WD4P8ZZ5HGQ5HE2EX99
    let dir = repo(&["changelog_fragment"]);
    let id = chore(dir.path(), &[]);
    let out = close(dir.path(), &id, &[]);
    assert_eq!(code(&out), 3);
    assert_eq!(json(&out)["error"]["code"], "E-DONE-CHANGELOG-FRAGMENT");
    let text = refusal_text(&out);
    assert!(text.contains(&format!("changelog.d/{id}.")), "{text}");
    assert!(text.contains("~HE2EX99"), "{text}");
    std::fs::create_dir_all(dir.path().join("changelog.d")).expect("mkdir");
    std::fs::write(
        dir.path().join(format!("changelog.d/{id}.added.md")),
        "Added a thing.\n",
    )
    .expect("fragment");
    ok(dir.path(), &["ticket", "close", &id, "--outcome", "done"]);
}

// frob:ticket 01M412CMSRCHNXHEEENY8ZYBDW
// frob:tests crates/frob/src/ticket/write.rs::Close.run
#[test]
fn no_changelog_with_a_reason_closes_without_a_fragment_and_records_the_event() {
    let dir = repo(&["changelog_fragment"]);
    let id = chore(dir.path(), &[]);
    let closed = ok(
        dir.path(),
        &[
            "ticket",
            "close",
            &id,
            "--outcome",
            "done",
            "--no-changelog",
            "--reason",
            "design document only",
        ],
    );
    assert_eq!(closed["data"]["category"], "done");
    assert_eq!(closed["data"]["changelog_exempt"], "design document only");
    let shown = ok(dir.path(), &["ticket", "show", &id, "--events"]);
    let kinds: Vec<_> = shown["data"]["events"]
        .as_array()
        .expect("events")
        .iter()
        .map(|e| e["kind"].as_str().expect("kind"))
        .collect();
    assert!(kinds.contains(&"changelog-exempt"), "{kinds:?}");
    let x = &shown["data"]["changelog_exempt"];
    assert_eq!(x["reason"], "design document only");
    assert!(x["actor"].as_str().is_some_and(|a| !a.is_empty()), "{x}");
    let md = common::ticket_markdown(dir.path(), &id);
    assert!(
        md.contains("## Changelog") && md.contains("design document only"),
        "{md}"
    );
}

// frob:ticket 01M412CMSRCHNXHEEENY8ZYBDW
// frob:tests crates/frob/src/ticket/write.rs::Close.run
#[test]
fn no_changelog_without_a_reason_is_a_usage_error_and_changes_nothing() {
    let dir = repo(&["changelog_fragment"]);
    let id = chore(dir.path(), &[]);
    let out = close(dir.path(), &id, &["--no-changelog"]);
    assert_eq!(code(&out), 2, "{}", String::from_utf8_lossy(&out.stdout));
    let text = json(&out)["error"]["message"].to_string();
    assert!(text.contains("--no-changelog needs --reason"), "{text}");
    let blank = close(dir.path(), &id, &["--no-changelog", "--reason", "  "]);
    assert_eq!(code(&blank), 2);
    let shown = ok(dir.path(), &["ticket", "show", &id]);
    assert_eq!(shown["data"]["summary"]["category"], "todo");
}

// frob:ticket 01M412CMSRCHNXHEEENY8ZYBDW
// frob:tests crates/frob/src/ticket/write.rs::Close.run
#[test]
fn a_refused_close_keeps_the_exemption_event_and_a_retry_does_not_repeat_it() {
    let dir = repo(&["criteria_evidenced", "changelog_fragment"]);
    let id = chore(dir.path(), &["--acceptance", "the widget works"]);
    let flags = ["--no-changelog", "--reason", "design only"];
    let refused = close(dir.path(), &id, &flags);
    assert_eq!(code(&refused), 3);
    assert_eq!(json(&refused)["error"]["code"], "E-DONE-CRITERIA-UNBOUND");
    let count = |dir: &Path| -> (usize, Value) {
        let shown = ok(dir, &["ticket", "show", &id, "--events"]);
        let n = shown["data"]["events"]
            .as_array()
            .expect("events")
            .iter()
            .filter(|e| e["kind"] == "changelog-exempt")
            .count();
        (n, shown)
    };
    let (n, shown) = count(dir.path());
    assert_eq!(n, 1, "the intent is recorded though the close was refused");
    assert_ne!(shown["data"]["summary"]["category"], "done");
    assert_eq!(shown["data"]["changelog_exempt"]["reason"], "design only");
    ok(
        dir.path(),
        &[
            "ticket",
            "close",
            &id,
            "--outcome",
            "done",
            "--no-changelog",
            "--no-evidence",
            "--reason",
            "design only",
        ],
    );
    let (n, shown) = count(dir.path());
    assert_eq!(n, 1, "the retry reused the event");
    assert_eq!(shown["data"]["summary"]["category"], "done");
}

// frob:ticket 01M412CMSRCHNXHEEENY8ZYBDW
// frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
#[test]
fn the_missing_fragment_remedy_names_both_the_fragment_verb_and_the_exemption() {
    let dir = repo(&["changelog_fragment"]);
    let id = chore(dir.path(), &[]);
    let text = refusal_text(&close(dir.path(), &id, &[]));
    assert!(text.contains("frob ticket fragment"), "{text}");
    assert!(text.contains("--no-changelog --reason"), "{text}");
}

#[test]
fn an_invalid_fragment_refuses_close_with_the_validation_message() {
    // frob:ticket 01M4069WD4P8ZZ5HGQ5HE2EX99
    let dir = repo(&["changelog_fragment"]);
    let id = chore(dir.path(), &[]);
    std::fs::create_dir_all(dir.path().join("changelog.d")).expect("mkdir");
    let bad_type = dir.path().join(format!("changelog.d/{id}.improved.md"));
    std::fs::write(&bad_type, "frob: Improved a thing.\n").expect("fragment");
    let out = close(dir.path(), &id, &[]);
    assert_eq!(code(&out), 3);
    assert_eq!(json(&out)["error"]["code"], "E-DONE-CHANGELOG-FRAGMENT");
    let text = refusal_text(&out);
    assert!(text.contains("unknown type `improved`"), "{text}");
    std::fs::remove_file(&bad_type).expect("remove");
    std::fs::write(
        dir.path().join(format!("changelog.d/{id}.changed.md")),
        "\n",
    )
    .expect("fragment");
    let out = close(dir.path(), &id, &[]);
    assert_eq!(code(&out), 3);
    assert!(
        refusal_text(&out).contains("empty fragment"),
        "{}",
        refusal_text(&out)
    );
    std::fs::write(
        dir.path().join(format!("changelog.d/{id}.changed.md")),
        "frob: Changed a thing.\n",
    )
    .expect("fragment");
    ok(dir.path(), &["ticket", "close", &id, "--outcome", "done"]);
}

#[test]
fn an_unevaluable_requirement_is_unresolved_and_the_bypass_does_not_cover_it() {
    let dir = repo(&["docs_touched_or_excepted"]);
    let id = chore(dir.path(), &[]);
    let out = close(dir.path(), &id, &["--no-evidence", "--reason", "x"]);
    assert_eq!(code(&out), 3);
    assert_eq!(json(&out)["error"]["code"], "E-DONE-UNRESOLVED");
    assert!(refusal_text(&out).contains("Unresolved"));
}

#[test]
fn an_objective_flavour_is_unresolved_and_a_plain_ticket_passes() {
    let dir = repo(&["objective_target_met"]);
    let plain = chore(dir.path(), &[]);
    ok(
        dir.path(),
        &["ticket", "close", &plain, "--outcome", "done"],
    );
    let obj = chore(dir.path(), &["--flavour", "quality_objective"]);
    let out = close(dir.path(), &obj, &[]);
    assert_eq!(code(&out), 3);
    assert_eq!(json(&out)["error"]["code"], "E-DONE-UNRESOLVED");
}

/// A bug with an unbound criterion in a repo enforcing every default requirement.
fn bug_with_criterion(dir: &Path) -> String {
    ok(
        dir,
        &[
            "ticket",
            "new",
            "--title",
            "b",
            "--type",
            "bug",
            "--acceptance",
            "it is fixed",
        ],
    )["data"]["id"]
        .as_str()
        .expect("id")
        .to_owned()
}

// frob:ticket 01M41KT4RMYMMP9SSFN8RZK7QV
// frob:tests crates/frob-evidence/src/done.rs::guards_apply
#[test]
fn invalid_duplicate_and_wont_fix_close_a_bug_on_a_reason_alone() {
    let dir = repo(&[
        "criteria_evidenced",
        "no_open_children",
        "changelog_fragment",
    ]);
    for outcome in ["invalid", "duplicate", "wont-fix"] {
        let id = bug_with_criterion(dir.path());
        let out = frob(
            dir.path(),
            &[
                "ticket",
                "close",
                &id,
                "--outcome",
                outcome,
                "--reason",
                "not a bug",
            ],
        );
        assert_eq!(
            code(&out),
            0,
            "{outcome}: {}",
            String::from_utf8_lossy(&out.stdout)
        );
        let shown = ok(dir.path(), &["ticket", "show", &id]);
        assert_eq!(shown["data"]["summary"]["category"], "done");
        assert_eq!(shown["data"]["summary"]["outcome"], outcome);
    }
}

// frob:ticket 01M41KT4RMYMMP9SSFN8RZK7QV
// frob:tests crates/frob/src/ticket/write.rs::Close.run
#[test]
fn a_non_done_outcome_without_a_reason_is_a_usage_error_and_changes_nothing() {
    let dir = repo(&[]);
    let id = bug_with_criterion(dir.path());
    let out = frob(
        dir.path(),
        &["ticket", "close", &id, "--outcome", "invalid"],
    );
    assert_eq!(code(&out), 2, "{}", String::from_utf8_lossy(&out.stdout));
    let blank = frob(
        dir.path(),
        &[
            "ticket",
            "close",
            &id,
            "--outcome",
            "invalid",
            "--reason",
            " ",
        ],
    );
    assert_eq!(code(&blank), 2);
    let shown = ok(dir.path(), &["ticket", "show", &id]);
    assert_eq!(shown["data"]["summary"]["category"], "todo");
}

// frob:ticket 01M41KT4RMYMMP9SSFN8RZK7QV
// frob:tests crates/frob-evidence/src/guard.rs::EvidenceGuard.check
#[test]
fn fixed_on_a_bug_without_evidence_is_still_refused() {
    let dir = repo(&["changelog_fragment"]);
    let id = bug_with_criterion(dir.path());
    let out = frob(dir.path(), &["ticket", "close", &id, "--outcome", "fixed"]);
    assert_eq!(code(&out), 3, "{}", String::from_utf8_lossy(&out.stdout));
    assert_eq!(json(&out)["error"]["code"], "E-EVIDENCE-MISSING");
}

// frob:ticket 01M41KT4RMYMMP9SSFN8RZK7QV
// frob:tests crates/frob-land/src/verb.rs::Land.from_matches
#[test]
fn land_with_a_non_done_outcome_needs_a_reason() {
    let dir = repo(&[]);
    let out = frob(dir.path(), &["land", "--outcome", "wont-fix"]);
    assert_eq!(code(&out), 2, "{}", String::from_utf8_lossy(&out.stdout));
    let text = json(&out)["error"]["message"].to_string();
    assert!(text.contains("needs --reason"), "{text}");
}

/// The handle (with `~`) of ticket `id`.
fn handle_of(dir: &Path, id: &str) -> String {
    ok(dir, &["ticket", "show", id])["data"]["summary"]["handle"]
        .as_str()
        .expect("handle")
        .to_owned()
}

/// Give ticket `id` a branch `ticket/<handle>` with one commit the base lacks; returns the handle.
fn unmerged_branch(dir: &Path, id: &str) -> String {
    let handle = handle_of(dir, id);
    let branch = format!("ticket/{}", handle.trim_start_matches('~'));
    git(dir, &["checkout", "-q", "-b", &branch]);
    let file = format!("work-{}.txt", handle.trim_start_matches('~'));
    std::fs::write(dir.join(&file), "work\n").expect("write");
    git(dir, &["add", &file]);
    git(dir, &["commit", "-q", "-m", "unmerged ticket work"]);
    git(dir, &["checkout", "-q", "main"]);
    handle
}

// frob:ticket 01M42M1KBKRWKN4D3A1CKZS2R3
// frob:tests crates/frob-evidence/src/done.rs::MergedGuard.check
// frob:tests crates/frob-evidence/src/done.rs::MergedGuard.for_ticket
// frob:tests crates/frob-evidence/src/done.rs::ticket_branch
#[test]
fn a_done_close_with_an_unmerged_ticket_branch_is_refused_naming_commits_and_remedy() {
    let dir = repo(&[]);
    let id = chore(dir.path(), &[]);
    unmerged_branch(dir.path(), &id);
    let out = close(dir.path(), &id, &["--no-evidence", "--reason", "docs only"]);
    assert_eq!(code(&out), 3, "{}", String::from_utf8_lossy(&out.stdout));
    assert_eq!(json(&out)["error"]["code"], "E-DONE-UNMERGED");
    let text = refusal_text(&out);
    assert!(text.contains("unmerged ticket work"), "{text}");
    assert!(text.contains("--no-land --reason"), "{text}");
    assert!(text.contains("frob land"), "{text}");
    let shown = ok(dir.path(), &["ticket", "show", &id]);
    assert_ne!(shown["data"]["summary"]["category"], "done");
}

// frob:ticket 01M42M1KBKRWKN4D3A1CKZS2R3
// frob:tests crates/frob-evidence/src/done.rs::MergedGuard.record_exemption
// frob:tests crates/frob-evidence/src/done.rs::MergedGuard.allow_no_land
// frob:tests crates/frob-ledger/src/event.rs::land_exemption
#[test]
fn no_land_with_a_reason_closes_and_audits_and_without_a_reason_is_a_usage_error() {
    let dir = repo(&[]);
    let id = chore(dir.path(), &[]);
    unmerged_branch(dir.path(), &id);
    let bare = close(dir.path(), &id, &["--no-evidence", "--no-land"]);
    assert_eq!(code(&bare), 2);
    let closed = ok(
        dir.path(),
        &[
            "ticket",
            "close",
            &id,
            "--outcome",
            "done",
            "--no-evidence",
            "--no-land",
            "--reason",
            "work continues on another branch",
        ],
    );
    assert_eq!(closed["data"]["category"], "done");
    let shown = ok(dir.path(), &["ticket", "show", &id, "--events"]);
    let kinds: Vec<_> = shown["data"]["events"]
        .as_array()
        .expect("events")
        .iter()
        .map(|e| e["kind"].as_str().expect("kind"))
        .collect();
    assert!(kinds.contains(&"land-exempt"), "{kinds:?}");
}

// frob:ticket 01M42M1KBKRWKN4D3A1CKZS2R3
// frob:tests crates/frob-evidence/src/done.rs::unmerged_commits
#[test]
fn merged_and_deleted_ticket_branches_close_cleanly_and_non_done_outcomes_are_exempt() {
    let dir = repo(&[]);
    let merged = chore(dir.path(), &[]);
    let handle = unmerged_branch(dir.path(), &merged);
    git(
        dir.path(),
        &[
            "merge",
            "-q",
            "--ff-only",
            &format!("ticket/{}", handle.trim_start_matches('~')),
        ],
    );
    let out = close(dir.path(), &merged, &["--no-evidence", "--reason", "x"]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));

    let deleted = chore(dir.path(), &[]);
    let h2 = unmerged_branch(dir.path(), &deleted);
    git(
        dir.path(),
        &[
            "branch",
            "-q",
            "-D",
            &format!("ticket/{}", h2.trim_start_matches('~')),
        ],
    );
    let out = close(dir.path(), &deleted, &["--no-evidence", "--reason", "x"]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));

    let dropped = chore(dir.path(), &[]);
    unmerged_branch(dir.path(), &dropped);
    let out = frob(
        dir.path(),
        &[
            "ticket",
            "close",
            &dropped,
            "--outcome",
            "wont-fix",
            "--reason",
            "not needed",
        ],
    );
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));
}

// frob:ticket 01M42M1KBKRWKN4D3A1CKZS2R3
// frob:tests crates/frob/src/ticket/doctor_cmd.rs::unmerged_done_issues
#[test]
fn doctor_reports_a_done_ticket_whose_branch_is_unmerged_unless_exempted() {
    let dir = repo(&[]);
    let id = chore(dir.path(), &[]);
    // Closed while the branch was absent, then the branch appears with unmerged work.
    let closed = close(dir.path(), &id, &["--no-evidence", "--reason", "x"]);
    assert_eq!(code(&closed), 0);
    let clean = ok(dir.path(), &["ticket", "doctor"]);
    assert_eq!(clean["data"]["ok"], true);
    unmerged_branch(dir.path(), &id);
    let out = frob(dir.path(), &["ticket", "doctor"]);
    let v = json(&out);
    assert_eq!(v["data"]["ok"], false, "{v}");
    assert_eq!(v["data"]["issues"][0]["code"], "E-DOCTOR-UNMERGED", "{v}");
    assert!(
        v["data"]["issues"][0]["message"]
            .to_string()
            .contains("unmerged ticket work")
    );

    let exempt = chore(dir.path(), &[]);
    unmerged_branch(dir.path(), &exempt);
    let out = frob(
        dir.path(),
        &[
            "ticket",
            "close",
            &exempt,
            "--outcome",
            "done",
            "--no-evidence",
            "--no-land",
            "--reason",
            "elsewhere",
        ],
    );
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));
    let v = json(&frob(dir.path(), &["ticket", "doctor"]));
    let issues = v["data"]["issues"].as_array().expect("issues");
    assert_eq!(issues.len(), 1, "{v}");
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
// frob:tests crates/frob/src/ticket/doctor_cmd.rs::evidence_report
#[test]
fn doctor_evidence_counts_a_close_nobody_leased_apart_from_the_window() {
    let dir = repo(&[]);
    let id = chore(dir.path(), &[]);
    let closed = close(dir.path(), &id, &["--no-evidence", "--reason", "x"]);
    assert_eq!(code(&closed), 0);
    let plain = ok(dir.path(), &["ticket", "doctor"]);
    assert!(plain["data"].get("evidence").is_none(), "{plain}");
    let v = ok(dir.path(), &["ticket", "doctor", "--evidence"]);
    let e = &v["data"]["evidence"];
    assert_eq!(e["window"], 50, "{v}");
    assert_eq!(e["leased"], 0, "{v}");
    assert_eq!(e["backfilled"], 1, "{v}");
    assert_eq!(e["waived"], 0, "{v}");
    assert_eq!(e["audit_replays"]["unproven"], 0, "{v}");
    assert!(e["regression_tiers"].is_object(), "{v}");
    assert!(e["newest_summary_age_secs"].is_null(), "{v}");
}

// frob:ticket 01MA2Z2C642RTNQS6CR82EHS7F
// frob:ticket 01MAGAF1AVHM4QZNSS3NB20TVH
// frob:tests crates/frob/src/ticket/doctor_gate.rs::work_findings
// frob:tests crates/frob/src/ticket/doctor_gate.rs::work_truth_issues
#[test]
fn doctor_reports_work_truth_findings_without_failing_ok() {
    let dir = repo(&[]);
    // Landed but open: a commit on main names the open ticket.
    let landed = chore(dir.path(), &["--acceptance", "it works"]);
    std::fs::write(dir.path().join("a.txt"), "a").expect("write");
    git(dir.path(), &["add", "-A"]);
    git(
        dir.path(),
        &["commit", "-q", "-m", &format!("feat: a (ticket {landed})")],
    );
    // Closed with no commit naming it.
    let closed = chore(dir.path(), &["--acceptance", "done by hand"]);
    let out = close(dir.path(), &closed, &["--no-evidence", "--reason", "x"]);
    assert_eq!(code(&out), 0);
    // Open leaf with no acceptance criteria.
    let orphan = chore(dir.path(), &[]);
    let v = ok(dir.path(), &["ticket", "doctor"]);
    let work = v["data"]["work"].as_array().expect("work");
    let of = |c: &str, id: &str| {
        work.iter()
            .any(|w| w["code"] == c && w["ticket"].as_str() == Some(id))
    };
    assert!(of("WORK011", &landed), "{v}");
    assert!(of("WORK010", &closed), "{v}");
    assert!(of("WORK013", &orphan), "{v}");
    assert!(!of("WORK013", &landed), "{v}");
    // The fixture tickets sit under no parent, so doctor also reports
    // E-DOCTOR-UNPARENTED for each open one (the closed ticket is exempt).
    assert!(of("E-DOCTOR-UNPARENTED", &landed), "{v}");
    assert!(of("E-DOCTOR-UNPARENTED", &orphan), "{v}");
    assert!(!of("E-DOCTOR-UNPARENTED", &closed), "{v}");
    let truth = work
        .iter()
        .filter(|w| w["code"].as_str().is_some_and(|c| c.starts_with("WORK")))
        .count();
    assert_eq!(truth, 3, "{v}");
    assert_eq!(work.len(), 5, "{v}");
    assert_eq!(v["data"]["ok"], true, "{v}");

    // `--only` narrows the listing to one code and names the real closing route.
    let only = ok(dir.path(), &["ticket", "doctor", "--only", "WORK011"]);
    let listed = only["data"]["work"].as_array().expect("work");
    assert_eq!(listed.len(), 1, "{only}");
    assert_eq!(
        listed[0]["ticket"].as_str(),
        Some(landed.as_str()),
        "{only}"
    );
    let msg = listed[0]["message"].as_str().expect("message");
    assert!(
        msg.contains("ticket closeout") && !msg.contains("--no-evidence"),
        "{msg}"
    );
    assert!(
        only["data"]["issues"]
            .as_array()
            .expect("issues")
            .is_empty(),
        "{only}"
    );

    // Naming the closed ticket in a landed commit clears WORK010.
    std::fs::write(dir.path().join("b.txt"), "b").expect("write");
    git(dir.path(), &["add", "-A"]);
    git(
        dir.path(),
        &["commit", "-q", "-m", &format!("feat: b (ticket {closed})")],
    );
    let v = ok(dir.path(), &["ticket", "doctor"]);
    assert!(
        !v["data"]["work"]
            .as_array()
            .expect("work")
            .iter()
            .any(|w| w["code"] == "WORK010"),
        "{v}"
    );
}

/// Create a ticket of `ty` with `extra` flags and return its id.
fn typed(dir: &Path, ty: &str, extra: &[&str]) -> String {
    let mut args = vec!["ticket", "new", "--title", "t", "--type", ty];
    args.extend_from_slice(extra);
    ok(dir, &args)["data"]["id"]
        .as_str()
        .expect("id")
        .to_owned()
}

// frob:ticket 01M1T07NXZ5WQR200M5H1NWDN9
// frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
#[test]
fn story_bug_and_security_without_criteria_are_refused_on_that_close_naming_the_type() {
    let dir = repo(&["criteria_evidenced"]);
    for ty in ["story", "bug", "security"] {
        let id = typed(dir.path(), ty, &[]);
        // The evidence guard runs first, so clear it with the audited bypass to reach the criteria check.
        let out = close(dir.path(), &id, &["--no-evidence", "--reason", "x"]);
        assert_eq!(code(&out), 3, "{ty}");
        assert_eq!(json(&out)["error"]["code"], "E-DONE-NO-CRITERIA", "{ty}");
        assert!(
            refusal_text(&out).contains(&format!("a {ty} ticket")),
            "{ty}"
        );
        let shown = ok(dir.path(), &["ticket", "show", &id]);
        assert_ne!(shown["data"]["summary"]["category"], "done", "{ty}");
    }
}

// frob:ticket 01M1T07NXZ5WQR200M5H1NWDN9
// frob:tests crates/frob-evidence/src/done.rs::criteria_required
#[test]
fn exempt_types_and_tickets_with_criteria_still_close() {
    let dir = repo(&["criteria_evidenced"]);
    for ty in ["chore", "docs", "epic"] {
        let id = typed(dir.path(), ty, &[]);
        let closed = ok(dir.path(), &["ticket", "close", &id, "--outcome", "done"]);
        assert_eq!(closed["data"]["category"], "done", "{ty}");
    }
    let id = typed(dir.path(), "chore", &["--acceptance", "it works"]);
    ok(
        dir.path(),
        &[
            "ticket",
            "evidence",
            "add",
            &id,
            "--provider",
            "file",
            "--ref",
            "frob.toml",
            "--accepts",
            "1",
        ],
    );
    let closed = ok(dir.path(), &["ticket", "close", &id, "--outcome", "done"]);
    assert_eq!(closed["data"]["category"], "done");
}

// frob:ticket 01M4FDQFHJKT30DHZEEA6GWB4R
// frob:tests crates/frob/src/ticket/write.rs::Closeout
#[test]
fn closeout_needs_bound_evidence_and_a_reason_then_closes_done_without_a_lease() {
    let dir = repo(&["criteria_evidenced"]);
    let id = chore(dir.path(), &["--acceptance", "the widget works"]);
    let no_reason = frob(dir.path(), &["ticket", "closeout", &id]);
    assert_eq!(code(&no_reason), 2, "{}", refusal_text(&no_reason));
    let unbound = frob(
        dir.path(),
        &["ticket", "closeout", &id, "--reason", "shipped"],
    );
    assert_eq!(code(&unbound), 3);
    assert_eq!(json(&unbound)["error"]["code"], "E-DONE-CRITERIA-UNBOUND");
    ok(
        dir.path(),
        &[
            "ticket",
            "evidence",
            "add",
            &id,
            "--provider",
            "file",
            "--ref",
            "frob.toml",
            "--accepts",
            "1",
        ],
    );
    let closed = ok(
        dir.path(),
        &["ticket", "closeout", &id, "--reason", "shipped last cycle"],
    );
    assert_eq!(closed["data"]["category"], "done");
    assert_eq!(closed["data"]["outcome"], "done");
    let shown = ok(dir.path(), &["ticket", "show", &id, "--events"]);
    let reasons: Vec<String> = shown["data"]["events"]
        .as_array()
        .expect("events")
        .iter()
        .filter(|e| e["kind"] == "transition")
        .filter_map(|e| e["body"]["reason"].as_str().map(str::to_owned))
        .collect();
    assert!(
        reasons
            .iter()
            .any(|r| r == "retroactive closeout: shipped last cycle"),
        "{reasons:?}"
    );
}

// frob:ticket 01MB6WXX446SVZYZ7Y30P6TZBA
// frob:tests crates/frob/src/ticket/write.rs::Closeout.run
#[test]
fn closeout_no_changelog_needs_the_flag_and_records_the_reason_as_the_exemption() {
    let dir = repo(&["changelog_fragment"]);
    let id = chore(dir.path(), &[]);
    let refused = frob(
        dir.path(),
        &["ticket", "closeout", &id, "--reason", "shipped"],
    );
    assert_eq!(code(&refused), 3, "{}", refusal_text(&refused));
    assert_eq!(json(&refused)["error"]["code"], "E-DONE-CHANGELOG-FRAGMENT");
    let closed = ok(
        dir.path(),
        &[
            "ticket",
            "closeout",
            &id,
            "--no-changelog",
            "--reason",
            "entry already in CHANGELOG.md",
        ],
    );
    assert_eq!(closed["data"]["category"], "done");
    let exempt = closed["data"]["changelog_exempt"].as_str().expect("exempt");
    assert!(exempt.contains("entry already in CHANGELOG.md"), "{exempt}");
}

// frob:ticket 01M7AV6DMGJBMR5ATRTSEWGFDJ
// frob:tests crates/frob-evidence/src/done.rs::criteria_required
#[test]
fn task_incident_and_invariant_without_criteria_are_refused() {
    let dir = repo(&["criteria_evidenced"]);
    for ty in ["task", "incident", "invariant"] {
        let id = typed(dir.path(), ty, &[]);
        let out = close(dir.path(), &id, &["--no-evidence", "--reason", "x"]);
        assert_eq!(code(&out), 3, "{ty}");
        assert_eq!(json(&out)["error"]["code"], "E-DONE-NO-CRITERIA", "{ty}");
    }
}

// frob:ticket 01M7AV6DMGJBMR5ATRTSEWGFDJ
// frob:tests crates/frob-evidence/src/done.rs::criteria_waived
#[test]
fn the_no_criteria_label_waives_the_zero_criteria_refusal() {
    let dir = repo(&["criteria_evidenced"]);
    let id = typed(dir.path(), "task", &["--label", "no-criteria"]);
    let closed = ok(
        dir.path(),
        &[
            "ticket",
            "close",
            &id,
            "--outcome",
            "done",
            "--no-evidence",
            "--reason",
            "x",
        ],
    );
    assert_eq!(closed["data"]["category"], "done");
}

// frob:ticket 01M9NENX43ECY70CDR03RAQ271
/// Offer `frob.toml` as `file` evidence for criterion 1 of `id`.
fn bind_file(dir: &Path, id: &str) {
    ok(
        dir,
        &[
            "ticket",
            "evidence",
            "add",
            id,
            "--provider",
            "file",
            "--ref",
            "frob.toml",
            "--accepts",
            "1",
        ],
    );
}

// frob:ticket 01M9NENX43ECY70CDR03RAQ271
// frob:tests crates/frob-evidence/src/class_low.rs::ClassFloors.check
#[test]
fn a_given_when_then_criterion_bound_to_a_file_is_refused_and_a_plain_one_closes() {
    let dir = repo(&["criteria_evidenced"]);
    let gwt = typed(
        dir.path(),
        "task",
        &[
            "--acceptance",
            "Given a ticket, when it closes, then it is done",
        ],
    );
    bind_file(dir.path(), &gwt);
    let out = close(dir.path(), &gwt, &[]);
    assert_eq!(code(&out), 3, "{}", String::from_utf8_lossy(&out.stdout));
    assert_eq!(json(&out)["error"]["code"], "E-DONE-CLASS-LOW");
    let text = refusal_text(&out);
    assert!(
        text.contains("needs `measured`")
            && text.contains("1. Given")
            && text.contains("--provider nextest"),
        "{text}"
    );
    let plain = chore(dir.path(), &["--acceptance", "the widget works"]);
    bind_file(dir.path(), &plain);
    let closed = ok(
        dir.path(),
        &["ticket", "close", &plain, "--outcome", "done"],
    );
    assert_eq!(closed["data"]["category"], "done");
}

// frob:ticket 01M9NENX43ECY70CDR03RAQ271
// frob:tests crates/frob-evidence/src/class_low.rs::ClassFloors.check
#[test]
fn the_audited_bypass_still_closes_a_given_when_then_criterion_bound_to_a_file() {
    let dir = repo(&["criteria_evidenced"]);
    let id = typed(
        dir.path(),
        "task",
        &[
            "--acceptance",
            "Given a ticket, when it closes, then it is done",
        ],
    );
    bind_file(dir.path(), &id);
    let closed = ok(
        dir.path(),
        &[
            "ticket",
            "close",
            &id,
            "--outcome",
            "done",
            "--no-evidence",
            "--reason",
            "by hand",
        ],
    );
    assert_eq!(closed["data"]["category"], "done");
}

fn bug(dir: &Path) -> String {
    ok(dir, &["ticket", "new", "--title", "b", "--type", "bug"])["data"]["id"]
        .as_str()
        .expect("id")
        .to_owned()
}

// frob:tests crates/frob-ledger/src/guards.rs::OutcomeGuard.check
#[test]
fn closing_a_todo_bug_without_an_outcome_suggests_fixed_and_frob_work() {
    let dir = repo(&[]);
    let id = bug(dir.path());
    let out = frob(dir.path(), &["ticket", "close", &id]);
    assert_eq!(json(&out)["error"]["code"], "E-CLOSE-OUTCOME");
    let text = refusal_text(&out);
    assert!(text.contains("--outcome fixed"), "{text}");
    assert!(text.contains("frob work"), "{text}");
}

// frob:tests crates/frob-evidence/src/guard.rs::EvidenceGuard.check
#[test]
fn closing_a_never_started_bug_names_frob_work_not_frob_test() {
    let dir = repo(&[]);
    let id = bug(dir.path());
    let out = frob(dir.path(), &["ticket", "close", &id, "--outcome", "fixed"]);
    assert_eq!(json(&out)["error"]["code"], "E-EVIDENCE-MISSING");
    let text = refusal_text(&out);
    assert!(text.contains("frob work"), "{text}");
    assert!(!text.contains("frob test run --base"), "{text}");
}

// frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
// frob:tests crates/frob/src/ticket/read.rs::criterion_classes
#[test]
fn ticket_show_and_evidence_list_print_the_class_per_criterion() {
    let dir = repo(&["criteria_evidenced"]);
    let id = chore(dir.path(), &["--acceptance", "one", "--acceptance", "two"]);
    ok(
        dir.path(),
        &[
            "ticket",
            "evidence",
            "add",
            &id,
            "--provider",
            "file",
            "--ref",
            "frob.toml",
            "--accepts",
            "1",
        ],
    );
    let shown = ok(dir.path(), &["ticket", "show", &id]);
    assert_eq!(shown["data"]["evidence"][0]["class"], "landed");
    let listed = ok(dir.path(), &["ticket", "evidence", "list", &id]);
    assert_eq!(listed["data"]["records"][0]["class"], "landed");
    let out = common::frob_command()
        .current_dir(dir.path())
        .env_remove("FROB_LOG")
        .args(["--text", "ticket", "show", &id])
        .output()
        .expect("run frob");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(text.contains("1. [x] [landed] one"), "{text}");
    assert!(text.contains("2. [ ] two"), "{text}");
}

// frob:ticket 01MAMTBJY0NAWRXJKN6Y06DS7C
// frob:tests crates/frob-evidence/src/class_low.rs::ClassFloors.check
#[test]
fn a_bug_bound_only_to_a_file_is_refused_and_retyping_it_as_a_chore_lowers_nothing() {
    let dir = repo(&["criteria_evidenced"]);
    let id = typed(dir.path(), "bug", &["--acceptance", "the widget works"]);
    bind_file(dir.path(), &id);
    // The retype may itself be refused; either way the floor stays that of a bug.
    let _ = frob(
        dir.path(),
        &["ticket", "update", &id, "--set", "type=chore"],
    );
    let out = close(dir.path(), &id, &[]);
    assert_eq!(code(&out), 3, "{}", String::from_utf8_lossy(&out.stdout));
    assert_eq!(json(&out)["error"]["code"], "E-DONE-CLASS-LOW");
    let text = refusal_text(&out);
    assert!(
        text.contains("has `landed`, needs `measured`") && text.contains("bug"),
        "{text}"
    );
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
// frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
#[test]
fn a_bug_fixed_without_a_regression_test_is_refused_and_no_evidence_does_not_excuse_it() {
    let dir = repo(&[]);
    let id = bug_with_criterion(dir.path());
    let out = frob(
        dir.path(),
        &[
            "ticket",
            "close",
            &id,
            "--outcome",
            "fixed",
            "--no-evidence",
            "--reason",
            "by hand",
        ],
    );
    assert_eq!(code(&out), 3, "{}", String::from_utf8_lossy(&out.stdout));
    let v = json(&out);
    assert_eq!(v["error"]["code"], "E-DONE-REGRESSION-MISSING");
    let text = refusal_text(&out);
    assert!(text.contains("--regression-test"), "{text}");
    assert!(text.contains("--no-regression"), "{text}");
    let shown = ok(dir.path(), &["ticket", "show", &id]);
    assert_eq!(shown["data"]["summary"]["category"], "todo");
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
// frob:tests crates/frob/src/ticket/write.rs::Close.run
#[test]
fn no_regression_with_a_reason_closes_a_bug_and_audits_the_waiver_with_its_scope_and_kind() {
    let dir = repo(&[]);
    let id = bug_with_criterion(dir.path());
    let args = [
        "ticket",
        "close",
        id.as_str(),
        "--outcome",
        "fixed",
        "--no-evidence",
        "--no-regression",
        "environment",
    ];
    let bare = frob(dir.path(), &args);
    assert_eq!(code(&bare), 2, "--no-regression needs --reason");
    let mut with_reason = args.to_vec();
    with_reason.extend(["--reason", "only reproduces on the vendor board"]);
    let closed = ok(dir.path(), &with_reason);
    assert_eq!(closed["data"]["category"], "done");
    let shown = ok(dir.path(), &["ticket", "show", &id, "--events"]);
    let events = shown["data"]["events"].as_array().expect("events");
    let waivers: Vec<&Value> = events
        .iter()
        .filter(|e| e["kind"] == "evidence-bypass" && e.to_string().contains("\"regression\""))
        .collect();
    assert_eq!(waivers.len(), 1, "{events:?}");
    assert!(
        waivers[0].to_string().contains("environment"),
        "{:?}",
        waivers[0]
    );
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
// frob:tests crates/frob/src/ticket/write.rs::CloseArgs
#[test]
fn an_unknown_no_regression_kind_is_a_usage_error() {
    let dir = repo(&[]);
    let id = bug_with_criterion(dir.path());
    let out = frob(
        dir.path(),
        &[
            "ticket",
            "close",
            &id,
            "--outcome",
            "fixed",
            "--no-regression",
            "lazy",
            "--reason",
            "x",
        ],
    );
    assert_eq!(code(&out), 2, "{}", String::from_utf8_lossy(&out.stdout));
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
// frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
#[test]
fn a_task_and_a_bug_with_regression_off_close_without_a_regression_test() {
    let dir = repo(&[]);
    let task = ok(
        dir.path(),
        &[
            "ticket",
            "new",
            "--title",
            "t",
            "--type",
            "task",
            "--acceptance",
            "done",
        ],
    )["data"]["id"]
        .as_str()
        .expect("id")
        .to_owned();
    let closed = ok(
        dir.path(),
        &[
            "ticket",
            "close",
            &task,
            "--outcome",
            "done",
            "--no-evidence",
            "--reason",
            "x",
        ],
    );
    assert_eq!(closed["data"]["category"], "done");
    let toml = dir.path().join("frob.toml");
    let text = std::fs::read_to_string(&toml).expect("frob.toml");
    assert!(
        text.contains("regression = \"fails-before\""),
        "init writes the knob"
    );
    std::fs::write(
        &toml,
        text.replace("regression = \"fails-before\"", "regression = \"off\""),
    )
    .expect("write");
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-q", "-m", "regression off"]);
    let id = bug_with_criterion(dir.path());
    let closed = ok(
        dir.path(),
        &[
            "ticket",
            "close",
            &id,
            "--outcome",
            "fixed",
            "--no-evidence",
            "--reason",
            "x",
        ],
    );
    assert_eq!(closed["data"]["category"], "done");
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// Rewrite `[pm.evidence]` `key` to `value` in `<root>/frob.toml`.
fn set_evidence_key(root: &Path, key: &str, value: &str) {
    let path = root.join("frob.toml");
    let text = std::fs::read_to_string(&path).expect("read frob.toml");
    let lines: Vec<String> = text
        .lines()
        .map(|l| {
            if l.starts_with(&format!("{key} =")) {
                format!("{key} = {value}")
            } else {
                l.to_owned()
            }
        })
        .collect();
    std::fs::write(&path, lines.join("\n") + "\n").expect("write frob.toml");
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// A repository whose share window is `window` closes, with the landed and waived caps set to 0.3.
fn share_repo(window: u32) -> tempfile::TempDir {
    let dir = repo(&[]);
    set_evidence_key(dir.path(), "share_window", &window.to_string());
    set_evidence_key(dir.path(), "max_landed_share", "0.3");
    set_evidence_key(dir.path(), "max_waived_share", "0.3");
    git(dir.path(), &["commit", "-q", "-am", "shares"]);
    dir
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// Lease a fresh chore, then close it on `landed` evidence (a file record) or on a waiver.
fn leased_close(dir: &Path, waived: bool) {
    let id = chore(dir, &["--acceptance", "one"]);
    ok(dir, &["work", "--here", &id]);
    if waived {
        let out = close(dir, &id, &["--no-evidence", "--reason", "x"]);
        assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));
        return;
    }
    let args = [
        "ticket",
        "evidence",
        "add",
        &id,
        "--provider",
        "file",
        "--ref",
        "frob.toml",
        "--accepts",
        "1",
    ];
    ok(dir, &args);
    let out = close(dir, &id, &[]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// The ids of the findings `frob check --only <rule>` reports.
fn fired(dir: &Path, rule: &str) -> Vec<String> {
    let out = frob(
        dir,
        &["check", "--skip-tools", "--only", rule, "--fail-on", "none"],
    );
    let v = json(&out);
    let findings = v["data"]["findings"].as_array().expect("findings");
    findings
        .iter()
        .filter(|f| f["rule"] == rule)
        .map(|f| f["severity"].as_str().unwrap_or("").to_owned())
        .collect()
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
// frob:tests crates/frob-pm/src/eval/shares.rs::judge
#[test]
fn pm052_and_pm053_fire_through_check_once_the_window_is_full_and_not_before() {
    let dir = share_repo(4);
    for waived in [true, false, true] {
        leased_close(dir.path(), waived);
    }
    assert!(fired(dir.path(), "PM052").is_empty());
    assert!(fired(dir.path(), "PM053").is_empty());
    leased_close(dir.path(), false);
    assert_eq!(fired(dir.path(), "PM052"), ["error"]);
    assert_eq!(fired(dir.path(), "PM053"), ["error"]);
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
// frob:tests crates/frob-pm/src/host.rs::PmHost.evidence_config
#[test]
fn the_share_caps_come_from_the_base_ref_not_the_working_copy() {
    let dir = share_repo(2);
    for _ in 0..2 {
        leased_close(dir.path(), true);
    }
    assert_eq!(fired(dir.path(), "PM053"), ["error"]);
    // The working copy loosens the cap; the committed base keeps the strict one.
    set_evidence_key(dir.path(), "max_waived_share", "1.0");
    assert_eq!(fired(dir.path(), "PM053"), ["error"]);
}
