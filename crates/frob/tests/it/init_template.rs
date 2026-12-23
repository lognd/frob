//! `frob init` writes an extensive `frob.toml` that the real loader accepts (frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8).

use crate::common;

use std::path::Path;

use serde_json::Value;

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// Run `frob <args> --json` in `dir`; returns the exit code and the JSON envelope.
fn run(dir: &Path, args: &[&str]) -> (i32, Value) {
    let out = common::frob_command()
        .current_dir(dir)
        .env_remove("FROB_LOG")
        .args(args)
        .arg("--json")
        .output()
        .expect("run frob");
    let json = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
    (out.status.code().expect("exit code"), json)
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
/// A repository with one crate that spawns a process and one that prints.
fn repo_with_crates() -> tempfile::TempDir {
    let dir = common::git_repo();
    let src = |krate: &str, text: &str| {
        let path = dir.path().join("crates").join(krate).join("src");
        std::fs::create_dir_all(&path).expect("mkdir");
        std::fs::write(path.join("lib.rs"), text).expect("write");
    };
    src(
        "runner",
        "pub fn go() {\n    let _ = std::process::Command::new(\"git\");\n}\n",
    );
    src("shout", "pub fn hi() {\n    println!(\"hi\");\n}\n");
    dir
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
#[test]
fn init_writes_an_extensive_template_the_loader_accepts() {
    let dir = common::git_repo();
    let (code, _) = run(dir.path(), &["init"]);
    assert_eq!(code, 0);
    let text = std::fs::read_to_string(dir.path().join("frob.toml")).expect("frob.toml");
    assert!(text.contains("# keep/delete:"), "hints are written");
    assert!(
        text.lines().count() > 300,
        "extensive: {} lines",
        text.lines().count()
    );
    for verb in ["config", "doctor"] {
        let args: &[&str] = if verb == "config" {
            &["config", "show"]
        } else {
            &["doctor"]
        };
        let (code, json) = run(dir.path(), args);
        assert_eq!(code, 0, "{verb}: {json}");
        assert!(json["error"].is_null(), "{verb}: {json}");
    }
    let (_, doctor) = run(dir.path(), &["doctor"]);
    assert_eq!(doctor["data"]["config"]["missing_knobs"], 0, "{doctor}");
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
#[test]
fn init_twice_leaves_the_template_unchanged() {
    let dir = common::git_repo();
    run(dir.path(), &["init"]);
    let first = std::fs::read_to_string(dir.path().join("frob.toml")).expect("frob.toml");
    let (code, json) = run(dir.path(), &["init"]);
    assert_eq!(code, 0);
    assert_eq!(json["data"]["config"]["added"], serde_json::json!([]));
    let second = std::fs::read_to_string(dir.path().join("frob.toml")).expect("frob.toml");
    assert_eq!(first, second);
}

// frob:ticket 01MAG0HZ8B3ADF32CFGXTJ9DG8
#[test]
fn init_lists_the_crates_that_spawn_and_print_so_the_repo_starts_clean() {
    let dir = repo_with_crates();
    let (code, _) = run(dir.path(), &["init"]);
    assert_eq!(code, 0);
    let text = std::fs::read_to_string(dir.path().join("frob.toml")).expect("frob.toml");
    let live = |key: &str| {
        text.lines()
            .find(|l| l.trim_start().starts_with(key))
            .unwrap_or_default()
            .to_owned()
    };
    assert!(live("process_spawners").contains("runner"), "{text}");
    assert!(live("output_presenters").contains("shout"), "{text}");
    let (code, json) = run(dir.path(), &["config", "show"]);
    assert_eq!(code, 0, "{json}");
}
