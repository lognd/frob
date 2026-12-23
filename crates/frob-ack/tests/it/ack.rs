//! Dogfood: ack and the DRIFT and AFFECT rules against a temporary git copy of a fixture crate.

use gob_path::Shown;
use std::path::Path;
use std::time::Duration;

use frob_ack::{Inputs, ack, check, evaluate, register};
use gob_exec::{Limits, Outcome, Program, Runner, Spec};
use gob_git::Repo;
use gob_rules::Finding;
use serde_json::Value;

const LIB: &str = r#"// frob:doc docs/guide.md#greeting
pub fn greet(name: &str) -> String {
    format!("hello {name}")
}

pub fn plain(x: u32) -> u32 {
    x + 1
}

pub fn base(x: u32) -> u32 {
    x * 2
}

pub fn caller(x: u32) -> u32 {
    base(x) + 1
}
"#;

const GUIDE: &str =
    "# Guide\n\n## Greeting\n\nGreets a person by name.\n\n## Farewell\n\nSays goodbye.\n";

pub(crate) struct Fixture {
    dir: tempfile::TempDir,
}

pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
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
        "git {args:?}: {}{}",
        out.stdout,
        out.stderr
    );
    out.stdout.trim().to_owned()
}

impl Fixture {
    pub(crate) fn new() -> Self {
        Self::with_autocrlf("false")
    }

    fn with_autocrlf(autocrlf: &str) -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let p = dir.path();
        git(p, &["init", "-q"]);
        git(p, &["symbolic-ref", "HEAD", "refs/heads/main"]);
        git(p, &["config", "user.name", "Test User"]);
        git(p, &["config", "user.email", "test@example.com"]);
        git(p, &["config", "core.autocrlf", autocrlf]);
        std::fs::write(p.join(".gitignore"), ".frob/\n").unwrap();
        std::fs::create_dir_all(p.join("src")).unwrap();
        std::fs::create_dir_all(p.join("docs")).unwrap();
        std::fs::write(p.join("src/lib.rs"), LIB).unwrap();
        std::fs::write(p.join("docs/guide.md"), GUIDE).unwrap();
        git(p, &["add", "-A"]);
        git(p, &["commit", "-q", "-m", "fixture"]);
        Self { dir }
    }

    pub(crate) fn root(&self) -> &Path {
        self.dir.path()
    }

    pub(crate) fn commit_all(&self, message: &str) {
        git(self.root(), &["add", "-A"]);
        git(self.root(), &["commit", "-q", "-m", message]);
    }

    /// Rewrites `file` with CRLF line endings, as a `core.autocrlf=true` checkout would.
    fn to_crlf(&self, file: &str) {
        let path = self.root().join(file);
        let text = std::fs::read_to_string(&path)
            .unwrap()
            .replace("\r\n", "\n");
        std::fs::write(path, text.replace('\n', "\r\n")).unwrap();
    }

    pub(crate) fn edit(&self, file: &str, from: &str, to: &str) {
        let path = self.root().join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains(from), "{from:?} not in {file}");
        std::fs::write(path, text.replace(from, to)).unwrap();
    }

    pub(crate) fn ack(&self, targets: &[&str]) -> frob_ack::AckOutcome {
        let t: Vec<String> = targets.iter().map(|s| (*s).to_owned()).collect();
        ack(
            self.root(),
            &t,
            false,
            Some("reviewed the contract in full"),
            gob_time::Clock::now(&gob_time::SystemClock),
        )
        .expect("ack")
    }

    pub(crate) fn findings(&self) -> Vec<Finding> {
        let inputs = Inputs::collect(self.root()).expect("collect");
        check(&inputs)
    }
}

pub(crate) fn ids(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| f.rule.to_string()).collect()
}

fn messages(findings: &[Finding], rule: &str) -> Vec<String> {
    findings
        .iter()
        .filter(|f| f.rule.as_str() == rule)
        .map(|f| f.message.clone())
        .collect()
}

