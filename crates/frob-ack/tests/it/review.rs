//! The reviewer path and base-ref protection of `frob ack` (drift-lock-v2.md DL4).

// frob:ticket 01MA5DE7VZ6XPRTG5Q2SYJ016Y

use frob_ack::tier::{policy, row_meets_tier};
use frob_ack::{AckError, AckOptions, ack_with, plan_ack_with};
use gob_config::DriftTier;
use gob_lock::LockFile;

use super::ack::{Fixture, git};

const TOPIC: &str = "docs/tutorial/frob/first.md";
const REASON: &str = "compared the tutorial text against the shipped behaviour";

/// A repository on `main` holding one tutorial topic and `frob_toml` (when given).
fn fixture(frob_toml: Option<&str>) -> Fixture {
    let fx = Fixture::new();
    std::fs::create_dir_all(fx.root().join("docs/tutorial/frob")).unwrap();
    std::fs::write(
        fx.root().join("docs/tutorial/MANIFEST.toml"),
        "[[topic]]\nid = \"first\"\n",
    )
    .unwrap();
    std::fs::write(fx.root().join(TOPIC), "# First\n\nrun frob check\n").unwrap();
    if let Some(t) = frob_toml {
        std::fs::write(fx.root().join("frob.toml"), t).unwrap();
    }
    fx.commit_all("tutorial");
    fx
}

fn opts(agent: Option<&str>, digest: Option<&str>) -> AckOptions {
    AckOptions {
        reviewer_agent: agent.map(str::to_owned),
        reviewed_digest: digest.map(str::to_owned),
        base_ref: None,
        enforce: true,
        ..AckOptions::default()
    }
}

fn now() -> gob_time::Stamp {
    gob_time::Clock::now(&gob_time::SystemClock)
}

fn digest_of(fx: &Fixture) -> String {
    let dry = AckOptions {
        enforce: false,
        ..opts(None, None)
    };
    plan_ack_with(
        fx.root(),
        &[TOPIC.to_owned()],
        false,
        Some(REASON),
        now(),
        &dry,
    )
    .unwrap()
    .digest
    .expect("a digest for a row to write")
}

fn run_ack(fx: &Fixture, o: &AckOptions) -> Result<frob_ack::AckOutcome, AckError> {
    ack_with(
        fx.root(),
        &[TOPIC.to_owned()],
        false,
        Some(REASON),
        now(),
        o,
    )
}

fn code(e: &AckError) -> &'static str {
    match e {
        AckError::Tier { code, .. } => code,
        other => panic!("not a tier refusal: {other}"),
    }
}

const LISTED: &str = "[evidence]\nreviewer_agents = [\"independent-reviewer\"]\n";

// frob:tests crates/frob-ack/src/ack.rs::plan_ack_with
#[test]
fn a_self_ack_never_meets_the_default_review_tier() {
    let fx = fixture(Some(LISTED));
    let e = run_ack(&fx, &opts(None, None)).unwrap_err();
    assert_eq!(code(&e), "E-ACK-TIER");
    assert!(!fx.root().join("frob.lock").exists(), "nothing was written");
}

// frob:tests crates/frob-ack/src/review.rs::authorize
#[test]
fn a_listed_reviewer_that_quotes_the_digest_is_recorded_on_the_row() {
    let fx = fixture(Some(LISTED));
    let d = digest_of(&fx);
    let out = run_ack(&fx, &opts(Some("independent-reviewer"), Some(&d))).unwrap();
    assert_eq!(out.acked, [TOPIC]);
    assert_eq!(out.reviewer.as_deref(), Some("agent:independent-reviewer"));
    let lock = LockFile::load(&fx.root().join("frob.lock")).unwrap();
    let row = &lock.entries[TOPIC];
    assert_eq!(row.reviewer.as_deref(), Some("agent:independent-reviewer"));
    assert_eq!(row.reviewed.as_deref(), Some(d.as_str()));
    let p = policy(fx.root(), None).unwrap();
    assert!(row_meets_tier(row, DriftTier::Review, &p.reviewer_agents).is_ok());
    // Acked at review, the same ack is now a no-op.
    let again = run_ack(&fx, &opts(Some("independent-reviewer"), Some(&d))).unwrap();
    assert!(again.acked.is_empty(), "{again:?}");
}

