//! A repository with no model: `check`, `status`, `graph show`, `status --view matrix` and `exceptions list` say
//! `no model: grimble init` in the envelope and name `grimble init` as the next command
//! (docs/design/shared/discoverability.md slice DS14).
// frob:ticket 01MA5Z1A1D08S6PNV6CN8R19K2

use std::path::Path;

use gob_cli::run_for_test;
use gob_diagnostics::RemedyCommand;
use serde_json::Value;

const MODEL: &str = "grimble = \"2\";\nmodule m;\n";

fn envelope(dir: &Path, verb: &[&str]) -> Value {
    let mut args = verb.to_vec();
    args.push("--json");
    let (code, out, err) = run_for_test(&grimble::cli(), &args, dir);
    assert_eq!(code, 0, "{verb:?}: {out} {err}");
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"))
}

fn warned(env: &Value) -> bool {
    env["warnings"]
        .as_array()
        .is_some_and(|w| w.iter().any(|m| m == "no model: grimble init"))
}

const VERBS: [&[&str]; 5] = [
    &["check"],
    &["status"],
    &["graph", "show"],
    &["status", "--view", "matrix"],
    &["exceptions", "list"],
];

// frob:tests crates/grimble/src/no_model.rs::mark
#[test]
fn every_read_verb_points_an_empty_repository_at_init() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("a.py"), "x = 1\n").expect("write");
    for verb in VERBS {
        let env = envelope(dir.path(), verb);
        assert!(warned(&env), "{verb:?}: {env}");
        let next: RemedyCommand =
            serde_json::from_value(env["next_command"].clone()).expect("next_command");
        assert_eq!(next.render(), "grimble init", "{verb:?}");
        assert_eq!(grimble::cli().check_remedy(&next), Ok(()), "{verb:?}");
    }
}

// frob:tests crates/grimble/src/no_model.rs::mark
#[test]
fn a_repository_with_a_model_gets_no_notice() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("grimble.toml"),
        "[grimble]\nmodels = [\"m.grmb\"]\n",
    )
    .expect("toml");
    std::fs::write(dir.path().join("m.grmb"), MODEL).expect("model");
    for verb in VERBS {
        let env = envelope(dir.path(), verb);
        assert!(!warned(&env), "{verb:?}: {env}");
        assert!(
            env.get("next_command").is_none_or(Value::is_null),
            "{verb:?}: {env}"
        );
    }
}