// frob:tests crates/frob-ack/src/rules/drift003.rs::Drift003
#[test]
fn acked_signature_change_fires_drift003_and_ack_clears_it() {
    let fx = Fixture::new();
    let out = fx.ack(&["src/lib.rs::plain"]);
    assert_eq!(out.acked, ["src/lib.rs::plain"]);
    assert_eq!(out.branch.as_deref(), Some("main"));
    assert!(out.commit.is_some());
    let repo = Repo::discover(fx.root()).unwrap();
    let blob = repo
        .read_blob_at("main", "frob.lock")
        .unwrap()
        .expect("committed");
    assert!(
        String::from_utf8(blob)
            .unwrap()
            .contains("src/lib.rs::plain")
    );
    assert!(fx.root().join("frob.lock").exists());
    assert_eq!(ids(&fx.findings()), Vec::<String>::new());

    fx.edit(
        "src/lib.rs",
        "pub fn plain(x: u32) -> u32",
        "pub fn plain(x: u64) -> u64",
    );
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT003"], "{found:?}");
    assert!(messages(&found, "DRIFT003")[0].contains("src/lib.rs::plain"));

    let again = fx.ack(&["src/lib.rs::plain"]);
    assert_eq!(again.acked, ["src/lib.rs::plain"]);
    assert_eq!(ids(&fx.findings()), Vec::<String>::new());
    let log = git(fx.root(), &["log", "--format=%s", "main"]);
    assert_eq!(log.lines().filter(|l| *l == "ack: 1 symbols").count(), 2);
}

#[test]
fn reack_of_unchanged_state_is_a_no_op() {
    let fx = Fixture::new();
    fx.ack(&["src/lib.rs::plain"]);
    let head = git(fx.root(), &["rev-parse", "main"]);
    let out = fx.ack(&["src/lib.rs::plain"]);
    assert!(out.acked.is_empty() && out.commit.is_none());
    assert_eq!(git(fx.root(), &["rev-parse", "main"]), head);
}

// frob:tests crates/frob-ack/src/rules/drift002.rs::Drift002
#[test]
fn doc_to_missing_heading_fires_drift002_with_nearest_heading() {
    let fx = Fixture::new();
    fx.edit("src/lib.rs", "guide.md#greeting", "guide.md#greting");
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT002"], "{found:?}");
    let msg = &messages(&found, "DRIFT002")[0];
    assert!(msg.contains("docs/guide.md#greting"), "{msg}");
    assert!(
        msg.contains("nearest heading is `docs/guide.md#greeting`"),
        "{msg}"
    );

    fx.edit(
        "src/lib.rs",
        "docs/guide.md#greting",
        "docs/missing.md#greeting",
    );
    let msg = &messages(&fx.findings(), "DRIFT002")[0];
    assert!(
        msg.contains("docs/missing.md` is not in the repository"),
        "{msg}"
    );
}

// frob:ticket 01M4H0WXVXJ18DX9SVX6EHT0AD
// frob:tests crates/frob-ack/src/rules/drift002.rs::Drift002
#[test]
fn drift002_on_a_moved_anchor_names_the_new_location() {
    let fx = Fixture::new();
    std::fs::write(
        fx.root().join("docs/MOVED.toml"),
        "[moved]\n\"docs/guide.md#farewell\" = \"docs/guide.md#greeting\"\n",
    )
    .unwrap();
    fx.edit("src/lib.rs", "guide.md#greeting", "guide.md#farewell");
    fx.edit("docs/guide.md", "## Farewell", "## Goodbye");
    let found = fx.findings();
    let msg = &messages(&found, "DRIFT002")[0];
    assert!(
        msg.contains("it moved to `docs/guide.md#greeting`"),
        "{msg}"
    );
}

// frob:tests crates/frob-ack/src/rules/drift001.rs::Drift001
#[test]
fn code_and_doc_changes_under_an_acked_binding_fire_drift001_naming_the_facet() {
    let fx = Fixture::new();
    fx.ack(&["src/lib.rs::greet"]);
    assert_eq!(ids(&fx.findings()), Vec::<String>::new());

    fx.edit(
        "docs/guide.md",
        "Greets a person by name.",
        "Greets everybody.",
    );
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT001"], "{found:?}");
    assert!(messages(&found, "DRIFT001")[0].contains("target facet"));
    fx.ack(&["src/lib.rs::greet"]);
    assert_eq!(ids(&fx.findings()), Vec::<String>::new());

    fx.edit("src/lib.rs", "hello {name}", "hi {name}");
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT001"], "{found:?}");
    assert!(messages(&found, "DRIFT001")[0].contains("body facet"));
    fx.ack(&["src/lib.rs::greet"]);

    fx.edit(
        "src/lib.rs",
        "pub fn greet(name: &str)",
        "pub fn greet(name: &String)",
    );
    let found = fx.findings();
    assert!(
        messages(&found, "DRIFT001")[0].contains("sig facet"),
        "{found:?}"
    );
}

