//! The line that says where a run summary went.

use frob_evidence::summary::{Counts, Header, Source};
use frob_tests::summary_verb::written_note;

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/frob-tests/src/summary_verb.rs::written_note
#[test]
fn the_written_note_names_the_digest_counts_source_and_commit() {
    let header = Header {
        commit: "c0ffee0123456789abcdef".to_owned(),
        tree: "t".to_owned(),
        suite: "nextest".to_owned(),
        platform: "x86_64-windows".to_owned(),
        toolchain: "unknown".to_owned(),
        source: Source::Local,
        digest: "d1g3st0123456789abcdef".to_owned(),
        uri: "dir:x".to_owned(),
        counts: Counts {
            pass: 3,
            fail: 1,
            skip: 1,
            flaky: 0,
        },
        partial: false,
        recorded_at: "2026-01-01T00:00:00Z".to_owned(),
    };
    let note = written_note(&header);
    assert!(
        note.contains("run summary d1g3st012345 (5 tests, source "),
        "{note}"
    );
    assert!(note.contains("at c0ffee012345;"), "{note}");
    assert!(
        note.ends_with("frob test show --commit c0ffee012345`"),
        "{note}"
    );
}

/// A one-commit repository with a clean tree, opened as a workspace.
fn clean_workspace() -> (tempfile::TempDir, frob_evidence::Workspace, String) {
    use crate::common::{git, write};
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path();
    git(p, &["init", "-q"]);
    git(p, &["config", "user.name", "Test User"]);
    git(p, &["config", "user.email", "test@example.com"]);
    git(p, &["config", "core.autocrlf", "false"]);
    write(p, "a.txt", "one\n");
    git(p, &["add", "-A"]);
    git(p, &["commit", "-q", "-m", "base"]);
    let head = git(p, &["rev-parse", "HEAD"]);
    let ws = frob_evidence::Workspace::open(p, std::sync::Arc::new(gob_time::SystemClock))
        .expect("workspace");
    (dir, ws, head)
}

fn one_run() -> frob_tests::run::RunReport {
    use frob_evidence::provider::{Capture, NonPassing};
    frob_tests::run::RunReport {
        runs: vec![frob_tests::run::FrameworkRun {
            framework: frob_tests::Framework::Nextest,
            args: Vec::new(),
            member: String::new(),
            capture: Capture {
                exit_code: Some(1),
                passed: false,
                measured: true,
                tests: vec!["t::a".to_owned(), "t::b".to_owned()],
                failed_tests: vec!["t::b".to_owned()],
                non_passing: NonPassing {
                    skipped: vec!["t::c".to_owned()],
                    ..NonPassing::default()
                },
                transcript: String::new(),
            },
        }],
    }
}

// frob:ticket 01MB72PN09T5CBW3687M48MYX4
// frob:tests crates/frob-tests/src/summary_verb.rs::write_run_summary
#[test]
fn a_run_summary_of_a_clean_head_counts_each_outcome_and_is_stored() {
    let (_dir, ws, head) = clean_workspace();
    let header = frob_tests::summary_verb::write_run_summary(&ws, &one_run(), false)
        .expect("summary written");
    assert_eq!(header.commit, head);
    assert_eq!(header.suite, "nextest");
    assert!(header.partial, "a selected run is partial unless --all");
    assert_eq!(
        (
            header.counts.pass,
            header.counts.fail,
            header.counts.skip,
            header.counts.total()
        ),
        (1, 1, 1, 3)
    );
    let stored = frob_evidence::summary::find(&ws.store, &head);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].digest, header.digest);
    let all = frob_tests::summary_verb::write_run_summary(&ws, &one_run(), true).expect("all");
    assert!(!all.partial);
}

// frob:ticket 01MB72PN09T5CBW3687M48MYX4
// frob:tests crates/frob-tests/src/summary_verb.rs::write_run_summary
#[test]
fn a_run_summary_is_refused_when_a_tracked_file_differs_from_head() {
    let (dir, ws, head) = clean_workspace();
    crate::common::write(dir.path(), "a.txt", "changed\n");
    let err = frob_tests::summary_verb::write_run_summary(&ws, &one_run(), true)
        .expect_err("dirty tree refused");
    assert!(err.contains("tracked files differ from HEAD"), "{err}");
    assert!(frob_evidence::summary::find(&ws.store, &head).is_empty());
}