#[test]
fn a_wrong_digest_an_unlisted_agent_and_a_stock_reason_are_refused() {
    let fx = fixture(Some(LISTED));
    let d = digest_of(&fx);
    let e = run_ack(&fx, &opts(Some("independent-reviewer"), Some("deadbeef"))).unwrap_err();
    assert_eq!(code(&e), "E-REVIEW-DIGEST");
    let e = run_ack(&fx, &opts(Some("independent-reviewer"), None)).unwrap_err();
    assert_eq!(code(&e), "E-REVIEW-DIGEST");
    let e = run_ack(&fx, &opts(Some("someone-else"), Some(&d))).unwrap_err();
    assert_eq!(code(&e), "E-REVIEW-NOT-LISTED");
    let e = ack_with(
        fx.root(),
        &[TOPIC.to_owned()],
        false,
        Some("lgtm"),
        now(),
        &opts(Some("independent-reviewer"), Some(&d)),
    )
    .unwrap_err();
    assert_eq!(code(&e), "E-REVIEW-REASON");
    assert!(!fx.root().join("frob.lock").exists());
}

#[test]
fn an_author_of_the_change_cannot_review_it() {
    // The fixture's commits are by `Test User <test@example.com>`: the local part `test` names them.
    let fx = fixture(Some("[evidence]\nreviewer_agents = [\"test\"]\n"));
    let d = digest_of(&fx);
    let e = run_ack(&fx, &opts(Some("test"), Some(&d))).unwrap_err();
    assert_eq!(code(&e), "E-REVIEW-SELF");
}

#[test]
fn a_tier_downgrade_in_the_branch_is_ignored_and_flagged() {
    let fx = fixture(Some(LISTED));
    git(fx.root(), &["switch", "-q", "-c", "feat"]);
    std::fs::write(
        fx.root().join("frob.toml"),
        format!("{LISTED}\n[drift.tutorial]\ntier = \"self\"\n"),
    )
    .unwrap();
    fx.commit_all("lower the tutorial tier");
    let p = policy(fx.root(), None).unwrap();
    assert_eq!(p.tier("tutorial"), DriftTier::Review);
    assert_eq!(p.downgrades.len(), 1, "{:?}", p.downgrades);
    let e = run_ack(&fx, &opts(None, None)).unwrap_err();
    assert_eq!(code(&e), "E-ACK-TIER");
    let dry = AckOptions {
        enforce: false,
        ..opts(None, None)
    };
    let plan = plan_ack_with(
        fx.root(),
        &[TOPIC.to_owned()],
        false,
        Some(REASON),
        now(),
        &dry,
    )
    .unwrap();
    assert_eq!(plan.downgrades.len(), 1);
}

#[test]
fn a_reviewer_listed_only_in_the_branch_is_not_honoured() {
    let fx = fixture(None);
    git(fx.root(), &["switch", "-q", "-c", "feat"]);
    std::fs::write(fx.root().join("frob.toml"), LISTED).unwrap();
    fx.commit_all("list my own reviewer");
    let d = digest_of(&fx);
    let e = run_ack(&fx, &opts(Some("independent-reviewer"), Some(&d))).unwrap_err();
    assert_eq!(code(&e), "E-REVIEW-NOT-LISTED");
}

#[test]
fn tiers_a_lock_row_cannot_record_are_refused() {
    let fx = fixture(Some("[drift.tutorial]\ntier = \"human\"\n"));
    let e = run_ack(&fx, &opts(None, None)).unwrap_err();
    assert_eq!(code(&e), "E-ACK-TIER-UNSUPPORTED");
}

#[test]
fn an_unknown_base_ref_is_an_error_and_a_broken_manifest_never_lowers_a_tier() {
    let fx = fixture(Some(LISTED));
    assert!(policy(fx.root(), Some("no-such-ref")).is_err());
    std::fs::write(
        fx.root().join("frob.toml"),
        "[drift.tutorial]\ntier = \"bogus\"\n",
    )
    .unwrap();
    assert!(policy(fx.root(), None).is_err());
}

