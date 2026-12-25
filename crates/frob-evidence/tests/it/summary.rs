//! EC8: the run-summary store: header and manifest round trip, a lost or altered blob is Unmeasured, a partial run adds to the last.

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15

use frob_evidence::Workspace;
use frob_evidence::summary::{self, Identity, Loaded, Manifest, Outcome, Source};

use crate::commit_provider::fixture;

fn ws() -> (tempfile::TempDir, Workspace) {
    let (dir, _handle, _ulid) = fixture();
    let ws = Workspace::open(dir.path(), std::sync::Arc::new(gob_time::SystemClock)).expect("ws");
    (dir, ws)
}

fn identity(commit: &str, suite: &str, partial: bool) -> Identity {
    Identity {
        commit: commit.to_owned(),
        tree: "t".repeat(40),
        suite: suite.to_owned(),
        platform: "x86_64-test".to_owned(),
        toolchain: "unknown".to_owned(),
        source: Source::Local,
        partial,
        recorded_at: "2026-12-24T00:00:00Z".to_owned(),
    }
}

fn manifest(rows: &[(&str, Outcome)]) -> Manifest {
    let mut m = Manifest::default();
    for (id, o) in rows {
        m.note(id, *o);
    }
    m
}

// frob:tests crates/frob-evidence/src/summary.rs::write
// frob:tests crates/frob-evidence/src/summary.rs::find
// frob:tests crates/frob-evidence/src/summary.rs::load
#[test]
fn a_written_summary_is_found_by_commit_and_loads_verified() {
    let (_dir, ws) = ws();
    let commit = "a".repeat(40);
    let m = manifest(&[("a", Outcome::Pass), ("b", Outcome::Fail)]);
    let header =
        summary::write(&ws.store, &identity(&commit, "nextest", false), &m).expect("write");
    assert_eq!(header.digest, m.digest());
    assert_eq!(header.counts.total(), 2);
    let found = summary::find(&ws.store, &commit);
    assert_eq!(found, vec![header.clone()]);
    assert_eq!(summary::load(&ws.store, &found[0]), Loaded::Manifest(m));
    // Silent: another commit has none.
    assert!(summary::find(&ws.store, &"b".repeat(40)).is_empty());
}

// frob:tests crates/frob-evidence/src/summary.rs::load
#[test]
fn a_missing_or_altered_blob_reads_unmeasured_never_failed() {
    let (dir, ws) = ws();
    let commit = "c".repeat(40);
    let header = summary::write(
        &ws.store,
        &identity(&commit, "nextest", false),
        &manifest(&[("a", Outcome::Pass)]),
    )
    .expect("write");
    let blob = dir
        .path()
        .join(".git/frob/artifacts")
        .join(header.uri.rsplit('/').next().expect("name"));
    std::fs::write(&blob, "pass\tother\n").expect("alter");
    assert!(matches!(
        summary::load(&ws.store, &header),
        Loaded::Unmeasured(reason) if reason.contains("digest")
    ));
    std::fs::remove_file(&blob).expect("remove");
    assert!(matches!(
        summary::load(&ws.store, &header),
        Loaded::Unmeasured(_)
    ));
}

// frob:tests crates/frob-evidence/src/summary.rs::write
#[test]
fn a_partial_run_is_added_to_the_partial_summary_of_the_same_identity_and_a_full_run_replaces() {
    let (_dir, ws) = ws();
    let commit = "d".repeat(40);
    let id = identity(&commit, "nextest", true);
    summary::write(
        &ws.store,
        &id,
        &manifest(&[("a", Outcome::Pass), ("b", Outcome::Fail)]),
    )
    .expect("one");
    let header = summary::write(
        &ws.store,
        &id,
        &manifest(&[("b", Outcome::Pass), ("c", Outcome::Pass)]),
    )
    .expect("two");
    assert_eq!(header.counts.pass, 3);
    assert_eq!(header.counts.fail, 0);
    // A different suite is a different summary; so is the whole-suite run beside the partial one.
    summary::write(
        &ws.store,
        &identity(&commit, "pytest", true),
        &manifest(&[("p", Outcome::Pass)]),
    )
    .expect("py");
    summary::write(
        &ws.store,
        &identity(&commit, "nextest", false),
        &manifest(&[("z", Outcome::Pass)]),
    )
    .expect("all");
    assert_eq!(summary::find(&ws.store, &commit).len(), 3);
}
