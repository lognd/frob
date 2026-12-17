//! The automatic garbage-collection pass through the real verbs: `work`, `doctor` and the throttle stamp.
// frob:ticket 01M424QEMYGC9VZZYX9BZXZK29

use crate::common;

use std::path::Path;
use std::process::Output;
use std::time::Duration;

use gob_exec::{Limits, Outcome, Program, Runner, Spec};
use serde_json::Value;

/// A trunk-mode repository with `frob init` run and one commit.
struct Repo {
    dir: tempfile::TempDir,
}

fn git(dir: &Path, args: &[&str]) {
    let spec = Spec {
        program: Program::Git,
        args: args.iter().map(|a| (*a).to_owned()).collect(),
        cwd: Some(dir.to_path_buf()),
        env: Vec::new(),
        timeout: Duration::from_secs(30),
        capture: true,
    };
    let out = Runner::new(Limits { jobs: 1 }).run(&spec).expect("run git");
    assert_eq!(
        out.status,
        Outcome::Exited(0),
        "git {args:?}: {}",
        out.stderr
    );
}

impl Repo {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        git(dir.path(), &["init", "-q"]);
        git(dir.path(), &["symbolic-ref", "HEAD", "refs/heads/main"]);
        git(dir.path(), &["config", "user.name", "Test User"]);
        git(dir.path(), &["config", "user.email", "test@example.com"]);
        git(dir.path(), &["config", "core.autocrlf", "false"]);
        let repo = Self { dir };
        assert_eq!(code(&repo.frob(&["init"])), 0);
        git(repo.path(), &["add", "-A"]);
        git(repo.path(), &["commit", "-q", "-m", "base"]);
        repo
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn frob(&self, args: &[&str]) -> Output {
        common::frob_command()
            .current_dir(self.path())
            .env_remove("FROB_LOG")
            .arg("--json")
            .args(args)
            .output()
            .expect("run frob")
    }

    fn ok(&self, args: &[&str]) -> Value {
        let out = self.frob(args);
        assert_eq!(
            code(&out),
            0,
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stdout)
        );
        json(&out)
    }
}

fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("not JSON ({e}): {}", String::from_utf8_lossy(&out.stdout)))
}

fn code(out: &Output) -> i32 {
    out.status.code().expect("exit code")
}

fn new_ticket(repo: &Repo, scope: &str) -> String {
    repo.ok(&["ticket", "new", "--title", "t", "--scope", scope])["data"]["id"]
        .as_str()
        .expect("id")
        .to_owned()
}

/// Turn the disk guard off so a low-disk host cannot force extra passes into the count.
fn no_guard(repo: &Repo) {
    let path = repo.path().join("frob.toml");
    let text = std::fs::read_to_string(&path).expect("frob.toml");
    std::fs::write(path, format!("{text}\n[gc]\nguard_min_free_gb = 0\n")).expect("write");
}

fn passes(repo: &Repo) -> u64 {
    let stamp = repo.path().join(".git").join("frob").join("gc.json");
    let text = std::fs::read_to_string(stamp).expect("gc stamp");
    serde_json::from_str::<Value>(&text).expect("json")["passes"]
        .as_u64()
        .expect("passes")
}

// frob:tests crates/frob-worktree/src/gc/pass.rs::run
#[test]
fn work_runs_one_pass_then_the_interval_throttles_the_next() {
    let repo = Repo::new();
    no_guard(&repo);
    let a = new_ticket(&repo, "a/**");
    let b = new_ticket(&repo, "b/**");
    repo.ok(&["work", &a]);
    assert_eq!(passes(&repo), 1, "the first work runs a pass");
    repo.ok(&["work", &b]);
    assert_eq!(
        passes(&repo),
        1,
        "a pass ran within the interval, so none runs"
    );
}

