//! The runner: launcher matrix against a stand-in binary, and the judge path against a scripted reviewer.

// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use gob_lock::{Packet, Probe, ScriptedReviewer};
use gob_review::{
    CommandReviewer, Request, ReviewConfig, TryReviewer, approval_at_base, export_head,
    judge_document, judge_verdict, recheck, review_at_base, review_in, review_packets, run_review,
    verdict_digest, verdict_path,
};

fn git(dir: &Path, args: &[&str]) {
    let st = Command::new("git")
        .args([
            "-c",
            "user.name=Builder",
            "-c",
            "user.email=builder@example.com",
        ])
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git runs");
    assert!(st.success(), "git {args:?}");
}

fn repo(frob_toml: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git(d, &["init", "-q", "-b", "main"]);
    std::fs::write(d.join("frob.toml"), frob_toml).unwrap();
    std::fs::write(d.join("a.rs"), "fn a() {}\n").unwrap();
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "base"]);
    dir
}

fn packet() -> Packet {
    Packet {
        class: "symbol".into(),
        subject: "a.rs::a".into(),
        fingerprint: "fp".into(),
        claim: BTreeMap::from([("reason".into(), "tidy".into())]),
        derived: BTreeMap::new(),
        diff: "sig CHANGED".into(),
        history: Vec::new(),
        probes: vec![Probe {
            id: "p1".into(),
            question: "which file".into(),
            expected: "a.rs".into(),
        }],
    }
}

fn answer(q: &str, reply: &str) -> String {
    format!(
        r#"{{"question":"{q}","reply":"{reply}","cite":{{"file":"a.rs","line":1,"text":"fn a"}}}}"#
    )
}

/// A verdict for `digest` that approves, with `{DIGEST}` left in when `digest` says so.
fn verdict(digest: &str, decision: &str) -> String {
    let answers = [
        answer("q1_addressed", "no"),
        answer("q2_cheaper_fix", "no"),
        answer("symbol.reason_describes_diff", "yes"),
        answer("symbol.dependents_covered", "yes"),
    ]
    .join(",");
    format!(
        r#"{{"packet":"{digest}","restated":"renames a","decision":"{decision}","answers":[{answers}],"probes":{{"p1":"a.rs"}},"reasons":"fine"}}"#
    )
}

fn read_a(f: &str) -> Option<String> {
    (f == "a.rs").then(|| "fn a() {}\n".to_owned())
}

fn fixture() -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let dir = exe.parent().unwrap().parent().unwrap().join("examples");
    let name = if cfg!(windows) {
        "fixture.exe"
    } else {
        "fixture"
    };
    let p = dir.join(name);
    assert!(
        p.exists(),
        "{} is built by cargo test",
        gob_path::Shown::of(&p).as_str()
    );
    p
}

fn launcher(dir: &Path, mode: &[&str], timeout: Duration, cap: usize) -> CommandReviewer {
    let mut argv = vec![gob_path::exact_text(&fixture()).unwrap().to_owned()];
    argv.extend(mode.iter().map(|s| (*s).to_owned()));
    CommandReviewer {
        argv,
        timeout,
        max_output: cap,
        checkout: dir.to_path_buf(),
    }
}

fn code(r: Result<gob_review::Approved, gob_lock::ReviewRefusal>) -> &'static str {
    r.map_or_else(|e| e.code, |_| "approved")
}

