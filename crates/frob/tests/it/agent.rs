//! `frob agent sync|status|uninstall` through the CLI, against tmp homes (never the real `~/.claude`).
// frob:ticket 01M5BJ2EVKDA4RYRDFRVHZ1FDQ

use std::path::Path;
use std::process::Output;

use serde_json::Value;

use crate::common;

const MANIFEST: &str = r#"[agent]
items = [
    "hook:guard = hooks/guard.py",
    "support:lib = hooks/_lib.py",
    "agent:reviewer = agents/reviewer.md",
]
hooks = ["guard:PreToolUse:Bash"]
"#;

fn frob(cwd: &Path, args: &[&str]) -> Output {
    common::frob_command()
        .current_dir(cwd)
        .env_remove("FROB_LOG")
        .args(args)
        .output()
        .expect("run frob")
}

fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).expect("stdout is JSON")
}

fn code(out: &Output) -> i32 {
    out.status.code().expect("exit code")
}

fn git(cwd: &Path, args: &[&str]) {
    let s = std::process::Command::new("git")
        .args(args)
        .current_dir(cwd)
        .status()
        .expect("git");
    assert!(s.success(), "git {args:?}");
}

/// A repo with the manifest and its sources, committed on `main`.
fn repo() -> tempfile::TempDir {
    let dir = common::git_repo();
    let r = dir.path();
    std::fs::create_dir_all(r.join("hooks")).unwrap();
    std::fs::create_dir_all(r.join("agents")).unwrap();
    std::fs::write(r.join("frob.toml"), MANIFEST).unwrap();
    std::fs::write(
        r.join("hooks/guard.py"),
        "#!/usr/bin/env python3\nprint(1)\n",
    )
    .unwrap();
    std::fs::write(r.join("hooks/_lib.py"), "X = 1\n").unwrap();
    std::fs::write(
        r.join("agents/reviewer.md"),
        "---\nname: reviewer\n---\nReview.\n",
    )
    .unwrap();
    git(r, &["add", "-A"]);
    git(r, &["commit", "-qm", "init"]);
    dir
}

fn sync(repo: &Path, home: &Path, extra: &[&str]) -> Output {
    let home_arg = gob_path::Shown::with_home(home, None);
    let mut args = vec![
        "agent",
        "sync",
        "--agent",
        "claude",
        "--home",
        home_arg.as_str(),
    ];
    args.extend_from_slice(extra);
    frob(repo, &args)
}

fn settings(home: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(home.join("settings.json")).unwrap()).unwrap()
}

/// A repo and an empty home after one successful `agent sync` into it.
fn synced() -> (tempfile::TempDir, tempfile::TempDir) {
    let repo = repo();
    let home = tempfile::tempdir().unwrap();
    let out = sync(repo.path(), home.path(), &[]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));
    (repo, home)
}

/// The bytes of every managed file under `h`.
fn snapshot(h: &Path) -> [Vec<u8>; 5] {
    [
        "hooks/guard.py",
        "hooks/_lib.py",
        "agents/reviewer.md",
        "settings.json",
        ".frob-agent.json",
    ]
    .map(|f| std::fs::read(h.join(f)).unwrap())
}

