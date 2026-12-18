//! `grimble approve grants` and CAP005 through the real CLI: a new or widened `may` grant is a
//! finding of `grimble check` until a listed attester approves it; an agent or a stranger is
//! refused.

// frob:ticket 01M4GYBNW01DT1MJ6NJN2GX6NN

use std::path::Path;
use std::process::Command;

use gob_cli::Presence;
use gob_cli::run_for_test;
use grimble::ack::ack_grants;
use grimble::presence::authorize;
use serde_json::Value;

const MODEL_NARROW: &str = "grimble = \"2\";\nmodule m;\nnode a : trusted { owns \"src/**\";\nmay fs.read at \"src/lib.rs\"; }\nnode d : trusted { owns \"design/**\"; }\n";
const MODEL_WIDE: &str = "grimble = \"2\";\nmodule m;\nnode a : trusted { owns \"src/**\";\nmay fs.read at \"src/**\"; }\nnode d : trusted { owns \"design/**\"; }\n";

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn git(dir: &Path, args: &[&str]) {
    let st = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git runs");
    assert!(st.success(), "git {args:?}");
}

/// A git repository whose user is `email`, holding `model` and two sources.
fn repo(email: &str, model: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git(d, &["init", "-q", "-b", "main"]);
    git(d, &["config", "user.email", email]);
    git(d, &["config", "user.name", "Me"]);
    write(
        d,
        "frob.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n[evidence]\nattesters = [\"me@example.com\"]\n",
    );
    write(d, "design/m.grmb", model);
    write(d, "src/lib.rs", "pub fn f() {}\n");
    write(d, "src/loose.rs", "pub fn g() {}\n");
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "base"]);
    dir
}

fn cap005(dir: &Path) -> Vec<String> {
    let (_, out, _) = run_for_test(&grimble::cli(), &["check", "--json"], dir);
    let env: Value = serde_json::from_str(&out).unwrap_or(Value::Null);
    env["data"]["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["rule"] == "CAP005")
        .map(|f| f["message"].as_str().unwrap_or_default().to_owned())
        .collect()
}

// frob:tests crates/grimble/src/ack.rs::ack_grants
#[test]
fn check_names_a_widened_grant_until_an_attester_acks_it() {
    let dir = repo("me@example.com", MODEL_NARROW);
    let d = dir.path();
    let human = Presence::interactive();
    let first = ack_grants(
        d,
        &human,
        None,
        "initial grants",
        "2026-10-02T00:00:00Z",
        false,
    )
    .unwrap();
    assert_eq!(first.grants.len(), 1, "{first:?}");
    assert!(first.commit.is_some(), "the ledger is committed");
    assert!(cap005(d).is_empty());

    write(d, "design/m.grmb", MODEL_WIDE);
    git(d, &["commit", "-q", "-am", "widen"]);
    let found = cap005(d);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("fs.read at \"src/**\""), "{found:?}");

    let dry = ack_grants(d, &human, None, "ok", "2026-10-03T00:00:00Z", true).unwrap();
    assert_eq!(dry.grants.len(), 1);
    assert_eq!(cap005(d).len(), 1, "a dry run approves nothing");

    ack_grants(
        d,
        &human,
        None,
        "reviewed the widening",
        "2026-10-03T00:00:00Z",
        false,
    )
    .unwrap();
    assert!(cap005(d).is_empty());

    write(d, "design/m.grmb", MODEL_NARROW);
    git(d, &["commit", "-q", "-am", "narrow"]);
    assert!(cap005(d).is_empty(), "narrowing needs no ack");
}

// frob:tests crates/grimble/src/ack.rs::ack_grants
#[test]
fn a_stranger_may_not_approve_grants() {
    let dir = repo("stranger@example.com", MODEL_NARROW);
    let err = ack_grants(
        dir.path(),
        &Presence::interactive(),
        None,
        "why",
        "2026-10-02T00:00:00Z",
        false,
    )
    .unwrap_err();
    assert!(err.to_string().contains("E-ATTEST-NOT-ATTESTER"), "{err}");
    assert!(!dir.path().join("grimble.grants.toml").exists());
}

// frob:tests crates/grimble/src/ack.rs::ack_grants
#[test]
fn an_agent_may_preview_pending_grants_with_a_dry_run() {
    let dir = repo("stranger@example.com", MODEL_NARROW);
    let agent = Presence::from_parts(false, false, |_| None);
    let data = ack_grants(
        dir.path(),
        &agent,
        None,
        "why",
        "2026-10-02T00:00:00Z",
        true,
    )
    .unwrap();
    assert_eq!(data.grants.len(), 1, "{:?}", data.grants);
    assert!(data.dry_run);
    assert!(!dir.path().join("grimble.grants.toml").exists());
    let refused = ack_grants(
        dir.path(),
        &agent,
        None,
        "why",
        "2026-10-02T00:00:00Z",
        false,
    );
    assert!(refused.is_err(), "a real ack is still refused for an agent");
}

