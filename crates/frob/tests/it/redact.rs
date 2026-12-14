//! Private-term redaction through the binary: refuse at write time, detect with `check`, repair with `doctor --fix`.
// frob:ticket 01M42EZ8J63P84XFKTR2GXRW72

use std::path::Path;
use std::process::Output;

use serde_json::Value;

use crate::common;

const TERM: &str = "zorblax-7";
const LABEL: &str = "<private-host>";

struct Repo {
    dir: tempfile::TempDir,
    config: tempfile::TempDir,
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

impl Repo {
    fn new() -> Self {
        let repo = Self {
            dir: common::git_repo(),
            config: tempfile::tempdir().expect("config dir"),
        };
        crate::common::seed_trunk(repo.path());
        assert_eq!(code(&repo.frob(&["init"])), 0);
        // ~AG0CHE0: opt the fixture out of the release severity ramp so rules new this release keep their error severity.
        {
            let toml = repo.path().join("frob.toml");
            let mut text = std::fs::read_to_string(&toml).expect("frob.toml");
            text.push_str("\n[rules]\nramp = false\n");
            std::fs::write(&toml, text).expect("write frob.toml");
        }
        git(repo.path(), &["add", "-A"]);
        git(repo.path(), &["commit", "-q", "-m", "base"]);
        repo
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn rule_file(&self) -> std::path::PathBuf {
        self.path().join(".git").join("frob").join("privacy.toml")
    }

    fn set_rule(&self) {
        let f = self.rule_file();
        std::fs::create_dir_all(f.parent().expect("parent")).expect("mkdir");
        std::fs::write(
            f,
            format!("[[rule]]\npattern = \"{TERM}\"\nreplace = \"{LABEL}\"\n"),
        )
        .expect("write rule");
    }

    fn frob(&self, args: &[&str]) -> Output {
        common::frob_command()
            .current_dir(self.path())
            .env_remove("FROB_LOG")
            .env("XDG_CONFIG_HOME", self.config.path())
            .env("HOME", self.config.path())
            .arg("--json")
            .args(args)
            .output()
            .expect("run frob")
    }

    fn frob_logged(&self, args: &[&str]) -> Output {
        common::frob_command()
            .current_dir(self.path())
            .env("FROB_LOG", "info")
            .env("XDG_CONFIG_HOME", self.config.path())
            .env("HOME", self.config.path())
            .arg("--json")
            .args(args)
            .output()
            .expect("run frob")
    }

    fn json(&self, args: &[&str]) -> (i32, Value) {
        let out = self.frob(args);
        let v = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
        (code(&out), v)
    }
}

fn code(out: &Output) -> i32 {
    out.status.code().expect("exit code")
}

fn everything(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn head(repo: &Repo) -> String {
    git(repo.path(), &["rev-parse", "HEAD"])
}

/// `ticket new`, `update` and `comment` with a private term exit 2 naming the label, never the term, and write nothing.
// frob:tests crates/frob-ledger/src/ledger.rs::Ledger.refuse_private
#[test]
fn writes_with_a_private_term_exit_2_and_write_nothing() {
    let repo = Repo::new();
    let (_, v) = repo.json(&["ticket", "new", "--title", "Clean", "--acceptance", "ok"]);
    let id = v["data"]["id"].as_str().expect("id").to_owned();
    repo.set_rule();
    let before = head(&repo);
    let tip_before = git(repo.path(), &["rev-list", "--all", "--count"]);
    let attempts: Vec<Vec<String>> = vec![
        vec!["ticket", "new", "--title", &format!("on {TERM}")],
        vec!["ticket", "update", &id, "--title", &format!("saw {TERM}")],
        vec!["ticket", "comment", &id, "--body", &format!("{TERM} again")],
    ]
    .into_iter()
    .map(|a| a.into_iter().map(str::to_owned).collect())
    .collect();
    for args in attempts {
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = repo.frob(&refs);
        let all = everything(&out);
        assert_eq!(code(&out), 2, "{refs:?}: {all}");
        assert!(all.contains(LABEL), "{all}");
        assert!(!all.contains(TERM), "term echoed: {all}");
    }
    assert_eq!(head(&repo), before);
    assert_eq!(
        git(repo.path(), &["rev-list", "--all", "--count"]),
        tip_before
    );
}

/// A fragment sentence with a private term is refused before any file is written.
// frob:tests crates/frob/src/ticket/fragment_cmd.rs::Fragment
#[test]
fn fragment_with_a_private_term_is_refused() {
    let repo = Repo::new();
    let (_, v) = repo.json(&["ticket", "new", "--title", "Clean", "--acceptance", "ok"]);
    let id = v["data"]["id"].as_str().expect("id").to_owned();
    repo.set_rule();
    let out = repo.frob(&[
        "ticket",
        "fragment",
        &id,
        "--sentence",
        &format!("fixed {TERM}."),
    ]);
    assert_eq!(code(&out), 2, "{}", everything(&out));
    assert!(!everything(&out).contains(TERM));
    assert!(!repo.path().join("changelog.d").exists());
}

/// `check` flags a leaked term as a TICK005 error without echoing it, doctor --fix repairs it in one commit, and a second run changes nothing.
// frob:tests crates/frob/src/ticket/doctor_cmd.rs::scrub_ledger
// frob:tests crates/frob-ledger/src/privacy.rs::Ledger.private_term_findings
#[test]
fn check_flags_and_doctor_fix_repairs() {
    let repo = Repo::new();
    let (_, v) = repo.json(&[
        "ticket",
        "new",
        "--title",
        "Leaky",
        "--acceptance",
        "ok",
        "--body",
        &format!("on {TERM}"),
    ]);
    let id = v["data"]["id"].as_str().expect("id").to_owned();
    git(repo.path(), &["add", "-A"]);

    let silent = repo.json(&["check", "--only", "TICK005"]);
    assert!(
        !silent.1.to_string().contains("TICK005"),
        "no local rules: {}",
        silent.1
    );

    repo.set_rule();
    let out = repo.frob(&["check", "--only", "TICK005"]);
    let all = everything(&out);
    assert_eq!(code(&out), 1, "{all}");
    assert!(all.contains("TICK005") && all.contains(LABEL), "{all}");
    assert!(!all.contains(TERM), "{all}");

    let base = head(&repo);
    let (c, fixed) = repo.json(&["ticket", "doctor", "--fix"]);
    assert_eq!(c, 0, "{fixed}");
    assert!(!fixed.to_string().contains(TERM));
    assert_eq!(fixed["data"]["scrubbed_tickets"][0], id.as_str());
    assert_ne!(head(&repo), base);
    assert_eq!(git(repo.path(), &["rev-parse", "HEAD~1"]), base);

    let again = repo.json(&["ticket", "doctor", "--fix"]);
    assert!(again.1["data"]["scrub_commit"].is_null(), "{}", again.1);
    let check = repo.frob(&["check", "--only", "TICK005"]);
    assert_eq!(code(&check), 0, "{}", everything(&check));
    let shown = repo.frob(&["ticket", "show", &id]);
    assert!(everything(&shown).contains(LABEL) && !everything(&shown).contains(TERM));
}

/// Nothing writes a rule or a term into the repository: no tracked privacy file, no rule in frob.toml, no term in any revision.
// frob:tests crates/frob-ledger/src/redact.rs::RuleSet.load_local
#[test]
fn the_repository_contains_neither_rule_nor_term() {
    let repo = Repo::new();
    repo.set_rule();
    for args in [
        &["ticket", "new", "--title", "Clean", "--acceptance", "ok"][..],
        &["doctor"][..],
        &["init"][..],
    ] {
        let (status, body) = repo.json(args);
        assert_eq!(status, 0, "frob {args:?} failed: {body}");
    }
    let tracked = git(repo.path(), &["ls-files"]);
    assert!(
        !tracked.lines().any(|l| l.ends_with("privacy.toml")),
        "{tracked}"
    );
    let toml = std::fs::read_to_string(repo.path().join("frob.toml")).expect("frob.toml");
    assert!(!toml.contains("[[rule]]") && !toml.contains("privacy") && !toml.contains(TERM));
    let revs = git(repo.path(), &["rev-list", "--all"]);
    let revs: Vec<&str> = revs.lines().collect();
    let mut args = vec!["grep", "-l", "-e", TERM, "-e", LABEL];
    args.extend(revs.iter().copied());
    assert_eq!(git(repo.path(), &args), "", "a rule or term was committed");
}

/// `frob init` names both local rule files (user and git common dir), writes neither, and never overwrites an existing one, even run twice.
// frob:ticket 01M42H140A7Y1AMEQJ0YVTYZDE
// frob:tests crates/frob/src/init.rs::Init
#[test]
fn init_names_both_privacy_files_and_writes_neither() {
    let repo = Repo::new();
    let user_file = repo.config.path().join("frob").join("privacy.toml");
    let run = |repo: &Repo| {
        let out = repo.frob_logged(&["init"]);
        assert_eq!(code(&out), 0, "{}", everything(&out));
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    let first = run(&repo);
    assert_eq!(first.matches("privacy.toml").count(), 2, "{first}");
    assert!(!repo.rule_file().exists() && !user_file.exists());
    repo.set_rule();
    let before = std::fs::read_to_string(repo.rule_file()).expect("rule file");
    let second = run(&repo);
    assert_eq!(second.matches("privacy.toml").count(), 2, "{second}");
    assert!(!user_file.exists());
    assert_eq!(
        std::fs::read_to_string(repo.rule_file()).expect("rule file"),
        before
    );
}