// frob:tests crates/frob-ack/src/rules/drift001.rs::Drift001
#[test]
fn describes_in_a_doc_pairs_without_a_code_side_frob_doc() {
    let fx = Fixture::new();
    fx.edit(
        "docs/guide.md",
        "Says goodbye.",
        "<!-- frob:describes src/lib.rs::plain -->\nSays goodbye.",
    );
    fx.ack(&["src/lib.rs::plain"]);
    assert_eq!(ids(&fx.findings()), Vec::<String>::new());

    fx.edit("docs/guide.md", "Says goodbye.", "Says farewell.");
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT001"], "{found:?}");
    assert!(messages(&found, "DRIFT001")[0].contains("target facet"));
    fx.ack(&["src/lib.rs::plain"]);

    fx.edit(
        "src/lib.rs",
        "x + 1\n}\n\npub fn base",
        "x + 2\n}\n\npub fn base",
    );
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT001"], "{found:?}");
    assert!(messages(&found, "DRIFT001")[0].contains("body facet"));
}

// frob:tests crates/frob-ack/src/rules/affect001.rs::Affect001
#[test]
fn changed_public_signature_with_unacked_dependents_fires_affect001() {
    let fx = Fixture::new();
    fx.ack(&["src/lib.rs::base"]);
    fx.edit(
        "src/lib.rs",
        "pub fn base(x: u32) -> u32",
        "pub fn base(x: u64) -> u32",
    );
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT003", "AFFECT001"], "{found:?}");
    assert!(messages(&found, "AFFECT001")[0].contains("src/lib.rs::caller"));

    fx.ack(&["src/lib.rs::caller"]);
    assert_eq!(ids(&fx.findings()), ["DRIFT003"]);
}

#[test]
fn path_target_acks_every_symbol_and_all_reacks_tracked() {
    let fx = Fixture::new();
    let out = fx.ack(&["src/lib.rs"]);
    assert!(out.acked.len() >= 5, "{:?}", out.acked);
    assert!(out.acked.contains(&"src/lib.rs::caller".to_owned()));
    fx.edit(
        "src/lib.rs",
        "x + 1\n}\n\npub fn base",
        "x + 2\n}\n\npub fn base",
    );
    let all = ack(
        fx.root(),
        &[],
        true,
        None,
        gob_time::Clock::now(&gob_time::SystemClock),
    )
    .unwrap();
    assert!(
        all.acked.contains(&"src/lib.rs::plain".to_owned()),
        "{:?}",
        all.acked
    );
    assert!(!all.acked.contains(&"src/lib.rs::caller".to_owned()));
}

#[test]
fn unknown_target_and_empty_request_are_errors() {
    let fx = Fixture::new();
    assert!(
        ack(
            fx.root(),
            &["nope".to_owned()],
            false,
            None,
            gob_time::Clock::now(&gob_time::SystemClock)
        )
        .is_err()
    );
    assert!(
        ack(
            fx.root(),
            &[],
            false,
            None,
            gob_time::Clock::now(&gob_time::SystemClock)
        )
        .is_err()
    );
}

#[test]
fn evaluate_matches_check_and_is_served_from_cache_on_repeat() {
    let fx = Fixture::new();
    fx.ack(&["src/lib.rs::plain"]);
    fx.edit("src/lib.rs", "guide.md#greeting", "guide.md#greting");
    fx.edit("src/lib.rs", "pub fn plain(x: u32)", "pub fn plain(x: u64)");
    let inputs = Inputs::collect(fx.root()).unwrap();
    let direct = check(&inputs);
    let first = evaluate(fx.root(), &inputs);
    let second = evaluate(fx.root(), &inputs);
    assert!(!direct.is_empty());
    assert_eq!(direct, first);
    assert_eq!(first, second);
}

pub(crate) fn cli() -> gob_cli::Cli {
    register(gob_cli::Cli::new("frob", "0.0.0"))
}