// frob:tests crates/grimble/src/presence.rs::authorize
#[test]
fn an_agent_or_a_pipe_is_refused_as_not_human() {
    let attesters = vec!["me@example.com".to_owned()];
    let piped = Presence::from_parts(false, false, |_| None);
    let err = authorize(&piped, Some("me@example.com"), &attesters).unwrap_err();
    assert!(err.to_string().contains("E-ATTEST-NOT-HUMAN"), "{err}");

    let agent = Presence::from_parts(true, true, |k| (k == "CLAUDECODE").then(|| "1".to_owned()));
    let err = authorize(&agent, Some("me@example.com"), &attesters).unwrap_err();
    assert!(err.to_string().contains("CLAUDECODE"), "{err}");

    let ok = authorize(&Presence::interactive(), Some("me@example.com"), &attesters).unwrap();
    assert_eq!(ok, "me@example.com");
    let none = authorize(&Presence::interactive(), None, &attesters).unwrap_err();
    assert!(none.to_string().contains("E-ATTEST-NOT-ATTESTER"), "{none}");
    let empty = authorize(&Presence::interactive(), Some("me@example.com"), &[]).unwrap_err();
    assert!(empty.to_string().contains("empty"), "{empty}");
}

// frob:tests crates/grimble/src/approve.rs::Approve
#[test]
fn the_cli_refuses_ack_grants_without_a_terminal() {
    let dir = repo("me@example.com", MODEL_NARROW);
    // The real binary with piped streams and no terminal, so the result never depends on the runner.
    let output = assert_cmd::Command::cargo_bin("grimble")
        .unwrap()
        .args(["approve", "grants", "--reason", "why", "--json"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_ne!(output.status.code(), Some(0), "{text}");
    assert!(text.contains("E-ATTEST-NOT-HUMAN"), "{text}");
    assert!(!dir.path().join("grimble.grants.toml").exists());
}

// frob:tests crates/gob-cli/src/presence.rs::Presence.detect
#[test]
fn detect_reads_the_real_streams_and_environment() {
    use std::io::IsTerminal;
    let detected = Presence::detect();
    let expected = Presence::from_parts(
        std::io::stdin().is_terminal(),
        std::io::stdout().is_terminal(),
        |name| std::env::var(name).ok(),
    );
    assert_eq!(detected, expected);
}

// ---- reviewer agent approvals (ticket 01MA0G55T476Y9B63SQ63D9BSC) ----

use grimble::agent_review::AgentReview;

const GOOD_REASON: &str =
    "fs.read at src/lib.rs is needed by the loader in parse.rs and the selector is the narrowest";

/// `repo()` with `rev-a` listed under `[evidence] reviewer_agents`, committed, and a model authored by `author`.
fn agent_repo(author_name: &str, author_email: &str, listed: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git(d, &["init", "-q", "-b", "main"]);
    git(d, &["config", "user.email", "session@example.com"]);
    git(d, &["config", "user.name", "Session"]);
    let names: Vec<String> = listed.iter().map(|n| format!("\"{n}\"")).collect();
    write(
        d,
        "frob.toml",
        &format!(
            "[grimble]\nmodels = [\"design/m.grmb\"]\n[evidence]\nattesters = [\"me@example.com\"]\nreviewer_agents = [{}]\n",
            names.join(", ")
        ),
    );
    write(d, "design/m.grmb", MODEL_NARROW);
    write(d, "src/lib.rs", "pub fn f() {}\n");
    git(d, &["add", "-A"]);
    git(
        d,
        &[
            "-c",
            &format!("user.name={author_name}"),
            "-c",
            &format!("user.email={author_email}"),
            "commit",
            "-q",
            "-m",
            "base",
        ],
    );
    dir
}

fn digest_of(d: &Path) -> String {
    let dry = ack_grants(
        d,
        &Presence::from_parts(false, false, |_| None),
        None,
        "r",
        "t",
        true,
    )
    .unwrap();
    assert!(!dry.digest.is_empty());
    dry.digest
}

fn review(name: &str, digest: &str) -> AgentReview {
    AgentReview {
        name: name.to_owned(),
        digest: Some(digest.to_owned()),
    }
}

fn run_agent(
    d: &Path,
    a: &AgentReview,
    reason: &str,
) -> Result<grimble::ack::AckData, gob_cli::CliError> {
    ack_grants(
        d,
        &Presence::from_parts(false, false, |_| None),
        Some(a),
        reason,
        "2026-12-17T00:00:00Z",
        false,
    )
}

fn code(e: &gob_cli::CliError) -> String {
    e.to_string()
}

// frob:tests crates/grimble/src/agent_review.rs::authorize_agent
#[test]
fn a_listed_independent_reviewer_agent_approves_and_is_marked_in_check_and_the_ledger() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let digest = digest_of(d);
    let data = run_agent(d, &review("rev-a", &digest), GOOD_REASON).unwrap();
    assert_eq!(data.reviewer_agent.as_deref(), Some("rev-a"));
    assert!(data.commit.is_some());
    let ledger = std::fs::read_to_string(d.join("grimble.grants.toml")).unwrap();
    assert!(ledger.contains("attester = \"agent:rev-a\""), "{ledger}");
    assert!(
        ledger.contains(&format!("reviewed_digest = \"{digest}\"")),
        "{ledger}"
    );
    assert!(cap005(d).is_empty(), "the approval counts");
    let (_, out, _) = run_for_test(&grimble::cli(), &["status", "--json"], d);
    assert!(out.contains("by agent:rev-a (digest "), "{out}");
}

// frob:tests crates/grimble/src/agent_review.rs::authorize_agent
#[test]
fn without_the_flag_an_agent_is_still_refused_as_not_human() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let agent = Presence::from_parts(false, false, |_| None);
    let err = ack_grants(dir.path(), &agent, None, GOOD_REASON, "t", false).unwrap_err();
    assert!(code(&err).contains("E-ATTEST-NOT-HUMAN"));
}

