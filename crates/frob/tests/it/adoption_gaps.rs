//! Adoption gaps (`docs/design/shared/adoption.md` AD1): `class: gap` entries in `next[]`, never findings.

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0

use crate::common;

use std::collections::BTreeSet;
use std::path::Path;

use frob_check::adoption::{Facts, GAP_CLASS, detect_from};
use serde_json::Value;

/// The probed facts that raise `ADOPT002`, `ADOPT005` and `ADOPT008`.
fn loud_probed() -> gob_check::adoption_probe::Probed {
    use gob_check::adoption_probe::{Activity, CheckTally, Probed};
    Probed {
        test_files: 4,
        model_files: 1,
        activity: Activity {
            authors: 2,
            ..Activity::default()
        },
        tally: CheckTally {
            errors: 3,
            top_rule: "DOC001".to_owned(),
        },
        ..Probed::default()
    }
}

/// Facts that raise all ten gaps.
fn loud_facts() -> Facts {
    let mut files: Vec<String> = (0..6).map(|i| format!("src/m{i}.rs")).collect();
    files.extend(["Cargo.lock", "a.css", "b.css", "c.tsx"].map(str::to_owned));
    Facts {
        files,
        markers: BTreeSet::new(),
        workflows: vec![(
            ".github/workflows/ci.yml".to_owned(),
            "run: make".to_owned(),
        )],
        harness: BTreeSet::from([".claude".to_owned(), "AGENTS.md".to_owned()]),
        doc_symbols: 12,
        release_tags: 2,
        probed: loud_probed(),
        ..Facts::default()
    }
}

/// Every setup gap `ADOPT000` can raise, one per missing piece.
fn setup_gaps() -> Vec<frob_check::adoption::Gap> {
    use gob_check::adoption::{Setup, setup_gap};
    [
        Setup::NoRepo,
        Setup::NoName,
        Setup::NoEmail,
        Setup::NoCommit,
        Setup::NoConfig,
        Setup::Ready,
    ]
    .iter()
    .filter_map(setup_gap)
    .collect()
}

/// The CLI and tutorial topics of `product`.
fn product_of(product: &str) -> (gob_cli::Cli, &'static [gob_cli::TopicFile]) {
    match product {
        "frob" => (frob_cli::cli(), frob_cli::tutorial_cmd::TOPICS),
        "grimble" => (grimble::cli(), grimble::tutorial_cmd::TOPICS),
        "crunk" => (crunk::cli(), crunk::tutorial_cmd::TOPICS),
        other => panic!("unknown product {other}"),
    }
}

// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
#[test]
fn the_loud_facts_raise_the_ten_adoption_gaps() {
    let gaps = detect_from(&loud_facts(), &BTreeSet::new());
    let ids: Vec<&str> = gaps.iter().map(|g| g.rule.as_str()).collect();
    assert_eq!(
        ids,
        [
            "ADOPT001", "ADOPT002", "ADOPT003", "ADOPT004", "ADOPT005", "ADOPT006", "ADOPT007",
            "ADOPT008", "ADOPT009", "ADOPT010"
        ]
    );
}

// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
#[test]
fn setup_raises_one_gap_per_missing_piece() {
    assert_eq!(setup_gaps().len(), 5, "one setup gap per missing piece");
}

/// Every adoption gap and every setup gap.
fn all_gaps() -> Vec<frob_check::adoption::Gap> {
    let mut gaps = detect_from(&loud_facts(), &BTreeSet::new());
    gaps.extend(setup_gaps());
    gaps
}

/// The command of `gap` is a real verb and flag of its product (git commands are fixed strings
/// proved by the journey test, so only their shape is checked).
fn assert_command_is_real(gap: &frob_check::adoption::Gap) {
    if gap.command.product == "git" {
        assert!(gap.run.starts_with("git "), "{}", gap.run);
        return;
    }
    let (cli, _) = product_of(&gap.command.product);
    cli.check_remedy(&gap.command)
        .unwrap_or_else(|why| panic!("{}: `{}`: {why}", gap.rule, gap.run));
}

/// The tutorial topic of `gap` exists in its product.
fn assert_topic_exists(gap: &frob_check::adoption::Gap) {
    let (_, topics) = product_of(&gap.topic.product);
    assert!(
        topics.iter().any(|(id, _)| *id == gap.topic.id),
        "{}: no tutorial topic `{}`",
        gap.rule,
        gap.run
    );
}

// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
// frob:tests Cli.check_remedy
#[test]
fn every_gap_command_names_a_real_verb_and_flag() {
    for gap in all_gaps() {
        assert_command_is_real(&gap);
    }
}

// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
#[test]
fn every_gap_topic_exists() {
    for gap in all_gaps() {
        assert_topic_exists(&gap);
    }
}

// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
#[test]
fn every_gap_is_a_gap_class_entry_with_a_rule_page_and_a_fact() {
    let registry = gob_rules::Registry::global();
    for gap in all_gaps() {
        assert_eq!(gap.class, GAP_CLASS);
        assert!(
            registry.by_id(&gap.rule).is_some(),
            "{} has no rule page",
            gap.rule
        );
        assert!(!gap.fact.is_empty());
    }
}

fn frob_in(dir: &Path, args: &[&str]) -> std::process::Output {
    common::frob_command()
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run frob")
}