pub(crate) fn run(fx: &Fixture, args: &[&str]) -> (i32, Value) {
    let mut full = vec!["--json"];
    full.extend_from_slice(args);
    let (code, out, err) = gob_cli::run_for_test(&cli(), &full, fx.root());
    let json = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out} {err}"));
    (code, json)
}

#[test]
fn verbs_ack_why_and_affects_work_end_to_end() {
    let fx = Fixture::new();
    let (code, v) = run(
        &fx,
        &[
            "ack",
            "src/lib.rs::greet",
            "--reason",
            "contract reviewed carefully",
        ],
    );
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["acked"][0], "src/lib.rs::greet");
    assert!(v["data"]["commit"].is_string());

    let (code, v) = run(&fx, &["ack", "src/lib.rs::greet"]);
    assert_eq!(code, 0);
    assert_eq!(v["data"]["acked"].as_array().unwrap().len(), 0);

    fx.edit("src/lib.rs", "hello {name}", "hi {name}");
    let (code, v) = run(&fx, &["graph", "why", "src/lib.rs::greet"]);
    assert_eq!(code, 0, "{v}");
    let data = &v["data"];
    assert_eq!(data["bindings"][0]["target"], "docs/guide.md#greeting");
    assert_eq!(data["bindings"][0]["line"], 1);
    assert_eq!(data["ack"]["changed_facets"][0], "body");
    assert_eq!(data["findings"][0]["rule"], "DRIFT001");

    let (code, v) = run(&fx, &["graph", "list", "base"]);
    assert_eq!(code, 0, "{v}");
    let listed = v["data"]["files"]["src/lib.rs"].to_string();
    assert!(listed.contains("src/lib.rs::caller"), "{listed}");

    let (code, _) = run(&fx, &["graph", "why", "no_such_symbol"]);
    assert_eq!(code, 2);
    let (code, _) = run(&fx, &["ack"]);
    assert_eq!(code, 2);

    let (code, v) = run(&fx, &["ack", "--dry-run", "src/lib.rs::plain"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["dry_run"], true);
}

// frob:tests crates/frob-ack/src/rules/drift001.rs::Drift001
#[test]
fn outer_attribute_change_on_an_acked_symbol_fires_drift001_on_attr() {
    let fx = Fixture::new();
    fx.ack(&["src/lib.rs::greet"]);
    fx.edit(
        "src/lib.rs",
        "pub fn greet(name: &str)",
        "#[inline]\npub fn greet(name: &str)",
    );
    let found = fx.findings();
    let msgs = messages(&found, "DRIFT001");
    assert!(msgs.iter().any(|m| m.contains("attr facet")), "{found:?}");
}

const V1_LOCK: &str = r#"version = 1

[entries."src/lib.rs::plain"]
sig = "00"
body = "00"
doc = "00"
acked_by = "Old <old@example.com>"
acked_at = "2026-10-01T00:00:00Z"

[entries."src/lib.rs::gone"]
sig = "00"
body = "00"
doc = "00"
acked_by = "Old <old@example.com>"
acked_at = "2026-10-01T00:00:00Z"
"#;

// frob:tests crates/frob-ack/src/rules/drift004.rs::Drift004
#[test]
fn version_one_lock_is_all_reattest_and_ack_all_under_scheme_two_clears_it() {
    let fx = Fixture::new();
    std::fs::write(fx.root().join("frob.lock"), V1_LOCK).unwrap();
    fx.commit_all("old lock");
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT004", "DRIFT004"], "{found:?}");
    let msgs = messages(&found, "DRIFT004");
    assert!(msgs.iter().any(|m| m.contains("src/lib.rs::plain")));
    assert!(
        msgs.iter().all(|m| m.contains("file version 1")),
        "{msgs:?}"
    );

    let t = vec!["src/lib.rs::plain".to_owned()];
    assert!(
        ack(
            fx.root(),
            &t,
            false,
            Some("reviewed the contract"),
            gob_time::Clock::now(&gob_time::SystemClock)
        )
        .is_err()
    );
    assert!(
        ack(
            fx.root(),
            &[],
            true,
            None,
            gob_time::Clock::now(&gob_time::SystemClock)
        )
        .is_err(),
        "migration needs a reason"
    );

    let out = ack(
        fx.root(),
        &[],
        true,
        Some("re-attest under digest scheme 2"),
        gob_time::Clock::now(&gob_time::SystemClock),
    )
    .unwrap();
    assert_eq!(out.acked, ["src/lib.rs::greet", "src/lib.rs::plain"]);
    assert_eq!(ids(&fx.findings()), Vec::<String>::new());
    let text = std::fs::read_to_string(fx.root().join("frob.lock")).unwrap();
    assert!(
        text.starts_with("version = 2\ndigest_scheme = 2\n"),
        "{text}"
    );
    assert!(
        !text.contains("gone"),
        "vanished entries are dropped: {text}"
    );
}