// frob:tests crates/grimble/src/agent_review.rs::authorize_agent
#[test]
fn an_unlisted_reviewer_name_is_refused() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let digest = digest_of(d);
    let err = run_agent(d, &review("rev-z", &digest), GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-NOT-LISTED"));
    assert!(!d.join("grimble.grants.toml").exists());
}

// frob:tests crates/grimble/src/agent_review.rs::authorize_agent
#[test]
fn a_name_listed_only_in_an_uncommitted_frob_toml_is_refused() {
    let dir = agent_repo("Builder", "builder@example.com", &[]);
    let d = dir.path();
    let digest = digest_of(d);
    write(
        d,
        "frob.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n[evidence]\nreviewer_agents = [\"rev-a\"]\n",
    );
    let err = run_agent(d, &review("rev-a", &digest), GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-NOT-LISTED"));
}

// frob:tests crates/grimble/src/agent_review.rs::authorize_agent
#[test]
fn a_missing_or_wrong_digest_is_refused() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let missing = AgentReview {
        name: "rev-a".into(),
        digest: None,
    };
    assert!(code(&run_agent(d, &missing, GOOD_REASON).unwrap_err()).contains("E-REVIEW-DIGEST"));
    let wrong = review("rev-a", "00ff");
    assert!(code(&run_agent(d, &wrong, GOOD_REASON).unwrap_err()).contains("E-REVIEW-DIGEST"));
}

// frob:tests crates/grimble/src/agent_review.rs::authorize_agent
#[test]
fn a_digest_of_an_earlier_state_is_refused_after_the_grants_change() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let old = digest_of(d);
    write(d, "design/m.grmb", MODEL_WIDE);
    git(d, &["commit", "-q", "-am", "widen"]);
    let err = run_agent(d, &review("rev-a", &old), GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-DIGEST"));
}

// frob:tests crates/gob-lock/src/review.rs::check_reason
#[test]
fn a_stock_or_empty_reason_is_refused() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let digest = digest_of(d);
    for r in ["", "lgtm", "looks good to me", "reviewed and approved"] {
        let err = run_agent(d, &review("rev-a", &digest), r).unwrap_err();
        assert!(code(&err).contains("E-REVIEW-REASON"), "{r}");
    }
}

