//! The adoption journey (`docs/design/shared/discoverability.md` section 5, the DS17 property, cut to
//! the DS1 to DS4 slices): an agent told "adopt frob" starts at `frob next --json` and follows only
//! `next_command`. In a bare directory, a one-file Rust crate, a node project and a docs-only
//! directory the chain must reach "nothing to do" within a few steps. The test fails on an empty
//! `next`, on a step offered again while the repository did not change (a loop, like the old
//! `grimble vet` without an advisory snapshot), and on a chain that never ends.
//!
//! git runs with an empty global config, so the identity steps are exercised on every machine.

// frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH

use crate::common;

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

/// More steps than any journey needs: git init, user.name, user.email, a commit, frob init, the model, vetting.
const MAX_STEPS: usize = 12;

/// Steps that only a person can finish, so a journey that reaches one stops there instead of looping:
/// (rule id, command, why). Each prints something for the person to act on and changes nothing the
/// detector can see. `ADOPT004`'s `frob next --ci` prints the workflow step to paste into CI; frob
/// never edits workflows, so the gap stays until the person does.
const HUMAN_TERMINALS: [(&str, &str, &str); 1] = [(
    "ADOPT004",
    "frob next --ci",
    "prints the CI step; a person pastes it into the workflow",
)];

/// Values an agent would type for the placeholders of a step.
const PLACEHOLDERS: [(&str, &str); 2] = [("<name>", "Journey"), ("<email>", "journey@example.com")];

/// A starting tree and the isolated git home its commands run with.
struct Journey {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Journey {
    /// A plain directory (not yet a git repository) holding `files`.
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        for (rel, text) in files {
            let path = dir.path().join(rel);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            std::fs::write(&path, text).expect("write");
        }
        let home = tempfile::tempdir().expect("home");
        std::fs::write(home.path().join("gitconfig"), "").expect("empty global config");
        Self { dir, home }
    }

    /// The environment that hides every ambient git identity and config.
    fn git_env(&self) -> Vec<(&'static str, String)> {
        let home = self.home.path();
        let shown = |p: &Path| gob_path::Shown::with_home(p, None).to_string();
        vec![
            ("GIT_CONFIG_GLOBAL", shown(&home.join("gitconfig"))),
            ("GIT_CONFIG_NOSYSTEM", "1".to_owned()),
            ("HOME", shown(home)),
            ("USERPROFILE", shown(home)),
            ("XDG_CONFIG_HOME", shown(home)),
        ]
    }

    /// Run `frob args` as a real process with the isolated git environment.
    fn frob(&self, args: &[&str]) -> std::process::Output {
        let mut cmd = common::frob_command();
        cmd.real_process().current_dir(self.dir.path()).args(args);
        for (k, v) in self.git_env() {
            cmd.env(k, v);
        }
        for k in [
            "GIT_AUTHOR_NAME",
            "GIT_AUTHOR_EMAIL",
            "GIT_COMMITTER_NAME",
            "GIT_COMMITTER_EMAIL",
            "EMAIL",
        ] {
            cmd.env_remove(k);
        }
        cmd.output().expect("run frob")
    }

    /// `frob next --json`'s data.
    fn next(&self) -> Value {
        let out = self.frob(&["next", "--json", "--all"]);
        assert_eq!(out.status.code(), Some(0), "next always exits 0");
        let v: Value = serde_json::from_slice(&out.stdout).expect("next json");
        v["data"].clone()
    }