// frob:tests crates/frob/src/agent_cmd.rs::AgentSync
#[test]
fn sync_into_empty_home_writes_the_managed_files() {
    let (_repo, home) = synced();
    let h = home.path();
    let guard = std::fs::read_to_string(h.join("hooks/guard.py")).unwrap();
    assert!(guard.starts_with("#!/usr/bin/env python3\n# frob-managed: do not edit"));
    assert!(
        std::fs::read_to_string(h.join("agents/reviewer.md"))
            .unwrap()
            .starts_with("---\nname: reviewer\n---\n<!-- frob-managed")
    );
    let cmd = settings(h)["hooks"]["PreToolUse"][0]["hooks"][0]["command"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(cmd.starts_with("python3 ") && cmd.ends_with("# frob-owned:guard"));
}

// frob:tests crates/frob/src/agent_cmd.rs::AgentSync
#[test]
fn a_second_sync_is_idempotent_and_byte_identical() {
    let (repo, home) = synced();
    let before = snapshot(home.path());
    let again = sync(repo.path(), home.path(), &[]);
    assert_eq!(code(&again), 0);
    assert_eq!(
        json(&again)["data"]["agents"][0]["written"],
        serde_json::json!([])
    );
    assert_eq!(
        before,
        snapshot(home.path()),
        "double sync is byte-identical"
    );
}

// frob:tests crates/frob/src/agent_cmd.rs::AgentSync
// frob:tests crates/frob/src/agent_cmd.rs::AgentUninstall
#[test]
fn uninstall_keeps_user_hooks_settings_and_edited_files() {
    let repo = repo();
    let home = tempfile::tempdir().unwrap();
    let h = home.path();
    std::fs::write(
        h.join("settings.json"),
        r#"{"model": "x", "hooks": {"PreToolUse": [{"matcher": "Edit", "hooks": [{"type": "command", "command": "mine.sh"}]}], "Stop": [{"hooks": [{"type": "command", "command": "bye"}]}]}}"#,
    )
    .unwrap();
    assert_eq!(code(&sync(repo.path(), h, &[])), 0);
    let s = settings(h);
    assert_eq!(
        s["hooks"]["PreToolUse"].as_array().unwrap().len(),
        2,
        "user group kept, frob group added"
    );
    assert!(
        h.join("settings.json.frob-bak").exists(),
        "backup before replacing"
    );

    std::fs::write(h.join("agents/reviewer.md"), "my own reviewer\n").unwrap();
    let un = frob(
        repo.path(),
        &[
            "agent",
            "uninstall",
            "--agent",
            "claude",
            "--home",
            gob_path::Shown::with_home(h, None).as_str(),
        ],
    );
    assert_eq!(code(&un), 0, "{}", String::from_utf8_lossy(&un.stdout));
    let s = settings(h);
    assert_eq!(s["model"], "x");
    assert_eq!(
        s["hooks"]["PreToolUse"][0]["hooks"][0]["command"],
        "mine.sh"
    );
    assert_eq!(s["hooks"]["PreToolUse"].as_array().unwrap().len(), 1);
    assert_eq!(s["hooks"]["Stop"][0]["hooks"][0]["command"], "bye");
    assert!(!h.join("hooks/guard.py").exists());
    assert_eq!(
        std::fs::read_to_string(h.join("agents/reviewer.md")).unwrap(),
        "my own reviewer\n"
    );
}

// frob:tests crates/frob/src/agent_cmd.rs::AgentStatus
#[test]
fn status_exits_one_on_drift_and_zero_when_clean() {
    let repo = repo();
    let home = tempfile::tempdir().unwrap();
    let h = home.path();
    let st = |h: &Path| {
        frob(
            repo.path(),
            &[
                "agent",
                "status",
                "--agent",
                "claude",
                "--home",
                gob_path::Shown::with_home(h, None).as_str(),
            ],
        )
    };
    assert_eq!(code(&st(h)), 1, "an empty home has drifted");
    assert_eq!(code(&sync(repo.path(), h, &[])), 0);
    assert_eq!(code(&st(h)), 0);
    std::fs::write(h.join("hooks/_lib.py"), "tampered\n").unwrap();
    let out = st(h);
    assert_eq!(code(&out), 1);
    assert_eq!(
        json(&out)["data"]["agents"][0]["files"][1]["state"],
        "differs"
    );
}

// frob:tests crates/frob/src/agent_cmd.rs::AgentSync
#[test]
fn stale_worktree_source_is_refused_unless_allowed() {
    let repo = repo();
    let r = repo.path();
    git(r, &["checkout", "-qb", "feat"]);
    git(r, &["checkout", "-q", "main"]);
    std::fs::write(r.join("hooks/_lib.py"), "X = 2\n").unwrap();
    git(r, &["commit", "-qam", "newer"]);
    git(r, &["checkout", "-q", "feat"]);
    let home = tempfile::tempdir().unwrap();
    let out = sync(r, home.path(), &[]);
    assert_eq!(code(&out), 3, "{}", String::from_utf8_lossy(&out.stdout));
    assert!(String::from_utf8_lossy(&out.stdout).contains("E-AGENT-STALE"));
    assert!(!home.path().join("hooks/_lib.py").exists());
    assert_eq!(code(&sync(r, home.path(), &["--allow-stale"])), 0);
}

// frob:tests crates/frob/src/agent_cmd.rs::AgentSync
#[test]
fn unknown_agent_is_a_usage_error() {
    let repo = repo();
    let r = repo.path();
    let bad = frob(r, &["agent", "status", "--agent", "nope"]);
    assert_ne!(code(&bad), 0);
}

// frob:tests crates/frob/src/agent_cmd.rs::targets
#[test]
fn home_with_agent_all_is_a_usage_error() {
    let repo = repo();
    let out = frob(
        repo.path(),
        &[
            "agent",
            "status",
            "--agent",
            "all",
            "--home",
            "/nonexistent",
        ],
    );
    assert_eq!(code(&out), 2);
}

// frob:ticket 01M9NHZQ91B173NMADGEC3G3HT
// frob:tests crates/frob/src/agent/mod.rs::Manifest.parse
#[test]
fn an_item_name_that_escapes_the_home_is_refused_and_nothing_is_written() {
    for name in ["..\\\\x", "../x", "..", ".hidden", "a\\\\b"] {
        let repo = repo();
        let r = repo.path();
        let manifest = format!("[agent]\nitems = [\"instruction:{name} = agents/reviewer.md\"]\n");
        std::fs::write(r.join("frob.toml"), manifest).unwrap();
        git(r, &["commit", "-qam", "evil"]);
        let outer = tempfile::tempdir().unwrap();
        let home = outer.path().join("inner");
        std::fs::create_dir_all(&home).unwrap();
        let out = sync(r, &home, &[]);
        assert_ne!(
            code(&out),
            0,
            "{name}: {}",
            String::from_utf8_lossy(&out.stdout)
        );
        assert!(!outer.path().join("x.md").exists(), "{name}");
        assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0, "{name}");
    }
}
