//! The history substrate reads the same cold and warm, and stays fast on a 100k-commit history
//! (ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM).

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write;
use std::process::{Command, Stdio};

use gob_git::{
    CODE_CORRUPT, CODE_REBUILT, CODE_WRITE, CacheSource, HistoryCache, HistoryOpts, HistoryWindow,
    LogMemo, Repo, parse_log, transactions,
};

fn unit(p: &str) -> Option<String> {
    let rest = p.strip_prefix("crates/")?;
    rest.split_once('/').map(|(n, _)| n.to_owned())
}

/// One `git fast-import` commit `i`, changing a file in crate `i % 50` and one in crate `(i + 1) % 50`.
fn fast_import_commit(script: &mut String, i: usize) {
    let (a, b) = (i % 50, (i + 1) % 50);
    write!(
        script,
        "commit refs/heads/main\nmark :{i}\ncommitter T <t@example.com> {t} +0000\ndata {n}\nfeat: change {i}\n",
        t = 1_600_000_000 + i,
        n = format!("feat: change {i}\n").len(),
    )
    .expect("writing to a String cannot fail");
    if i > 1 {
        writeln!(script, "from :{}", i - 1).expect("writing to a String cannot fail");
    }
    for c in [a, b] {
        write!(
            script,
            "M 100644 inline crates/c{c}/f.rs\ndata 2\n{}\n",
            i % 10
        )
        .expect("writing to a String cannot fail");
    }
    script.push('\n');
}