    /// Run one step's command the way an agent would, placeholders filled in.
    fn run(&self, command: &str) {
        let words: Vec<String> = command
            .split_whitespace()
            .map(|w| {
                let w = w.trim_matches('\'');
                PLACEHOLDERS
                    .iter()
                    .find(|(p, _)| *p == w)
                    .map_or_else(|| w.to_owned(), |(_, v)| (*v).to_owned())
            })
            .collect();
        let args: Vec<&str> = words.iter().skip(1).map(String::as_str).collect();
        match words.first().map(String::as_str) {
            Some("git") => self.git(&args),
            Some("frob") => self.frob_step(&args),
            Some("grimble") => {
                let (code, out, err) =
                    gob_cli::run_for_test(&grimble::cli(), &args, self.dir.path());
                assert_eq!(code, 0, "`{command}`: {out}{err}");
            }
            Some("crunk") => {
                let (code, out, err) = gob_cli::run_for_test(&crunk::cli(), &args, self.dir.path());
                assert_eq!(code, 0, "`{command}`: {out}{err}");
            }
            other => panic!("`{command}`: no runner for {other:?}"),
        }
    }

    fn git(&self, args: &[&str]) {
        let mut cmd = std::process::Command::new("git");
        cmd.args(args).current_dir(self.dir.path());
        for (k, v) in self.git_env() {
            cmd.env(k, v);
        }
        let out = cmd.output().expect("run git");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// Run a frob step; a sibling `init` that is not built next to the test binary runs in process instead.
    fn frob_step(&self, args: &[&str]) {
        let mut json_args = args.to_vec();
        json_args.push("--json");
        let out = self.frob(&json_args);
        assert_eq!(
            out.status.code(),
            Some(0),
            "frob {args:?}: {}",
            String::from_utf8_lossy(&out.stdout)
        );
        let v: Value = serde_json::from_slice(&out.stdout).expect("frob json");
        for with in v["data"]["with"].as_array().into_iter().flatten() {
            if with["ok"] == true {
                continue;
            }
            assert_eq!(with["product"], "grimble", "{with}");
            let (code, out, err) =
                gob_cli::run_for_test(&grimble::cli(), &["init"], self.dir.path());
            assert_eq!(code, 0, "grimble init stand-in: {out}{err}");
        }
    }
}

/// What a step can change: the tree's paths and the git state (local config, `HEAD`).
///
/// Ignored files (`.grimble/`, `.frob/`) are not walked, so a step that only writes ignored state
/// leaves the fingerprint unchanged; it must still answer its gap, or the walk reports a loop.
fn fingerprint(j: &Journey) -> String {
    let root = j.dir.path();
    let walk = gob_walk::walk_paths(root, &gob_walk::WalkConfig::source_scan(&[])).expect("walk");
    let mut rows: Vec<String> = walk.files.into_iter().map(|f| f.path).collect();
    rows.sort();
    for args in [
        &["config", "--local", "--list"][..],
        &["rev-parse", "HEAD"][..],
    ] {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("run git");
        rows.push(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    rows.join("\n")
}

/// Follow `next_command` from `files` to the fixed point; returns the step ids taken, in order.
fn walk(name: &str, files: &[(&str, &str)]) -> Vec<String> {
    let j = Journey::new(files);
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut ids = Vec::new();
    for _ in 0..MAX_STEPS {
        let data = j.next();
        let command = data["next_command"].as_str().unwrap_or_default().to_owned();
        assert!(!command.is_empty(), "{name}: next named no command: {data}");
        let agent = j.frob(&["next", "--for", "agent", "--text"]);
        assert!(
            !agent.stdout.is_empty(),
            "{name}: the agent view of next is empty"
        );
        let steps = data["steps"].as_array().expect("steps");
        let Some(first) = steps.first() else {
            assert_eq!(
                command, "frob check",
                "{name}: the fixed point names the gate"
            );
            return ids;
        };
        assert_eq!(
            first["run"],
            command.as_str(),
            "{name}: next_command is the first step"
        );
        if HUMAN_TERMINALS
            .iter()
            .any(|(id, cmd, _)| first["id"] == *id && command == *cmd)
        {
            ids.push(format!(
                "{}:human",
                first["id"].as_str().unwrap_or_default()
            ));
            return ids;
        }
        let key = (command.clone(), fingerprint(&j));
        assert!(
            seen.insert(key),
            "{name}: loop: `{command}` offered again with the repository unchanged (after {ids:?})"
        );
        ids.push(first["id"].as_str().unwrap_or_default().to_owned());
        j.run(&command);
    }
    panic!("{name}: no fixed point within {MAX_STEPS} steps: {ids:?}");
}

const RUST: [(&str, &str); 3] = [
    (
        "Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    ),
    (
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
    ),
    (
        "Cargo.lock",
        "version = 3\n\n[[package]]\nname = \"tiny\"\nversion = \"0.1.0\"\n",
    ),
];

const NODE: [(&str, &str); 3] = [
    (
        "package.json",
        "{\"name\": \"tiny\", \"version\": \"1.0.0\"}\n",
    ),
    ("index.js", "module.exports = (a, b) => a + b;\n"),
    ("test.js", "require(\"./index\");\n"),
];

// frob:tests crates/gob-product/src/next_cmd.rs::build
#[test]
fn a_bare_directory_is_set_up_by_following_next_alone() {
    let ids = walk("bare", &[]);
    assert!(
        !ids.is_empty() && ids.iter().all(|id| id == "ADOPT000"),
        "{ids:?}"
    );
}

// frob:tests crates/gob-product/src/next_cmd.rs::build
#[test]
fn a_one_file_rust_crate_reaches_a_model_and_vetting_without_a_loop() {
    let ids = walk("rust", &RUST);
    assert_eq!(ids.last().map(String::as_str), Some("ADOPT003"), "{ids:?}");
    assert!(
        ids.iter().any(|id| id == "ADOPT001"),
        "a manifest offers grimble: {ids:?}"
    );
}

// frob:tests crates/gob-product/src/next_cmd.rs::build
#[test]
fn a_node_project_is_offered_a_model() {
    let ids = walk("node", &NODE);
    assert_eq!(ids.last().map(String::as_str), Some("ADOPT001"), "{ids:?}");
}

// frob:tests crates/gob-product/src/next_cmd.rs::build
#[test]
fn a_docs_only_directory_needs_only_setup() {
    let ids = walk("docs-only", &[("README.md", "# Notes\n")]);
    assert!(ids.iter().all(|id| id == "ADOPT000"), "{ids:?}");
}

/// The tree of adoption fixture `name` as owned (path, text) rows.
fn bank_tree(name: &str) -> Vec<(String, String)> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/adoption")
        .join(name)
        .join("tree.json");
    let text = std::fs::read_to_string(path).expect("read tree.json");
    let tree: Value = serde_json::from_str(&text).expect("tree json");
    tree.as_object()
        .expect("tree is an object")
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().expect("file text").to_owned()))
        .collect()
}

/// Walk the bank fixture `name`: the journey from a plain (not yet git) directory holding its tree.
fn bank_walk(name: &str) -> Vec<String> {
    let rows = bank_tree(name);
    let files: Vec<(&str, &str)> = rows.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    walk(name, &files)
}

// frob:ticket 01MA5Z1FKH30H3PK1MD12BC9B3
// frob:tests crates/gob-product/src/next_cmd.rs::build
#[test]
fn every_adoption_fixture_reaches_a_fixed_point_or_a_human_terminal() {
    for name in [
        "bare",
        "docs-only",
        "rust-only",
        "rust-tests",
        "rust-tests-ci",
        "ui-only",
    ] {
        let ids = bank_walk(name);
        assert_eq!(
            ids.first().map(String::as_str),
            Some("ADOPT000"),
            "{name}: setup first: {ids:?}"
        );
    }
}

// frob:ticket 01MA5Z1FKH30H3PK1MD12BC9B3
// frob:tests crates/gob-product/src/next_cmd.rs::build
#[test]
fn the_ci_journey_stops_at_the_human_step_it_documents() {
    let ids = bank_walk("rust-tests-ci");
    assert_eq!(
        ids.iter().filter(|id| id.ends_with(":human")).count(),
        1,
        "{ids:?}"
    );
    assert_eq!(
        ids.last().map(String::as_str),
        Some("ADOPT004:human"),
        "{ids:?}"
    );
}
