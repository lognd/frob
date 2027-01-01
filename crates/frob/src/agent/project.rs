//! Project-scope Claude Code settings: `<repo>/.claude/settings.json` gains the frob MCP server and a
//! permission allowlist for frob's read-only verbs.
//!
//! The server command is the one `frob init --agent` resolved: bare `frob` when `PATH` finds the
//! running frob, else its absolute path, so the harness can start it. The `.frob-bak` copy the
//! settings writer leaves beside the file is removed again: the repository's history is the backup.
//!
//! Merge-only by construction: unrelated keys are preserved, an existing `mcpServers.frob` entry is the
//! user's and is kept, allowlist entries are appended only when absent, and a file that is not valid JSON
//! (or has the wrong shape) is an error that leaves it untouched.

// frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
// frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::AgentError;
use super::claude::{load_settings, write_settings};
use super::engine::{BACKUP_SUFFIX, io};

/// Repository-relative path of the project settings file.
pub const PROJECT_SETTINGS: &str = ".claude/settings.json";

/// Name of the MCP server entry frob registers.
const SERVER: &str = "frob";

/// The `Bash(...)` permission rules for frob's read-only verbs.
pub const READ_ALLOWLIST: &[&str] = &[
    "Bash(frob ticket show:*)",
    "Bash(frob ticket list:*)",
    "Bash(frob lease list:*)",
    "Bash(frob board show:*)",
    "Bash(frob check:*)",
    "Bash(frob status:*)",
    "Bash(frob doctor:*)",
    "Bash(frob explain:*)",
    "Bash(frob config show:*)",
    "Bash(frob agent status:*)",
    "Bash(frob next:*)",
    "Bash(frob tutorial:*)",
];

fn shape(path: &Path, detail: &str) -> AgentError {
    AgentError::Shape {
        path: path.to_path_buf(),
        detail: detail.to_owned(),
    }
}

/// The object at `parent[key]`, created empty when absent; a non-object is a shape error.
fn object_at<'a>(
    path: &Path,
    parent: &'a mut Value,
    key: &str,
) -> Result<&'a mut serde_json::Map<String, Value>, AgentError> {
    let slot = parent
        .as_object_mut()
        .ok_or_else(|| shape(path, "top level is not an object"))?
        .entry(key)
        .or_insert_with(|| json!({}));
    slot.as_object_mut()
        .ok_or_else(|| shape(path, &format!("`{key}` is not an object")))
}

/// One MCP server entry: `mcpServers.<name>` started as `<program> serve`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServer {
    /// The entry name, the product (`frob`, `grimble`, `crunk`).
    pub name: String,
    /// The program to start: a bare name `PATH` finds, or an absolute path.
    pub program: String,
}

/// Merge the MCP `servers` (each started as `<program> serve`) and read allowlist into `settings`; true when anything was added.
fn merge(path: &Path, settings: &mut Value, servers: &[McpServer]) -> Result<bool, AgentError> {
    let mut changed = false;
    let entries = object_at(path, settings, "mcpServers")?;
    for server in servers {
        if !entries.contains_key(&server.name) {
            entries.insert(
                server.name.clone(),
                json!({"command": server.program, "args": ["serve"]}),
            );
            changed = true;
            tracing::info!(server = %server.name, "MCP server added to project settings");
        }
    }
    let perms = object_at(path, settings, "permissions")?;
    let allow = perms
        .entry("allow")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or_else(|| shape(path, "`permissions.allow` is not an array"))?;
    for rule in READ_ALLOWLIST {
        if !allow.iter().any(|e| e.as_str() == Some(rule)) {
            allow.push(json!(rule));
            changed = true;
            tracing::info!(rule, "allowlist entry added");
        }
    }
    Ok(changed)
}

/// The `.frob-bak` copy path beside `path`.
// frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(BACKUP_SUFFIX);
    path.with_file_name(name)
}

/// Remove the `.frob-bak` copy beside `path` unless `dry_run`; true when one was there.
// frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
fn drop_backup(path: &Path, dry_run: bool) -> Result<bool, AgentError> {
    let bak = backup_path(path);
    if !bak.is_file() {
        return Ok(false);
    }
    if !dry_run {
        gob_fs::remove_file_if_present(&bak).map_err(|e| io(&bak, e))?;
        tracing::info!(backup = %gob_path::Shown::of(&bak), "settings backup removed");
    }
    Ok(true)
}

// frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
// frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC
/// Write the frob MCP server (`program serve`) and read-verb allowlist into `<root>/.claude/settings.json`
/// and remove the `.frob-bak` copy beside it; true when anything changed (or would).
///
/// # Errors
/// [`AgentError::Json`] for a file that is not valid JSON and [`AgentError::Shape`] for one whose
/// `mcpServers`, `permissions` or `permissions.allow` has the wrong type; the file is left untouched.
pub fn configure(root: &Path, program: &str, dry_run: bool) -> Result<bool, AgentError> {
    let frob = McpServer {
        name: SERVER.to_owned(),
        program: program.to_owned(),
    };
    configure_servers(root, &[frob], dry_run)
}

/// [`configure`] with every MCP server in `servers` (frob first, then grimble and crunk when
/// `init --agent` found their configs); an existing entry of the same name is the user's and is kept.
///
/// # Errors
/// As [`configure`].
// frob:ticket 01MA5Z14BW21CHE88V079BX05T
pub fn configure_servers(
    root: &Path,
    servers: &[McpServer],
    dry_run: bool,
) -> Result<bool, AgentError> {
    let path = root.join(PROJECT_SETTINGS);
    let mut settings = load_settings(&path)?;
    let wrote = if merge(&path, &mut settings, servers)? {
        write_settings(&path, &settings, dry_run)?
    } else {
        tracing::debug!(path = %gob_path::Shown::of(&path), "project settings already configured");
        false
    };
    Ok(drop_backup(&path, dry_run)? || wrote)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(root: &Path) -> Value {
        serde_json::from_slice(&std::fs::read(root.join(PROJECT_SETTINGS)).unwrap()).unwrap()
    }

    fn write(root: &Path, text: &str) {
        std::fs::create_dir_all(root.join(".claude")).unwrap();
        std::fs::write(root.join(PROJECT_SETTINGS), text).unwrap();
    }

    fn allow(v: &Value) -> Vec<&str> {
        v["permissions"]["allow"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect()
    }

    // frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn a_missing_claude_dir_is_created_with_the_server_and_allowlist() {
        let dir = tempfile::tempdir().unwrap();
        assert!(configure(dir.path(), "frob", false).unwrap());
        let v = read(dir.path());
        assert_eq!(v["mcpServers"]["frob"]["args"], json!(["serve"]));
        assert_eq!(allow(&v), READ_ALLOWLIST);
    }

    fn three_servers() -> [McpServer; 3] {
        let server = |name: &str, program: &str| McpServer {
            name: name.to_owned(),
            program: program.to_owned(),
        };
        [
            server("frob", "frob"),
            server("grimble", "tools/grimble.exe"),
            server("crunk", "crunk"),
        ]
    }

    // frob:ticket 01MA5Z14BW21CHE88V079BX05T
    // frob:tests crates/frob/src/agent/project.rs::configure_servers
    #[test]
    fn every_server_given_is_registered_with_its_program() {
        let dir = tempfile::tempdir().unwrap();
        assert!(configure_servers(dir.path(), &three_servers(), false).unwrap());
        let v = read(dir.path());
        assert_eq!(v["mcpServers"]["grimble"]["command"], "tools/grimble.exe");
        assert_eq!(v["mcpServers"]["grimble"]["args"], json!(["serve"]));
    }

    // frob:ticket 01MA5Z14BW21CHE88V079BX05T
    // frob:tests crates/frob/src/agent/project.rs::configure_servers
    #[test]
    fn a_users_own_server_entry_is_kept_and_a_second_run_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), r#"{"mcpServers":{"crunk":{"command":"mine"}}}"#);
        assert!(configure_servers(dir.path(), &three_servers(), false).unwrap());
        assert_eq!(read(dir.path())["mcpServers"]["crunk"]["command"], "mine");
        assert!(!configure_servers(dir.path(), &three_servers(), false).unwrap());
    }

    // frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn running_twice_changes_nothing_and_duplicates_nothing() {
        let dir = tempfile::tempdir().unwrap();
        configure(dir.path(), "frob", false).unwrap();
        let first = std::fs::read(dir.path().join(PROJECT_SETTINGS)).unwrap();
        assert!(!configure(dir.path(), "frob", false).unwrap());
        assert_eq!(
            std::fs::read(dir.path().join(PROJECT_SETTINGS)).unwrap(),
            first
        );
    }

    // frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn an_existing_file_keeps_unrelated_keys_other_servers_and_allow_entries() {
        let dir = tempfile::tempdir().unwrap();
        write(
            dir.path(),
            r#"{"model":"x","mcpServers":{"other":{"command":"o"}},
                "permissions":{"deny":["Bash(rm:*)"],"allow":["Bash(ls:*)","Bash(frob board show:*)"]}}"#,
        );
        assert!(configure(dir.path(), "frob", false).unwrap());
        let v = read(dir.path());
        assert_eq!(v["model"], "x");
        assert_eq!(v["mcpServers"]["other"]["command"], "o");
        assert_eq!(v["permissions"]["deny"], json!(["Bash(rm:*)"]));
        let a = allow(&v);
        assert_eq!(a[0], "Bash(ls:*)");
        assert_eq!(
            a.iter()
                .filter(|e| **e == "Bash(frob board show:*)")
                .count(),
            1
        );
        assert_eq!(a.len(), READ_ALLOWLIST.len() + 1);
        assert!(!dir.path().join(".claude/settings.json.frob-bak").exists());
    }

    // frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn the_server_is_started_by_the_program_given() {
        let dir = tempfile::tempdir().unwrap();
        configure(dir.path(), "tools/frob.exe", false).unwrap();
        assert_eq!(
            read(dir.path())["mcpServers"]["frob"]["command"],
            "tools/frob.exe"
        );
    }

    // frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn a_leftover_backup_is_removed_even_when_the_settings_are_current() {
        let dir = tempfile::tempdir().unwrap();
        configure(dir.path(), "frob", false).unwrap();
        let bak = dir.path().join(".claude/settings.json.frob-bak");
        std::fs::write(&bak, "{}").unwrap();
        assert!(configure(dir.path(), "frob", false).unwrap());
        assert!(!bak.exists());
        assert!(!configure(dir.path(), "frob", false).unwrap());
    }

    // frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn the_allowlist_admits_next_tutorial_and_explain() {
        let dir = tempfile::tempdir().unwrap();
        configure(dir.path(), "frob", false).unwrap();
        let v = read(dir.path());
        for rule in [
            "Bash(frob next:*)",
            "Bash(frob tutorial:*)",
            "Bash(frob explain:*)",
        ] {
            assert!(allow(&v).contains(&rule), "{rule}");
        }
    }

    // frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn a_users_own_frob_server_entry_is_never_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        write(
            dir.path(),
            r#"{"mcpServers":{"frob":{"command":"/opt/frob"}}}"#,
        );
        configure(dir.path(), "frob", false).unwrap();
        assert_eq!(
            read(dir.path())["mcpServers"]["frob"]["command"],
            "/opt/frob"
        );
    }

    // frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn malformed_json_is_an_error_and_the_file_is_untouched() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "{ not json");
        let e = configure(dir.path(), "frob", false).unwrap_err();
        assert!(matches!(e, AgentError::Json { .. }), "{e}");
        assert_eq!(
            std::fs::read_to_string(dir.path().join(PROJECT_SETTINGS)).unwrap(),
            "{ not json"
        );
    }

    // frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn a_wrongly_shaped_file_is_a_shape_error_and_untouched() {
        for bad in [
            "[]",
            r#"{"mcpServers":[]}"#,
            r#"{"permissions":"x"}"#,
            r#"{"permissions":{"allow":{}}}"#,
        ] {
            let dir = tempfile::tempdir().unwrap();
            write(dir.path(), bad);
            let e = configure(dir.path(), "frob", false).unwrap_err();
            assert!(matches!(e, AgentError::Shape { .. }), "{bad}: {e}");
            assert_eq!(
                std::fs::read_to_string(dir.path().join(PROJECT_SETTINGS)).unwrap(),
                bad
            );
        }
    }

    // frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn a_dry_run_reports_the_change_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        assert!(configure(dir.path(), "frob", true).unwrap());
        assert!(!dir.path().join(PROJECT_SETTINGS).exists());
    }

    // frob:ticket 01M4CTV1F6JTX89DKB1QKDYH7A
    // frob:tests crates/frob/src/agent/project.rs::configure
    #[test]
    fn an_empty_file_counts_as_an_empty_object() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "  \n");
        assert!(configure(dir.path(), "frob", false).unwrap());
        assert_eq!(allow(&read(dir.path())), READ_ALLOWLIST);
    }
}

#[cfg(test)]
mod split_helper_tests {
    use super::*;

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/agent/project.rs::backup_path
    #[test]
    fn the_backup_sits_beside_the_file_with_the_suffix() {
        let bak = backup_path(Path::new("dir/settings.json"));
        assert_eq!(bak.parent(), Some(Path::new("dir")));
        let mut expected = std::ffi::OsString::from("settings.json");
        expected.push(BACKUP_SUFFIX);
        assert_eq!(bak.file_name(), Some(expected.as_os_str()));
    }
}