// frob:tests crates/frob-ack/src/rules/drift004.rs::Drift004
#[test]
fn scheme_one_lock_under_version_two_is_all_reattest() {
    let fx = Fixture::new();
    fx.ack(&["src/lib.rs::plain"]);
    let text = std::fs::read_to_string(fx.root().join("frob.lock")).unwrap();
    std::fs::write(
        fx.root().join("frob.lock"),
        text.replace("digest_scheme = 2", "digest_scheme = 1"),
    )
    .unwrap();
    fx.commit_all("scheme one lock");
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT004"], "{found:?}");
    assert!(messages(&found, "DRIFT004")[0].contains("digest scheme 1"));
    let out = ack(
        fx.root(),
        &[],
        true,
        Some("re-attest under scheme 2"),
        gob_time::Clock::now(&gob_time::SystemClock),
    )
    .unwrap();
    assert_eq!(out.acked, ["src/lib.rs::greet", "src/lib.rs::plain"]);
    assert_eq!(ids(&fx.findings()), Vec::<String>::new());
}

#[test]
fn lock_and_symbols_agree_on_the_digest_scheme() {
    assert_eq!(gob_lock::DIGEST_SCHEME, gob_symbols::DIGEST_SCHEME);
    assert_eq!(gob_symbols::DIGEST_SCHEME, 2);
}

// frob:tests crates/frob-ack/src/rules/drift001.rs::Drift001
#[test]
fn crlf_checkout_under_autocrlf_is_not_drift_but_a_real_edit_still_is() {
    let fx = Fixture::with_autocrlf("true");
    fx.ack(&["src/lib.rs::greet", "src/lib.rs::plain"]);
    assert_eq!(ids(&fx.findings()), Vec::<String>::new());

    fx.to_crlf("src/lib.rs");
    fx.to_crlf("docs/guide.md");
    assert_eq!(git(fx.root(), &["diff", "--stat"]), "");
    let found = fx.findings();
    assert_eq!(ids(&found), Vec::<String>::new(), "{found:?}");

    fx.edit("src/lib.rs", "hello {name}", "hi {name}");
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT001"], "{found:?}");
    assert!(messages(&found, "DRIFT001")[0].contains("body facet"));
}

// frob:ticket 01M4D6NH5VT2E2ZRRVYMD4XAA7
// frob:tests crates/frob-ack/src/inputs.rs::collect
#[test]
fn a_fresh_worktree_shares_the_primary_checkouts_cache_not_its_own() {
    let fx = Fixture::new();
    let _ = fx.findings();
    std::hint::black_box(evaluate(
        fx.root(),
        &Inputs::collect(fx.root()).expect("collect"),
    ));
    let shared = gob_cache::shared_dir(fx.root(), ".frob")
        .expect("per-user cache dir")
        .join("cache.sqlite");
    assert!(shared.exists(), "the primary run fills the shared cache");
    assert!(
        !fx.root().join(".frob/cache.sqlite").exists(),
        "no per-checkout cache"
    );
    let wt = fx.root().join("wt");
    let wt_arg = Shown::with_home(&wt, None);
    git(
        fx.root(),
        &["worktree", "add", "-q", "-b", "side", wt_arg.as_str()],
    );
    let inputs = Inputs::collect(&wt).expect("collect in the worktree");
    std::hint::black_box(evaluate(&wt, &inputs));
    assert!(
        !wt.join(".frob/cache.sqlite").exists(),
        "the worktree opens the shared cache instead of creating its own"
    );
}

const TICKET: &str = "01MA2Z3E50NFKXH6Y9Q6P66K5V";