// frob:tests crates/gob-review/src/runner.rs::judge_document
#[test]
fn a_scripted_reviewer_approves_only_a_whole_true_verdict() {
    let p = packet();
    let good = verdict(&p.digest(), "approved");
    let rev = ScriptedReviewer::new(good.clone());
    let ok = run_review(&p, &rev, &read_a).unwrap();
    assert_eq!(ok.verdict, verdict_digest(&good));
    assert_eq!(ok.reviewed, p.subject_digest());
    assert!(rev.seen()[0].contains(&p.digest()));
    let bad = |text: String| code(run_review(&p, &ScriptedReviewer::new(text), &read_a));
    assert_eq!(bad(verdict("0000", "approved")), "E-REVIEW-VERDICT-VOID");
    assert_eq!(bad(verdict(&p.digest(), "rejected")), "E-REVIEW-REJECTED");
    assert_eq!(bad(verdict(&p.digest(), "escalate")), "E-REVIEW-REJECTED");
    assert_eq!(bad(good.replace("fn a", "fn zz")), "E-REVIEW-VERDICT-VOID");
    assert_eq!(
        bad(good.replace(r#""p1":"a.rs""#, r#""p1":"b.rs""#)),
        "E-REVIEW-VERDICT-VOID"
    );
    assert_eq!(
        bad(good.replace(r#""reasons""#, r#""extra":1,"reasons""#)),
        "E-REVIEW-VERDICT-VOID"
    );
    assert_eq!(bad(format!("{good}\n{good}")), "E-REVIEW-VERDICT-VOID");
    assert_eq!(bad(format!("{good} trailing")), "E-REVIEW-VERDICT-VOID");
    assert_eq!(bad(String::new()), "E-REVIEW-VERDICT-VOID");
    assert_eq!(
        code(judge_document(&p, &format!("  {good}\n"), &read_a)),
        "approved"
    );
}

// frob:tests crates/gob-review/src/runner.rs::run_review
#[test]
fn no_byte_string_from_a_reviewer_writes_a_row_unless_judge_approves() {
    let p = packet();
    let good = verdict(&p.digest(), "approved");
    // Every proper prefix of an approving verdict is not an approval.
    for cut in 0..good.len() {
        if !good.is_char_boundary(cut) {
            continue;
        }
        let r = judge_document(&p, &good[..cut], &read_a);
        assert!(r.is_err(), "prefix of {cut} bytes approved");
    }
}

// frob:tests crates/gob-review/src/runner.rs::CommandReviewer
#[test]
fn the_launcher_matrix() {
    let repo = repo("");
    let d = repo.path();
    let p = packet();
    let template = d.join("v.json");
    std::fs::write(&template, verdict("{DIGEST}", "approved")).unwrap();
    let t = gob_path::exact_text(&template).unwrap().to_owned();
    let long = Duration::from_secs(60);
    let run =
        |mode: &[&str], timeout, cap| run_review(&p, &launcher(d, mode, timeout, cap), &read_a);
    assert_eq!(code(run(&["echo", &t], long, 1 << 20)), "approved");
    std::fs::write(&template, verdict("{DIGEST}", "rejected")).unwrap();
    assert_eq!(code(run(&["echo", &t], long, 1 << 20)), "E-REVIEW-REJECTED");
    for (mode, why) in [
        (vec!["junk"], "E-REVIEW-VERDICT-VOID"),
        (vec!["exit3"], "E-REVIEW-RUNNER-FAILED"),
        (vec!["flood"], "E-REVIEW-RUNNER-FAILED"),
    ] {
        assert_eq!(code(run(&mode, long, 1000)), why, "{mode:?}");
    }
    // The sleeper outlives the timeout and is killed: a runner failure, not a hang.
    assert_eq!(
        code(run(&["sleep"], Duration::from_millis(300), 1000)),
        "E-REVIEW-RUNNER-FAILED"
    );
    let missing = CommandReviewer {
        argv: vec!["definitely-not-a-program-frob".into()],
        timeout: long,
        max_output: 100,
        checkout: d.to_path_buf(),
    };
    assert!(
        missing
            .try_review("x")
            .unwrap_err()
            .contains("cannot start")
    );
}

// frob:tests crates/gob-review/src/export.rs::export_head
#[test]
fn the_runner_sees_a_scrubbed_environment_and_a_read_only_export_without_git() {
    let repo = repo("");
    let d = repo.path();
    std::fs::write(d.join("later.txt"), "uncommitted").unwrap();
    let out = repo.path().join("env.txt");
    let checkout = export_head(d).unwrap();
    assert_eq!(checkout.read("a.rs").unwrap().trim_end(), "fn a() {}");
    assert!(
        checkout.read("later.txt").is_none(),
        "only HEAD is exported"
    );
    assert!(checkout.read("../frob.toml").is_none());
    assert!(
        std::fs::write(checkout.path().join("a.rs"), "x").is_err(),
        "read-only"
    );
    assert!(
        std::env::var("CARGO_MANIFEST_DIR").is_ok(),
        "cargo sets this for the test"
    );
    let mode = [
        "env".to_owned(),
        gob_path::exact_text(&out).unwrap().to_owned(),
    ];
    let r = launcher(
        &checkout.path(),
        &[&mode[0], &mode[1]],
        Duration::from_secs(60),
        1000,
    );
    assert_eq!(r.try_review("p").unwrap(), "{}");
    let seen = std::fs::read_to_string(&out).unwrap();
    assert!(
        !seen.contains("hunter2") && !seen.contains("FROB_SECRET"),
        "{seen}"
    );
    assert!(seen.contains("FROB_REVIEW_CHECKOUT="), "{seen}");
    assert!(seen.contains("HOME=\n"), "{seen}");
    let ls = seen.lines().find(|l| l.starts_with("LS=")).unwrap();
    assert!(ls.contains("a.rs") && !ls.contains(".git"), "{ls}");
}

fn request<'a>(
    root: &'a Path,
    cfg: &'a ReviewConfig,
    listed: &'a [String],
    files: &'a BTreeSet<String>,
) -> Request<'a> {
    Request {
        root,
        cfg,
        name: Some("rev-a".into()),
        listed,
        base_ref: Some("main"),
        review: true,
        verdict_file: None,
        reason: Some("checked the rename against every caller"),
        files,
        extra_stock: &[],
        keep_rejected: false,
    }
}

// frob:tests crates/gob-review/src/runner.rs::review_packets
#[test]
fn no_runner_is_refused_and_independence_is_checked_before_anything_runs() {
    let repo = repo("");
    let d = repo.path();
    let listed = vec!["rev-a".to_owned()];
    let files = BTreeSet::from(["a.rs".to_owned()]);
    let p = packet();
    let packets = BTreeMap::from([("a.rs::a".to_owned(), p.clone())]);
    let none = ReviewConfig::default();
    let e = review_packets(&request(d, &none, &listed, &files), &packets).unwrap_err();
    assert_eq!(e.code, "E-REVIEW-NO-RUNNER");
    assert!(e.message.contains("runner") && e.message.contains("base ref"));
    let template = d.join("v.json");
    std::fs::write(&template, verdict("{DIGEST}", "approved")).unwrap();
    let cfg = ReviewConfig {
        runner: vec![
            gob_path::exact_text(&fixture()).unwrap().to_owned(),
            "echo".into(),
            gob_path::exact_text(&template).unwrap().to_owned(),
        ],
        reviewer: Some("rev-a".into()),
        ..ReviewConfig::default()
    };
    let unlisted: Vec<String> = Vec::new();
    let e = review_packets(&request(d, &cfg, &unlisted, &files), &packets).unwrap_err();
    assert_eq!(e.code, "E-REVIEW-NOT-LISTED");
    let mut as_author = request(d, &cfg, &listed, &files);
    as_author.name = Some("builder".into());
    let authors = vec!["builder".to_owned()];
    as_author.listed = &authors;
    assert_eq!(
        review_packets(&as_author, &packets).unwrap_err().code,
        "E-REVIEW-SELF"
    );
    let done = review_packets(&request(d, &cfg, &listed, &files), &packets).unwrap();
    assert_eq!(done.principal, "agent:rev-a");
    let (reviewed, v) = &done.marks["a.rs::a"];
    assert_eq!(reviewed, &p.subject_digest());
    assert_eq!(verdict_digest(&done.docs[v]), *v);
    assert_eq!(verdict_path(v), format!("frob.reviews/{v}.json"));
    let moved = BTreeMap::from([("a.rs::a".to_owned(), "other".to_owned())]);
    assert_eq!(
        recheck(&packets, &moved).unwrap_err().code,
        "E-REVIEW-STALE"
    );
    let same = BTreeMap::from([("a.rs::a".to_owned(), p.subject_digest())]);
    assert!(recheck(&packets, &same).is_ok());
}

// frob:tests crates/gob-review/src/policy.rs::review_in
#[test]
fn the_runner_comes_from_the_base_ref_and_a_branch_edit_is_ignored() {
    let base = "[review]\nreviewer = \"rev-a\"\nrunner = [\"ok\", \"-x\"]\ntimeout_secs = 9\nmax_output_bytes = 77\n";
    let repo = repo(base);
    let d = repo.path();
    let cfg = review_at_base(d);
    assert_eq!(cfg.reviewer.as_deref(), Some("rev-a"));
    assert_eq!(cfg.runner, ["ok", "-x"]);
    assert_eq!(
        (cfg.timeout_secs, cfg.max_output_bytes, cfg.require_verdict),
        (9, 77, true)
    );
    git(d, &["checkout", "-q", "-b", "feature"]);
    std::fs::write(
        d.join("frob.toml"),
        "[review]\nreviewer = \"me\"\nrunner = [\"evil\"]\n",
    )
    .unwrap();
    git(d, &["commit", "-qam", "branch edit"]);
    assert_eq!(
        review_at_base(d),
        cfg,
        "the branch's own [review] is not read"
    );
    assert_eq!(
        review_in("[review]\nrunner = [1]\n"),
        ReviewConfig::default()
    );
    assert_eq!(review_in("nonsense ["), ReviewConfig::default());
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:tests crates/gob-review/src/runner.rs::judge_verdict
#[test]
fn a_judged_rejection_is_kept_with_its_document_and_a_void_verdict_still_refuses() {
    let p = packet();
    let (kept, why) = judge_verdict(&p, &verdict(&p.digest(), "rejected"), &read_a).unwrap();
    assert!(why.is_some(), "a rejection says why");
    assert_eq!(kept.verdict, verdict_digest(&kept.document));
    assert_eq!(kept.reviewed, p.subject_digest());
    let (_, why) = judge_verdict(&p, &verdict(&p.digest(), "approved"), &read_a).unwrap();
    assert!(why.is_none());
    let void = judge_verdict(&p, &verdict("other", "rejected"), &read_a).unwrap_err();
    assert_eq!(void.code, "E-REVIEW-VERDICT-VOID");
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
// frob:tests crates/gob-review/src/policy.rs::approval_at_base
#[test]
fn the_dual_floor_and_models_come_from_the_base_ref_and_a_branch_edit_is_ignored() {
    let base = "[approval]\nassurance = { dual = \"process\" }\n[[approval.principal]]\nid = \"rev-a\"\nclass = \"reviewer\"\nmodel = \"m1\"\n";
    let repo = repo(base);
    let d = repo.path();
    let at_base = approval_at_base(d);
    assert_eq!(gob_lock::model_of(&at_base, "rev-a").as_deref(), Some("m1"));
    git(d, &["checkout", "-q", "-b", "feature"]);
    std::fs::write(
        d.join("frob.toml"),
        "[approval]\n[[approval.principal]]\nid = \"rev-a\"\nclass = \"reviewer\"\nmodel = \"m9\"\n",
    )
    .unwrap();
    git(d, &["commit", "-qam", "branch edit"]);
    assert_eq!(
        approval_at_base(d),
        at_base,
        "the branch's own [approval] is not read"
    );
}
