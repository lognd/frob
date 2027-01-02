//! The history substrate reads the same cold and warm, and stays fast on a 100k-commit history
//! (ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM).

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use gob_git::{HistoryOpts, HistoryWindow, LogMemo, Repo, parse_log, transactions};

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

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history.rs::history_window
#[test]
fn a_100k_commit_history_is_windowed_cold_in_under_two_seconds() {
    let Some((dir, repo)) = synthetic_repo(100_000) else {
        return;
    };
    let opts = HistoryOpts::default();
    let t = Instant::now();
    let got = repo
        .history_window(dir.path(), None, &opts, &unit)
        .expect("window");
    let took = t.elapsed();
    let HistoryWindow::Resolved { transactions, .. } = got else {
        panic!("{got:?}")
    };
    assert_eq!(transactions.len(), opts.window);
    assert!(took < Duration::from_secs(2), "cold window took {took:?}");
}

/// The `git log --name-status` text of `n` one-file commits, in [`gob_git::LOG_FORMAT`].
fn synthetic_log(n: usize) -> String {
    let mut text = String::new();
    for i in 0..n {
        writeln!(
            text,
            "\u{1}{i:040x}\ta@x\tfeat: change {i}\nM\tcrates/c{}/f.rs\nM\tcrates/c{}/g.rs",
            i % 50,
            (i + 1) % 50
        )
        .expect("writing to a String cannot fail");
    }
    text
}

// frob:ticket 01MB9EG6RZ4EX5PJ9XGXQ99DKM
// frob:tests crates/gob-git/src/history.rs::transactions
#[test]
fn parsing_and_grouping_100k_commits_takes_under_two_seconds() {
    let text = synthetic_log(100_000);
    let opts = HistoryOpts {
        window: 100_000,
        ..HistoryOpts::default()
    };
    let t = Instant::now();
    let commits = parse_log(&text);
    let txs = transactions(&commits, &opts, &unit);
    let took = t.elapsed();
    assert_eq!(txs.len(), 100_000);
    // An unoptimised build is about ten times slower than the release one the 2 s bound is stated for.
    let budget = Duration::from_secs(if cfg!(debug_assertions) { 20 } else { 2 });
    assert!(took < budget, "mining took {took:?}");
}
