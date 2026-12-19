//! `grimble serve` is taken by grimble's own MCP server (stdio; a token only when the harness sets
//! `GOB_SERVE_TOKEN`), not the generic verb.

// frob:ticket 01M3Z714XYJEHXHNWXKVXAYFQJ
// frob:ticket 01M8MR0JWR5J3HAR4YVGCTCC5T

use std::ffi::OsString;
use std::path::PathBuf;

use grimble::serve_mcp::{cwd_of, requested};

// frob:tests crates/grimble/src/serve_mcp.rs::requested
#[test]
fn every_spelling_of_serve_is_taken() {
    assert!(requested(&["serve", "--json"]));
    assert!(requested(&["serve"]));
    assert!(requested(&["--cwd", "x", "serve"]));
    assert!(requested(&["--cwd=x", "serve"]));
    assert!(requested(&["--format", "json", "-vv", "serve"]));
    assert!(requested(&["--cwd", "serve", "serve"]));
}

// frob:tests crates/grimble/src/serve_mcp.rs::requested
#[test]
fn other_verbs_and_serve_schema_or_help_are_not_taken() {
    assert!(!requested(&["check", "--json"]));
    assert!(!requested(&["check", "serve"]));
    assert!(!requested(&["--cwd", "serve", "check"]));
    assert!(!requested(&["serve", "--schema"]));
    assert!(!requested(&["serve", "--help"]));
    assert!(!requested::<&str>(&[]));
}

// frob:tests crates/grimble/src/serve_mcp.rs::cwd_of
#[test]
fn cwd_is_read_from_both_spellings_and_the_last_wins() {
    assert_eq!(cwd_of(&["serve"]), Ok(None));
    assert_eq!(
        cwd_of(&["--cwd", "a", "serve"]),
        Ok(Some(PathBuf::from("a")))
    );
    assert_eq!(
        cwd_of(&["--cwd=a", "serve", "--cwd", "b"]),
        Ok(Some(PathBuf::from("b")))
    );
    assert!(cwd_of(&["serve", "--cwd"]).is_err());
}

/// Every spelling of `serve` that launches the server.
fn spellings(dir: &std::path::Path) -> Vec<Vec<OsString>> {
    vec![
        vec![OsString::from("serve")],
        vec![
            OsString::from("--cwd"),
            dir.as_os_str().to_owned(),
            OsString::from("serve"),
        ],
        vec![OsString::from("--json"), OsString::from("serve")],
    ]
}

/// The JSON replies the spawned `grimble <args>` gives to `input`, with `token` as
/// `GOB_SERVE_TOKEN` (unset when `None`), and its stderr.
fn spawn_serve(
    dir: &std::path::Path,
    args: &[OsString],
    token: Option<&str>,
    input: &str,
) -> (Vec<serde_json::Value>, String) {
    let mut cmd = assert_cmd::Command::cargo_bin("grimble").expect("grimble binary");
    cmd.current_dir(dir).args(args).write_stdin(input);
    match token {
        Some(t) => cmd.env(gob_serve::TOKEN_ENV, t),
        None => cmd.env_remove(gob_serve::TOKEN_ENV),
    };
    let out = cmd.output().expect("run");
    let replies = String::from_utf8(out.stdout)
        .expect("utf8")
        .lines()
        .map(|l| serde_json::from_str(l).expect("json line"))
        .collect();
    (replies, String::from_utf8(out.stderr).expect("utf8"))
}

/// The handshake a standard MCP client sends: no `_meta.token` anywhere.
const STANDARD_CLIENT: &str = concat!(
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
    "\n",
    r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    "\n",
    r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
    "\n",
);

