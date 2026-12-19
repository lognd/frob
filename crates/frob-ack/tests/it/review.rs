//! The reviewer path and base-ref protection of `frob ack` (drift-lock-v2.md DL4).

// frob:ticket 01MA5DE7VZ6XPRTG5Q2SYJ016Y

use frob_ack::tier::{policy, row_meets_tier};
use frob_ack::{AckError, AckOptions, ack_with, plan_ack, plan_ack_with};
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

fn opts() -> AckOptions {
    AckOptions {
        base_ref: None,
        enforce: true,
        ..AckOptions::default()
    }
}

/// `--reviewer who --verdict file`.
fn by(who: &str, file: &std::path::Path) -> AckOptions {
    AckOptions {
        verdict_file: Some(file.to_path_buf()),
        reviewer: Some(who.into()),
        ..opts()
    }
}

/// The digest of the review packet for the fixture's tutorial topic.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn packet_digest(fx: &Fixture) -> String {
    let plan = plan_ack_with(
        fx.root(),
        &[TOPIC.to_owned()],
        false,
        Some(REASON),
        now(),
        &AckOptions {
            enforce: false,
            ..opts()
        },
    )
    .unwrap();
    plan.packet
        .expect("a packet to review")
        .lines()
        .find_map(|l| l.strip_prefix("digest: ").map(str::to_owned))
        .expect("digest line")
}

/// An approving verdict for the packet of the fixture's tutorial topic, written beside the repo.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn verdict_file(fx: &Fixture) -> std::path::PathBuf {
    let d = packet_digest(fx);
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
    let file = fx.root().join("verdict.json");
    std::fs::write(
        &file,
        format!(
            r#"{{"packet":"{d}","restated":"acks the first tutorial topic","decision":"approved","answers":[{answers}],"probes":{{}},"reasons":"read it"}}"#
        ),
    )
    .unwrap();
    file
}

