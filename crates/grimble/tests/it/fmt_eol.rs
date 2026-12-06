//! `grimble fmt` keeps each file's line endings (LF, CRLF) and normalizes mixed ones with a note.

// frob:ticket 01M963DEXFYQX4GFHRQSK0P9FS

use std::path::Path;

use gob_cli::run_for_test;
use serde_json::Value;

const FORMATTED: &str = "grimble = \"2\";\nmodule m;\n";
const MESSY: &str = "grimble   =   \"2\";\nmodule m;\n";

fn grimble(dir: &Path, args: &[&str]) -> (i32, Value, String) {
    let cli = grimble::cli();
    let (code, out, err) = run_for_test(&cli, args, dir);
    (code, serde_json::from_str(&out).unwrap_or(Value::Null), err)
}

fn repo_with(model: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("grimble.toml"),
        "[grimble]\nmodels = [\"design/m.grmb\"]\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("design/m.grmb"), model).unwrap();
    dir
}

fn model(dir: &Path) -> Vec<u8> {
    std::fs::read(dir.join("design/m.grmb")).unwrap()
}

// frob:tests crates/grimble/src/fmt_cmd.rs::Fmt
#[test]
fn a_formatted_crlf_file_passes_check_and_is_left_alone() {
    let crlf = FORMATTED.replace('\n', "\r\n");
    let dir = repo_with(&crlf);
    let (code, env, _) = grimble(dir.path(), &["fmt", "--check", "--json"]);
    assert_eq!(code, 0, "{env}");
    let (code, _, _) = grimble(dir.path(), &["fmt", "--json"]);
    assert_eq!(code, 0);
    assert_eq!(model(dir.path()), crlf.as_bytes());
}

// frob:tests crates/grimble/src/fmt_cmd.rs::Fmt
#[test]
fn fmt_rewrites_a_messy_crlf_file_as_crlf() {
    let dir = repo_with(&MESSY.replace('\n', "\r\n"));
    let (code, _, _) = grimble(dir.path(), &["fmt", "--check", "--json"]);
    assert_eq!(code, 1);
    let (code, _, _) = grimble(dir.path(), &["fmt", "--json"]);
    assert_eq!(code, 0);
    assert_eq!(
        model(dir.path()),
        FORMATTED.replace('\n', "\r\n").as_bytes()
    );
}

// frob:tests crates/grimble/src/fmt_cmd.rs::Fmt
#[test]
fn fmt_rewrites_a_messy_lf_file_as_lf() {
    let dir = repo_with(MESSY);
    let (code, _, _) = grimble(dir.path(), &["fmt", "--json"]);
    assert_eq!(code, 0);
    assert_eq!(model(dir.path()), FORMATTED.as_bytes());
}

// frob:tests crates/grimble/src/fmt_cmd.rs::Fmt
#[test]
fn mixed_endings_are_normalized_to_the_dominant_one_with_a_note() {
    let dir = repo_with("grimble = \"2\";\r\nmodule m;\n");
    let (code, env, _) = grimble(dir.path(), &["fmt", "--check", "--json"]);
    assert_eq!(
        code, 1,
        "mixed endings differ from the canonical form: {env}"
    );
    assert_eq!(env["data"]["changed"][0], "design/m.grmb");
    assert!(
        env["data"]["notes"][0]
            .as_str()
            .unwrap()
            .contains("mixed line endings"),
        "{env}"
    );
    let (code, _, _) = grimble(dir.path(), &["fmt", "--json"]);
    assert_eq!(code, 0);
    // One CRLF against one LF is a tie, which goes to LF.
    assert_eq!(model(dir.path()), FORMATTED.as_bytes());
}