/// Given a harness that launches `grimble serve` on stdio with no token, when a standard client
/// shakes hands and lists tools, then every spelling answers with instructions and the tools.
// frob:ticket 01MA5Z14BW21CHE88V079BX05T
// frob:tests crates/grimble/src/serve_mcp.rs::run
// frob:tests crates/grimble/src/serve_tools.rs::launch
// frob:tests crates/gob-serve/src/lib.rs::Server.serve_stdio
#[test]
fn a_standard_client_on_stdio_lists_the_tools_without_a_token() {
    let dir = tempfile::tempdir().expect("dir");
    for args in spellings(dir.path()) {
        let (replies, stderr) = spawn_serve(dir.path(), &args, None, STANDARD_CLIENT);
        assert_eq!(replies.len(), 2, "{args:?}: {replies:?}");
        let instructions = replies[0]["result"]["instructions"].as_str();
        assert!(
            instructions.is_some_and(|t| t.contains("grimble next")),
            "{args:?}: {replies:?}"
        );
        let names: Vec<&str> = replies[1]["result"]["tools"]
            .as_array()
            .expect("tools")
            .iter()
            .filter_map(|t| t["name"].as_str())
            .collect();
        assert_eq!(names, ["check", "graph", "explore"], "{args:?}");
        assert!(stderr.contains("no token"), "{args:?}: {stderr}");
    }
}

/// Given `GOB_SERVE_TOKEN` set by the harness, when a request omits it, then it is refused, and
/// with it the tools are listed; the token never reaches stderr.
// frob:ticket 01MA5Z14BW21CHE88V079BX05T
// frob:tests crates/grimble/src/serve_mcp.rs::run
#[test]
fn a_harness_token_from_the_environment_gates_every_request() {
    let dir = tempfile::tempdir().expect("dir");
    let token = "placeholder-harness-token";
    let input = format!(
        "{}\n{}\n",
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
        serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta":{"token":token}}}),
    );
    for args in spellings(dir.path()) {
        let (replies, stderr) = spawn_serve(dir.path(), &args, Some(token), &input);
        assert_eq!(replies[0]["error"]["code"], -32001, "{args:?}: {replies:?}");
        assert!(replies[0].get("result").is_none(), "{args:?}");
        assert!(
            replies[1]["result"]["tools"].is_array(),
            "{args:?}: {replies:?}"
        );
        assert!(stderr.contains("GOB_SERVE_TOKEN"), "{args:?}: {stderr}");
        assert!(!stderr.contains(token), "{args:?}: token leaked: {stderr}");
    }
}

// frob:ticket 01MA5Z14BW21CHE88V079BX05T
// frob:ticket 01MA6VZ6TP348W9FBQP9ATNHTF
// frob:tests crates/grimble/src/serve_mcp.rs::env_token
#[test]
fn the_environment_token_is_absent_only_when_unset_and_an_empty_one_is_refused() {
    use grimble::serve_mcp::env_token;
    assert!(env_token(None).expect("unset").is_none());
    let err = env_token(Some(std::ffi::OsStr::new(""))).expect_err("empty refuses");
    assert!(
        err.contains("GOB_SERVE_TOKEN") && err.contains("unset"),
        "{err}"
    );
    let token = env_token(Some(std::ffi::OsStr::new("t")))
        .expect("set")
        .expect("token");
    assert!(token.verify("t"));
}

/// Given `GOB_SERVE_TOKEN` set but empty, when `grimble serve` starts, then it exits 2 without
/// serving, and says to unset the variable or set a non-empty token.
// frob:ticket 01MA6VZ6TP348W9FBQP9ATNHTF
// frob:tests crates/grimble/src/serve_mcp.rs::serve_at
#[test]
fn an_empty_harness_token_refuses_to_serve() {
    let dir = tempfile::tempdir().expect("dir");
    let out = assert_cmd::Command::cargo_bin("grimble")
        .expect("grimble binary")
        .current_dir(dir.path())
        .arg("serve")
        .env(gob_serve::TOKEN_ENV, "")
        .write_stdin(STANDARD_CLIENT)
        .output()
        .expect("run");
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty(), "served: {:?}", out.stdout);
    let stderr = String::from_utf8(out.stderr).expect("utf8");
    assert!(
        stderr.contains("unset") && stderr.contains("non-empty"),
        "{stderr}"
    );
}

// frob:tests crates/grimble/src/serve_mcp.rs::process_args
#[test]
fn process_args_exclude_the_program_name() {
    let args = grimble::serve_mcp::process_args();
    assert_eq!(args.len() + 1, std::env::args_os().count());
}