fn with_ticket(
    fx: &Fixture,
    targets: &[&str],
    ticket: &str,
) -> Result<frob_ack::AckOutcome, frob_ack::AckError> {
    let t: Vec<String> = targets.iter().map(|s| (*s).to_owned()).collect();
    frob_ack::ack_with(
        fx.root(),
        &t,
        false,
        Some("reviewed the contract in full"),
        gob_time::Clock::now(&gob_time::SystemClock),
        &frob_ack::AckOptions {
            ticket: Some(ticket.to_owned()),
            ..frob_ack::AckOptions::default()
        },
    )
}

// frob:tests crates/frob-ack/src/ack.rs::plan_ack_with
// frob:tests crates/frob-ack/src/eval.rs::drift007
#[test]
fn ticket_is_recorded_validated_and_judged_against_the_ledger() {
    let fx = Fixture::new();
    let bad = with_ticket(&fx, &["src/lib.rs::plain"], "not-a-ticket").unwrap_err();
    assert!(bad.to_string().contains("--ticket"), "{bad}");
    let out = with_ticket(&fx, &["src/lib.rs::plain"], TICKET).expect("ack");
    assert_eq!(out.acked, ["src/lib.rs::plain"]);
    let lock = std::fs::read_to_string(fx.root().join("frob.lock")).unwrap();
    assert!(lock.contains(&format!("ticket = \"{TICKET}\"")), "{lock}");
    // No ledger branch: the standing is unknown, which is reported, never passed.
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT007"], "{found:?}");
    assert!(messages(&found, "DRIFT007")[0].contains("cannot be read"));
    // A ledger that does not hold the ticket: an error.
    let empty = git(fx.root(), &["hash-object", "-t", "tree", "/dev/null"]);
    let commit = git(fx.root(), &["commit-tree", &empty, "-m", "ledger"]);
    git(
        fx.root(),
        &["update-ref", "refs/heads/frob-tickets", &commit],
    );
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT007"], "{found:?}");
    assert!(
        messages(&found, "DRIFT007")[0].contains("does not hold"),
        "{found:?}"
    );
}

// frob:tests crates/frob-ack/src/ack.rs::revoke_with
// frob:tests crates/frob-ack/src/ack.rs::refuse_revoked
#[test]
fn revoke_marks_the_row_fires_drift005_and_a_self_ack_cannot_undo_it() {
    let fx = Fixture::new();
    fx.ack(&["src/lib.rs::plain"]);
    let now = || gob_time::Clock::now(&gob_time::SystemClock);
    let opts = frob_ack::AckOptions::default();
    let key = "src/lib.rs::plain";
    assert!(frob_ack::revoke_with(fx.root(), key, " ", now(), &opts, false).is_err());
    assert!(
        frob_ack::revoke_with(fx.root(), "src/lib.rs::nope", "x", now(), &opts, false).is_err()
    );
    let dry = frob_ack::revoke_with(fx.root(), key, "wrong", now(), &opts, true).unwrap();
    assert_eq!(dry.acked, [key]);
    assert!(dry.commit.is_none());
    assert_eq!(ids(&fx.findings()), Vec::<String>::new());
    let out = frob_ack::revoke_with(
        fx.root(),
        key,
        "the contract was misread",
        now(),
        &opts,
        false,
    )
    .unwrap();
    assert_eq!(out.acked, [key]);
    assert!(out.commit.is_some());
    let log = git(fx.root(), &["log", "--format=%s", "main"]);
    assert!(log.lines().any(|l| l == format!("revoke: {key}")), "{log}");
    let found = fx.findings();
    assert_eq!(ids(&found), ["DRIFT005"], "{found:?}");
    assert!(messages(&found, "DRIFT005")[0].contains("revoked"));
    let again = frob_ack::revoke_with(fx.root(), key, "again", now(), &opts, false).unwrap();
    assert!(again.acked.is_empty() && again.commit.is_none());
    let t = [key.to_owned()];
    let err = frob_ack::ack(fx.root(), &t, false, Some("trust me"), now()).unwrap_err();
    assert!(err.to_string().contains("E-ACK-REVOKED"), "{err}");
}