/// A configured git repository holding a lockfile and a CI workflow: two gaps, no finding.
fn gap_repo(config: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    let init = gob_exec::Runner::new(gob_exec::Limits { jobs: 1 })
        .run(&gob_exec::Spec {
            program: gob_exec::Program::Git,
            args: vec!["init".to_owned(), "-q".to_owned()],
            cwd: Some(root.to_path_buf()),
            env: Vec::new(),
            timeout: std::time::Duration::from_secs(30),
            capture: true,
        })
        .expect("git init");
    assert_eq!(init.status, gob_exec::Outcome::Exited(0));
    std::fs::write(root.join("frob.toml"), config).expect("frob.toml");
    std::fs::write(root.join("Cargo.lock"), "").expect("lock");
    std::fs::create_dir_all(root.join(".github/workflows")).expect("mkdir");
    std::fs::write(root.join(".github/workflows/ci.yml"), "run: make\n").expect("workflow");
    dir
}

#[test]
fn gaps_ride_next_and_never_fail_the_check_or_enter_findings() {
    let dir = gap_repo("");
    let out = frob_in(dir.path(), &["check", "--json", "--skip-tools"]);
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    let next = v["data"]["next"].as_array().expect("next array");
    let rules: Vec<&str> = next.iter().filter_map(|g| g["rule"].as_str()).collect();
    assert_eq!(rules, ["ADOPT003", "ADOPT004"]);
    assert!(next.iter().all(|g| g["class"] == "gap"));
    assert_eq!(next[0]["run"], "grimble vet");
    let ids: Vec<&str> = v["data"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["rule"].as_str())
        .collect();
    assert!(
        ids.iter().all(|id| !id.starts_with("ADOPT")),
        "gaps are never findings: {ids:?}"
    );
    assert_eq!(v["data"]["counts"]["error"], 0);
    assert_eq!(v["data"]["required_unresolved"], 0);
}

#[test]
fn a_rule_switched_off_in_frob_toml_is_not_detected() {
    let dir = gap_repo("[rules.ADOPT003]\nseverity = \"off\"\nreason = \"no third-party deps\"\n");
    let out = frob_in(dir.path(), &["check", "--json", "--skip-tools"]);
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    let rules: Vec<&str> = v["data"]["next"]
        .as_array()
        .expect("next array")
        .iter()
        .filter_map(|g| g["rule"].as_str())
        .collect();
    assert_eq!(rules, ["ADOPT004"]);
}

// frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ
// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
#[test]
fn next_lists_the_gaps_as_steps_exits_zero_and_works_without_frob_toml() {
    let dir = gap_repo("");
    let out = frob_in(dir.path(), &["next", "--json"]);
    assert_eq!(out.status.code(), Some(0));
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    let steps = v["data"]["steps"].as_array().expect("steps");
    let ids: Vec<&str> = steps.iter().filter_map(|s| s["id"].as_str()).collect();
    // The repository has no commit (and maybe no identity on this machine): setup comes first.
    assert_eq!(ids, ["ADOPT000", "ADOPT004", "ADOPT003"]);
    assert!(
        steps[0]["run"]
            .as_str()
            .is_some_and(|r| r.starts_with("git "))
    );
    assert_eq!(v["data"]["next_command"], steps[0]["run"]);
    assert_eq!(steps[2]["run"], "grimble vet");
    assert_eq!(v["data"]["more"], 0);
    assert_eq!(v["data"]["regressions"], serde_json::json!([]));
    let again = frob_in(dir.path(), &["next", "--json"]);
    assert_eq!(out.stdout, again.stdout, "deterministic");
    let agent = frob_in(dir.path(), &["next", "--for", "agent", "--text"]);
    let text = String::from_utf8_lossy(&agent.stdout);
    assert!(
        text.contains("ADOPT004, frob next --ci, frob tutorial ci"),
        "{text}"
    );

    std::fs::remove_file(dir.path().join("frob.toml")).expect("rm config");
    let bare = frob_in(dir.path(), &["next", "--json"]);
    assert_eq!(bare.status.code(), Some(0));
}

// frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
#[test]
fn next_lists_ladder_regressions_and_ci_prints_the_step_without_a_workflow() {
    let dir = gap_repo("[adoption]\nlevel = 1\n");
    std::fs::remove_dir_all(dir.path().join(".github")).expect("rm workflows");
    let out = frob_in(dir.path(), &["next", "--json"]);
    assert_eq!(out.status.code(), Some(0));
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    let regressions = v["data"]["regressions"].as_array().expect("regressions");
    assert!(
        regressions
            .iter()
            .any(|r| r.as_str().is_some_and(|r| r.contains("ci.runs_check"))),
        "{v}"
    );
    let ci = frob_in(dir.path(), &["next", "--ci", "--json"]);
    let v: Value = serde_json::from_slice(&ci.stdout).expect("json");
    assert!(
        v["data"]["ci_step"]
            .as_str()
            .is_some_and(|s| s.contains("frob check")),
        "{v}"
    );
}

// frob:ticket 01MA51K4DADE0MDE59KV7BYHH7
#[test]
fn init_agent_answers_the_adopt006_gap_it_offers() {
    let dir = gap_repo("");
    std::fs::write(dir.path().join("AGENTS.md"), "# Agents\n").expect("AGENTS.md");
    let open = |dir: &Path| -> Vec<String> {
        let out = frob_in(dir, &["check", "--json", "--skip-tools"]);
        let v: Value = serde_json::from_slice(&out.stdout).expect("json");
        v["data"]["next"]
            .as_array()
            .expect("next array")
            .iter()
            .filter_map(|g| g["rule"].as_str().map(str::to_owned))
            .collect()
    };
    assert!(open(dir.path()).contains(&"ADOPT006".to_owned()));
    let init = frob_in(dir.path(), &["init", "--agent"]);
    assert_eq!(init.status.code(), Some(0), "{init:?}");
    assert!(
        !open(dir.path()).contains(&"ADOPT006".to_owned()),
        "the command a gap offers must answer it"
    );
}
