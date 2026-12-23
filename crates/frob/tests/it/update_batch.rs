//! `frob ticket update` over several tickets: one commit, all or nothing.

use crate::common;

use std::path::Path;
use std::process::Output;

use serde_json::Value;

/// A repository with `frob init` run, one base commit, an epic and three tasks.
struct Fixture {
    dir: tempfile::TempDir,
    epic: String,
    tasks: Vec<String>,
}

fn frob(dir: &Path, args: &[&str]) -> Output {
    common::frob_command()
        .current_dir(dir)
        .env_remove("FROB_LOG")
        .arg("--json")
        .args(args)
        .output()
        .expect("run frob")
}

fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).expect("json")
}

fn commits(dir: &Path) -> usize {
    let out = std::process::Command::new("git")
        .args(["rev-list", "--count", "frob-tickets"])
        .current_dir(dir)
        .output()
        .expect("git");
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse()
        .expect("count")
}

fn new_ticket(dir: &Path, title: &str, ty: &str) -> String {
    let out = frob(dir, &["ticket", "new", "--title", title, "--type", ty]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    json(&out)["data"]["handle"]
        .as_str()
        .expect("handle")
        .to_owned()
}

impl Fixture {
    fn new() -> Self {
        let dir = common::git_repo();
        assert_eq!(frob(dir.path(), &["init"]).status.code(), Some(0));
        common::commit_all(dir.path());
        let epic = new_ticket(dir.path(), "Epic", "epic");
        let tasks = (0..3)
            .map(|i| new_ticket(dir.path(), &format!("Task {i}"), "task"))
            .collect();
        Self { dir, epic, tasks }
    }

    fn show(&self, t: &str) -> Value {
        json(&frob(self.dir.path(), &["ticket", "show", t]))["data"].clone()
    }
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
// frob:tests crates/frob/src/ticket/update_batch.rs::run
/// Several tickets named on the command line move under an epic in ONE commit.
#[test]
fn positional_batch_reparents_in_one_commit() {
    let f = Fixture::new();
    let before = commits(f.dir.path());
    let mut args = vec!["ticket", "update"];
    args.extend(f.tasks.iter().map(String::as_str));
    args.extend(["--parent", &f.epic]);
    let out = frob(f.dir.path(), &args);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let v = json(&out);
    assert_eq!(v["data"]["tickets"].as_array().expect("tickets").len(), 3);
    assert_eq!(
        commits(f.dir.path()),
        before + 2,
        "one write commit plus one reindex commit for three tickets"
    );
    let epic_id = f.show(&f.epic)["summary"]["id"].clone();
    assert!(epic_id.is_string(), "epic id present");
    for t in &f.tasks {
        assert_eq!(f.show(t)["summary"]["parent"], epic_id, "{t}");
    }
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
// frob:tests crates/frob/src/ticket/update_batch.rs::parse_lines
/// `--from FILE` takes `TICKET` and `TICKET key=value` lines, comments included.
#[test]
fn from_file_applies_per_line_sets_in_one_commit() {
    let f = Fixture::new();
    let file = f.dir.path().join("batch.txt");
    let text = format!(
        "# reprioritise\n{} priority=high\n\n{} priority=low\n{}\n",
        f.tasks[0], f.tasks[1], f.tasks[2]
    );
    std::fs::write(&file, text).expect("write");
    let before = commits(f.dir.path());
    let out = frob(
        f.dir.path(),
        &[
            "ticket",
            "update",
            "--from",
            &gob_path::Shown::with_home(&file, None).to_string(),
            "--parent",
            &f.epic,
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert_eq!(
        commits(f.dir.path()),
        before + 2,
        "one write plus one reindex commit"
    );
    assert_eq!(f.show(&f.tasks[0])["summary"]["priority"], "high");
    assert_eq!(f.show(&f.tasks[1])["summary"]["priority"], "low");
    assert!(f.show(&f.tasks[2])["summary"]["parent"].is_string());
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
// frob:tests crates/frob/src/ticket/update_batch.rs::run
/// An unknown ticket among valid ones refuses the batch, names the culprit, and writes nothing.
#[test]
fn a_bad_line_refuses_the_whole_batch() {
    let f = Fixture::new();
    let before = commits(f.dir.path());
    let out = frob(
        f.dir.path(),
        &[
            "ticket",
            "update",
            &f.tasks[0],
            "~nosuchticket",
            "--parent",
            &f.epic,
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("~nosuchticket"), "{text}");
    assert!(text.contains("nothing was written"), "{text}");
    assert_eq!(commits(f.dir.path()), before, "ledger untouched");
    assert!(f.show(&f.tasks[0])["summary"]["parent"].is_null());
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
// frob:tests crates/frob/src/ticket/update_batch.rs::refuse_unbatchable
/// Scope and criteria edits stay one ticket at a time and the refusal says so.
#[test]
fn a_batch_refuses_scope_and_criteria_flags() {
    let f = Fixture::new();
    let out = frob(
        f.dir.path(),
        &[
            "ticket",
            "update",
            &f.tasks[0],
            &f.tasks[1],
            "--add-scope",
            "src/**",
        ],
    );
    assert_ne!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("--add-scope"), "{text}");
    assert!(text.contains("E-UPDATE-BATCH-FLAG"), "{text}");
}
