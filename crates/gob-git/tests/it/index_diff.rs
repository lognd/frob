//! `diff_names(Head, Index)` agrees with what is staged, including symlink entries.

// frob:ticket 01M90H0CCZGR9328P74GJZ95SH

use std::path::Path;
use std::process::Command;

use gob_git::{ChangeKind, ChangedPath, Repo, TreeRef};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=T", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// Stage a symlink entry pointing at `target`, without touching the disk (any host).
fn stage_link(dir: &Path, name: &str, target: &str) {
    let blob = {
        let f = dir.join(".link-target");
        std::fs::write(&f, target).unwrap();
        let id = git(dir, &["hash-object", "-w", ".link-target"]);
        std::fs::remove_file(f).unwrap();
        id
    };
    git(
        dir,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("120000,{blob},{name}"),
        ],
    );
}

fn staged(dir: &Path) -> Vec<ChangedPath> {
    Repo::discover(dir)
        .unwrap()
        .diff_names(&TreeRef::Head, &TreeRef::Index)
        .unwrap()
}

#[test]
// frob:tests crates/gob-git/src/status.rs::Repo.diff_names
fn a_committed_symlink_is_not_reported_as_staged() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    git(dir, &["init", "-q", "-b", "main"]);
    std::fs::write(dir.join("a.txt"), "a\n").unwrap();
    git(dir, &["add", "a.txt"]);
    stage_link(dir, "link", "a.txt");
    git(dir, &["commit", "-q", "-m", "base"]);
    assert_eq!(staged(dir), Vec::<ChangedPath>::new());
    stage_link(dir, "link", "elsewhere.txt");
    assert_eq!(
        staged(dir),
        vec![ChangedPath {
            path: "link".to_owned(),
            kind: ChangeKind::Modified
        }]
    );
}
