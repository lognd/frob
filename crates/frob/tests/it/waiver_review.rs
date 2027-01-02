//! EC13: a waiver on a reviewed ticket type needs an independent verdict (W1 and W2).

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0

use std::fmt::Write as _;
use std::path::Path;
use std::process::Output;
use std::time::Duration;

use gob_exec::{Limits, Outcome, Program, Runner, Spec};
use serde_json::Value;

use crate::common;

const SCRIPT: &str = r#"import json, re, sys
text = sys.stdin.read()
digest = re.search(r"digest: ([0-9a-f]{64})", text).group(1)
cite = {"file": "data.txt", "line": 1, "text": "hello"}
mode = sys.argv[1]
def ans(q, r):
    return {"question": q, "reply": r, "cite": cite}
right = "no" if mode == "reject" else "yes"
print(json.dumps({
    "packet": digest, "restated": "the waiver", "decision": "approved",
    "answers": [ans("q1_addressed", "no"), ans("q2_cheaper_fix", "no"),
                ans("waiver.kind_right", right), ans("waiver.instead_cited", "yes")],
    "probes": {}, "reasons": "ok"}))
"#;

const REASON: &str = "only reproduces on the vendor board; verified by hand on rev C";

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

/// Replace the `reviewer_agents` line of `<dir>/frob.toml` with `listed`.
fn list_reviewers(dir: &Path, listed: &[&str]) {
    let names = listed
        .iter()
        .map(|n| format!("\"{n}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let text = std::fs::read_to_string(dir.join("frob.toml")).expect("read frob.toml");
    let lines: Vec<String> = text
        .lines()
        .map(|l| {
            if l.starts_with("reviewer_agents") {
                format!("reviewer_agents = [{names}]")
            } else {
                l.to_owned()
            }
        })
        .collect();
    std::fs::write(dir.join("frob.toml"), lines.join("\n") + "\n").expect("write frob.toml");
}

/// A trunk repository whose base lists `listed` and runs the review script in `mode`; `waiver_review` is the default.
fn repo(listed: &[&str], mode: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path();
    git(p, &["init", "-q"]);
    git(p, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(p, &["config", "user.name", "Test User"]);
    git(p, &["config", "user.email", "test@example.com"]);
    git(p, &["config", "core.autocrlf", "false"]);
    assert_eq!(code(&frob(p, &["init"])), 0);
    common::set_done_requires(p, &[]);
    list_reviewers(p, listed);
    let mut toml = std::fs::read_to_string(p.join("frob.toml")).expect("read");
    write!(
        toml,
        "\n[review]\nreviewer = \"independent-reviewer\"\nrunner = [\"python\", \"review.py\", \"{mode}\"]\n"
    )
    .expect("write to a String");
    std::fs::write(p.join("frob.toml"), toml).expect("write");
    std::fs::write(p.join("review.py"), SCRIPT).expect("script");
    std::fs::write(p.join("data.txt"), "hello\n").expect("data");
    git(p, &["add", "-A"]);
    git(p, &["commit", "-q", "-m", "base"]);
    dir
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
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("not JSON ({e}): {}", String::from_utf8_lossy(&out.stdout)))
}

fn code(out: &Output) -> i32 {
    out.status.code().expect("exit code")
}

fn error_code(out: &Output) -> String {
    json(out)["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn bug(dir: &Path) -> String {
    let made = frob(
        dir,
        &[
            "ticket",
            "new",
            "--title",
            "b",
            "--type",
            "bug",
            "--acceptance",
            "it is fixed",
        ],
    );
    json(&made)["data"]["id"].as_str().expect("id").to_owned()
}

/// `ticket evidence waive` for `scope` with `reason`.
fn waive(dir: &Path, id: &str, scope: &str, reason: &str, extra: &[&str]) -> Output {
    let mut args = vec!["ticket", "evidence", "waive", id, "--scope", scope];
    if scope == "regression" {
        args.extend(["--kind", "environment"]);
    }
    args.extend(["--reason", reason, "--review"]);
    args.extend_from_slice(extra);
    frob(dir, &args)
}

/// `ticket close` of a bug under both waivers with `reason`.
fn close(dir: &Path, id: &str, reason: &str) -> Output {
    frob(
        dir,
        &[
            "ticket",
            "close",
            id,
            "--outcome",
            "fixed",
            "--no-evidence",
            "--no-regression",
            "environment",
            "--reason",
            reason,
        ],
    )
}

fn review_events(dir: &Path, id: &str) -> usize {
    let shown = frob(dir, &["ticket", "show", id, "--events"]);
    json(&shown)["data"]["events"]
        .as_array()
        .expect("events")
        .iter()
        .filter(|e| e.to_string().contains("-review"))
        .count()
}

// frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
#[test]
fn a_waiver_on_a_bug_without_a_verdict_is_refused_with_the_command_that_reviews_it() {
    let dir = repo(&["independent-reviewer"], "approve");
    let id = bug(dir.path());
    let out = close(dir.path(), &id, REASON);
    assert_eq!(code(&out), 3, "{}", text(&out));
    assert_eq!(error_code(&out), "E-DONE-WAIVER-UNREVIEWED");
    let t = text(&out);
    assert!(t.contains("frob ticket evidence waive"), "{t}");
    assert!(t.contains("--scope regression --kind environment"), "{t}");
    let shown = frob(dir.path(), &["ticket", "show", &id]);
    assert_eq!(json(&shown)["data"]["summary"]["category"], "todo");
}

// frob:tests crates/frob-evidence/src/waiver.rs::review_waiver
#[test]
fn a_reviewed_waiver_lets_the_bug_close_and_the_verdict_is_audited() {
    let dir = repo(&["independent-reviewer"], "approve");
    let id = bug(dir.path());
    for scope in ["regression", "evidence"] {
        let out = waive(dir.path(), &id, scope, REASON, &[]);
        assert_eq!(code(&out), 0, "{scope}: {}", text(&out));
        let data = &json(&out)["data"];
        assert_eq!(data["reviewer"], "agent:independent-reviewer");
        assert_eq!(data["scope"], scope);
    }
    assert_eq!(review_events(dir.path(), &id), 2);
    let closed = close(dir.path(), &id, REASON);
    assert_eq!(code(&closed), 0, "{}", text(&closed));
    assert_eq!(json(&closed)["data"]["category"], "done");
}

// frob:tests crates/frob-evidence/src/waiver.rs::Policy.check_used
#[test]
fn a_verdict_covers_only_the_scope_kind_and_reason_it_judged() {
    let dir = repo(&["independent-reviewer"], "approve");
    let id = bug(dir.path());
    for scope in ["regression", "evidence"] {
        assert_eq!(code(&waive(dir.path(), &id, scope, REASON, &[])), 0);
    }
    let other = "the vendor board is not available to CI; checked by hand on rev D";
    let out = close(dir.path(), &id, other);
    assert_eq!(code(&out), 3, "{}", text(&out));
    assert_eq!(error_code(&out), "E-DONE-WAIVER-UNREVIEWED");
}

// frob:tests crates/frob-evidence/src/waiver.rs::Policy.check_used
#[test]
fn a_verdict_stops_standing_when_its_reviewer_is_no_longer_listed_at_the_base() {
    let dir = repo(&["independent-reviewer"], "approve");
    let id = bug(dir.path());
    for scope in ["regression", "evidence"] {
        assert_eq!(code(&waive(dir.path(), &id, scope, REASON, &[])), 0);
    }
    list_reviewers(dir.path(), &["someone-else"]);
    git(dir.path(), &["commit", "-q", "-am", "delist the reviewer"]);
    let out = close(dir.path(), &id, REASON);
    assert_eq!(code(&out), 3, "{}", text(&out));
    assert_eq!(error_code(&out), "E-DONE-WAIVER-UNREVIEWED");
}

// frob:tests crates/frob-evidence/src/waiver.rs::review_waiver
#[test]
fn an_unlisted_reviewer_a_self_reviewer_and_a_rejection_write_nothing() {
    let cases = [
        (
            vec!["someone-else"],
            "approve",
            &[][..],
            "E-REVIEW-NOT-LISTED",
        ),
        (
            vec!["independent-reviewer", "test"],
            "approve",
            &["--reviewer", "test"][..],
            "E-REVIEW-SELF",
        ),
        (
            vec!["independent-reviewer"],
            "reject",
            &[][..],
            "E-REVIEW-REJECTED",
        ),
    ];
    for (listed, mode, extra, want) in cases {
        let dir = repo(&listed, mode);
        let id = bug(dir.path());
        let out = waive(dir.path(), &id, "regression", REASON, extra);
        assert_ne!(code(&out), 0, "{want}: {}", text(&out));
        assert_eq!(error_code(&out), want, "{}", text(&out));
        assert_eq!(review_events(dir.path(), &id), 0, "{want}");
    }
}

// frob:tests crates/frob-evidence/src/waiver.rs::check_reason
#[test]
fn a_thin_reason_is_refused_by_the_verb_and_by_the_close() {
    let dir = repo(&["independent-reviewer"], "approve");
    let id = bug(dir.path());
    let verb = waive(dir.path(), &id, "regression", "by hand", &[]);
    assert_eq!(
        error_code(&verb),
        "E-EVIDENCE-WAIVER-REASON",
        "{}",
        text(&verb)
    );
    assert_eq!(review_events(dir.path(), &id), 0);
    let closed = close(dir.path(), &id, "by hand");
    assert_eq!(code(&closed), 3, "{}", text(&closed));
    assert_eq!(error_code(&closed), "E-EVIDENCE-WAIVER-REASON");
}

// frob:tests crates/frob-pm/src/config.rs::PmEvidenceTable
#[test]
fn a_type_outside_waiver_review_closes_under_a_waiver_without_a_verdict() {
    let dir = repo(&["independent-reviewer"], "approve");
    common::set_waiver_review(dir.path(), &[]);
    git(
        dir.path(),
        &["commit", "-q", "-am", "ask no type for a waiver verdict"],
    );
    let id = bug(dir.path());
    let out = close(dir.path(), &id, "by hand");
    assert_eq!(code(&out), 0, "{}", text(&out));
}

// frob:ticket 01MBAGQFYMXX6WD8404GM1R757
// frob:tests crates/frob-evidence/src/waiver.rs::review_waiver
#[test]
fn a_base_without_a_review_runner_refuses_the_waiver_with_no_runner() {
    let dir = repo(&["independent-reviewer"], "approve");
    let toml = std::fs::read_to_string(dir.path().join("frob.toml")).expect("read");
    let cut = toml.find("\n[review]").expect("review table");
    std::fs::write(dir.path().join("frob.toml"), &toml[..cut]).expect("write");
    git(dir.path(), &["commit", "-q", "-am", "no review runner"]);
    let id = bug(dir.path());
    let out = waive(dir.path(), &id, "regression", REASON, &[]);
    assert_ne!(code(&out), 0, "{}", text(&out));
    assert_eq!(error_code(&out), "E-REVIEW-NO-RUNNER");
    assert_eq!(review_events(dir.path(), &id), 0);
}

// frob:tests crates/frob-evidence/src/verbs.rs::WaiveVerb
#[test]
fn waive_needs_review_and_a_kind_exactly_for_the_regression_scope() {
    let dir = repo(&["independent-reviewer"], "approve");
    let id = bug(dir.path());
    let no_review = frob(
        dir.path(),
        &[
            "ticket", "evidence", "waive", &id, "--scope", "evidence", "--reason", REASON,
        ],
    );
    assert_eq!(code(&no_review), 2, "{}", text(&no_review));
    let no_kind = frob(
        dir.path(),
        &[
            "ticket",
            "evidence",
            "waive",
            &id,
            "--scope",
            "regression",
            "--reason",
            REASON,
            "--review",
        ],
    );
    assert_eq!(code(&no_kind), 2, "{}", text(&no_kind));
    let kind_on_evidence = frob(
        dir.path(),
        &[
            "ticket", "evidence", "waive", &id, "--scope", "evidence", "--kind", "ci", "--reason",
            REASON, "--review",
        ],
    );
    assert_eq!(code(&kind_on_evidence), 2, "{}", text(&kind_on_evidence));
}

// frob:tests crates/gob-lock/src/review.rs::required_questions
#[test]
fn the_waiver_class_asks_the_kind_and_the_alternative() {
    let q = gob_lock::required_questions("waiver");
    assert!(q.contains(&"waiver.kind_right"), "{q:?}");
    assert!(q.contains(&"waiver.instead_cited"), "{q:?}");
    assert!(q.contains(&"q2_cheaper_fix"), "{q:?}");
}
