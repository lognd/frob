//! EC8: run summaries. `frob test record` writes a manifest from a junit report and `frob test show` prints it,
//! each refusal firing and the happy path silent.

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15

use std::path::Path;
use std::process::Output;

use serde_json::Value;

use crate::common;

const JUNIT: &str = r#"<testsuites><testsuite name="s">
<testcase classname="pkg::bin" name="adds"/>
<testcase classname="pkg::bin" name="subtracts"><failure message="boom"/></testcase>
<testcase classname="pkg::bin" name="ignored"><skipped/></testcase>
<testcase classname="pkg::bin" name="retried"><flakyFailure message="first"/></testcase>
</testsuite></testsuites>"#;

fn frob(cwd: &Path, args: &[&str]) -> Output {
    common::frob_command()
        .current_dir(cwd)
        .env_remove("FROB_LOG")
        .args(args)
        .output()
        .expect("run frob")
}

fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "stdout is not JSON ({e}): {}",
            String::from_utf8_lossy(&out.stdout)
        )
    })
}

/// A committed repository and a junit report outside it.
fn rig() -> (tempfile::TempDir, tempfile::TempDir, String) {
    let repo = common::git_repo();
    std::fs::write(repo.path().join("a.txt"), "a\n").expect("write");
    std::fs::write(
        repo.path().join("frob.toml"),
        "[tickets]\nref_mode = \"trunk\"\n",
    )
    .expect("frob.toml");
    common::commit_all(repo.path());
    let (junit, path) = junit_report();
    (repo, junit, path)
}

/// A junit report in a directory of its own, and its path.
fn junit_report() -> (tempfile::TempDir, String) {
    let junit = tempfile::tempdir().expect("junit dir");
    let path = junit.path().join("junit.xml");
    std::fs::write(&path, JUNIT).expect("write junit");
    let path = gob_path::forward_slashes(&path);
    (junit, path)
}

fn remedy(v: &Value) -> String {
    v["error"]["remedy"].as_str().unwrap_or_default().to_owned()
}