fn now() -> gob_time::Stamp {
    gob_time::Clock::now(&gob_time::SystemClock)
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

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/frob-ack/src/ack.rs::plan_ack
#[test]
fn a_plain_plan_names_the_topic_and_writes_nothing() {
    let fx = fixture(Some(LISTED));
    let plan = plan_ack(fx.root(), &[TOPIC.to_owned()], false, Some(REASON), now()).unwrap();
    assert_eq!(plan.acked, [TOPIC]);
    assert!(
        !fx.root().join("frob.lock").exists(),
        "a plan writes nothing"
    );
}

// frob:tests crates/frob-ack/src/ack.rs::plan_ack_with
#[test]
fn a_self_ack_never_meets_the_default_review_tier() {
    let fx = fixture(Some(LISTED));
    let e = run_ack(&fx, &opts()).unwrap_err();
    assert_eq!(code(&e), "E-ACK-TIER");
    assert!(!fx.root().join("frob.lock").exists(), "nothing was written");
}

// frob:tests crates/frob-ack/src/tier.rs::row_meets_tier
#[test]
fn a_judged_verdict_meets_review_and_the_same_ack_is_then_a_no_op() {
    let fx = fixture(Some(LISTED));
    let f = verdict_file(&fx);
    let out = run_ack(&fx, &by("independent-reviewer", &f)).unwrap();
    assert_eq!(out.acked, [TOPIC]);
    let lock = LockFile::load(&fx.root().join("frob.lock")).unwrap();
    let row = &lock.entries[TOPIC];
    let p = policy(fx.root(), None).unwrap();
    assert!(p.review.require_verdict, "the default requires a verdict");
    let read = frob_ack::tier::reader(fx.root());
    let meets = |r: &gob_lock::LockEntry, req| {
        row_meets_tier(
            r,
            DriftTier::Review,
            &p.reviewer_agents,
            req,
            &p.approval,
            &read,
        )
    };
    assert!(meets(row, true).is_ok());
    // A legacy digest-only row (no verdict) stops meeting `review` once a verdict is required.
    let mut legacy = row.clone();
    legacy.verdict = None;
    assert!(meets(&legacy, true).is_err());
    assert!(meets(&legacy, false).is_ok());
    let again = run_ack(&fx, &by("independent-reviewer", &f)).unwrap();
    assert!(again.acked.is_empty(), "{again:?}");
}

// frob:tests crates/frob-ack/src/review.rs::run_reviews
#[test]
fn an_unlisted_reviewer_and_a_stock_reason_are_refused() {
    let fx = fixture(Some(LISTED));
    let f = verdict_file(&fx);
    let e = run_ack(&fx, &by("someone-else", &f)).unwrap_err();
    assert_eq!(code(&e), "E-REVIEW-NOT-LISTED");
    let e = ack_with(
        fx.root(),
        &[TOPIC.to_owned()],
        false,
        Some("lgtm"),
        now(),
        &by("independent-reviewer", &f),
    )
    .unwrap_err();
    assert_eq!(code(&e), "E-REVIEW-REASON");
    assert!(!fx.root().join("frob.lock").exists());
}

#[test]
fn an_author_of_the_change_cannot_review_it() {
    // The fixture's commits are by `Test User <test@example.com>`: the local part `test` names them.
    let fx = fixture(Some("[evidence]\nreviewer_agents = [\"test\"]\n"));
    let f = verdict_file(&fx);
    let e = run_ack(&fx, &by("test", &f)).unwrap_err();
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
    let e = run_ack(&fx, &opts()).unwrap_err();
    assert_eq!(code(&e), "E-ACK-TIER");
    let dry = AckOptions {
        enforce: false,
        ..opts()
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
    let f = verdict_file(&fx);
    let e = run_ack(&fx, &by("independent-reviewer", &f)).unwrap_err();
    assert_eq!(code(&e), "E-REVIEW-NOT-LISTED");
}

#[test]
fn tiers_a_lock_row_cannot_record_are_refused() {
    let fx = fixture(Some("[drift.tutorial]\ntier = \"human\"\n"));
    let e = run_ack(&fx, &opts()).unwrap_err();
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

// frob:tests crates/frob-ack/src/review.rs::run_reviews
#[test]
fn frob_ack_refuses_the_shared_review_cases_with_the_codes_grimble_uses() {
    // The same inputs are in `grimble` tests/it/ack_grants.rs (`grimble_refuses_...`).
    let fx = fixture(Some(LISTED));
    let f = verdict_file(&fx);
    let ack = |who: &str, reason: &str| {
        ack_with(
            fx.root(),
            &[TOPIC.to_owned()],
            false,
            Some(reason),
            now(),
            &by(who, &f),
        )
        .unwrap_err()
    };
    let got = [ack("nobody", REASON), ack("independent-reviewer", "lgtm")];
    let codes: Vec<&str> = got.iter().map(code).collect();
    assert_eq!(codes, ["E-REVIEW-NOT-LISTED", "E-REVIEW-REASON"]);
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
            ..opts()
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
        ..opts()
    };
    let none = run_ack(
        &fx,
        &AckOptions {
            review: true,
            reviewer: Some("independent-reviewer".into()),
            ..opts()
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

// ---- tier `dual` (l9-l12.md slice L9b) ----

/// Three listed reviewers: rev-a and rev-c share model m1, rev-b is m2; the tutorial class is `dual`.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
fn dual_toml(process_floor: bool) -> String {
    let mut t = String::from(
        "[drift.tutorial]\ntier = \"dual\"\n[evidence]\nreviewer_agents = [\"rev-a\", \"rev-b\", \"rev-c\"]\n[approval]\n",
    );
    if process_floor {
        t.push_str("assurance = { dual = \"process\" }\n");
    }
    for (n, m) in [("rev-a", "m1"), ("rev-b", "m2"), ("rev-c", "m1")] {
        t.push_str(&dual_principal(n, m));
    }
    t
}

/// `--reviewer who --verdict FILE` with a verdict of `decision` for the packet as it stands now.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
fn vote(fx: &Fixture, who: &str, decision: &str) -> Result<frob_ack::AckOutcome, AckError> {
    let f = verdict_file(fx);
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
    run_ack(fx, &by(who, &f))
}

/// Whether the topic's row meets tier `dual` now, and why not.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
fn meets_dual(fx: &Fixture) -> Result<(), String> {
    let lock = LockFile::load(&fx.root().join("frob.lock")).unwrap();
    let p = policy(fx.root(), None).unwrap();
    row_meets_tier(
        &lock.entries[TOPIC],
        DriftTier::Dual,
        &p.reviewer_agents,
        p.review.require_verdict,
        &p.approval,
        &frob_ack::tier::reader(fx.root()),
    )
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:tests crates/frob-ack/src/dual.rs::stack
// frob:tests crates/frob-ack/src/dual.rs::same_state
// frob:tests crates/frob-ack/src/tier.rs::row_votes
// frob:tests crates/frob-ack/src/tier.rs::dual_row
#[test]
fn a_second_reviewer_with_another_model_is_recorded_on_top_and_meets_dual() {
    let fx = fixture(Some(&dual_toml(true)));
    vote(&fx, "rev-a", "approved").unwrap();
    let why = meets_dual(&fx).unwrap_err();
    assert!(why.contains("under-tier"), "{why}");
    vote(&fx, "rev-b", "approved").unwrap();
    let lock = LockFile::load(&fx.root().join("frob.lock")).unwrap();
    let row = &lock.entries[TOPIC];
    assert_eq!(
        row.reviewer.as_deref(),
        Some("agent:rev-a"),
        "the first stays"
    );
    assert_eq!(
        row.second_review.as_ref().map(|s| s.reviewer.as_str()),
        Some("agent:rev-b")
    );
    assert_eq!(meets_dual(&fx), Ok(()));
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:tests crates/frob-ack/src/dual.rs::gate
#[test]
fn two_sessions_of_one_model_and_one_principal_twice_do_not_meet_dual() {
    let fx = fixture(Some(&dual_toml(true)));
    vote(&fx, "rev-a", "approved").unwrap();
    assert_eq!(
        code(&vote(&fx, "rev-c", "approved").unwrap_err()),
        "E-REVIEW-SAME-MODEL"
    );
    assert_eq!(
        code(&vote(&fx, "rev-a", "approved").unwrap_err()),
        "E-REVIEW-SAME-PRINCIPAL"
    );
    assert!(meets_dual(&fx).is_err());
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:tests crates/frob-ack/src/dual.rs::gate
#[test]
fn the_default_key_floor_makes_dual_unreachable_for_reviewers() {
    let fx = fixture(Some(&dual_toml(false)));
    assert_eq!(
        code(&vote(&fx, "rev-a", "approved").unwrap_err()),
        "E-REVIEW-DUAL-UNREACHABLE"
    );
    assert!(!fx.root().join("frob.lock").exists(), "nothing was written");
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:tests crates/frob-ack/src/dual.rs::disagree
#[test]
fn a_rejection_after_a_first_approval_is_a_disagreement_and_approves_nothing() {
    let fx = fixture(Some(&dual_toml(true)));
    vote(&fx, "rev-a", "approved").unwrap();
    let before = std::fs::read_to_string(fx.root().join("frob.lock")).unwrap();
    assert_eq!(
        code(&vote(&fx, "rev-b", "rejected").unwrap_err()),
        "E-REVIEW-DISAGREE"
    );
    let after = std::fs::read_to_string(fx.root().join("frob.lock")).unwrap();
    assert_eq!(before, after, "nothing was written");
    assert!(meets_dual(&fx).is_err());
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
