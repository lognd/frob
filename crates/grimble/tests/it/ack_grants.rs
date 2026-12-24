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

// frob:ticket 01MA5VEXCR9BQPCNGZMXKKZE1B
// The node is `authenticated`: any atom on a `trusted` node is grant-high (tier dual), which one reviewer agent does not meet.
const MODEL_NARROW: &str = "grimble = \"2\";\nmodule m;\nnode a : authenticated { owns \"src/**\";\nmay fs.read at \"src/lib.rs\"; }\nnode d : trusted { owns \"design/**\"; }\n";
const MODEL_WIDE: &str = "grimble = \"2\";\nmodule m;\nnode a : authenticated { owns \"src/**\";\nmay fs.read at \"src/**\"; }\nnode d : trusted { owns \"design/**\"; }\n";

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

use grimble::ack::Judged;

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

/// The packet digest of the pending grants, from a dry run (what an external reviewer reads).
fn packet_digest(d: &Path, reason: &str) -> String {
    let dry = ack_grants(
        d,
        &Presence::from_parts(false, false, |_| None),
        None,
        reason,
        "t",
        true,
    )
    .unwrap();
    dry.review_packet
        .expect("a packet to review")
        .lines()
        .find_map(|l| l.strip_prefix("digest: ").map(str::to_owned))
        .expect("digest line")
}

/// An approving verdict for `packet`, answering every grant question with a cite into `src/lib.rs`.
fn verdict_file(d: &Path, packet: &str) -> std::path::PathBuf {
    let answers = [
        ("q1_addressed", "no"),
        ("q2_cheaper_fix", "no"),
        ("grant.new_files", "yes"),
        ("grant.use_site", "yes"),
        ("grant.narrowest_selector", "yes"),
        ("grant.same_change_adds_use", "yes"),
    ]
    .map(|(q, a)| {
        format!(
            r#"{{"question":"{q}","reply":"{a}","cite":{{"file":"src/lib.rs","line":1,"text":"pub fn f() {{}}"}}}}"#
        )
    })
    .join(",");
    let f = d.join("verdict.json");
    std::fs::write(
        &f,
        format!(
            r#"{{"packet":"{packet}","restated":"grants fs.read to the loader","decision":"approved","answers":[{answers}],"probes":{{}},"reasons":"read it"}}"#
        ),
    )
    .unwrap();
    f
}

fn run_agent(
    d: &Path,
    who: &str,
    packet: &str,
    reason: &str,
) -> Result<grimble::ack::AckData, gob_cli::CliError> {
    let j = Judged {
        review: false,
        reviewer: Some(who.to_owned()),
        verdict_file: Some(verdict_file(d, packet)),
    };
    ack_grants(
        d,
        &Presence::from_parts(false, false, |_| None),
        Some(&j),
        reason,
        "2026-12-17T00:00:00Z",
        false,
    )
}

fn code(e: &gob_cli::CliError) -> String {
    e.to_string()
}

// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
// frob:tests crates/grimble/src/ack.rs::ack_grants
#[test]
fn a_listed_independent_reviewer_approves_and_is_marked_in_check_and_the_ledger() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let p = packet_digest(d, GOOD_REASON);
    let data = run_agent(d, "rev-a", &p, GOOD_REASON).unwrap();
    assert_eq!(data.reviewer_agent.as_deref(), Some("rev-a"));
    assert!(data.commit.is_some());
    let ledger = std::fs::read_to_string(d.join("grimble.grants.toml")).unwrap();
    assert!(ledger.contains("reviewer = \"agent:rev-a\""), "{ledger}");
    assert!(
        ledger.contains("reviewed = ") && ledger.contains("verdict = "),
        "{ledger}"
    );
    assert!(
        !ledger.contains("attester") && !ledger.contains("reviewed_digest"),
        "{ledger}"
    );
    assert!(cap005(d).is_empty(), "the approval counts");
    let (_, out, _) = run_for_test(&grimble::cli(), &["status", "--json"], d);
    assert!(out.contains("by agent:rev-a (reviewed "), "{out}");
}

// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
// frob:tests crates/grimble-bind/src/grant_ack.rs::counts
#[test]
fn a_legacy_digest_only_reviewer_row_no_longer_counts_with_the_default_policy() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let p = packet_digest(d, GOOD_REASON);
    run_agent(d, "rev-a", &p, GOOD_REASON).unwrap();
    assert!(cap005(d).is_empty());
    // Strip the verdict (and use the old names): the row is the digest-only review of before.
    let ledger = std::fs::read_to_string(d.join("grimble.grants.toml")).unwrap();
    let legacy: String = ledger
        .lines()
        .filter(|l| !l.starts_with("verdict = "))
        .map(|l| {
            l.replace("reviewer = ", "attester = ")
                .replace("reviewed = ", "reviewed_digest = ")
        })
        .collect::<Vec<_>>()
        .join("\n");
    write(d, "grimble.grants.toml", &legacy);
    git(d, &["commit", "-q", "-am", "legacy ledger"]);
    assert_eq!(
        cap005(d).len(),
        1,
        "a digest-only row no longer meets review"
    );
}

