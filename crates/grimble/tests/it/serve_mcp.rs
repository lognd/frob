//! `grimble serve` is taken by the token-gated server, not the tokenless generic verb.

// frob:ticket 01M3Z714XYJEHXHNWXKVXAYFQJ
// frob:ticket 01M8MR0JWR5J3HAR4YVGCTCC5T

use std::ffi::OsString;
use std::path::PathBuf;

use grimble::serve_mcp::{cwd_of, requested};

// frob:tests crates/grimble/src/serve_mcp.rs::requested
#[test]
fn every_spelling_of_serve_is_taken() {
    assert!(requested(&["serve", "--mcp"]));
    assert!(requested(&["serve", "--json", "--mcp"]));
    assert!(requested(&["serve"]));
    assert!(requested(&["--cwd", "x", "serve", "--mcp"]));
    assert!(requested(&["--cwd=x", "serve"]));
    assert!(requested(&["--format", "json", "-vv", "serve"]));
    assert!(requested(&["--cwd", "serve", "serve"]));
}

// frob:tests crates/grimble/src/serve_mcp.rs::requested
#[test]
fn other_verbs_and_serve_schema_or_help_are_not_taken() {
    assert!(!requested(&["check", "--mcp"]));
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

// frob:tests crates/grimble/src/serve_mcp.rs::run
#[test]
fn the_spawned_binary_gates_every_spelling_of_serve_on_the_token() {
    let dir = tempfile::tempdir().expect("dir");
    let ping = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}\n";
    for args in [
        vec![OsString::from("serve")],
        vec![OsString::from("serve"), OsString::from("--mcp")],
        vec![
            OsString::from("--cwd"),
            dir.path().as_os_str().to_owned(),
            OsString::from("serve"),
            OsString::from("--mcp"),
        ],
        vec![OsString::from("--json"), OsString::from("serve")],
    ] {
        let out = assert_cmd::Command::cargo_bin("grimble")
            .expect("grimble binary")
            .current_dir(dir.path())
            .args(&args)
            .write_stdin(ping)
            .output()
            .expect("run");
        let stdout = String::from_utf8(out.stdout).expect("utf8");
        let reply: serde_json::Value = serde_json::from_str(stdout.trim()).expect("one json line");
        assert_eq!(reply["error"]["code"], -32001, "{args:?}: {reply}");
        assert!(reply.get("result").is_none(), "{args:?}: {reply}");
        let stderr = String::from_utf8(out.stderr).expect("utf8");
        assert!(
            stderr.contains("token"),
            "{args:?}: announce missing: {stderr}"
        );
    }
}

// frob:tests crates/grimble/src/serve_mcp.rs::process_args
#[test]
fn process_args_exclude_the_program_name() {
    let args = grimble::serve_mcp::process_args();
    assert_eq!(args.len() + 1, std::env::args_os().count());
}
