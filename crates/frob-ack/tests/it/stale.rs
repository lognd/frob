//! The tutorial pin of drift-lock-v2.md DL3 (a topic is an ack row) and `frob stale` (DL2).

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB

use frob_ack::pins::{PinState, collect_pins};
use frob_ack::rules::drift005::Drift005;
use gob_rules::{Finding, RuleDecl, Severity};

use super::ack::{Fixture, git, ids, run};

const TOPIC: &str = "docs/tutorial/frob/first.md";

fn with_tutorial() -> Fixture {
    let fx = Fixture::new();
    let dir = fx.root().join("docs/tutorial/frob");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        fx.root().join("docs/tutorial/MANIFEST.toml"),
        "[[topic]]\nid = \"first\"\n",
    )
    .unwrap();
    std::fs::write(fx.root().join(TOPIC), "# First\n\nrun frob check\n").unwrap();
    // These tests are about pinning, not review: the base tier is `self` (see review.rs for `review`).
    std::fs::write(
        fx.root().join("frob.toml"),
        "[drift.tutorial]\ntier = \"self\"\n",
    )
    .unwrap();
    fx.commit_all("tutorial");
    fx
}

fn drift(found: &[Finding]) -> Vec<String> {
    ids(found)
        .into_iter()
        .filter(|i| i.starts_with("DRIFT"))
        .collect()
}

// frob:tests crates/frob-ack/src/pins.rs::pins
#[test]
fn an_unacked_topic_fires_drift005_and_an_edit_after_ack_fires_drift001_until_acked() {
    let fx = with_tutorial();
    assert_eq!(drift(&fx.findings()), ["DRIFT005"]);

    let out = fx.ack(&[TOPIC]);
    assert_eq!(out.acked, [TOPIC], "one row per page, not one per heading");
    assert!(drift(&fx.findings()).is_empty(), "{:?}", fx.findings());
    assert_eq!(collect_pins(fx.root()).unwrap()[0].state, PinState::Live);

    fx.edit(TOPIC, "run frob check", "run frob check --json");
    assert_eq!(drift(&fx.findings()), ["DRIFT001"]);
    assert!(matches!(
        collect_pins(fx.root()).unwrap()[0].state,
        PinState::Stale { .. }
    ));

    fx.ack(&[&format!("doc:{TOPIC}")]);
    assert!(drift(&fx.findings()).is_empty());
}

// frob:tests crates/frob-ack/src/pins.rs::pins
#[test]
fn without_a_manifest_topics_are_not_pinned() {
    let fx = with_tutorial();
    std::fs::remove_file(fx.root().join("docs/tutorial/MANIFEST.toml")).unwrap();
    assert!(drift(&fx.findings()).is_empty());
    assert!(collect_pins(fx.root()).unwrap().is_empty());
}

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB
// frob:tests crates/frob-ack/src/stale.rs::Stale
#[test]
fn stale_severity_is_the_reporting_rules_own_severity() {
    let fx = with_tutorial();
    let (_, v) = run(&fx, &["stale"]);
    let item = &v["data"]["stale"][0];
    assert_eq!(item["rule"], Drift005::DEF.id);
    assert_eq!(item["severity"], "error", "{v}");
    assert_eq!(Drift005::DEF.severity, Severity::Error);
}

// frob:tests crates/frob-ack/src/stale.rs::Stale
#[test]
fn stale_lists_every_stale_row_with_the_command_and_diff_shows_the_edit() {
    let fx = with_tutorial();
    let (code, v) = run(&fx, &["stale"]);
    assert_eq!(code, 1, "{v}");
    assert_eq!(v["data"]["schema"], "frob.stale/1");
    assert_eq!(v["data"]["stale"][0]["id"], TOPIC);
    assert_eq!(v["data"]["stale"][0]["kind"], "missing");
    let cmd = v["data"]["stale"][0]["ack_command"].as_str().unwrap();
    assert!(
        cmd.starts_with(&format!("frob ack {TOPIC} --reason")),
        "{cmd}"
    );

    let (code, v) = run(&fx, &["ack", TOPIC, "--reason", "read the first topic"]);
    assert_eq!(code, 0, "{v}");
    let (code, v) = run(&fx, &["stale"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["count"], 0);

    fx.edit(TOPIC, "run frob check", "run frob check --json");
    let (code, v) = run(&fx, &["stale", "--class", "tutorial"]);
    assert_eq!(code, 1, "{v}");
    assert_eq!(v["data"]["stale"][0]["kind"], "drift");
    assert_eq!(v["data"]["stale"][0]["class"], "tutorial");
    assert_eq!(v["data"]["stale"][0]["age_days"], 0);
    let (code, v) = run(&fx, &["stale", "--class", "doc-code"]);
    assert_eq!(code, 0, "{v}");

    let (code, v) = run(&fx, &["stale", "--diff", TOPIC]);
    assert_eq!(code, 0, "{v}");
    let diff = v["data"]["diff"].as_str().unwrap();
    assert!(diff.contains("-run frob check\n"), "{diff}");
    assert!(diff.contains("+run frob check --json\n"), "{diff}");

    let (code, _) = run(&fx, &["stale", "--class", "nope"]);
    assert_eq!(code, 2);
    // Read-only: nothing was committed by listing.
    assert_eq!(
        git(fx.root(), &["status", "--porcelain"]).lines().count(),
        1
    );
}

// frob:ticket 01MAH8C68DQV874P7SWN517A6N
// frob:tests crates/frob-ack/src/stale.rs::Stale
#[test]
fn stale_help_learn_breadcrumb_names_the_drift_topic() {
    let fx = Fixture::new();
    let (_, out, err) = gob_cli::run_for_test(&super::ack::cli(), &["stale", "--help"], fx.root());
    let page = format!("{out}{err}");
    assert!(page.contains("Learn: frob tutorial drift"), "{page}");
}