// frob:tests crates/grimble/src/ack.rs::ack_grants
#[test]
fn without_a_verdict_an_agent_is_still_refused_as_not_human() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let agent = Presence::from_parts(false, false, |_| None);
    let err = ack_grants(dir.path(), &agent, None, GOOD_REASON, "t", false).unwrap_err();
    assert!(code(&err).contains("E-ATTEST-NOT-HUMAN"));
}

// frob:tests crates/grimble/src/ack.rs::judge_grants
#[test]
fn an_unlisted_reviewer_name_is_refused() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let p = packet_digest(d, GOOD_REASON);
    let err = run_agent(d, "rev-z", &p, GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-NOT-LISTED"));
    assert!(!d.join("grimble.grants.toml").exists());
}

// frob:tests crates/grimble/src/ack.rs::judge_grants
#[test]
fn a_name_listed_only_in_an_uncommitted_frob_toml_is_refused() {
    let dir = agent_repo("Builder", "builder@example.com", &[]);
    let d = dir.path();
    let p = packet_digest(d, GOOD_REASON);
    write(
        d,
        "frob.toml",
        "[grimble]\nmodels = [\"design/m.grmb\"]\n[evidence]\nreviewer_agents = [\"rev-a\"]\n",
    );
    let err = run_agent(d, "rev-a", &p, GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-NOT-LISTED"));
}

// frob:tests crates/grimble/src/ack.rs::judge_grants
#[test]
fn a_verdict_of_an_earlier_state_is_void_after_the_grants_change() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let old = packet_digest(d, GOOD_REASON);
    write(d, "design/m.grmb", MODEL_WIDE);
    git(d, &["commit", "-q", "-am", "widen"]);
    let err = run_agent(d, "rev-a", &old, GOOD_REASON).unwrap_err();
    assert!(
        code(&err).contains("E-REVIEW-VERDICT-VOID"),
        "{}",
        code(&err)
    );
    let err = run_agent(d, "rev-a", "00ff", GOOD_REASON).unwrap_err();
    assert!(
        code(&err).contains("E-REVIEW-VERDICT-VOID"),
        "{}",
        code(&err)
    );
}

// frob:tests crates/gob-lock/src/review.rs::check_reason
#[test]
fn a_stock_or_empty_reason_is_refused() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let p = packet_digest(d, GOOD_REASON);
    for r in ["", "lgtm", "looks good to me", "reviewed and approved"] {
        let err = run_agent(d, "rev-a", &p, r).unwrap_err();
        assert!(code(&err).contains("E-REVIEW-REASON"), "{r}");
    }
}

