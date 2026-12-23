//! `crunk check --changed`: findings narrowed to files changed since `--base` and under `--ticket-scope`.

// frob:ticket 01M9NMGR5R6MNS1ERN94A2NCW7

use std::path::Path;
use std::process::Command;

use crunk_check::{CheckError, CheckOptions, run};

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, text).expect("write");
}

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}");
}

/// A committed repository with one off-palette color in `styles/old.css`; `styles/new.css` is
/// added afterwards (uncommitted) with another one.
fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "crunk.toml",
        crunk_spec::presets::preset("default").expect("default preset"),
    );
    write(dir.path(), "styles/old.css", ".a { color: #1b1b1b; }\n");
    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "legacy"]);
    write(dir.path(), "styles/new.css", ".b { color: #2c2c2c; }\n");
    dir
}

fn files_of(found: &crunk_check::CrunkRun, rule: &str) -> Vec<String> {
    found
        .report
        .findings
        .iter()
        .filter(|f| f.rule.as_str() == rule)
        .filter_map(|f| f.span)
        .filter_map(|s| found.report.files.path(s.file).map(str::to_owned))
        .collect()
}

fn changed(base: Option<&str>, scope: Option<&[&str]>) -> CheckOptions {
    CheckOptions {
        base: base.map(str::to_owned),
        ticket_scope: scope.map(|s| s.iter().map(|p| (*p).to_owned()).collect()),
        changed_only: true,
        ..CheckOptions::default()
    }
}

// frob:tests crates/crunk-check/src/scope.rs::Scope::apply
#[test]
fn changed_hides_findings_in_files_unchanged_since_the_base() {
    let dir = repo();
    let all = run(dir.path(), &CheckOptions::default()).expect("run");
    let both = files_of(&all, "COLOR001");
    assert!(both.iter().any(|f| f.ends_with("old.css")), "{both:?}");
    assert!(both.iter().any(|f| f.ends_with("new.css")), "{both:?}");

    let only_new = run(dir.path(), &changed(Some("HEAD"), None)).expect("run");
    let files = files_of(&only_new, "COLOR001");
    assert!(
        !files.is_empty() && files.iter().all(|f| f.ends_with("new.css")),
        "{files:?}"
    );
    assert_eq!(only_new.report.scope.as_deref(), Some("changed since HEAD"));
    assert!(
        only_new.warnings.iter().any(|w| w.contains("hidden")),
        "{:?}",
        only_new.warnings
    );
}

// frob:tests crates/crunk-check/src/scope.rs::Scope::resolve
#[test]
fn an_unknown_base_is_an_error_not_a_whole_project_run() {
    let dir = repo();
    let refused = run(dir.path(), &changed(Some("no-such-ref"), None));
    assert!(
        matches!(refused, Err(CheckError::Base(_))),
        "expected CheckError::Base"
    );
}

// frob:tests crates/crunk-check/src/scope.rs::Scope::resolve
#[test]
fn a_directory_that_is_no_repository_is_an_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        dir.path(),
        "crunk.toml",
        crunk_spec::presets::preset("default").expect("default preset"),
    );
    let refused = run(dir.path(), &changed(Some("main"), None));
    assert!(
        matches!(refused, Err(CheckError::Base(_))),
        "expected CheckError::Base"
    );
}

// frob:tests crates/crunk-check/src/scope.rs::Scope::resolve
#[test]
fn changed_without_a_scope_is_refused() {
    let dir = repo();
    let refused = run(dir.path(), &changed(None, None));
    assert!(
        matches!(refused, Err(CheckError::Base(_))),
        "expected CheckError::Base"
    );
}

// frob:tests crates/crunk-check/src/scope.rs::Scope::apply
#[test]
fn ticket_scope_narrows_to_the_named_files_under_changed() {
    let dir = repo();
    let found = run(dir.path(), &changed(None, Some(&["styles/old.css"]))).expect("run");
    let files = files_of(&found, "COLOR001");
    assert!(
        !files.is_empty() && files.iter().all(|f| f.ends_with("old.css")),
        "{files:?}"
    );
}

// frob:tests crates/crunk-check/src/lib.rs::run_to_tier
#[test]
fn base_alone_never_narrows_the_run() {
    // `frob check` always passes `--base`; without `--changed` that must stay a whole-project run.
    let dir = repo();
    let opts = CheckOptions {
        base: Some("HEAD".to_owned()),
        ..CheckOptions::default()
    };
    let found = run(dir.path(), &opts).expect("run");
    assert!(found.report.scope.is_none());
    let files = files_of(&found, "COLOR001");
    assert!(files.iter().any(|f| f.ends_with("old.css")), "{files:?}");
}
