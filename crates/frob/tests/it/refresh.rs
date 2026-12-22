//! `frob remote refresh` probes the remote once, caches the answer, and `refresh status` reads the cache alone.
// frob:ticket 01M5CW046DKVK5QSJR8TMEN0F2

use crate::common;

use std::path::Path;

use serde_json::Value;

fn git(dir: &Path, args: &[&str]) {
    let st = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .status()
        .expect("git");
    assert!(st.success(), "git {args:?}");
}

fn frob(dir: &Path, args: &[&str]) -> (i32, Value) {
    let out = common::frob_command()
        .current_dir(dir)
        .env_remove("FROB_LOG")
        .arg("--json")
        .args(args)
        .output()
        .expect("run frob");
    let json = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
    (out.status.code().unwrap_or(-1), json)
}

/// A real clone on `main` of a local `origin`, so both share one root commit (independent `c1` commits only match when made in the same second).
fn clone_with_origin() -> (tempfile::TempDir, tempfile::TempDir) {
    let origin = common::git_repo();
    git(
        origin.path(),
        &["commit", "-q", "--allow-empty", "-m", "c1"],
    );
    let url = gob_path::exact_text(origin.path())
        .expect("utf8 path")
        .to_owned();
    let clone = tempfile::tempdir().expect("tmp");
    let st = std::process::Command::new("git")
        .args(["clone", "-q", &url, "."])
        .current_dir(clone.path())
        .status()
        .expect("clone");
    assert!(st.success(), "git clone");
    std::fs::write(
        clone.path().join("frob.toml"),
        "[tickets]\nref = \"main\"\nref_mode = \"trunk\"\n",
    )
    .expect("toml");
    (origin, clone)
}

// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn refresh_probes_then_status_reads_the_cache() {
    let (_origin, clone) = clone_with_origin();
    let (code, v) = frob(clone.path(), &["remote", "refresh"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["outcome"], "probed");
    assert_eq!(v["data"]["class"], "ok");
    let (code, v) = frob(clone.path(), &["remote", "status"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["status"], "frob:ok");
    assert_eq!(v["data"]["outcome"], "status");
}

// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn no_remote_is_local_only_without_warnings() {
    let repo = common::git_repo();
    git(repo.path(), &["commit", "-q", "--allow-empty", "-m", "c1"]);
    std::fs::write(
        repo.path().join("frob.toml"),
        "[tickets]\nref = \"main\"\nref_mode = \"trunk\"\n",
    )
    .expect("toml");
    let (code, v) = frob(repo.path(), &["remote", "refresh"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["status"], "frob:local-only");
    let (code, v) = frob(repo.path(), &["remote", "status"]);
    assert_eq!(code, 0);
    assert_eq!(v["data"]["status"], "frob:local-only");
}

// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn missing_base_exits_one_with_e_sync_no_base() {
    let (_origin, clone) = clone_with_origin();
    std::fs::write(
        clone.path().join("frob.toml"),
        "[tickets]\nref = \"experimental\"\nref_mode = \"trunk\"\n",
    )
    .expect("toml");
    let (code, v) = frob(clone.path(), &["remote", "refresh"]);
    assert_eq!(code, 1, "{v}");
    assert_eq!(v["error"]["code"], "E-SYNC-NO-BASE", "{v}");
}

// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn unreachable_remote_exits_three() {
    let (origin, clone) = clone_with_origin();
    std::fs::remove_dir_all(origin.path().join(".git")).expect("rm");
    let (code, v) = frob(clone.path(), &["remote", "refresh"]);
    assert_eq!(code, 3, "{v}");
    assert_eq!(v["error"]["code"], "W-SYNC-OFFLINE", "{v}");
}

/// Origin and clone sharing one root commit, then origin gains `c2`, so the clone's `main` can fast-forward.
fn shared_history() -> (tempfile::TempDir, tempfile::TempDir) {
    let (origin, clone) = clone_with_origin();
    git(
        origin.path(),
        &["commit", "-q", "--allow-empty", "-m", "c2"],
    );
    (origin, clone)
}

// frob:ticket 01M5CW049SPSRGGP5ENQD7BPB3
// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn refresh_fast_forwards_a_behind_base() {
    let (origin, clone) = shared_history();
    let want = String::from_utf8(
        std::process::Command::new("git")
            .args(["rev-parse", "main"])
            .current_dir(origin.path())
            .output()
            .expect("rp")
            .stdout,
    )
    .expect("utf8");
    let (code, v) = frob(clone.path(), &["remote", "refresh"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["base_sync"], "fast-forwarded", "{v}");
    let got = String::from_utf8(
        std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(clone.path())
            .output()
            .expect("rp")
            .stdout,
    )
    .expect("utf8");
    assert_eq!(got, want);
}