// frob:tests crates/frob/src/doctor.rs::gc_info
#[test]
fn doctor_reports_the_last_pass_and_init_fix_runs_one_unthrottled() {
    let repo = Repo::new();
    no_guard(&repo);
    let before = repo.ok(&["doctor"])["data"]["gc"].clone();
    assert_eq!(before["state"], "ok");
    assert_eq!(before["passes"], 0);
    assert!(before["last_run_unix"].is_null());
    assert!(
        before["usage"].as_array().expect("usage").is_empty(),
        "the dry-run plan is opt-in"
    );
    let planned = repo.ok(&["doctor", "--gc-plan"])["data"]["gc"].clone();
    assert!(planned["usage"].as_array().expect("usage").len() >= 4);
    let fixed = repo.ok(&["init", "--fix"]);
    assert_eq!(fixed["data"]["repair"]["gc"]["fixed"]["reclaimed_bytes"], 0);
    let again = repo.ok(&["init", "--fix"]);
    assert!(
        again["data"]["repair"]["gc"]["fixed"].is_object(),
        "not throttled"
    );
    let after = repo.ok(&["doctor"])["data"]["gc"].clone();
    assert_eq!(after["passes"], 2);
    assert!(after["last_run_unix"].is_i64());
    assert_eq!(
        code(&repo.frob(&["doctor"])),
        0,
        "findings never fail doctor"
    );
}

// frob:ticket 01M42MGP62EPY4K7C29M0388X5
// frob:tests crates/frob-lease/src/store.rs::LeaseStore.quarantine_corrupt
#[test]
fn doctor_reports_a_corrupt_lease_and_init_fix_quarantines_it() {
    let repo = Repo::new();
    let leases = repo.path().join(".git").join("frob").join("leases");
    std::fs::create_dir_all(&leases).expect("leases dir");
    let bad = leases.join("01M42MGP62EPY4K7C29M0388X5.toml");
    std::fs::write(&bad, "not = [valid").expect("corrupt");

    let v = repo.ok(&["doctor"]);
    let corrupt = v["data"]["leases"]["corrupt"].as_array().expect("corrupt");
    assert_eq!(corrupt.len(), 1, "{v}");
    assert!(corrupt[0]["message"].is_string(), "{v}");
    assert!(
        v["warnings"]
            .as_array()
            .expect("warnings")
            .iter()
            .any(|w| w.as_str().is_some_and(|w| w.contains("frob init --fix"))),
        "{v}"
    );
    assert!(bad.exists(), "reporting never moves the file");

    let v = repo.ok(&["init", "--fix"]);
    assert_eq!(
        v["data"]["repair"]["leases"]["quarantined"]
            .as_array()
            .map(Vec::len),
        Some(1),
        "{v}"
    );
    assert!(!bad.exists());
    assert!(
        bad.with_extension("toml.corrupt").exists(),
        "kept, not deleted"
    );
    let v = repo.ok(&["doctor"]);
    assert_eq!(
        v["data"]["leases"]["corrupt"].as_array().map(Vec::len),
        Some(0),
        "{v}"
    );
}

// frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ
// frob:tests crates/frob/src/fmt_cmd.rs::canonical
#[test]
fn fmt_check_reports_and_fmt_rewrites_frob_toml() {
    let repo = Repo::new();
    let path = repo.path().join("frob.toml");
    std::fs::write(&path, "[gc]  \nenabled = true\n\n\n").expect("write");
    let out = repo.frob(&["fmt", "--check"]);
    assert_eq!(code(&out), 1, "unformatted file fails --check");
    assert_eq!(
        std::fs::read_to_string(&path).expect("read"),
        "[gc]  \nenabled = true\n\n\n",
        "--check never writes"
    );
    let v = repo.ok(&["fmt"]);
    assert_eq!(v["data"]["changed"][0], "frob.toml", "{v}");
    assert_eq!(
        std::fs::read_to_string(&path).expect("read"),
        "[gc]\nenabled = true\n"
    );
    assert_eq!(code(&repo.frob(&["fmt", "--check"])), 0);
}