// frob:tests crates/grimble/src/ack.rs::judge_grants
#[test]
fn the_author_cannot_review_its_own_change() {
    // The commit author is named rev-a, matching the reviewer.
    let dir = agent_repo("rev-a", "rev-a@example.com", &["rev-a"]);
    let d = dir.path();
    let p = packet_digest(d, GOOD_REASON);
    let err = run_agent(d, "rev-a", &p, GOOD_REASON).unwrap_err();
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
    let p = packet_digest(d, GOOD_REASON);
    let err = run_agent(d, "rev-a", &p, GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-SELF"));
}

// frob:tests crates/gob-review/src/authors.rs::authors_of
#[test]
fn the_session_identity_cannot_review_what_it_runs_against() {
    let dir = agent_repo("Builder", "builder@example.com", &["Session"]);
    let d = dir.path();
    let p = packet_digest(d, GOOD_REASON);
    let err = run_agent(d, "Session", &p, GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-SELF"));
}

// frob:tests crates/gob-review/src/authors.rs::authors_of
#[test]
fn uncommitted_grant_sources_fail_closed() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    write(d, "design/m.grmb", MODEL_WIDE);
    let p = packet_digest(d, GOOD_REASON);
    let err = run_agent(d, "rev-a", &p, GOOD_REASON).unwrap_err();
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
    let p = packet_digest(d, GOOD_REASON);
    // Not a repository: the committed list is empty, so the agent is refused as unlisted first.
    assert!(run_agent(d, "rev-a", &p, GOOD_REASON).is_err());
}

// frob:tests crates/grimble/src/approve.rs::Approve
#[test]
fn the_removed_reviewer_agent_flags_are_unknown_to_the_cli() {
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    for flags in [["--reviewer-agent", "rev-a"], ["--reviewed-digest", "ab"]] {
        let output = assert_cmd::Command::cargo_bin("grimble")
            .unwrap()
            .args([
                "approve",
                "grants",
                flags[0],
                flags[1],
                "--reason",
                GOOD_REASON,
                "--json",
            ])
            .current_dir(dir.path())
            .output()
            .unwrap();
        assert_ne!(output.status.code(), Some(0), "{flags:?}");
    }
}

// frob:tests crates/grimble/src/approve.rs::Approve
#[test]
fn the_cli_refuses_a_reviewer_without_a_listed_name() {
    let dir = agent_repo("Builder", "builder@example.com", &[]);
    let output = assert_cmd::Command::cargo_bin("grimble")
        .unwrap()
        .args([
            "approve",
            "grants",
            "--reviewer",
            "rev-a",
            "--verdict",
            "verdict.json",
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

// frob:tests crates/grimble/src/ack.rs::judge_grants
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
    let p = packet_digest(d, GOOD_REASON);
    let err = run_agent(d, "rev-a", &p, GOOD_REASON).unwrap_err();
    assert!(code(&err).contains("E-REVIEW-NOT-LISTED"), "{}", code(&err));
}

// frob:tests crates/grimble/src/ack.rs::judge_grants
#[test]
fn grimble_refuses_the_shared_review_cases_with_the_codes_frob_ack_uses() {
    // The same inputs are in `frob-ack` tests/it/review.rs (`frob_ack_refuses_...`).
    let dir = agent_repo("Builder", "builder@example.com", &["rev-a"]);
    let d = dir.path();
    let p = packet_digest(d, GOOD_REASON);
    let cases = [("nobody", GOOD_REASON), ("rev-a", "lgtm")];
    let got: Vec<String> = cases
        .iter()
        .map(|(who, r)| {
            let e = run_agent(d, who, &p, r).unwrap_err().to_string();
            e.split_whitespace()
                .find(|w| w.starts_with("E-REVIEW-"))
                .unwrap_or("?")
                .trim_end_matches(':')
                .to_owned()
        })
        .collect();
    assert_eq!(got, ["E-REVIEW-NOT-LISTED", "E-REVIEW-REASON"]);
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:tests crates/grimble/src/ack.rs::reviewable
#[test]
fn under_the_default_key_floor_no_reviewer_pair_can_meet_dual() {
    let dir = dual_repo(&[("rev-a", "m1"), ("rev-b", "m2")], false);
    let d = dir.path();
    let p = packet_digest(d, GOOD_REASON);
    let e = run_agent(d, "rev-a", &p, GOOD_REASON).unwrap_err();
    assert!(code(&e).contains("E-REVIEW-DUAL-UNREACHABLE"), "{e}");
    assert!(code(&e).contains("`key`"), "{e}");
    assert!(!d.join("grimble.grants.toml").exists(), "nothing written");
}

/// `agent_repo` whose node `a` is `trusted` (so its grant is grant-high, tier `dual`), listing each
/// `(reviewer, model)` as a reviewer agent and an `[[approval.principal]]`; `process_floor` lowers
/// the `dual` assurance floor to `process` on the base branch.
fn dual_repo(reviewers: &[(&str, &str)], process_floor: bool) -> tempfile::TempDir {
    let names: Vec<&str> = reviewers.iter().map(|(n, _)| *n).collect();
    let dir = agent_repo("Builder", "builder@example.com", &names);
    let d = dir.path();
    let mut toml = std::fs::read_to_string(d.join("frob.toml")).unwrap();
    toml.push_str("[approval]\n");
    if process_floor {
        toml.push_str("assurance = { dual = \"process\" }\n");
    }
    for (n, m) in reviewers {
        toml.push_str(&dual_principal(n, m));
    }
    write(d, "frob.toml", &toml);
    write(
        d,
        "design/m.grmb",
        &MODEL_NARROW.replace("node a : authenticated", "node a : trusted"),
    );
    git(d, &["commit", "-q", "-am", "trusted node, dual policy"]);
    dir
}

/// A verdict for `packet` from `who` with `decision`, at `verdict.json`.
fn vote(d: &Path, who: &str, decision: &str) -> grimble::ack::Judged {
    let p = packet_digest(d, GOOD_REASON);
    let f = verdict_file(d, &p);
    let text = std::fs::read_to_string(&f)
        .unwrap()
        .replace(
            "\"decision\":\"approved\"",
            &format!("\"decision\":\"{decision}\""),
        )
        .replace(
            "\"reasons\":\"read it\"",
            &format!("\"reasons\":\"read by {who}\""),
        );
    std::fs::write(&f, text).unwrap();
    Judged {
        review: false,
        reviewer: Some(who.to_owned()),
        verdict_file: Some(f),
    }
}

fn cast(d: &Path, who: &str, decision: &str) -> Result<grimble::ack::AckData, gob_cli::CliError> {
    let j = vote(d, who, decision);
    ack_grants(
        d,
        &Presence::from_parts(false, false, |_| None),
        Some(&j),
        GOOD_REASON,
        "2026-12-19T00:00:00Z",
        false,
    )
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:tests crates/grimble/src/ack.rs::ack_grants
// frob:tests crates/grimble-bind/src/grant_ack.rs::Pending.identity
// frob:tests crates/grimble-bind/src/grant_ack.rs::Pending.fingerprint
// frob:tests crates/grimble-bind/src/grant_ack.rs::approve_with
#[test]
fn two_reviewers_with_different_models_meet_dual_and_the_first_reads_under_tier() {
    let dir = dual_repo(&[("rev-a", "m1"), ("rev-b", "m2")], true);
    let d = dir.path();
    cast(d, "rev-a", "approved").unwrap();
    let ledger = std::fs::read_to_string(d.join("grimble.grants.toml")).unwrap();
    assert!(ledger.contains("model = \"m1\""), "{ledger}");
    let found = cap005(d);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("under-tier"), "{found:?}");
    assert!(
        found[0].contains("--reviewer NAME"),
        "a next command: {found:?}"
    );
    cast(d, "rev-b", "approved").unwrap();
    let ledger = std::fs::read_to_string(d.join("grimble.grants.toml")).unwrap();
    assert!(
        ledger.contains("agent:rev-a") && ledger.contains("agent:rev-b"),
        "the first vote is kept: {ledger}"
    );
    assert!(cap005(d).is_empty(), "dual is met");
}

// frob:tests crates/grimble/src/ack.rs::ack_grants
#[test]
fn a_grant_of_code_eval_needs_two_reviewers_on_a_node_that_is_not_trusted() {
    let dir = dual_repo(&[("rev-a", "m1"), ("rev-b", "m2")], true);
    let d = dir.path();
    write(
        d,
        "design/m.grmb",
        &MODEL_NARROW.replace("may fs.read", "may code.eval"),
    );
    git(
        d,
        &["commit", "-q", "-am", "code.eval on an authenticated node"],
    );
    cast(d, "rev-a", "approved").unwrap();
    let found = cap005(d);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("under-tier"), "{found:?}");
    cast(d, "rev-b", "approved").unwrap();
    assert!(cap005(d).is_empty(), "the second reviewer meets dual");
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:tests crates/grimble/src/ack.rs::reviewable
// frob:tests crates/grimble/src/ack.rs::DualGate
#[test]
fn two_sessions_of_one_model_do_not_meet_dual() {
    let dir = dual_repo(&[("rev-a", "m1"), ("rev-b", "m2"), ("rev-c", "m1")], true);
    let d = dir.path();
    cast(d, "rev-a", "approved").unwrap();
    let e = cast(d, "rev-c", "approved").unwrap_err();
    assert!(code(&e).contains("E-REVIEW-SAME-MODEL"), "{e}");
    let e = cast(d, "rev-a", "approved").unwrap_err();
    assert!(code(&e).contains("E-REVIEW-SAME-PRINCIPAL"), "{e}");
    let found = cap005(d);
    assert!(
        found.len() == 1 && found[0].contains("under-tier"),
        "{found:?}"
    );
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:tests crates/grimble/src/ack.rs::record_rejection
#[test]
fn disagreement_is_recorded_and_only_a_human_resolves_it() {
    let dir = dual_repo(&[("rev-a", "m1"), ("rev-b", "m2"), ("rev-c", "m3")], true);
    let d = dir.path();
    cast(d, "rev-a", "approved").unwrap();
    let e = cast(d, "rev-b", "rejected").unwrap_err();
    assert!(code(&e).contains("E-REVIEW-DISAGREE"), "{e}");
    let found = cap005(d);
    assert!(
        found.len() == 1 && found[0].contains("escalated"),
        "{found:?}"
    );
    let e = cast(d, "rev-c", "approved").unwrap_err();
    assert!(
        code(&e).contains("E-REVIEW-ESCALATED"),
        "a third reviewer cannot outvote: {e}"
    );
    git(d, &["config", "user.email", "me@example.com"]);
    ack_grants(
        d,
        &Presence::interactive(),
        None,
        GOOD_REASON,
        "2026-12-19T01:00:00Z",
        false,
    )
    .unwrap();
    assert!(cap005(d).is_empty(), "a human meets dual");
}

/// One `[[approval.principal]]` table naming reviewer `n` with model `m`.
fn dual_principal(n: &str, m: &str) -> String {
    [
        "[[approval.principal]]\nid = \"",
        n,
        "\"\nclass = \"reviewer\"\nmodel = \"",
        m,
        "\"\n",
    ]
    .concat()
}