// frob:ticket 01M5CW049SPSRGGP5ENQD7BPB3
// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn refresh_reports_an_ahead_base_without_failing() {
    let (_origin, clone) = clone_with_origin();
    let (code, v) = frob(clone.path(), &["remote", "refresh"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["pushed"], false);
    assert_eq!(v["data"]["ledger"], "none");
}

// frob:ticket 01M5CW04D5QJCJ5S72V8PE22M6
// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn status_reports_age_and_ranked_stale_notices() {
    let (_origin, clone) = clone_with_origin();
    let dir = clone.path().join(".git").join("frob");
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(
        dir.join("refresh.toml"),
        "probed_at = 1\nclass = \"ok\"\nremote = \"origin\"\nbase = \"main\"\nfailures = 0\nnext_attempt_at = 0\ndetail = \"\"\n[oids]\n",
    )
    .expect("state");
    let (code, v) = frob(clone.path(), &["remote", "status"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["freshness"], "stale", "{v}");
    assert!(v["data"]["age_secs"].as_i64().expect("age") > 86_400, "{v}");
    let codes: Vec<&str> = v["data"]["notices"]
        .as_array()
        .expect("notices")
        .iter()
        .map(|n| n["code"].as_str().expect("code"))
        .collect();
    assert_eq!(codes, ["W-SYNC-STALE", "E-SYNC-STALE"], "{v}");
    let warnings = v["warnings"].as_array().expect("warnings");
    assert_eq!(warnings.len(), 2, "{v}");
    assert!(
        warnings[0]
            .as_str()
            .expect("w")
            .starts_with("W-SYNC-STALE:")
    );
}

// frob:ticket 01M5CW04D5QJCJ5S72V8PE22M6
// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn fresh_probe_reports_age_zero_and_no_warnings() {
    let (_origin, clone) = clone_with_origin();
    let (code, v) = frob(clone.path(), &["remote", "refresh"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["freshness"], "fresh", "{v}");
    assert!(v["data"]["age_secs"].as_i64().expect("age") < 60, "{v}");
    assert_eq!(v["warnings"].as_array().map_or(0, Vec::len), 0, "{v}");
}

// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn background_returns_at_once_and_quiet_prints_nothing() {
    let (_origin, clone) = clone_with_origin();
    let out = common::frob_command()
        .current_dir(clone.path())
        .env_remove("FROB_LOG")
        .env_remove("CI")
        .env_remove("FROB_SYNC_INNER")
        .args(["--json", "remote", "refresh", "--background"])
        .output()
        .expect("run frob");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(v["data"]["outcome"], "background", "{v}");
}

// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn background_returns_at_once_and_quiet_prints_nothing_part_2() {
    let (_quiet_origin, quiet) = clone_with_origin();
    let out = common::frob_command()
        .current_dir(quiet.path())
        .env_remove("FROB_LOG")
        .args(["--text", "--quiet", "remote", "refresh", "--force"])
        .output()
        .expect("run frob");
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty(), "{:?}", out.stdout);
}

/// Origin and clone each gain a different commit on `main`, so their bases truly diverge.
fn diverged_history() -> (tempfile::TempDir, tempfile::TempDir) {
    let (origin, clone) = clone_with_origin();
    git(
        origin.path(),
        &["commit", "-q", "--allow-empty", "-m", "remote"],
    );
    git(
        clone.path(),
        &["commit", "-q", "--allow-empty", "-m", "local"],
    );
    (origin, clone)
}

// frob:ticket 01M5D6XE7SPVA3WCMB28DJWDMH
// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn refresh_exits_one_when_the_base_truly_diverged() {
    let (_origin, clone) = diverged_history();
    let (code, v) = frob(clone.path(), &["remote", "refresh"]);
    assert_eq!(code, 1, "{v}");
    assert!(v.to_string().contains("E-SYNC-DIVERGED"), "{v}");
}

