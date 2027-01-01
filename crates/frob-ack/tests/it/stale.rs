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

/// Rewrites every `acked_at` of `frob.lock` to `days` days ago and the config to `config`.
fn age_row(fx: &Fixture, days: i64, config: &str) {
    age_lock(fx, days);
    std::fs::write(fx.root().join("frob.toml"), config).unwrap();
}

/// `text` with every `acked_at` line set to `at`.
fn with_acked_at(text: &str, at: &str) -> String {
    let lines: Vec<String> = text
        .lines()
        .map(|l| {
            if l.starts_with("acked_at") {
                format!("acked_at = \"{at}\"")
            } else {
                l.to_owned()
            }
        })
        .collect();
    lines.join("\n") + "\n"
}

/// The timestamp `days` days ago, as the lock writes it.
fn days_ago(days: i64) -> String {
    let then = gob_time::Clock::now(&gob_time::SystemClock).unix() - days * 86_400;
    jiff::Timestamp::from_second(then).unwrap().to_string()
}

/// Rewrites every `acked_at` of `frob.lock` to `days` days ago.
fn age_lock(fx: &Fixture, days: i64) {
    let lock = fx.root().join("frob.lock");
    let text = std::fs::read_to_string(&lock).unwrap();
    std::fs::write(&lock, with_acked_at(&text, &days_ago(days))).unwrap();
}

// frob:ticket 01MA2Z3F7WRWH2M1699JHKQCT0
// frob:tests crates/frob-ack/src/age.rs::standing
#[test]
fn stale_severity_follows_the_drift008_age_ladder() {
    let fx = with_tutorial();
    fx.ack(&[TOPIC]);
    fx.edit(TOPIC, "run frob check", "run frob check --json");
    let ladder = "[drift.tutorial]\ntier = \"self\"\nwarn_after = \"3d\"\nerror_after = \"14d\"\n";
    let sev = |fx: &Fixture| {
        let (code, v) = run(fx, &["stale"]);
        assert_eq!(code, 1, "{v}");
        v["data"]["stale"][0]["severity"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    // Past error_after: error. Past only warn_after: unresolved, the rung DRIFT008 reports.
    age_row(&fx, 30, ladder);
    assert_eq!(sev(&fx), "error");
    age_row(&fx, 5, ladder);
    assert_eq!(sev(&fx), "unresolved");
    let rules = ids(&fx.findings());
    assert!(rules.contains(&"DRIFT008".to_owned()), "{rules:?}");
    // A branch cannot soften the base ref's `error` severity to `warn` (the stricter reading wins).
    age_row(&fx, 30, &format!("{ladder}severity = \"warn\"\n"));
    assert_eq!(sev(&fx), "error");
    // Younger than the first rung, or no ladder at all: the rule's own severity (age never passes a row).
    age_row(&fx, 1, ladder);
    assert_eq!(sev(&fx), "error");
    age_row(&fx, 5, "[drift.tutorial]\ntier = \"self\"\n");
    assert_eq!(sev(&fx), "error");
    // A class other than the configured one is not judged.
    age_row(
        &fx,
        5,
        "[drift.doc-code]\ntier = \"self\"\nwarn_after = \"3d\"\n",
    );
    assert_eq!(sev(&fx), "error");
}

// frob:ticket 01MB70B006HKQDTQ9NW9RRJ8WG
// frob:tests crates/frob-ack/src/stale.rs::stale_items
#[test]
fn stale_items_lists_a_missing_topic_then_a_drifted_one_with_its_age() {
    let fx = with_tutorial();
    let inputs = frob_ack::Inputs::collect(fx.root()).unwrap();
    let items = frob_ack::stale::stale_items(&inputs, &inputs.now);
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0].id, TOPIC);
    assert_eq!(items[0].kind, "missing");
    assert_eq!(items[0].class, "tutorial");
    assert_eq!(items[0].age_days, None);

    fx.ack(&[TOPIC]);
    let inputs = frob_ack::Inputs::collect(fx.root()).unwrap();
    assert!(frob_ack::stale::stale_items(&inputs, &inputs.now).is_empty());

    fx.edit(TOPIC, "run frob check", "run frob check --json");
    age_lock(&fx, 4);
    let inputs = frob_ack::Inputs::collect(fx.root()).unwrap();
    let items = frob_ack::stale::stale_items(&inputs, &inputs.now);
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0].kind, "drift");
    assert_eq!(items[0].stale_facets, ["file"]);
    assert_eq!(items[0].age_days, Some(4));
}

// frob:ticket 01MB70B006HKQDTQ9NW9RRJ8WG
// frob:tests crates/frob-ack/src/tier.rs::Downgrade.describe
#[test]
fn a_downgrade_describes_the_ignored_tier_under_its_table_key() {
    let d = frob_ack::tier::Downgrade {
        class: "doc-code",
        base: gob_lock::Tier::Review,
        head: gob_lock::Tier::SelfAck,
    };
    assert_eq!(
        d.describe(),
        "[drift.doc_code] tier is `review` at the base ref and `self` in the working tree; the lower tier is ignored"
    );
}

// frob:ticket 01MB7BF4K8B8HRBJDF602HRAK1
// frob:tests crates/frob-ack/src/eval.rs::drift009
#[test]
fn a_row_whose_topic_file_was_deleted_fires_drift009_and_a_present_file_does_not() {
    let fx = with_tutorial();
    fx.ack(&[TOPIC]);
    assert!(drift(&fx.findings()).is_empty(), "{:?}", fx.findings());

    std::fs::remove_file(fx.root().join(TOPIC)).unwrap();
    let found = fx.findings();
    assert_eq!(drift(&found), ["DRIFT009"], "{found:?}");
    let msg = found
        .iter()
        .find(|f| f.rule.to_string() == "DRIFT009")
        .unwrap();
    assert_eq!(msg.severity, Severity::Error);
    assert!(
        msg.message.contains(TOPIC) && msg.message.contains("delete"),
        "{}",
        msg.message
    );
}
