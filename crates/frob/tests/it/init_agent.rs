//! `frob init --agent` onboards a coding agent: the `AGENTS.md`/`CLAUDE.md` block, the allowlist, a
//! startable MCP command, no `.frob-bak` left behind, and `frob agent install` offered for the hooks
//! (slice DS10 of docs/design/shared/discoverability.md).
// frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC

use crate::common;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::Value;

/// A committed repository with an empty home directory beside it, so no real agent settings are read.
fn fixture() -> (tempfile::TempDir, tempfile::TempDir) {
    let dir = common::git_repo();
    common::commit_all(dir.path());
    (dir, tempfile::tempdir().expect("home"))
}

/// Run `frob --json <args>` in `dir` with `home` as the home directory and `path` as `PATH`.
fn frob_at(dir: &Path, home: &Path, path: &OsString, args: &[&str]) -> Output {
    common::frob_command()
        .current_dir(dir)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("PATH", path)
        .arg("--json")
        .args(args)
        .output()
        .expect("run frob")
}

/// The hermetic `PATH` with every directory holding a `frob` removed.
fn path_without_frob() -> OsString {
    let kept: Vec<PathBuf> = std::env::split_paths(&common::hermetic_path())
        .filter(|d| !d.join("frob").exists() && !d.join("frob.exe").exists())
        .collect();
    std::env::join_paths(kept).expect("join PATH")
}