// frob:ticket 01M5D6XE7SPVA3WCMB28DJWDMH
// frob:tests crates/frob/src/refresh_cmd.rs::Refresh
#[test]
fn refresh_keeps_independent_roots_report_only() {
    let origin = common::git_repo();
    git(
        origin.path(),
        &["commit", "-q", "--allow-empty", "-m", "remote"],
    );
    let url = gob_path::exact_text(origin.path())
        .expect("utf8 path")
        .to_owned();
    let local = common::git_repo();
    git(
        local.path(),
        &["commit", "-q", "--allow-empty", "-m", "local"],
    );
    git(local.path(), &["remote", "add", "origin", &url]);
    std::fs::write(
        local.path().join("frob.toml"),
        "[tickets]\nref = \"main\"\nref_mode = \"trunk\"\n",
    )
    .expect("toml");
    let (code, v) = frob(local.path(), &["remote", "refresh"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["base_sync"], "unrelated", "{v}");
}

/// A clone of `origin` using the orphan ticket-branch layout, with the ledger branch present locally.
fn orphan_clone(origin: &Path) -> tempfile::TempDir {
    let url = gob_path::exact_text(origin).expect("utf8 path").to_owned();
    let clone = tempfile::tempdir().expect("tmp");
    let st = std::process::Command::new("git")
        .args(["clone", "-q", &url, "."])
        .current_dir(clone.path())
        .status()
        .expect("clone");
    assert!(st.success(), "git clone");
    for (key, value) in [("user.name", "Test"), ("user.email", "test@example.com")] {
        git(clone.path(), &["config", key, value]);
    }
    std::fs::write(
        clone.path().join("frob.toml"),
        "[tickets]\nref = \"main\"\nref_mode = \"orphan\"\n",
    )
    .expect("toml");
    clone
}

/// Two orphan-layout clones that each filed one ticket on the shared ledger branch; the first has already refreshed (pushed), the second has not.
fn diverged_ledgers() -> (tempfile::TempDir, tempfile::TempDir, tempfile::TempDir) {
    let (origin, first) = clone_with_origin();
    std::fs::write(
        first.path().join("frob.toml"),
        "[tickets]\nref = \"main\"\nref_mode = \"orphan\"\n",
    )
    .expect("toml");
    git(first.path(), &["config", "user.name", "Test"]);
    git(first.path(), &["config", "user.email", "test@example.com"]);
    assert_eq!(frob(first.path(), &["ticket", "branch", "init"]).0, 0);
    assert_eq!(frob(first.path(), &["remote", "refresh"]).0, 0);
    let second = orphan_clone(origin.path());
    let (code, v) = frob(second.path(), &["remote", "refresh"]);
    assert_eq!(code, 0, "second clone fetches the ledger: {v}");
    let (code, v) = frob(
        first.path(),
        &["ticket", "new", "--title", "Filed in the first clone"],
    );
    assert_eq!(code, 0, "{v}");
    let (code, v) = frob(
        second.path(),
        &["ticket", "new", "--title", "Filed in the second clone"],
    );
    assert_eq!(code, 0, "{v}");
    assert_eq!(frob(first.path(), &["remote", "refresh", "--force"]).0, 0);
    (origin, first, second)
}

/// True when an index page on the ledger branch of `dir` mentions a ticket titled `title`.
fn ledger_names_title(dir: &Path, title: &str) -> bool {
    let out = std::process::Command::new("git")
        .args(["grep", "-l", "-e", title, "frob-tickets", "--", "indexes"])
        .current_dir(dir)
        .output()
        .expect("git grep");
    String::from_utf8_lossy(&out.stdout).contains("indexes")
}

fn ledger_listing(dir: &Path) -> String {
    let out = std::process::Command::new("git")
        .args([
            "grep",
            "-l",
            "-e",
            "Filed in the",
            "frob-tickets",
            "--",
            "indexes",
        ])
        .current_dir(dir)
        .output()
        .expect("git grep");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

// frob:ticket 01M7179W20SP4SF3GP0G32HAM7
// frob:tests crates/frob/src/refresh_cmd.rs::regenerate_pages
#[test]
fn merged_ledger_refresh_leaves_pages_naming_both_clones_tickets() {
    let (_origin, _first, second) = diverged_ledgers();
    let (code, v) = frob(second.path(), &["remote", "refresh", "--force"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["ledger"], "merged", "{v}");
    assert_eq!(v["data"]["pushed"], true, "{v}");
    let pages = ledger_listing(second.path());
    let both = [
        ledger_names_title(second.path(), "Filed in the first clone"),
        ledger_names_title(second.path(), "Filed in the second clone"),
    ];
    assert_eq!(both, [true, true], "pages after merge: {pages}");
}