// frob:tests crates/grimble/src/agent_review.rs::authorize_agent
#[test]
fn the_author_cannot_review_its_own_change() {
    // The commit author is named rev-a, matching the reviewer.
    let dir = agent_repo("rev-a", "rev-a@example.com", &["rev-a"]);
    let d = dir.path();
    let digest = digest_of(d);
    let err = run_agent(d, &review("rev-a", &digest), GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-SELF"));
}

// frob:tests crates/gob-review/src/authors.rs::authors_of
#[test]
fn a_co_author_trailer_makes_the_reviewer_an_author() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    write(d, "design/m.grmb", MODEL_WIDE);
    git(
        d,
        &[
            "commit",
            "-q",
            "-am",
            "widen\n\nCo-Authored-By: rev-a <noreply@example.com>",
        ],
    );
    let digest = digest_of(d);
    let err = run_agent(d, &review("rev-a", &digest), GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-SELF"));
}

// frob:tests crates/gob-review/src/authors.rs::authors_of
#[test]
fn the_session_identity_cannot_review_what_it_runs_against() {
    let dir = agent_repo("Builder", "builder@example.com", &["Session"]);
    let d = dir.path();
    let digest = digest_of(d);
    let err = run_agent(d, &review("Session", &digest), GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-SELF"));
}

// frob:tests crates/gob-review/src/authors.rs::authors_of
#[test]
fn uncommitted_grant_sources_fail_closed() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    write(d, "design/m.grmb", MODEL_WIDE);
    let digest = digest_of(d);
    let err = run_agent(d, &review("rev-a", &digest), GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-AUTHOR-UNKNOWN"));
}

// frob:tests crates/gob-review/src/authors.rs::authors_of
#[test]
fn a_directory_that_is_not_a_repository_cannot_name_an_author() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    write(
        d,
        "frob.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n[evidence]\nreviewer_agents = [\"rev-a\"]\n",
    );
    write(d, "design/m.grmb", MODEL_NARROW);
    write(d, "src/lib.rs", "pub fn f() {}\n");
    let digest = digest_of(d);
    // Not a repository: the committed list is empty, so the agent is refused as unlisted first.
    assert!(run_agent(d, &review("rev-a", &digest), GOOD_REASON).is_err());
}

// frob:tests crates/grimble/src/approve.rs::Approve
#[test]
fn the_cli_requires_grants_for_the_reviewer_flags() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let output = assert_cmd::Command::cargo_bin("grimble")
        .unwrap()
        .args([
            "ack",
            "--reviewer-agent",
            "rev-a",
            "--reason",
            "x",
            "--json",
        ])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_ne!(output.status.code(), Some(0));
}

// frob:tests crates/grimble/src/approve.rs::Approve
#[test]
fn the_cli_refuses_an_agent_without_a_listed_name() {
    let dir = agent_repo("Builder", "builder@example.com", &[]);
    let output = assert_cmd::Command::cargo_bin("grimble")
        .unwrap()
        .args([
            "approve",
            "grants",
            "--reviewer-agent",
            "rev-a",
            "--reviewed-digest",
            "ab",
            "--reason",
            GOOD_REASON,
            "--json",
        ])
        .current_dir(dir.path())
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_ne!(output.status.code(), Some(0), "{text}");
    assert!(text.contains("E-REVIEW-NOT-LISTED"), "{text}");
}

// frob:tests crates/grimble/src/agent_review.rs::authorize_agent
#[test]
fn a_reviewer_listed_only_by_a_branch_commit_is_refused() {
    let dir = agent_repo("Builder", "builder@example.com", &[]);
    let d = dir.path();
    git(d, &["switch", "-q", "-c", "feat"]);
    write(
        d,
        "frob.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n[evidence]\nattesters = [\"me@example.com\"]\nreviewer_agents = [\"rev-a\"]\n",
    );
    git(d, &["commit", "-q", "-am", "list my own reviewer"]);
    let digest = digest_of(d);
    let err = run_agent(d, &review("rev-a", &digest), GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-NOT-LISTED"), "{}", code(&err));
}

// frob:tests crates/grimble/src/agent_review.rs::authorize_agent
#[test]
fn grimble_refuses_the_shared_review_cases_with_the_codes_frob_ack_uses() {
    // The same four inputs are in `frob-ack` tests/it/review.rs (`frob_ack_refuses_...`).
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let digest = digest_of(d);
    let cases = [
        (review("nobody", &digest), GOOD_REASON),
        (review("rev-a", &digest), "lgtm"),
        (review("rev-a", "not-the-digest"), GOOD_REASON),
    ];
    let got: Vec<String> = cases
        .iter()
        .map(|(a, r)| {
            let e = run_agent(d, a, r).unwrap_err().to_string();
            e.split_whitespace()
                .find(|w| w.starts_with("E-REVIEW-"))
                .unwrap_or("?")
                .trim_end_matches(':')
                .to_owned()
        })
        .collect();
    assert_eq!(
        got,
        ["E-REVIEW-NOT-LISTED", "E-REVIEW-REASON", "E-REVIEW-DIGEST"]
    );
}
