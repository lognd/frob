//! One walk answers "which tips are not on the base" for a long history (ticket 01M9Q0TS5V9HJX1KY3CSDHQA04).

use std::fmt::Write as _;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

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
        write!(
            script,
            "commit refs/heads/main\nmark :{i}\ncommitter T <t@example.com> {} +0000\ndata 2\nc\n",
            1_600_000_000 + i
        )
        .expect("writing to a String cannot fail");
        if i > 1 {
            writeln!(script, "from :{}", i - 1).expect("writing to a String cannot fail");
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

/// Every 3rd commit of an `n`-commit history as a tip, the base one behind head, and head.
fn tips_base_head(repo: &Repo, n: usize) -> (Vec<Oid>, Oid, Oid) {
    let rev = |s: &str| repo.rev_parse(s).expect("rev");
    let tips = (0..n)
        .step_by(3)
        .map(|k| rev(&format!("main~{k}")))
        .collect();
    (tips, rev("main~1"), rev("main"))
}

// frob:ticket 01M9QAE6MXGGE00MZFTS4KPWVP
// frob:tests crates/gob-git/src/read.rs::Repo.tips_not_reachable_from
#[test]
fn tips_not_reachable_from_names_only_the_tip_off_the_base() {
    let Some((_d, repo)) = long_history(600) else {
        return;
    };
    let (tips, base, head) = tips_base_head(&repo, 600);
    let behind = repo.tips_not_reachable_from(&tips, base).expect("walk");
    assert_eq!(behind.len(), 1, "only head is off the base: {behind:?}");
    assert!(behind.contains(&head));
}

// frob:ticket 01M9QAE6MXGGE00MZFTS4KPWVP
// frob:tests crates/gob-git/src/read.rs::Repo.tips_not_reachable_from
#[test]
fn tips_not_reachable_from_finishes_a_long_history_in_one_walk() {
    // A per-tip merge_base loop over 2000 tips of a 6000-commit history takes minutes; one walk takes
    // well under a second, so the generous bound is not a flaky margin.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let Some((_d, repo)) = long_history(6000) else {
            tx.send(None).ok();
            return;
        };
        let (tips, base, _) = tips_base_head(&repo, 6000);
        let behind = repo.tips_not_reachable_from(&tips, base).expect("walk");
        tx.send(Some(behind.len())).ok();
    });
    let behind = rx
        .recv_timeout(Duration::from_secs(60))
        .expect("the walk finished within the generous bound");
    assert!(matches!(behind, None | Some(1)), "{behind:?}");
}
