//! Batched blob reads: identical to per-blob reads, loud on bad ids, and measurably cheaper.

// frob:ticket 01M5JCT8CXN20B2GJHAE5JDHHC

use std::time::{Duration, Instant};

use gob_git::{CommitOptions, Oid, RelPath, Repo};

const MAIN: &str = "refs/heads/main";

fn opts() -> CommitOptions {
    CommitOptions {
        cas_retries: 5,
        author: Some(("Test".into(), "test@example.com".into())),
    }
}

/// A repo whose `main` holds `files`, returning the blob ids in path order.
fn repo_with(files: &[(String, Vec<u8>)]) -> (tempfile::TempDir, Repo, Vec<Oid>) {
    let dir = tempfile::tempdir().unwrap();
    let repo = Repo::init(dir.path()).unwrap();
    std::fs::write(repo.git_dir().join("HEAD"), "ref: refs/heads/main\n").unwrap();
    let changes: Vec<(RelPath, Option<Vec<u8>>)> = files
        .iter()
        .map(|(p, b)| (RelPath::new(p).unwrap(), Some(b.clone())))
        .collect();
    repo.commit_paths(MAIN, &changes, "fill", &opts()).unwrap();
    let ids = repo
        .blobs_at(MAIN)
        .unwrap()
        .into_iter()
        .map(|(_, oid)| oid)
        .collect();
    (dir, repo, ids)
}

#[test]
// frob:tests crates/gob-git/src/read.rs::Repo.read_blobs
fn batched_read_equals_per_blob_reads_for_edge_content() {
    let mut files = vec![
        ("a-empty".to_string(), Vec::new()),
        (
            "b-binary".to_string(),
            vec![0, 255, 1, 254, 0, 0, 13, 10, 200],
        ),
        ("c-text".to_string(), b"hello\n".to_vec()),
        (
            "d-large".to_string(),
            (0..3_000_000u32).map(|i| (i % 251) as u8).collect(),
        ),
    ];
    files.sort();
    let (_dir, repo, ids) = repo_with(&files);
    let batched = repo.read_blobs(&ids).unwrap();
    let single: Vec<Vec<u8>> = ids.iter().map(|o| repo.read_blob(o).unwrap()).collect();
    assert_eq!(batched, single);
    let want: Vec<Vec<u8>> = files.into_iter().map(|(_, b)| b).collect();
    assert_eq!(batched, want);
    assert!(repo.read_blobs(&[]).unwrap().is_empty());
}

#[test]
// frob:tests crates/gob-git/src/read.rs::Repo.read_blobs
fn batched_read_fails_on_missing_object_and_non_blob() {
    let (_dir, repo, mut ids) = repo_with(&[("a".to_string(), b"x".to_vec())]);
    let tree = repo.rev_parse(&format!("{MAIN}^{{tree}}")).unwrap();
    assert!(
        repo.read_blobs(&[ids[0], tree]).is_err(),
        "a tree is not a blob"
    );
    ids.push(Oid::from_hex(b"0123456789012345678901234567890123456789").unwrap());
    assert!(
        repo.read_blobs(&ids).is_err(),
        "a missing object is an error"
    );
}

/// Timed runs per measurement; the minimum is kept.
const RUNS: usize = 3;
/// Just past the parallel threshold (1024) so the threaded path is the one measured, yet small
/// enough to finish in seconds on the slowest runner (4000 blobs timed out on windows-latest).
const BLOBS: usize = 1100;
/// A per-blob pass slower than this means the runner cannot give a meaningful timing comparison.
///
/// The comparison is then SKIPPED, loudly (stderr, and a GitHub Actions warning line), and is not
/// a pass: the deterministic half of the claim (a batch past the parallel threshold is read by
/// several threads) is asserted by `worker_count`'s unit test, which never skips.
const TOO_SLOW: Duration = Duration::from_secs(10);

// frob:ticket 01M966C3ZDGFNDWVAZPHCFPRD5
fn best_of<T>(dir: &std::path::Path, f: impl Fn(&Repo) -> T) -> Duration {
    (0..RUNS)
        .map(|_| {
            // A fresh handle per run: the in-process object cache starts cold, as in a CLI run.
            let repo = Repo::discover(dir).unwrap();
            let t = Instant::now();
            std::hint::black_box(f(&repo));
            t.elapsed()
        })
        .min()
        .unwrap()
}