/// A linear `n`-commit history on `main`; `None` when git is absent.
fn synthetic_repo(n: usize) -> Option<(tempfile::TempDir, Repo)> {
    let dir = tempfile::tempdir().ok()?;
    Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(dir.path())
        .status()
        .ok()?
        .success()
        .then_some(())?;
    let mut script = String::new();
    (1..=n).for_each(|i| fast_import_commit(&mut script, i));
    let mut child = Command::new("git")
        .args(["fast-import", "--quiet"])
        .current_dir(dir.path())
        .stdin(Stdio::piped())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(script.as_bytes()).ok()?;
    child.wait().ok()?.success().then_some(())?;
    let repo = Repo::discover(dir.path()).ok()?;
    Some((dir, repo))
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history.rs::history_window_memo
#[test]
fn a_cold_and_a_warm_memoized_window_are_identical() {
    let Some((dir, repo)) = synthetic_repo(300) else {
        return;
    };
    let held: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    let (load, store) = (
        |k: &str| held.borrow().get(k).cloned(),
        |k: &str, v: &str| {
            held.borrow_mut().insert(k.to_owned(), v.to_owned());
        },
    );
    let memo = LogMemo {
        load: &load,
        store: &store,
    };
    let opts = HistoryOpts::default();
    let plain = repo
        .history_window(dir.path(), None, &opts, &unit)
        .expect("plain");
    let cold = repo
        .history_window_memo(dir.path(), None, &opts, &unit, Some(memo))
        .expect("cold");
    let warm = repo
        .history_window_memo(dir.path(), None, &opts, &unit, Some(memo))
        .expect("warm");
    assert_eq!(held.borrow().len(), 1, "the cold read stored its log");
    assert_eq!(cold, warm);
    assert_eq!(plain, cold);
    assert!(matches!(warm, HistoryWindow::Resolved { .. }));
}

/// The cold window of a 100k-commit history and the raw log text it read; `None` when git is absent.
// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
fn cold_100k_window(opts: &HistoryOpts) -> Option<(HistoryWindow, String)> {
    let (dir, repo) = synthetic_repo(100_000)?;
    let held: RefCell<String> = RefCell::new(String::new());
    let (load, store) = (
        |_: &str| None,
        |_: &str, v: &str| {
            v.clone_into(&mut held.borrow_mut());
        },
    );
    let memo = LogMemo {
        load: &load,
        store: &store,
    };
    let got = repo
        .history_window_memo(dir.path(), None, opts, &unit, Some(memo))
        .expect("window");
    let log = held.borrow().clone();
    Some((got, log))
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history.rs::history_window
#[test]
fn a_100k_commit_history_is_windowed_cold_to_the_window_size() {
    let opts = HistoryOpts::default();
    let Some((got, _)) = cold_100k_window(&opts) else {
        return;
    };
    let HistoryWindow::Resolved { transactions, .. } = got else {
        panic!("{got:?}")
    };
    assert_eq!(transactions.len(), opts.window);
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history.rs::history_window
#[test]
fn a_cold_window_of_a_100k_commit_history_reads_only_the_window_not_all_of_it() {
    let opts = HistoryOpts::default();
    let Some((_, log)) = cold_100k_window(&opts) else {
        return;
    };
    let read = parse_log(&log).len();
    assert!(
        read <= opts.window * 4 && read < 100_000,
        "the cold read walked {read} commits"
    );
}

/// The `git log --name-status` text of `n` one-file commits, in [`gob_git::LOG_FORMAT`].
fn synthetic_log(n: usize) -> String {
    let mut text = String::new();
    for i in 0..n {
        writeln!(
            text,
            "\u{1}{i:040x}\ta@x\t{i}\t\tfeat: change {i}\nM\tcrates/c{}/f.rs\nM\tcrates/c{}/g.rs",
            i % 50,
            (i + 1) % 50
        )
        .expect("writing to a String cannot fail");
    }
    text
}

/// The window options that take all of a 100k-commit log.
fn all_100k() -> HistoryOpts {
    HistoryOpts {
        window: 100_000,
        ..HistoryOpts::default()
    }
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history.rs::parse_log
#[test]
fn parsing_a_100k_commit_log_yields_every_commit() {
    assert_eq!(parse_log(&synthetic_log(100_000)).len(), 100_000);
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history.rs::transactions
#[test]
fn grouping_100k_commits_yields_one_transaction_each() {
    let commits = parse_log(&synthetic_log(100_000));
    let txs = transactions(&commits, &all_100k(), &unit);
    assert_eq!(txs.len(), 100_000);
}

fn git_in(dir: &std::path::Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .stdout(Stdio::null())
        .status()
        .expect("git")
        .success();
    assert!(ok, "git {args:?}");
}

fn commit_file(dir: &std::path::Path, file: &str, msg: &str) {
    let p = dir.join(file);
    std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    std::fs::write(&p, format!("{msg}\n")).expect("write");
    git_in(dir, &["add", "-A"]);
    git_in(dir, &["commit", "-q", "-m", msg]);
}

fn cached(repo: &Repo, dir: &std::path::Path, cache: &std::path::Path) -> gob_git::CachedWindow {
    let hc = HistoryCache {
        dir: cache,
        unit_digest: "test",
    };
    repo.history_window_cached(dir, None, &HistoryOpts::default(), &unit, &hc)
        .expect("cached")
}

fn plain(repo: &Repo, dir: &std::path::Path) -> HistoryWindow {
    repo.history_window(dir, None, &HistoryOpts::default(), &unit)
        .expect("plain")
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
fn cache_file(cache: &std::path::Path) -> std::path::PathBuf {
    let mut files: Vec<_> = gob_fs::dir_entries(cache)
        .expect("cache dir")
        .into_iter()
        .map(|e| e.path())
        .collect();
    assert_eq!(files.len(), 1, "{files:?}");
    files.remove(0)
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history_cache.rs::history_window_cached
#[test]
fn a_cold_then_warm_cached_window_equals_the_uncached_one() {
    let Some((dir, repo)) = synthetic_repo(300) else {
        return;
    };
    let cache = tempfile::tempdir().expect("cache");
    let cold = cached(&repo, dir.path(), cache.path());
    let warm = cached(&repo, dir.path(), cache.path());
    assert_eq!(
        (cold.source, warm.source),
        (CacheSource::Cold, CacheSource::Warm)
    );
    assert!(cold.notes.is_empty() && warm.notes.is_empty());
    assert_eq!(cold.window, plain(&repo, dir.path()));
    assert_eq!(warm.window, cold.window);
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history_cache.rs::history_window_cached
#[test]
fn new_commits_extend_the_cache_and_equal_a_cold_read() {
    let Some((dir, repo)) = synthetic_repo(300) else {
        return;
    };
    let cache = tempfile::tempdir().expect("cache");
    cached(&repo, dir.path(), cache.path());
    commit_file(dir.path(), "crates/c1/new.rs", "feat: one");
    commit_file(dir.path(), "crates/brandnew/new.rs", "fix: two");
    let inc = cached(&repo, dir.path(), cache.path());
    assert_eq!(inc.source, CacheSource::Incremental, "{:?}", inc.notes);
    assert_eq!(inc.window, plain(&repo, dir.path()));
    let warm = cached(&repo, dir.path(), cache.path());
    assert_eq!(warm.source, CacheSource::Warm);
    assert_eq!(warm.window, inc.window);
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history_cache.rs::history_window_cached
#[test]
fn a_full_window_keeps_extending_exactly_as_the_walk_bound_slides() {
    let Some((dir, repo)) = synthetic_repo(60) else {
        return;
    };
    let opts = HistoryOpts {
        window: 5,
        ..HistoryOpts::default()
    };
    let cache = tempfile::tempdir().expect("cache");
    let hc = HistoryCache {
        dir: cache.path(),
        unit_digest: "t",
    };
    let run = || {
        repo.history_window_cached(dir.path(), None, &opts, &unit, &hc)
            .expect("cached")
    };
    run();
    for i in 0..30 {
        commit_file(
            dir.path(),
            &format!("crates/c{}/x.rs", i % 7),
            &format!("feat: n{i}"),
        );
        let got = run();
        let want = repo
            .history_window(dir.path(), None, &opts, &unit)
            .expect("plain");
        assert_eq!(
            got.window, want,
            "step {i}: {:?} {:?}",
            got.source, got.notes
        );
    }
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history_cache.rs::load
#[test]
fn a_corrupt_cache_is_reported_rebuilt_and_never_changes_the_result() {
    let Some((dir, repo)) = synthetic_repo(50) else {
        return;
    };
    let cache = tempfile::tempdir().expect("cache");
    let first = cached(&repo, dir.path(), cache.path());
    let file = cache_file(cache.path());
    let mut bytes = std::fs::read(&file).expect("read");
    let mid = bytes.len() / 2;
    bytes[mid] ^= 0xff;
    std::fs::write(&file, &bytes).expect("corrupt");
    let again = cached(&repo, dir.path(), cache.path());
    assert_eq!(again.source, CacheSource::Cold);
    assert_eq!(again.notes.len(), 1, "{:?}", again.notes);
    assert_eq!(again.notes[0].code, CODE_CORRUPT);
    assert_eq!(again.window, first.window);
    let healed = cached(&repo, dir.path(), cache.path());
    assert_eq!((healed.source, healed.notes.len()), (CacheSource::Warm, 0));
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history_cache.rs::history_window_cached
#[test]
fn a_cache_from_an_unrelated_anchor_is_rebuilt_with_a_note() {
    let Some((dir, repo)) = synthetic_repo(50) else {
        return;
    };
    let cache = tempfile::tempdir().expect("cache");
    git_in(dir.path(), &["checkout", "-q", "-b", "side", "main~10"]);
    commit_file(dir.path(), "crates/c2/z.rs", "feat: other");
    cached(&repo, dir.path(), cache.path());
    git_in(dir.path(), &["checkout", "-q", "main"]);
    let got = cached(&repo, dir.path(), cache.path());
    assert_eq!(got.source, CacheSource::Cold);
    assert_eq!(
        got.notes.iter().map(|n| n.code).collect::<Vec<_>>(),
        [CODE_REBUILT]
    );
    assert_eq!(got.window, plain(&repo, dir.path()));
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history_cache.rs::extend
#[test]
fn a_rename_a_shared_ticket_and_a_merge_each_force_a_noted_rebuild() {
    let Some((dir, repo)) = synthetic_repo(40) else {
        return;
    };
    let d = dir.path();
    let cache = tempfile::tempdir().expect("cache");
    let t = "01MB9EG6RZ4EX5PJ9XGXQ99DKM";
    commit_file(d, "crates/c1/t.rs", &format!("feat: a ({t})"));
    cached(&repo, d, cache.path());
    commit_file(d, "crates/c2/t.rs", &format!("feat: b ({t})"));
    let shared = cached(&repo, d, cache.path());
    assert_eq!(
        (shared.source, shared.notes[0].code),
        (CacheSource::Cold, CODE_REBUILT)
    );
    assert_eq!(shared.window, plain(&repo, d));
    std::fs::create_dir_all(d.join("crates/c9")).expect("mkdir");
    git_in(d, &["mv", "crates/c1/t.rs", "crates/c9/t.rs"]);
    git_in(d, &["commit", "-q", "-m", "move"]);
    let moved = cached(&repo, d, cache.path());
    assert_eq!(
        (moved.source, moved.notes[0].code),
        (CacheSource::Cold, CODE_REBUILT)
    );
    assert_eq!(moved.window, plain(&repo, d));
    git_in(d, &["checkout", "-q", "-b", "topic"]);
    commit_file(d, "crates/c3/t.rs", "feat: side");
    git_in(d, &["checkout", "-q", "main"]);
    commit_file(d, "crates/c4/t.rs", "feat: main");
    git_in(d, &["merge", "-q", "--no-ff", "-m", "merge topic", "topic"]);
    let merged = cached(&repo, d, cache.path());
    assert_eq!(
        (merged.source, merged.notes[0].code),
        (CacheSource::Cold, CODE_REBUILT)
    );
    assert_eq!(merged.window, plain(&repo, d));
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history_cache.rs::store
#[test]
fn an_unwritable_cache_is_a_warning_and_the_window_is_still_right() {
    let Some((dir, repo)) = synthetic_repo(20) else {
        return;
    };
    let holder = tempfile::tempdir().expect("holder");
    let blocked = holder.path().join("file");
    std::fs::write(&blocked, "x").expect("file");
    let got = cached(&repo, dir.path(), &blocked.join("history"));
    assert_eq!(
        got.notes.iter().map(|n| n.code).collect::<Vec<_>>(),
        [CODE_WRITE]
    );
    assert_eq!(got.window, plain(&repo, dir.path()));
}

/// Write `body` to each of `files` and commit them with `msg`.
fn commit_bodies(d: &std::path::Path, files: &[&str], body: &str, msg: &str) {
    for f in files {
        let p = d.join(f);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(&p, format!("{body}\n")).expect("write");
    }
    git_in(d, &["add", "-A"]);
    git_in(d, &["commit", "-q", "-m", msg]);
}

fn kept(repo: &Repo, d: &std::path::Path) -> usize {
    match plain(repo, d) {
        HistoryWindow::Resolved { transactions, .. } => transactions.len(),
        other @ HistoryWindow::Unresolved { .. } => panic!("{other:?}"),
    }
}

fn empty_repo() -> Option<(tempfile::TempDir, Repo)> {
    let dir = tempfile::tempdir().ok()?;
    git_in(dir.path(), &["init", "-q", "-b", "main"]);
    let repo = Repo::discover(dir.path()).ok()?;
    Some((dir, repo))
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history.rs::transactions
#[test]
fn quick_commits_with_the_same_author_subject_and_paths_stay_distinct() {
    let Some((dir, repo)) = empty_repo() else {
        return;
    };
    let d = dir.path();
    for i in 0..4 {
        commit_bodies(
            d,
            &["crates/a/x.rs", "crates/b/y.rs"],
            &format!("v{i}"),
            "wip",
        );
    }
    assert_eq!(kept(&repo, d), 4);
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history.rs::transactions
#[test]
fn a_true_cherry_pick_onto_another_branch_still_counts_once() {
    let Some((dir, repo)) = empty_repo() else {
        return;
    };
    let d = dir.path();
    commit_bodies(d, &["crates/b/y.rs"], "base", "feat: base");
    git_in(d, &["checkout", "-q", "-b", "topic"]);
    commit_bodies(d, &["crates/a/x.rs"], "fix", "wip");
    git_in(d, &["checkout", "-q", "main"]);
    commit_bodies(d, &["crates/c/m.rs"], "main", "feat: main");
    git_in(d, &["cherry-pick", "topic"]);
    git_in(
        d,
        &[
            "merge",
            "-q",
            "--no-ff",
            "-s",
            "ours",
            "-m",
            "merge topic",
            "topic",
        ],
    );
    // base, main and one of the two copies of the pick; the merge touches nothing.
    assert_eq!(kept(&repo, d), 3);
}