// frob:tests crates/frob-tests/src/summary_verb.rs::RecordVerb
// frob:tests crates/frob-tests/src/summary_verb.rs::ShowVerb
#[test]
fn a_recorded_junit_report_is_shown_back_with_its_failing_and_flaky_tests() {
    let (repo, _junit, path) = rig();
    let out = frob(repo.path(), &["test", "record", "--junit", &path]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let v = json(&out);
    let counts = &v["data"]["counts"];
    assert_eq!(
        (
            counts["pass"].as_u64(),
            counts["fail"].as_u64(),
            counts["skip"].as_u64(),
            counts["flaky"].as_u64()
        ),
        (Some(1), Some(1), Some(1), Some(1))
    );
    assert_eq!(v["data"]["summary"]["source"], "local");
    assert_eq!(v["data"]["summary"]["partial"], false);
    let digest = v["data"]["digest"].as_str().expect("digest").to_owned();
    assert_eq!(digest.len(), 64);
    assert!(
        v["next_command"].to_string().contains("test")
            && v["next_command"].to_string().contains("show"),
        "the next step names `test show`: {}",
        v["next_command"]
    );

    let out = frob(repo.path(), &["test", "show"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let v = json(&out);
    let one = &v["data"]["summaries"][0];
    assert_eq!(one["header"]["digest"], digest);
    assert_eq!(one["failed"][0], "pkg::bin::subtracts");
    assert_eq!(one["flaky"][0], "pkg::bin::retried");
}

// frob:tests crates/frob-tests/src/summary_verb.rs::RecordVerb
#[test]
fn the_same_report_has_the_same_digest_whoever_records_it() {
    let (repo, _junit, path) = rig();
    let first = json(&frob(repo.path(), &["test", "record", "--junit", &path]));
    let again = json(&frob(
        repo.path(),
        &["test", "record", "--junit", &path, "--suite", "other"],
    ));
    assert_eq!(first["data"]["digest"], again["data"]["digest"]);
}

// frob:tests crates/frob-tests/src/summary_verb.rs::RecordVerb
#[test]
fn a_dry_run_writes_nothing() {
    let (repo, _junit, path) = rig();
    let out = frob(
        repo.path(),
        &["test", "record", "--junit", &path, "--dry-run"],
    );
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(json(&out)["data"]["dry_run"], true);
    let shown = frob(repo.path(), &["test", "show"]);
    assert_eq!(json(&shown)["error"]["code"], "E-EVIDENCE-SUMMARY-MISSING");
}

// frob:tests crates/frob-tests/src/summary_verb.rs::ShowVerb
#[test]
fn showing_a_commit_without_a_summary_names_the_commands_that_write_one() {
    let (repo, _junit, _path) = rig();
    let out = frob(repo.path(), &["test", "show"]);
    assert_ne!(out.status.code(), Some(0));
    let v = json(&out);
    assert_eq!(v["error"]["code"], "E-EVIDENCE-SUMMARY-MISSING");
    let r = remedy(&v);
    assert!(
        r.contains("frob test run --all") && r.contains("frob test record --junit"),
        "{r}"
    );
}

// frob:tests crates/frob-tests/src/summary_verb.rs::RecordVerb
#[test]
fn recording_on_a_dirty_tree_is_refused_unless_the_commit_is_named() {
    let (repo, _junit, path) = rig();
    std::fs::write(repo.path().join("a.txt"), "changed\n").expect("write");
    let out = frob(repo.path(), &["test", "record", "--junit", &path]);
    assert_ne!(out.status.code(), Some(0));
    let v = json(&out);
    assert_eq!(v["error"]["code"], "E-TESTS-SUMMARY-DIRTY");
    assert!(remedy(&v).contains("--commit"), "{}", remedy(&v));
    let named = frob(
        repo.path(),
        &["test", "record", "--junit", &path, "--commit", "HEAD"],
    );
    assert_eq!(
        named.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&named.stdout)
    );
}

// frob:tests crates/frob-tests/src/summary_verb.rs::RecordVerb
#[test]
fn a_missing_or_empty_report_is_refused_with_how_to_write_one() {
    let (repo, junit, _path) = rig();
    let missing = frob(repo.path(), &["test", "record", "--junit", "no-such.xml"]);
    assert_eq!(json(&missing)["error"]["code"], "E-TESTS-JUNIT");
    let empty = junit.path().join("empty.xml");
    std::fs::write(&empty, "<testsuites/>").expect("write");
    let out = frob(
        repo.path(),
        &[
            "test",
            "record",
            "--junit",
            &gob_path::forward_slashes(&empty),
        ],
    );
    let v = json(&out);
    assert_eq!(v["error"]["code"], "E-TESTS-JUNIT");
    assert!(remedy(&v).contains("--junitxml"), "{}", remedy(&v));
}

// frob:tests crates/frob-tests/src/summary_verb.rs::RecordVerb
#[test]
fn two_partial_reports_at_one_commit_are_added_together() {
    let (repo, junit, path) = rig();
    let second = junit.path().join("second.xml");
    std::fs::write(
        &second,
        r#"<testsuites><testcase classname="pkg::bin" name="extra"/><testcase classname="pkg::bin" name="subtracts"/></testsuites>"#,
    )
    .expect("write");
    frob(
        repo.path(),
        &["test", "record", "--junit", &path, "--partial"],
    );
    let out = frob(
        repo.path(),
        &[
            "test",
            "record",
            "--junit",
            &gob_path::forward_slashes(&second),
            "--partial",
        ],
    );
    let v = json(&out);
    // 4 from the first report plus `extra`; `subtracts` now passes (the newer outcome wins).
    assert_eq!(v["data"]["counts"]["pass"], 3);
    assert_eq!(v["data"]["counts"]["fail"], 0);
}

// frob:tests crates/frob-tests/src/summary_verb.rs::RecordVerb
// frob:tests crates/frob-tests/src/summary_verb.rs::ShowVerb
#[test]
fn the_summary_verbs_are_in_the_test_group_and_print_their_schemas() {
    let repo = common::git_repo();
    for verb in ["record", "show"] {
        let out = frob(repo.path(), &["test", verb, "--schema"]);
        assert_eq!(out.status.code(), Some(0), "{verb}");
        assert!(json(&out).is_object());
    }
    let help = frob(repo.path(), &["test", "--help"]);
    let text =
        String::from_utf8_lossy(&help.stdout).into_owned() + &String::from_utf8_lossy(&help.stderr);
    for word in ["run", "record", "show"] {
        assert!(
            text.contains(word),
            "`frob test --help` lists {word}: {text}"
        );
    }
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
// frob:tests crates/frob-evidence/src/verbs.rs::AddVerb
#[test]
fn from_summary_belongs_to_test_providers_and_is_documented_in_help() {
    let (repo, _junit, _path) = rig();
    let out = frob(
        repo.path(),
        &[
            "ticket",
            "evidence",
            "add",
            "t",
            "--provider",
            "command",
            "--ref",
            "true",
            "--accepts",
            "1",
            "--from-summary",
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("test provider"),
        "usage names the test providers"
    );
    // Silent: the flag is in --help with the refusals it can end in.
    let help = frob(repo.path(), &["ticket", "evidence", "add", "--help"]);
    let text =
        String::from_utf8_lossy(&help.stdout).into_owned() + &String::from_utf8_lossy(&help.stderr);
    assert!(text.contains("--from-summary"), "{text}");
    assert!(text.contains("E-EVIDENCE-SUMMARY-STALE"), "{text}");
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
// frob:tests crates/frob-evidence/src/verbs.rs::AddVerb
#[test]
fn defer_belongs_to_test_providers_conflicts_with_measuring_flags_and_is_documented_in_help() {
    let (repo, _junit, _path) = rig();
    let out = frob(
        repo.path(),
        &[
            "ticket",
            "evidence",
            "add",
            "t",
            "--provider",
            "command",
            "--ref",
            "true",
            "--accepts",
            "1",
            "--defer",
        ],
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stdout).contains("test provider"));
    let both = frob(
        repo.path(),
        &[
            "ticket",
            "evidence",
            "add",
            "t",
            "--provider",
            "nextest",
            "--ref",
            "test(=a)",
            "--accepts",
            "1",
            "--defer",
            "--from-summary",
        ],
    );
    assert_ne!(
        both.status.code(),
        Some(0),
        "--defer and --from-summary conflict"
    );
    let help = frob(repo.path(), &["ticket", "evidence", "add", "--help"]);
    let text =
        String::from_utf8_lossy(&help.stdout).into_owned() + &String::from_utf8_lossy(&help.stderr);
    assert!(text.contains("--defer"), "{text}");
    assert!(text.contains("E-LAND-CHECK-RED"), "{text}");
}

/// A downloaded CI artifact directory: `junit.xml` and `run.json` naming `sha`.
fn artifact(sha: &str, junit: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("artifact dir");
    if junit {
        std::fs::write(dir.path().join("junit.xml"), JUNIT).expect("junit");
    }
    std::fs::write(
        dir.path().join("run.json"),
        format!(r#"{{"sha":"{sha}","workflow":"ci.yml","job":"nextest","run_id":"7"}}"#),
    )
    .expect("run.json");
    dir
}

fn head(repo: &Path) -> String {
    let out = std::process::Command::new("git")
        .current_dir(repo)
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("git rev-parse");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// frob:ticket 01MAMTBSRH0XM7FZAM6A9JS95F
// frob:tests crates/frob-tests/src/fetch_verb.rs::FetchVerb
#[test]
fn a_ci_artifact_of_the_same_sha_is_admitted_with_source_ci() {
    let (repo, _junit, _path) = rig();
    let sha = head(repo.path());
    let dir = artifact(&sha, true);
    let from = gob_path::forward_slashes(dir.path());
    let out = frob(
        repo.path(),
        &["test", "fetch", "--commit", &sha, "--from", &from],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let v = json(&out);
    assert_eq!(v["data"]["summary"]["source"], "ci");
    assert_eq!(v["data"]["run_id"], "7");
}

// frob:ticket 01MAMTBSRH0XM7FZAM6A9JS95F
// frob:tests crates/frob-tests/src/fetch_verb.rs::FetchVerb
#[test]
fn a_ci_artifact_of_another_sha_or_with_no_report_is_refused_and_writes_nothing() {
    let (repo, _junit, _path) = rig();
    let sha = head(repo.path());
    let other = artifact(&"0".repeat(40), true);
    let from = gob_path::forward_slashes(other.path());
    let out = frob(
        repo.path(),
        &["test", "fetch", "--commit", &sha, "--from", &from],
    );
    assert_ne!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("E-TESTS-FETCH-SHA"));
    let bare = artifact(&sha, false);
    let from = gob_path::forward_slashes(bare.path());
    let out = frob(
        repo.path(),
        &["test", "fetch", "--commit", &sha, "--from", &from],
    );
    assert_ne!(out.status.code(), Some(0));
    assert!(remedy(&json(&out)).contains("junit"));
    let shown = json(&frob(repo.path(), &["test", "show"]));
    assert_eq!(shown["data"]["summaries"].as_array().map_or(0, Vec::len), 0);
}