// frob:tests crates/frob-ack/src/stale.rs::batch_targets
// frob:tests crates/frob-ack/src/stale.rs::set_digest
#[test]
fn reviewed_set_acks_the_class_read_and_refuses_a_set_that_moved() {
    let fx = Fixture::new();
    let reason = "contract reviewed carefully";
    let (code, v) = run(&fx, &["ack", "src/lib.rs::greet", "--reason", reason]);
    assert_eq!(code, 0, "{v}");
    let (code, v) = run(&fx, &["ack", "--class", "doc-code", "--reviewed-set", "x"]);
    assert_eq!(code, 2, "nothing stale yet: {v}");
    fx.edit("src/lib.rs", "hello {name}", "hi {name}");
    let (_, v) = run(&fx, &["stale", "--class", "doc-code"]);
    let read = v["data"]["set_digests"]["doc-code"]
        .as_str()
        .expect("a digest for the stale class")
        .to_owned();
    let args = |d: &str| {
        vec![
            "ack".to_owned(),
            "--class".to_owned(),
            "doc-code".to_owned(),
            "--reviewed-set".to_owned(),
            d.to_owned(),
            "--reason".to_owned(),
            reason.to_owned(),
        ]
    };
    let call = |d: &str| {
        let a = args(d);
        let refs: Vec<&str> = a.iter().map(String::as_str).collect();
        run(&fx, &refs)
    };
    let (code, v) = call("0000");
    assert_eq!(code, 2, "{v}");
    assert!(
        v.to_string().contains(&read),
        "names the current digest: {v}"
    );
    // Editing the same anchor again moves the digest, so the set read is no longer the set acked.
    fx.edit("src/lib.rs", "hi {name}", "yo {name}");
    let (code, v) = call(&read);
    assert_eq!(code, 2, "{v}");
    let (_, v) = run(&fx, &["stale", "--class", "doc-code"]);
    let fresh = v["data"]["set_digests"]["doc-code"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_ne!(fresh, read);
    let (code, v) = call(&fresh);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["data"]["acked"][0], "src/lib.rs::greet");
    let (_, v) = run(&fx, &["stale"]);
    assert_eq!(v["data"]["count"], 0, "{v}");
}

// frob:tests crates/frob-ack/src/stale.rs::batch_targets
// frob:tests crates/frob-ack/src/stale.rs::batch_id
#[test]
fn reviewed_set_refuses_an_omitted_or_cleared_row_and_stamps_one_batch_id() {
    let fx = Fixture::new();
    let reason = "contract reviewed carefully";
    fx.ack(&["src/lib.rs::plain", "src/lib.rs::base"]);
    fx.edit("src/lib.rs", "pub fn plain(x: u32)", "pub fn plain(x: u64)");
    fx.edit("src/lib.rs", "pub fn base(x: u32)", "pub fn base(x: u64)");
    let digest = |fx: &Fixture| {
        let (_, v) = run(fx, &["stale", "--class", "code"]);
        v["data"]["set_digests"]["code"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let both = digest(&fx);
    // Clearing one row leaves a set that omits it: the digest read for one row is not the digest of two.
    let (code, v) = run(&fx, &["ack", "src/lib.rs::base", "--reason", reason]);
    assert_eq!(code, 0, "{v}");
    let one = digest(&fx);
    assert_ne!(one, both);
    fx.edit("src/lib.rs", "pub fn base(x: u64)", "pub fn base(x: i64)");
    let call = |d: &str| {
        run(
            &fx,
            &[
                "ack",
                "--class",
                "code",
                "--reviewed-set",
                d,
                "--reason",
                reason,
            ],
        )
    };
    let (code, v) = call(&one);
    assert_eq!(code, 2, "a set that omits a stale row is refused: {v}");
    let text = v.to_string();
    assert!(
        text.contains("src/lib.rs::base"),
        "names the omitted row: {text}"
    );
    assert!(text.contains("src/lib.rs::plain"), "{text}");
    let now = digest(&fx);
    let (code, v) = call(&now);
    assert_eq!(code, 0, "{v}");
    let lock = std::fs::read_to_string(fx.root().join("frob.lock")).unwrap();
    let ids: Vec<&str> = lock
        .lines()
        .filter_map(|l| l.strip_prefix("batch = \""))
        .collect();
    assert_eq!(ids.len(), 2, "both rows carry a batch id: {lock}");
    assert_eq!(ids[0], ids[1], "one batch id for the whole set");
    assert!(ids[0].starts_with(&now[..16]), "{ids:?}");
    // The set is clear now, so the old digest names a row that is not stale: refused.
    let (code, v) = call(&now);
    assert_eq!(code, 2, "a cleared set is refused: {v}");
}