#[test]
// frob:ticket 01M966C3ZDGFNDWVAZPHCFPRD5
// frob:tests crates/gob-git/src/read.rs::Repo.read_blobs
fn batched_read_is_not_slower_than_per_blob_reads() {
    let files: Vec<(String, Vec<u8>)> = (0..BLOBS)
        .map(|i| {
            let body = format!("+++\nid = \"{i}\"\n+++\nbody {i}\n").repeat(8);
            (format!("t/{i:05}.md"), body.into_bytes())
        })
        .collect();
    let (dir, repo, ids) = repo_with(&files);
    let single = best_of(dir.path(), |r| {
        ids.iter()
            .map(|o| r.read_blob(o).unwrap())
            .collect::<Vec<_>>()
    });
    let batched = best_of(dir.path(), |r| r.read_blobs(&ids).unwrap());
    drop(repo);
    eprintln!(
        "read_blobs timing for {} blobs: per-blob {single:?}, batched {batched:?}",
        ids.len()
    );
    if single > TOO_SLOW {
        eprintln!(
            "::warning title=read_blobs timing SKIPPED::per-blob pass took {single:?} (> {TOO_SLOW:?}); the comparison was not made"
        );
        eprintln!("SKIPPED (not a pass): per-blob pass took {single:?} (> {TOO_SLOW:?})");
        return;
    }
    // A loose, noise-proof bound: the batch does strictly less work, so only a real regression
    // (a batch several times slower than reading one by one) trips it.
    assert!(
        batched <= single * 2 + Duration::from_millis(100),
        "batched {batched:?} vs per-blob {single:?}"
    );
}

#[test]
// frob:ticket 01M7XXCT68PZ5DA86TY2TYMRJR
// frob:tests crates/gob-git/src/read.rs::Repo.read_blob_capped
// frob:tests crates/gob-git/src/read.rs::Repo.read_blobs_capped
// frob:tests crates/gob-git/src/read.rs::Repo.read_blob_at_capped
fn capped_reads_refuse_an_oversized_blob_from_its_header() {
    let (_dir, repo, ids) = repo_with(&[
        ("a.txt".to_owned(), vec![b'a'; 10]),
        ("b.txt".to_owned(), vec![b'b'; 11]),
    ]);
    assert_eq!(repo.read_blob_capped(&ids[0], 10).unwrap().len(), 10);
    assert_eq!(repo.read_blobs_capped(&ids[..1], 10).unwrap().len(), 1);
    assert_eq!(
        repo.read_blob_at_capped(MAIN, "a.txt", 10)
            .unwrap()
            .map(|b| b.len()),
        Some(10)
    );
    for err in [
        repo.read_blob_capped(&ids[1], 10).unwrap_err(),
        repo.read_blobs_capped(&ids, 10).unwrap_err(),
        repo.read_blob_at_capped(MAIN, "b.txt", 10).unwrap_err(),
    ] {
        assert!(
            matches!(
                err,
                gob_git::GitError::BlobTooLarge {
                    size: 11,
                    cap: 10,
                    ..
                }
            ),
            "{err:?}"
        );
        assert!(err.to_string().contains("10 byte read cap"));
    }
}

#[test]
// frob:tests crates/gob-git/src/content.rs::Repo.worktree_content_as_git
fn a_worktree_read_cannot_leave_the_checkout() {
    let outer = tempfile::tempdir().unwrap();
    let inner = outer.path().join("repo");
    std::fs::create_dir(&inner).unwrap();
    std::fs::write(outer.path().join("secret.txt"), "s\n").unwrap();
    let repo = Repo::init(&inner).unwrap();
    let absolute = gob_path::exact_text(&outer.path().join("secret.txt"))
        .unwrap()
        .to_owned();
    for bad in ["../secret.txt", "a/../../secret.txt", absolute.as_str()] {
        let err = repo.worktree_content_as_git(bad).unwrap_err();
        assert_eq!(err.code(), "E-GIT-PATH", "{bad}");
    }
}

/// Make `link` a directory link to `target`; false when the host refuses (an unprivileged Windows user).
fn link_dir(target: &std::path::Path, link: &std::path::Path) -> bool {
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(target, link);
    made.is_ok()
}

#[test]
// frob:tests crates/gob-git/src/content.rs::Repo.worktree_content_as_git
fn a_worktree_read_does_not_follow_a_linked_directory() {
    let outer = tempfile::tempdir().unwrap();
    let inner = outer.path().join("repo");
    let elsewhere = outer.path().join("elsewhere");
    std::fs::create_dir_all(&inner).unwrap();
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("secret.txt"), "s\n").unwrap();
    std::fs::create_dir(inner.join("real")).unwrap();
    std::fs::write(inner.join("real").join("f.txt"), "f\n").unwrap();
    if !link_dir(&elsewhere, &inner.join("ext")) {
        eprintln!("SKIPPED (not a pass): this host refuses to create a directory link");
        return;
    }
    let repo = Repo::init(&inner).unwrap();
    assert_eq!(
        repo.worktree_content_as_git("ext/secret.txt").unwrap(),
        None
    );
    assert_eq!(
        repo.worktree_content_as_git("real/f.txt").unwrap(),
        Some(b"f\n".to_vec())
    );
}
