//! Evidence reuse: a passing run is shared by tree, provider and ref; a dirty tree shares nothing.

use std::path::Path;
use std::time::Duration;

use frob_evidence::Workspace;
use frob_evidence::provider::{Capture, NonPassing, build_record};
use frob_evidence::record::{EvidenceRecord, Provider};
use frob_evidence::reuse;
use frob_evidence::scrub::PathScrub;
use gob_exec::{Limits, Outcome as ExecOutcome, Program, Runner, Spec};

fn git(dir: &Path, args: &[&str]) {
    let spec = Spec {
        program: Program::Git,
        args: args.iter().map(|a| (*a).to_owned()).collect(),
        cwd: Some(dir.to_path_buf()),
        env: Vec::new(),
        timeout: Duration::from_secs(30),
        capture: true,
    };
    let out = Runner::new(Limits { jobs: 1 }).run(&spec).expect("git");
    assert_eq!(
        out.status,
        ExecOutcome::Exited(0),
        "git {args:?}: {}",
        out.stderr
    );
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path();
    git(p, &["init", "-q"]);
    git(p, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(p, &["config", "user.name", "Test User"]);
    git(p, &["config", "user.email", "test@example.com"]);
    git(p, &["config", "core.autocrlf", "false"]);
    std::fs::write(p.join("data.txt"), "hello\n").expect("write");
    std::fs::write(p.join("frob.toml"), "[tickets]\nref_mode = \"trunk\"\n").expect("frob.toml");
    git(p, &["add", "-A"]);
    git(p, &["commit", "-q", "-m", "first"]);
    dir
}

fn passing(ws: &Workspace, accepts: &[usize]) -> EvidenceRecord {
    let cap = Capture {
        exit_code: Some(0),
        passed: true,
        measured: true,
        tests: vec!["a::b".to_owned()],
        failed_tests: Vec::new(),
        non_passing: NonPassing::default(),
        transcript: "ok".to_owned(),
    };
    build_record(
        &ws.store,
        &PathScrub::new(&ws.root, &ws.root),
        Provider::Pytest,
        "tests/",
        &cap,
        accepts,
        ws.ledger.clock().now(),
    )
    .expect("record")
}

#[test]
fn a_passing_run_is_shared_by_tree_provider_and_ref() {
    // frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
    // frob:tests crates/frob-evidence/src/reuse.rs::lookup
    let dir = repo();
    let ws = Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("ws");
    assert!(reuse::lookup(&ws, Provider::Pytest, "tests/", &[1]).is_none());
    reuse::remember(&ws, Provider::Pytest, "tests/", &passing(&ws, &[1]));
    let shared = reuse::lookup(&ws, Provider::Pytest, "tests/", &[2, 3]).expect("shared run");
    assert_eq!(shared.accepts, vec![2, 3]);
    assert!(shared.head.is_some());
    assert!(reuse::lookup(&ws, Provider::Pytest, "other/", &[1]).is_none());
    assert!(reuse::lookup(&ws, Provider::Vitest, "tests/", &[1]).is_none());
}

#[test]
fn a_new_tree_or_a_dirty_tree_shares_nothing() {
    // frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
    // frob:tests crates/frob-evidence/src/reuse.rs::remember
    let dir = repo();
    let ws = Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("ws");
    reuse::remember(&ws, Provider::Pytest, "tests/", &passing(&ws, &[1]));
    std::fs::write(dir.path().join("data.txt"), "changed\n").expect("write");
    assert!(
        reuse::lookup(&ws, Provider::Pytest, "tests/", &[1]).is_none(),
        "dirty"
    );
    git(dir.path(), &["commit", "-qam", "second"]);
    let ws = Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("ws");
    assert!(
        reuse::lookup(&ws, Provider::Pytest, "tests/", &[1]).is_none(),
        "new tree"
    );
    assert!(!reuse::reusable_provider(Provider::Command));
}
