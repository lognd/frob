//! One walk answers "which tips are not on the base" for a long history (ticket 01M9Q0TS5V9HJX1KY3CSDHQA04).

use std::fmt::Write as _;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use gob_git::{Oid, Repo};

/// A linear `n`-commit history on `refs/heads/main` made with `git fast-import`; `None` when git is absent.
fn long_history(n: usize) -> Option<(tempfile::TempDir, Repo)> {
    let dir = tempfile::tempdir().ok()?;
    Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(dir.path())
        .status()
        .ok()?
        .success()
        .then_some(())?;
    let mut script = String::new();
    for i in 1..=n {
        let _ = write!(
            script,
            "commit refs/heads/main\nmark :{i}\ncommitter T <t@example.com> {} +0000\ndata 2\nc\n",
            1_600_000_000 + i
        );
        if i > 1 {
            let _ = writeln!(script, "from :{}", i - 1);
        }
        script.push('\n');
    }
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

// frob:ticket 01M9Q0TS5V9HJX1KY3CSDHQA04
// frob:tests crates/gob-git/src/read.rs::Repo.tips_not_reachable_from
#[test]
fn tips_not_reachable_from_answers_a_long_history_in_one_bounded_walk() {
    let Some((_d, repo)) = long_history(6000) else {
        return;
    };
    let rev = |s: &str| repo.rev_parse(s).expect("rev");
    let head = rev("main");
    // Every 3rd commit of the history is a tip (2000 of them); the base is one behind head.
    let tips: Vec<Oid> = (0..6000)
        .step_by(3)
        .map(|k| rev(&format!("main~{k}")))
        .collect();
    let base = rev("main~1");
    let started = Instant::now();
    let behind = repo.tips_not_reachable_from(&tips, base).expect("walk");
    let took = started.elapsed();
    assert_eq!(behind.len(), 1, "only head is off the base: {behind:?}");
    assert!(behind.contains(&head));
    // The per-tip merge_base loop this replaced is far over this on the same history.
    assert!(took < Duration::from_secs(3), "took {took:?}");
}
