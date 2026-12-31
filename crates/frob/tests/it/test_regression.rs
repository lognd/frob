//! EC9 and EC11 through the command line: a run summary binds a regression test with `--from-summary`, and the
//! bug rule refuses a close until that test is in the ticket's diff (tier `added`).

use std::path::Path;

use serde_json::Value;

use crate::test_prove::{commit, frob, json, repo};

const JUNIT: &str = r#"<testsuites><testsuite name="s"><testcase classname="t" name="adds"/></testsuite></testsuites>"#;

/// Record a junit report holding `t::adds` at HEAD.
fn record_summary(dir: &Path) {
    let report = dir.join("..").join(format!(
        "junit-{}.xml",
        gob_path::forward_slashes(Path::new(dir.file_name().unwrap_or_default()))
    ));
    std::fs::write(&report, JUNIT).expect("junit");
    let path = gob_path::forward_slashes(&report);
    let out = frob(dir, &["test", "record", "--junit", &path]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

fn add_from_summary(dir: &Path, id: &str, extra: &[&str]) -> std::process::Output {
    let mut args = vec![
        "ticket",
        "evidence",
        "add",
        id,
        "--provider",
        "nextest",
        "--ref",
        "test(=t::adds)",
        "--accepts",
        "1",
        "--from-summary",
    ];
    args.extend_from_slice(extra);
    frob(dir, &args)
}

fn close_fixed(dir: &Path, id: &str) -> Value {
    json(&frob(
        dir,
        &[
            "ticket",
            "close",
            id,
            "--outcome",
            "fixed",
            "--no-changelog",
            "--reason",
            "test",
        ],
    ))
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
// frob:tests crates/frob-evidence/src/commit/bind.rs::summary_record
#[test]
fn from_summary_binds_the_selected_test_of_a_stored_summary_without_running_anything() {
    let (dir, id) = repo();
    commit(
        dir.path(),
        &id,
        &[("tests/t.rs", "#[test]\nfn adds() {}\n")],
    );
    record_summary(dir.path());
    let out = add_from_summary(dir.path(), &id, &[]);
    let v = json(&out);
    assert_eq!(out.status.code(), Some(0), "{v}");
    let listed = json(&frob(dir.path(), &["ticket", "evidence", "list", &id]));
    assert_eq!(
        listed["data"]["records"].as_array().map_or(0, Vec::len),
        1,
        "{listed}"
    );
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
// frob:tests crates/frob-evidence/src/commit/bind.rs::summary_record
#[test]
fn from_summary_is_refused_stale_when_no_commit_names_the_ticket() {
    let (dir, id) = repo();
    record_summary(dir.path());
    let out = add_from_summary(dir.path(), &id, &[]);
    assert_ne!(out.status.code(), Some(0));
    assert_eq!(json(&out)["error"]["code"], "E-EVIDENCE-SUMMARY-STALE");
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
// frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
#[test]
fn a_bug_closes_once_a_regression_test_the_diff_adds_is_bound() {
    let (dir, id) = repo();
    let toml = dir.path().join("frob.toml");
    let text = std::fs::read_to_string(&toml).expect("frob.toml");
    assert!(text.contains("regression = \"fails-before\""), "{text}");
    std::fs::write(
        &toml,
        text.replace("regression = \"fails-before\"", "regression = \"added\""),
    )
    .expect("tier added");
    commit(
        dir.path(),
        &id,
        &[
            ("lib.rs", "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n"),
            ("tests/t.rs", "#[test]\nfn adds() {}\n"),
        ],
    );
    record_summary(dir.path());
    let plain = add_from_summary(dir.path(), &id, &[]);
    assert_eq!(
        plain.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&plain.stdout)
    );
    let refused = close_fixed(dir.path(), &id);
    assert_eq!(
        refused["error"]["code"], "E-DONE-REGRESSION-MISSING",
        "{refused}"
    );
    let out = add_from_summary(dir.path(), &id, &["--regression-test", "t::adds"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let closed = close_fixed(dir.path(), &id);
    assert_eq!(closed["data"]["category"], "done", "{closed}");
}