// frob:tests crates/frob-ack/src/review.rs::authorize
#[test]
fn frob_ack_refuses_the_shared_review_cases_with_the_codes_grimble_uses() {
    // The same three inputs are in `grimble` tests/it/ack_grants.rs (`grimble_refuses_...`).
    let fx = fixture(Some(LISTED));
    let d = digest_of(&fx);
    let ack = |who: &str, digest: &str, reason: &str| {
        let o = opts(Some(who), Some(digest));
        ack_with(
            fx.root(),
            &[TOPIC.to_owned()],
            false,
            Some(reason),
            now(),
            &o,
        )
        .unwrap_err()
    };
    let got = [
        ack("nobody", &d, REASON),
        ack("independent-reviewer", &d, "lgtm"),
        ack("independent-reviewer", "not-the-digest", REASON),
    ];
    let codes: Vec<&str> = got.iter().map(code).collect();
    assert_eq!(
        codes,
        ["E-REVIEW-NOT-LISTED", "E-REVIEW-REASON", "E-REVIEW-DIGEST"]
    );
}

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
// frob:tests crates/frob-ack/src/review.rs::run_reviews
#[test]
fn a_verdict_file_is_judged_stored_beside_the_lock_and_a_bad_one_writes_nothing() {
    let fx = fixture(Some(LISTED));
    let plan = plan_ack_with(
        fx.root(),
        &[TOPIC.to_owned()],
        false,
        Some(REASON),
        now(),
        &AckOptions {
            enforce: false,
            ..opts(None, None)
        },
    )
    .unwrap();
    let packet = plan.packet.expect("a packet to review");
    let d = packet
        .lines()
        .find_map(|l| l.strip_prefix("digest: "))
        .expect("digest line")
        .to_owned();
    let answers = [
        ("q1_addressed", "no"),
        ("q2_cheaper_fix", "no"),
        ("symbol.reason_describes_diff", "yes"),
        ("symbol.dependents_covered", "yes"),
    ]
    .map(|(q, a)| {
            format!(
                r#"{{"question":"{q}","reply":"{a}","cite":{{"file":"{TOPIC}","line":3,"text":"run frob check"}}}}"#
            )
        })
        .join(",");
    let doc = |digest: &str| {
        format!(
            r#"{{"packet":"{digest}","restated":"acks the first tutorial topic","decision":"approved","answers":[{answers}],"probes":{{}},"reasons":"read it"}}"#
        )
    };
    let file = fx.root().join("verdict.json");
    let review = |f: &std::path::Path| AckOptions {
        verdict_file: Some(f.to_path_buf()),
        reviewer: Some("independent-reviewer".into()),
        ..opts(None, None)
    };
    let none = run_ack(
        &fx,
        &AckOptions {
            review: true,
            reviewer: Some("independent-reviewer".into()),
            ..opts(None, None)
        },
    )
    .unwrap_err();
    assert_eq!(code(&none), "E-REVIEW-NO-RUNNER");
    std::fs::write(&file, doc("0000")).unwrap();
    let e = run_ack(&fx, &review(&file)).unwrap_err();
    assert_eq!(code(&e), "E-REVIEW-VERDICT-VOID");
    assert!(!fx.root().join("frob.lock").exists(), "nothing was written");
    std::fs::write(&file, doc(&d)).unwrap();
    let out = run_ack(&fx, &review(&file)).unwrap();
    assert_eq!(out.reviewer.as_deref(), Some("agent:independent-reviewer"));
    let lock = LockFile::load(&fx.root().join("frob.lock")).unwrap();
    let row = &lock.entries[TOPIC];
    let v = row
        .verdict
        .clone()
        .expect("the row carries the verdict digest");
    assert!(row.reviewed.is_some());
    let stored = std::fs::read_to_string(fx.root().join(gob_review::verdict_path(&v))).unwrap();
    assert_eq!(gob_review::verdict_digest(&stored), v);
}