/// `frob init --agent` in `dir` with no `frob` on `PATH`.
fn init_agent(dir: &Path, home: &Path) -> Output {
    let out = frob_at(dir, home, &path_without_frob(), &["init", "--agent"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    out
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn envelope(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).expect("json envelope")
}

fn settings(dir: &Path) -> Value {
    let bytes = std::fs::read(dir.join(".claude/settings.json")).expect("settings");
    serde_json::from_slice(&bytes).expect("settings json")
}

fn read(dir: &Path, file: &str) -> String {
    std::fs::read_to_string(dir.join(file)).expect("read")
}

/// Given an `AGENTS.md` with the owner's text, when `init --agent` runs, then both agent files carry the block and the text stays.
// frob:tests crates/frob/src/init.rs::Init.run
#[test]
fn init_agent_writes_the_block_into_agents_and_claude_md_keeping_user_text() {
    let (dir, home) = fixture();
    std::fs::write(dir.path().join("AGENTS.md"), "# House rules\nbe kind\n").expect("write");
    init_agent(dir.path(), home.path());
    let agents = read(dir.path(), "AGENTS.md");
    assert!(
        agents.starts_with("# House rules\nbe kind\n\n<!-- frob:agent-begin -->"),
        "{agents}"
    );
    assert!(agents.contains("`frob next --json`"), "{agents}");
    let claude = read(dir.path(), "CLAUDE.md");
    assert!(claude.starts_with("<!-- frob:agent-begin -->"), "{claude}");
    assert!(
        claude.trim_end().ends_with("<!-- frob:agent-end -->"),
        "{claude}"
    );
}

/// Given `init --agent` ran once, when it runs again, then no file changes and the run reports nothing done.
// frob:tests crates/frob/src/init.rs::Init.run
#[test]
fn init_agent_twice_changes_nothing() {
    let (dir, home) = fixture();
    init_agent(dir.path(), home.path());
    let files = ["AGENTS.md", "CLAUDE.md", ".claude/settings.json"];
    let before: Vec<String> = files.iter().map(|f| read(dir.path(), f)).collect();
    let second = envelope(&init_agent(dir.path(), home.path()));
    let after: Vec<String> = files.iter().map(|f| read(dir.path(), f)).collect();
    assert_eq!(before, after);
    assert_eq!(
        second["data"]["agent_files"][0]["changed"], false,
        "{second}"
    );
    assert_eq!(
        second["data"]["agent_settings"]["changed"], false,
        "{second}"
    );
}

/// When `init --agent` runs, then the allowlist admits `next`, `tutorial` and `explain`.
// frob:tests crates/frob/src/init.rs::Init.run
#[test]
fn init_agent_allows_next_tutorial_and_explain() {
    let (dir, home) = fixture();
    init_agent(dir.path(), home.path());
    let v = settings(dir.path());
    let allow = v["permissions"]["allow"].as_array().expect("allow");
    for rule in [
        "Bash(frob next:*)",
        "Bash(frob tutorial:*)",
        "Bash(frob explain:*)",
    ] {
        assert!(allow.iter().any(|e| e == rule), "{rule} in {allow:?}");
    }
}

/// Given no `frob` on `PATH`, when `init --agent` runs, then the MCP server command is the absolute path of this frob.
// frob:tests crates/frob/src/init.rs::Init.run
#[test]
fn init_agent_writes_an_absolute_mcp_command_when_frob_is_not_on_path() {
    let (dir, home) = fixture();
    init_agent(dir.path(), home.path());
    let command = settings(dir.path())["mcpServers"]["frob"]["command"]
        .as_str()
        .expect("command")
        .to_owned();
    assert!(Path::new(&command).is_absolute(), "{command}");
    assert!(Path::new(&command).is_file(), "{command}");
}

/// Given this frob first on `PATH`, when `init --agent` runs, then the MCP server command is bare `frob`.
// frob:tests crates/frob/src/init.rs::Init.run
#[test]
fn init_agent_writes_bare_frob_when_path_finds_this_frob() {
    let (dir, home) = fixture();
    let bin = Path::new(env!("CARGO_BIN_EXE_frob"))
        .parent()
        .expect("bin dir");
    let mut dirs = vec![bin.to_path_buf()];
    dirs.extend(std::env::split_paths(&path_without_frob()));
    let path = std::env::join_paths(dirs).expect("join PATH");
    let out = frob_at(dir.path(), home.path(), &path, &["init", "--agent"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    assert_eq!(
        settings(dir.path())["mcpServers"]["frob"]["command"],
        "frob"
    );
}

/// Given a grimble model but no `crunk.toml`, with both binaries findable, when `init --agent`
/// runs, then the grimble MCP server is registered (bare or absolute, startable) and crunk is not.
// frob:ticket 01MA5Z14BW21CHE88V079BX05T
// frob:tests crates/frob/src/init.rs::Init.run
#[test]
fn init_agent_registers_the_sibling_servers_whose_configs_exist() {
    let (dir, home) = fixture();
    std::fs::create_dir_all(dir.path().join("design")).expect("design dir");
    std::fs::write(dir.path().join("design/model.grmb"), "").expect("model");
    let bin = tempfile::tempdir().expect("bin");
    for name in ["grimble", "crunk"] {
        let fake = bin
            .path()
            .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        std::fs::copy(env!("CARGO_BIN_EXE_frob"), fake).expect("fake binary");
    }
    let mut dirs = vec![bin.path().to_path_buf()];
    dirs.extend(std::env::split_paths(&path_without_frob()));
    let path = std::env::join_paths(dirs).expect("join PATH");
    let out = frob_at(dir.path(), home.path(), &path, &["init", "--agent"]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    let servers = &settings(dir.path())["mcpServers"];
    let command = servers["grimble"]["command"].as_str().expect("grimble");
    assert_eq!(servers["grimble"]["args"], serde_json::json!(["serve"]));
    let program = Path::new(command);
    assert_eq!(
        program.file_stem().and_then(|s| s.to_str()),
        Some("grimble")
    );
    assert!(command == "grimble" || program.is_file(), "{command}");
    assert!(servers.get("crunk").is_none(), "{servers}");
}

/// Given existing project settings, when `init --agent` merges into them, then no `.frob-bak` copy is left.
// frob:tests crates/frob/src/init.rs::Init.run
#[test]
fn init_agent_leaves_no_settings_backup() {
    let (dir, home) = fixture();
    std::fs::create_dir_all(dir.path().join(".claude")).expect("mkdir");
    std::fs::write(dir.path().join(".claude/settings.json"), r#"{"model":"x"}"#).expect("write");
    init_agent(dir.path(), home.path());
    assert_eq!(settings(dir.path())["model"], "x");
    assert!(!dir.path().join(".claude/settings.json.frob-bak").exists());
}

/// Given no session hooks in the home directory, when `init --agent` runs, then its next step is `frob agent install`.
// frob:tests crates/frob/src/init.rs::Init.run
#[test]
fn init_agent_offers_agent_install_when_the_hooks_are_missing() {
    let (dir, home) = fixture();
    let v = envelope(&init_agent(dir.path(), home.path()));
    assert_eq!(
        v["next_command"]["verb"],
        serde_json::json!(["agent", "install"]),
        "{v}"
    );
}

/// Given the session hooks installed, when `init --agent` runs, then its next step is the gate.
// frob:tests crates/frob/src/init.rs::Init.run
#[test]
fn init_agent_names_the_gate_once_the_hooks_are_installed() {
    let (dir, home) = fixture();
    let path = path_without_frob();
    assert_eq!(
        frob_at(dir.path(), home.path(), &path, &["init"])
            .status
            .code(),
        Some(0)
    );
    let install = frob_at(
        dir.path(),
        home.path(),
        &path,
        &["agent", "install", "--agent", "claude"],
    );
    assert_eq!(install.status.code(), Some(0), "{}", stdout(&install));
    let v = envelope(&init_agent(dir.path(), home.path()));
    assert_eq!(
        v["next_command"]["verb"],
        serde_json::json!(["check"]),
        "{v}"
    );
}
