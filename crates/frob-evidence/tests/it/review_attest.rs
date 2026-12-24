//! `evidence add --provider attestation --review`: a listed reviewer agent attests through the shared review path.

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT

use std::path::Path;

use super::commit_provider::{commit_file, fixture};

const SCRIPT: &str = r#"import json, re, sys
text = sys.stdin.read()
digest = re.search(r"digest: ([0-9a-f]{64})", text).group(1)
cite = {"file": "data.txt", "line": 1, "text": "hello"}
mode = sys.argv[1]
def ans(q, r):
    return {"question": q, "reply": r, "cite": cite}
holds = "no" if mode == "reject" else "yes"
print(json.dumps({
    "packet": digest, "restated": "the criterion", "decision": "approved",
    "answers": [ans("q1_addressed", "no"), ans("q2_cheaper_fix", "no"),
                ans("attestation.criterion_holds", holds),
                ans("attestation.statement_matches_change", "yes")],
    "probes": {}, "reasons": "ok"}))
"#;

/// The ticket's work is on `main`; `main`'s frob.toml lists `listed` and runs the script in `mode` (none: no `[review]`).
fn setup(listed: &[&str], mode: Option<&str>) -> (tempfile::TempDir, String) {
    let (dir, handle, ulid) = fixture();
    let p = dir.path();
    std::fs::write(p.join("review.py"), SCRIPT).expect("script");
    let names = listed
        .iter()
        .map(|n| format!("\"{n}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let mut toml =
        format!("[tickets]\nref_mode = \"trunk\"\n[evidence]\nreviewer_agents = [{names}]\n");
    if let Some(mode) = mode {
        toml.push_str(&format!(
            "[review]\nreviewer = \"independent-reviewer\"\nrunner = [\"python\", \"review.py\", \"{mode}\"]\n"
        ));
    }
    commit_file(p, "frob.toml", &toml, &["config"]);
    commit_file(
        p,
        "f.txt",
        "one\n",
        &["work", &format!("Frob-Ticket: {ulid}")],
    );
    (dir, handle)
}

fn review(dir: &Path, handle: &str, extra: &[&str]) -> (i32, serde_json::Value, String) {
    let cli = frob_evidence::register(gob_cli::Cli::new("frob", "0"));
    let mut args = vec![
        "--json",
        "ticket",
        "evidence",
        "add",
        handle,
        "--provider",
        "attestation",
        "--review",
        "--statement",
        "the first criterion holds because f.txt carries the work",
        "--accepts",
        "1",
    ];
    args.extend_from_slice(extra);
    let (code, out, err) = gob_cli::run_for_test(&cli, &args, dir);
    let v = serde_json::from_str(&out).unwrap_or(serde_json::Value::Null);
    (code, v, format!("{out}{err}"))
}

// frob:tests crates/frob-evidence/src/review.rs::attest_by_review
#[test]
fn a_listed_reviewer_agent_attests_through_the_runner() {
    let (dir, handle) = setup(&["independent-reviewer"], Some("approve"));
    let (code, v, text) = review(dir.path(), &handle, &[]);
    assert_eq!(code, 0, "{text}");
    let rec = &v["data"]["record"];
    assert_eq!(rec["attestation"]["by"], "agent:independent-reviewer");
    assert_eq!(rec["provider"], "attestation");
    assert!(
        rec["inline"]
            .as_str()
            .unwrap_or_default()
            .contains("attestation.criterion_holds")
    );
}

// frob:tests crates/frob-evidence/src/review.rs::attest_by_review
#[test]
fn a_reviewer_that_authored_the_change_is_refused() {
    let (dir, handle) = setup(&["independent-reviewer", "test"], Some("approve"));
    let (code, _, text) = review(dir.path(), &handle, &["--reviewer", "test"]);
    assert_ne!(code, 0);
    assert!(text.contains("E-REVIEW-SELF"), "{text}");
}

// frob:tests crates/frob-evidence/src/review.rs::attest_by_review
#[test]
fn an_unlisted_reviewer_is_refused() {
    let (dir, handle) = setup(&["someone-else"], Some("approve"));
    let (code, _, text) = review(dir.path(), &handle, &[]);
    assert_ne!(code, 0);
    assert!(text.contains("E-REVIEW-NOT-LISTED"), "{text}");
}

// frob:tests crates/frob-evidence/src/review.rs::attest_by_review
#[test]
fn a_rejecting_verdict_writes_nothing() {
    let (dir, handle) = setup(&["independent-reviewer"], Some("reject"));
    let (code, _, text) = review(dir.path(), &handle, &[]);
    assert_ne!(code, 0);
    assert!(text.contains("E-REVIEW-REJECTED"), "{text}");
}

// frob:tests crates/frob-evidence/src/review.rs::attest_by_review
#[test]
fn no_configured_runner_is_refused() {
    let (dir, handle) = setup(&["independent-reviewer"], None);
    let (code, _, text) = review(dir.path(), &handle, &[]);
    assert_ne!(code, 0);
    assert!(text.contains("E-REVIEW-NO-RUNNER"), "{text}");
}

// frob:tests crates/frob-evidence/src/review.rs::attest_by_review
#[test]
fn review_needs_the_attestation_provider_and_a_criterion() {
    let (dir, handle) = setup(&["independent-reviewer"], Some("approve"));
    let cli = frob_evidence::register(gob_cli::Cli::new("frob", "0"));
    let (code, out, err) = gob_cli::run_for_test(
        &cli,
        &[
            "ticket",
            "evidence",
            "add",
            &handle,
            "--provider",
            "command",
            "--ref",
            "git status",
            "--accepts",
            "1",
            "--review",
        ],
        dir.path(),
    );
    assert_ne!(code, 0);
    assert!(format!("{out}{err}").contains("--review belongs to --provider attestation"));
}
