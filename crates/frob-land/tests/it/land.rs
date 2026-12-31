#![allow(
    clippy::result_large_err,
    reason = "LandError is large by value; these tests only call land and inspect the error"
)]

//! `land` end to end in temporary repositories (system git required: gob-git spawns it for worktrees and merges).

use gob_path::Shown;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use frob_evidence::events;
use frob_evidence::provider::hash_file;
use frob_land::{LandError, LandLock, LandOptions, LandOutcome, RetryPolicy, land};
use frob_lease::{LeaseConfig, LeaseStore};
use frob_ledger::model::{Category, Outcome, TicketType};
use frob_ledger::ops::NewTicket;
use frob_ledger::{Ledger, LedgerConfig, TicketId};
use frob_worktree::{WorkOptions, Workspace, WorktreeConfig};
use gob_cli::CliError;
use gob_diagnostics::{ExitCode, RefusalClass};
use gob_exec::{Limits, Outcome as ExecOutcome, Program, Runner, Spec};
use gob_git::{CommitOptions, RelPath, Repo};

const MAIN: &str = "refs/heads/main";

fn git_out(dir: &Path, args: &[&str]) -> (i32, String) {
    let spec = Spec {
        program: Program::Git,
        args: args.iter().map(|s| (*s).to_owned()).collect(),
        cwd: Some(dir.to_path_buf()),
        // frob:ticket 01M7BBZ1HGMWFJ3ZGEWXF2C1DD
        // The managed post-commit hook would otherwise run a detached `frob check` from PATH,
        // spawning every configured stage behind the test's back.
        env: vec![(
            frob_worktree::post_commit::OPT_OUT_ENV.to_owned(),
            "1".to_owned(),
        )],
        timeout: Duration::from_secs(60),
        capture: true,
    };
    let out = Runner::new(Limits { jobs: 1 })
        .run(&spec)
        .expect("git runs");
    let ExecOutcome::Exited(code) = out.status else {
        panic!("git {args:?} did not exit");
    };
    (code, format!("{}{}", out.stdout, out.stderr))
}

fn git(dir: &Path, args: &[&str]) {
    let (code, text) = git_out(dir, args);
    assert_eq!(code, 0, "git {args:?}: {text}");
}

fn git_available() -> bool {
    Runner::new(Limits { jobs: 1 })
        .run(&Spec {
            program: Program::Git,
            args: vec!["--version".to_owned()],
            cwd: None,
            env: Vec::new(),
            timeout: Duration::from_secs(10),
            capture: true,
        })
        .is_ok_and(|o| o.status == ExecOutcome::Exited(0))
}

fn marker() -> String {
    ["TO", "DO"].concat()
}

/// `<tmp>/repo` on `main` with a root commit; worktrees go to `<tmp>/repo-wt`.
struct Fixture {
    _tmp: tempfile::TempDir,
    root: PathBuf,
}

/// A started ticket: its id, handle and worktree.
struct Started {
    id: TicketId,
    handle: String,
    wt: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        Self::requiring("criteria_evidenced")
    }

    /// A fixture whose `[pm] done_requires` is exactly `requirement`.
    fn requiring(requirement: &str) -> Self {
        Self::configured(requirement, "")
    }

    /// A fixture whose `frob.toml` is the `[pm]` requirement followed by `extra` TOML.
    fn configured(requirement: &str, extra: &str) -> Self {
        Self::configured_off(
            requirement,
            extra,
            &["PM007", "PM032", "PM033", "DOC003", "DOC007"],
        )
    }

    /// A fixture with PM033 (the ready-queue rule) left on, for tests that read its message.
    // frob:ticket 01M9TRY860TJQJKAC5XCFM7989
    fn with_ready_queue_rule() -> Self {
        Self::configured_off(
            "criteria_evidenced",
            "",
            &["PM007", "PM032", "DOC003", "DOC007"],
        )
    }

    /// Like `configured`, with exactly the rules in `off` switched off in `frob.toml`.
    // frob:ticket 01M9TRY860TJQJKAC5XCFM7989
    fn configured_off(requirement: &str, extra: &str, off: &[&str]) -> Self {
        use std::fmt::Write as _;
        let mut rules_off = String::new();
        for r in off {
            write!(
                rules_off,
                "[rules.{r}]\nseverity = \"off\"\nreason = \"fixture\"\n"
            )
            .ok();
        }
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("repo");
        std::fs::create_dir(&root).expect("mkdir");
        let repo = Repo::init(&root).expect("init");
        std::fs::write(repo.git_dir().join("HEAD"), "ref: refs/heads/main\n").expect("head");
        let cfg = std::fs::read_to_string(repo.git_dir().join("config")).expect("config");
        std::fs::write(
            repo.git_dir().join("config"),
            format!(
                "{cfg}[user]\n\tname = Test User\n\temail = test@example.com\n[core]\n\tautocrlf = false\n[init]\n\tdefaultBranch = main\n"
            ),
        )
        .expect("identity");
        drop(repo);
        let repo = Repo::discover(&root).expect("discover");
        repo.commit_paths(
            MAIN,
            &[
                (
                    RelPath::new("README.md").expect("path"),
                    Some(b"hello\n".to_vec()),
                ),
                (
                    RelPath::new("frob.toml").expect("path"),
                    Some(
                        format!("[tickets]\nref_mode = \"trunk\"\n[rules]\nramp = false\n{rules_off}[pm]\ndone_requires = [\"{requirement}\"]\n{extra}").into_bytes(),
                    ),
                ),
                (
                    RelPath::new(".gitignore").expect("path"),
                    Some(b".frob/\n".to_vec()),
                ),
            ],
            "root",
            &CommitOptions::default(),
        )
        .expect("root commit");
        Self { _tmp: tmp, root }
    }

    fn repo(&self) -> Repo {
        Repo::discover(&self.root).expect("repo")
    }

    fn ledger(&self) -> Ledger {
        Ledger::open(
            self.repo(),
            LedgerConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        )
    }

    fn leases(&self) -> LeaseStore {
        LeaseStore::open(
            &self.repo(),
            LeaseConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        )
        .expect("leases")
    }

    fn main_tip(&self) -> String {
        self.repo().rev_parse("main").expect("main").to_string()
    }

    /// Create a task with `scope` and `work` it.
    fn start(&self, title: &str, scope: &[&str]) -> Started {
        self.start_with(title, scope, &[])
    }

    /// Like `start`, with acceptance criteria on the ticket.
    fn start_with(&self, title: &str, scope: &[&str], acceptance: &[&str]) -> Started {
        self.start_typed(title, TicketType::Task, scope, acceptance)
    }

    /// Like `start_with`, with an explicit ticket type.
    fn start_typed(
        &self,
        title: &str,
        ty: TicketType,
        scope: &[&str],
        acceptance: &[&str],
    ) -> Started {
        let ledger = self.ledger();
        let leases = self.leases();
        let cfg = WorktreeConfig::load(&self.root).expect("config");
        let mut req = NewTicket::new(title, ty);
        req.scope = scope.iter().map(|s| (*s).to_owned()).collect();
        req.acceptance = acceptance.iter().map(|s| (*s).to_owned()).collect();
        if ty == TicketType::Task && acceptance.is_empty() {
            // Task fixtures that are not about criteria waive the zero-criteria refusal explicitly (~SEWGFDJ).
            req.labels = vec!["no-criteria".to_owned()];
        }
        let created = ledger.new_ticket(req).expect("new");
        let id = created.ticket.front.id;
        let ws = Workspace {
            ledger: &ledger,
            leases: &leases,
            config: &cfg,
        };
        let started = ws
            .work(&id.to_string(), &WorkOptions::default())
            .expect("work");
        Started {
            id,
            handle: created.handle,
            wt: started.path,
        }
    }

    /// Write `rel` in the worktree and commit it there.
    fn commit_in(wt: &Path, rel: &str, text: &str) {
        let full = wt.join(rel);
        std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
        std::fs::write(full, text).expect("write");
        git(wt, &["add", "-A"]);
        git(wt, &["commit", "-q", "-m", &format!("add {rel}")]);
    }

    /// Record a measured file evidence record for `rel` on the ticket.
    fn evidence(s: &Started, rel: &str) {
        let rec = hash_file(
            &s.wt,
            rel,
            &[],
            frob_ledger::model::Stamp::from_unix(1_800_000_000),
        )
        .expect("hash");
        // From the worktree, as `frob ticket evidence add` runs there: the ledger commit moves
        // `main` without syncing the primary checkout, which land must cope with.
        let from_wt = Ledger::open(
            Repo::discover(&s.wt).expect("repo"),
            LedgerConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        );
        events::append(&from_wt, s.id, &rec).expect("append");
    }

    fn opts(s: &Started) -> LandOptions {
        LandOptions {
            handle: Some(s.handle.clone()),
            tool_trust: Some(Arc::new(frob_check::tool_trust::TrustAnyTool)),
            ..LandOptions::default()
        }
    }
}

fn refusal(e: &LandError) -> &gob_diagnostics::Refusal {
    e.refusal().unwrap_or_else(|| panic!("not a refusal: {e}"))
}

// frob:tests crates/frob-land/src/cited_tickets.rs::gate
#[test]
fn dangling_ticket_citation_blocks_land_before_push() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Cite", &["src/**"]);
    Fixture::commit_in(
        &s.wt,
        "src/c.rs",
        "// frob:ticket 01M7ZZZZZZZZZZZZZZZZZZZZZZ\nfn c() {}\n",
    );
    Fixture::evidence(&s, "src/c.rs");
    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("dangling citation must refuse");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-CITED-MISSING", "{r:?}");
    assert!(r.message.contains("E-DOCTOR-CITED-MISSING"), "{r:?}");
}

#[test]
fn happy_path_lands_closes_and_cleans_up() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");

    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land");
    assert!(!out.already && out.closed && !out.dry_run);
    assert_eq!(out.outcome, Some(Outcome::Done));
    let blob = fx.repo().read_blob_at("main", "src/a.rs").expect("read");
    assert_eq!(
        blob.as_deref(),
        Some(b"fn a() {}\n".as_slice()),
        "base has the commit"
    );
    assert!(
        fx.root.join("src/a.rs").exists(),
        "primary checkout updated"
    );

    let ledger = fx.ledger();
    let view = ledger.show(s.id).expect("show");
    assert_eq!(view.summary.category, Category::Done);
    assert_eq!(view.ticket.front.outcome, Some(Outcome::Done));
    let kinds: Vec<String> = ledger
        .events(s.id)
        .expect("events")
        .into_iter()
        .map(|e| e.kind)
        .collect();
    assert!(kinds.iter().any(|k| k == "land"), "{kinds:?}");
    assert!(
        fx.leases().live_lease(s.id).expect("lease").is_none(),
        "lease released"
    );
    assert!(!s.wt.exists(), "worktree removed");
    let (_, branches) = git_out(&fx.root, &["branch", "--list", "ticket/*"]);
    assert!(branches.trim().is_empty(), "branch deleted: {branches}");
    let (_, log) = git_out(&fx.root, &["log", "--format=%s", "main"]);
    assert!(
        log.contains("tickets(land)"),
        "ledger commit on the ledger ref: {log}"
    );
    assert!(
        log.contains("tickets(close)") || log.contains("tickets(transition)"),
        "{log}"
    );

    let again = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("second land");
    assert!(again.already && !again.closed, "second land is a no-op");
}

/// Seconds recorded for `a` in a land summary's per-activity totals, if it has an entry.
fn activity_secs(
    totals: &[frob_metrics::activity::ActivityTotal],
    a: frob_metrics::activity::Activity,
) -> Option<i64> {
    totals.iter().find(|t| t.activity == a).map(|t| t.secs)
}

// frob:ticket 01M48Q2BWRT117K8E163MWHDN2
// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn land_summary_carries_per_activity_totals_and_writes_nothing_to_the_code_branch() {
    use frob_metrics::activity::{Activity, Journal, Signal};
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add activity", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let journal = Journal::in_common_dir(&fx.root.join(".git"));
    for sig in [
        Signal::Lease { at: 0 },
        Signal::Commit { at: 100 },
        Signal::TestRun { from: 150, to: 250 },
    ] {
        journal.record(&s.id.to_string(), &sig).expect("record");
    }
    let (_, before) = git_out(&fx.root, &["ls-tree", "-r", "--name-only", "main"]);

    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land");

    // The real lease signal from `start` adds a second or so of implementing time after the seeded span.
    assert!(activity_secs(&out.activity, Activity::Implementing).is_some_and(|i| i >= 150));
    assert_eq!(activity_secs(&out.activity, Activity::Testing), Some(100));
    assert_eq!(activity_secs(&out.activity, Activity::Waiting), Some(0));
    assert!(activity_secs(&out.activity, Activity::Landing).is_some_and(|l| l >= 0));

    let (_, after) = git_out(&fx.root, &["ls-tree", "-r", "--name-only", "main"]);
    let added: Vec<&str> = after
        .lines()
        .filter(|l| !before.lines().any(|b| b == *l))
        .collect();
    assert!(
        added.iter().all(|p| p.starts_with("src/")
            || p.starts_with("changelog.d/")
            || p.starts_with(".frob/")
            || p.starts_with("tickets/")),
        "only the ticket's own work reaches main: {added:?}"
    );
    assert!(
        !after.lines().any(|l| l.contains("activity")
            || std::path::Path::new(l)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("jsonl"))),
        "no activity journal on the code branch: {after}"
    );
    let (_, status) = git_out(&fx.root, &["status", "--porcelain"]);
    assert!(
        !status.contains("activity"),
        "journal is untracked-invisible: {status}"
    );
}

// frob:ticket 01M5CW03RV49WAJZQ1B76X0RQ0
// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn trunk_land_pushes_after_the_ledger_step_so_origin_has_the_close() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let origin = fx.root.with_file_name("origin.git");
    git(&fx.root, &["init", "-q", "--bare", "../origin.git"]);
    git(&fx.root, &["remote", "add", "origin", "../origin.git"]);
    let s = fx.start("Add pushed", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/p.rs", "fn p() {}\n");
    Fixture::evidence(&s, "src/p.rs");

    let out = land(
        &fx.root,
        &LandOptions {
            push: true,
            ..Fixture::opts(&s)
        },
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land");
    assert!(out.closed && out.pushed, "{:?}", out.warnings);
    let (_, remote_tip) = git_out(&origin, &["rev-parse", "main"]);
    assert_eq!(
        remote_tip.trim(),
        fx.main_tip(),
        "one push carried code and close"
    );
    let (_, log) = git_out(&origin, &["log", "--format=%s", "main"]);
    assert!(
        log.contains("tickets(land)"),
        "origin lacks the land event: {log}"
    );
    assert!(
        log.contains("tickets(close)") || log.contains("tickets(transition)"),
        "origin lacks the close: {log}"
    );
}

/// Counts `repository discovered` events per git dir on the thread that installs it.
#[derive(Clone, Default)]
struct DiscoverCounter {
    seen: Arc<std::sync::Mutex<Vec<String>>>,
}

impl tracing::Subscriber for DiscoverCounter {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
    fn event(&self, event: &tracing::Event<'_>) {
        struct V(String, String);
        impl tracing::field::Visit for V {
            fn record_debug(&mut self, f: &tracing::field::Field, v: &dyn std::fmt::Debug) {
                match f.name() {
                    "message" => self.0 = format!("{v:?}"),
                    "git_dir" => self.1 = format!("{v:?}"),
                    _ => {}
                }
            }
        }
        let mut v = V(String::new(), String::new());
        event.record(&mut v);
        if v.0 == "repository discovered" {
            self.seen.lock().expect("lock").push(v.1);
        }
    }
}

/// A fixture whose started ticket committed `text` at `rel` and recorded evidence for it.
fn fixture_with_evidence(title: &str, rel: &str, text: &str) -> (Fixture, Started) {
    let fx = Fixture::new();
    let s = fx.start(title, &["src/**"]);
    Fixture::commit_in(&s.wt, rel, text);
    Fixture::evidence(&s, rel);
    (fx, s)
}

/// Land the started ticket while `counter` records every repository discovery.
fn land_counting(
    fx: &Fixture,
    s: &Started,
    counter: &DiscoverCounter,
) -> Result<LandOutcome, LandError> {
    tracing::subscriber::with_default(counter.clone(), || {
        land(
            &fx.root,
            &Fixture::opts(s),
            &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
        )
    })
}

// frob:ticket 01M4CTE7T75F9XM8XN1R1VFD4X
// frob:tests crates/frob-land/src/land.rs::begin
#[test]
fn land_opens_each_repository_once() {
    if !git_available() {
        return;
    }
    let (fx, s) = fixture_with_evidence("Add a", "src/a.rs", "fn a() {}\n");

    let counter = DiscoverCounter::default();
    let out = land_counting(&fx, &s, &counter).expect("land");
    assert!(out.closed);
    let seen = counter.seen.lock().expect("lock").clone();
    // The invoking (primary) checkout is opened once and shared by the workspace, the lease
    // store and gc; the ticket worktree and the ratchet checkout are opened by frob-check.
    // The logged value is Debug-escaped (backslashes doubled on Windows) and gix may log either
    // separator, so compare both sides as `/` text.
    let primary = norm(&Shown::with_home(fx.repo().git_dir(), None).to_string());
    let opens = seen.iter().filter(|d| norm(d) == primary).count();
    assert_eq!(opens, 1, "primary opened {opens} times: {seen:?}");
}

// frob:ticket 01M424QEMYGC9VZZYX9BZXZK29
#[test]
fn land_runs_the_throttled_gc_pass_after_removing_the_worktree() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add g", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/g.rs", "fn g() {}\n");
    Fixture::evidence(&s, "src/g.rs");
    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land");
    assert!(out.closed && !s.wt.exists());
    let stamp = fx.repo().common_dir().join("frob").join("gc.json");
    let text = std::fs::read_to_string(&stamp).expect("land left a gc stamp");
    assert!(text.contains("\"passes\": 1"), "{text}");
}

#[test]
fn red_check_refuses_with_exit_3_and_moves_nothing() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add b", &["src/**"]);
    Fixture::commit_in(
        &s.wt,
        "src/b.rs",
        &format!("// {}: finish this\nfn b() {{}}\n", marker()),
    );
    Fixture::evidence(&s, "src/b.rs");
    let before = fx.main_tip();

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("red check");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-CHECK-RED");
    assert_eq!(r.class, RefusalClass::GuardNeedsAction);
    assert_eq!(
        r.remedy.as_deref(),
        Some(format!("frob check --ticket {}", s.handle).as_str())
    );
    assert_eq!(CliError::from(err).exit_code(), ExitCode::Refused);
    assert_eq!(fx.main_tip(), before, "base did not move");
    assert_eq!(
        fx.ledger().show(s.id).expect("show").summary.category,
        Category::InProgress
    );
    assert!(s.wt.exists() && fx.leases().live_lease(s.id).expect("lease").is_some());
}

/// One new error among pre-existing ones: only the new error is listed, the rest are counted.
#[test]
fn red_check_lists_only_blocking_findings_and_counts_the_rest() {
    if !git_available() {
        return;
    }
    // PM rules stay on so main carries pre-existing blocking findings (warnings are retired).
    let fx = Fixture::configured_off("criteria_evidenced", "", &["DOC003", "DOC007"]);
    let s = fx.start("Add b", &["src/**"]);
    Fixture::commit_in(
        &s.wt,
        "src/b.rs",
        &format!("// {}: finish this\nfn b() {{}}\n", marker()),
    );
    Fixture::evidence(&s, "src/b.rs");

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("red check");
    let msg = refusal(&err).message.clone();
    assert!(msg.contains("has 1 new blocking finding(s)"), "{msg}");
    assert!(msg.contains("TODO001 src/b.rs"), "error is listed: {msg}");
    let (listed, tail) = msg.split_once("; ").expect("tail counts the rest");
    assert_eq!(
        listed.matches(" src/").count() + listed.matches(" -:").count(),
        1,
        "only the blocking finding is listed: {msg}"
    );
    assert!(tail.contains("pre-existing blocking finding(s)"), "{msg}");
}

#[test]
fn dirty_worktree_refuses_and_lists_paths() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add c", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/c.rs", "fn c() {}\n");
    std::fs::write(s.wt.join("src/scratch.rs"), "fn x() {}\n").expect("write");
    let before = fx.main_tip();

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("dirty");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-DIRTY");
    assert_eq!(r.class, RefusalClass::GuardNeedsAction);
    assert!(r.message.contains("src/scratch.rs"), "{}", r.message);
    assert_eq!(fx.main_tip(), before);
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
// frob:tests crates/frob-land/src/remedies.rs::dirty_refusal
#[test]
fn untracked_build_output_is_to_be_ignored_not_committed() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add c", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/c.rs", "fn c() {}\n");
    std::fs::create_dir_all(s.wt.join("target/debug")).expect("mkdir");
    std::fs::write(s.wt.join("target/debug/c.o"), "obj").expect("write");

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("dirty");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-DIRTY");
    assert!(r.message.contains("target/ (untracked)"), "{}", r.message);
    assert!(!r.message.contains("c.o"), "{}", r.message);
    let remedy = r.remedy.as_deref().expect("remedy");
    assert!(remedy.starts_with("add target/ to "), "{remedy}");
    assert!(remedy.contains(".gitignore first"), "{remedy}");
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
// frob:tests crates/frob-land/src/remedies.rs::not_leased
#[test]
fn land_with_no_lease_here_points_at_work_not_land() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let opts = LandOptions {
        tool_trust: Some(Arc::new(frob_check::tool_trust::TrustAnyTool)),
        ..LandOptions::default()
    };
    let err = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("nothing leased here");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-NOT-LEASED");
    assert_eq!(r.remedy.as_deref(), Some("frob work <ticket>"));
    let next = r.next_command.as_deref().expect("next command");
    assert_eq!(next.verb_path(), "work");
    assert!(!r.message.contains("frob land"), "{}", r.message);
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
// frob:tests crates/frob-evidence/src/guard.rs::missing_next_command
#[test]
fn missing_evidence_on_a_leased_ticket_leads_with_frob_test() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add m", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/m.rs", "fn m() {}\n");
    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("no evidence");
    let r = refusal(&err);
    assert_eq!(r.code, "E-EVIDENCE-MISSING", "{r:?}");
    assert!(
        r.message.starts_with("run `frob test run --base <ref>`:"),
        "{}",
        r.message
    );
    assert!(
        r.message.contains(&format!(
            "frob ticket evidence add {} --provider command",
            s.handle
        )),
        "{}",
        r.message
    );
    let next = r.next_command.as_deref().expect("next command");
    assert_eq!(next.render(), "frob test run --base <ref>");
}

#[test]
fn conflicting_base_refuses_with_paths_and_leaves_the_worktree_clean() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Edit readme", &["README.md"]);
    Fixture::commit_in(&s.wt, "README.md", "from the ticket\n");
    Fixture::evidence(&s, "README.md");
    fx.repo()
        .commit_paths(
            MAIN,
            &[(
                RelPath::new("README.md").expect("path"),
                Some(b"from the base\n".to_vec()),
            )],
            "base edit",
            &CommitOptions::default(),
        )
        .expect("base commit");
    let before = fx.main_tip();

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("conflict");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-CONFLICT");
    assert!(r.message.contains("README.md"), "{}", r.message);
    assert_eq!(fx.main_tip(), before);
    let (_, status) = git_out(&s.wt, &["status", "--porcelain"]);
    assert!(
        !status.lines().any(|l| l.starts_with("UU")),
        "merge was aborted: {status}"
    );
}

// frob:tests crates/frob-land/src/land.rs::merge_base_in
// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
#[test]
fn a_conflict_in_frob_toml_refuses_with_the_conflict_code_and_restores_the_worktree() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Edit config", &["frob.toml"]);
    Fixture::commit_in(
        &s.wt,
        "frob.toml",
        "[tickets]\nref_mode = \"trunk\"\n[pm]\ndone_requires = [\"criteria_evidenced\", \"no_open_children\"]\n",
    );
    Fixture::evidence(&s, "frob.toml");
    fx.repo()
        .commit_paths(
            MAIN,
            &[(
                RelPath::new("frob.toml").expect("path"),
                Some(
                    b"[tickets]\nref_mode = \"trunk\"\n[pm]\ndone_requires = [\"criteria_evidenced\", \"objective_target_met\"]\n"
                        .to_vec(),
                ),
            )],
            "base config edit",
            &CommitOptions::default(),
        )
        .expect("base commit");
    let head = git_out(&s.wt, &["rev-parse", "HEAD"]).1;
    let status = git_out(&s.wt, &["status", "--porcelain"]).1;
    let toml = std::fs::read(s.wt.join("frob.toml")).expect("read");

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("conflict");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-CONFLICT", "{err}");
    assert!(r.message.contains("frob.toml"), "{}", r.message);
    assert_eq!(git_out(&s.wt, &["rev-parse", "HEAD"]).1, head);
    assert_eq!(git_out(&s.wt, &["status", "--porcelain"]).1, status);
    assert_eq!(std::fs::read(s.wt.join("frob.toml")).expect("read"), toml);
    let (merge_head, _) = git_out(&s.wt, &["rev-parse", "-q", "--verify", "MERGE_HEAD"]);
    assert_ne!(merge_head, 0, "no merge in progress");
}

// frob:tests crates/frob-land/src/land.rs::merge_base_in
// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
#[test]
fn a_conflict_in_frob_toml_and_a_lockfile_probes_with_the_committed_config_and_refuses() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    fx.repo()
        .commit_paths(
            MAIN,
            &[(
                RelPath::new("uv.lock").expect("path"),
                Some(b"base\n".to_vec()),
            )],
            "uv base",
            &CommitOptions::default(),
        )
        .expect("commit");
    let s = fx.start("Edit config and lock", &["frob.toml", "uv.lock"]);
    Fixture::commit_in(&s.wt, "uv.lock", "ticket\n");
    Fixture::commit_in(
        &s.wt,
        "frob.toml",
        "[tickets]\nref_mode = \"trunk\"\n[pm]\ndone_requires = [\"criteria_evidenced\", \"no_open_children\"]\n",
    );
    Fixture::evidence(&s, "frob.toml");
    move_main(&fx.root, "uv.lock", "moved\n");
    move_main(
        &fx.root,
        "frob.toml",
        "[tickets]\nref_mode = \"trunk\"\n[pm]\ndone_requires = [\"criteria_evidenced\", \"objective_target_met\"]\n",
    );
    let head = git_out(&s.wt, &["rev-parse", "HEAD"]).1;
    let status = git_out(&s.wt, &["status", "--porcelain"]).1;
    let toml = std::fs::read(s.wt.join("frob.toml")).expect("read");

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("conflict");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-CONFLICT", "{err}");
    assert!(r.message.contains("frob.toml"), "{}", r.message);
    assert_eq!(git_out(&s.wt, &["rev-parse", "HEAD"]).1, head);
    assert_eq!(git_out(&s.wt, &["status", "--porcelain"]).1, status);
    assert_eq!(std::fs::read(s.wt.join("frob.toml")).expect("read"), toml);
    let (merge_head, _) = git_out(&s.wt, &["rev-parse", "-q", "--verify", "MERGE_HEAD"]);
    assert_ne!(merge_head, 0, "no merge in progress");
}

#[test]
fn lock_contention_refuses_retryably_naming_the_holder() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add d", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/d.rs", "fn d() {}\n");
    Fixture::evidence(&s, "src/d.rs");
    let held = LandLock::acquire(fx.repo().common_dir(), Duration::ZERO, "someone landing ~x")
        .expect("lock");
    let before = fx.main_tip();

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("locked");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-LOCKED");
    assert_eq!(r.class, RefusalClass::GuardRetryByWaiting);
    assert!(r.class.retryable());
    assert!(r.message.contains("someone landing ~x"), "{}", r.message);
    assert_eq!(fx.main_tip(), before);
    drop(held);
    land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("lands once the lock is free");
}

#[test]
fn dry_run_plan_is_deterministic_and_changes_nothing() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add e", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/e.rs", "fn e() {}\n");
    Fixture::evidence(&s, "src/e.rs");
    let before = fx.main_tip();
    let dry = LandOptions {
        dry_run: true,
        ..Fixture::opts(&s)
    };

    let a = land(
        &fx.root,
        &dry,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("dry run");
    let b = land(
        &fx.root,
        &dry,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("dry run again");
    assert!(a.dry_run && !a.closed);
    assert_eq!(a.plan, b.plan);
    assert_eq!(a.digest, b.digest);
    assert!(a.digest.as_deref().is_some_and(|d| d.len() == 64));
    assert!(a.plan.len() >= 6, "{:?}", a.plan);
    assert_eq!(fx.main_tip(), before, "nothing moved");
    assert!(s.wt.exists());
    assert_eq!(
        fx.ledger().show(s.id).expect("show").summary.category,
        Category::InProgress
    );
}

// frob:ticket 01M4FG552GZ9FMB000B76AS8XH
// frob:tests crates/frob-land/src/land.rs::ledger_only_ahead
#[test]
fn dry_run_treats_a_base_that_moved_only_by_ledger_commits_as_merged() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add g", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/g.rs", "fn g() {}\n");
    Fixture::evidence(&s, "src/g.rs");
    let dry = LandOptions {
        dry_run: true,
        ..Fixture::opts(&s)
    };
    let clock = || Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;

    move_main(&fx.root, "tickets/zz-note.txt", "note\n");
    let ledger_only = land(&fx.root, &dry, &clock()).expect("dry run");
    assert!(
        !ledger_only
            .warnings
            .iter()
            .any(|w| w.contains("check skipped")),
        "{:?}",
        ledger_only.warnings
    );

    move_main(&fx.root, "src/other.rs", "fn other() {}\n");
    let code = land(&fx.root, &dry, &clock()).expect("dry run");
    assert!(
        code.warnings.iter().any(|w| w.contains("check skipped")),
        "a code commit on the base is still reported: {:?}",
        code.warnings
    );
}

#[test]
fn missing_evidence_refuses_unless_bypassed_with_a_reason() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add f", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/f.rs", "fn f() {}\n");

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("no evidence");
    assert_eq!(refusal(&err).code, "E-EVIDENCE-MISSING");

    let opts = LandOptions {
        no_evidence_reason: Some("covered elsewhere".to_owned()),
        ..Fixture::opts(&s)
    };
    let out = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("bypassed land");
    assert!(out.closed);
}

/// Land `s` (a leased ticket with evidence missing and an unbound criterion), optionally as a dry run.
fn land_unproven(fx: &Fixture, dry_run: bool) -> LandError {
    let s = fx.start_with("Add g", &["src/**"], &["it works"]);
    Fixture::commit_in(&s.wt, "src/g.rs", "fn g() {}\n");
    let opts = LandOptions {
        dry_run,
        ..Fixture::opts(&s)
    };
    land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("unproven")
}

// frob:ticket 01M9WGXKN1ND6ZSM40H0N40TFZ
#[test]
fn a_leased_land_reports_missing_evidence_and_unbound_criteria_together() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let err = land_unproven(&fx, false);
    let r = refusal(&err);
    assert_eq!(r.code, "E-EVIDENCE-MISSING", "{r:?}");
    assert!(
        r.message.contains("E-DONE-CRITERIA-UNBOUND"),
        "{}",
        r.message
    );
    assert!(r.message.contains("--accepts-all"), "{}", r.message);
}

// frob:ticket 01M9WGXKN1ND6ZSM40H0N40TFZ
#[test]
fn a_dry_run_reports_the_same_combined_refusal() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let err = land_unproven(&fx, true);
    let r = refusal(&err);
    assert_eq!(r.code, "E-EVIDENCE-MISSING", "{r:?}");
    assert!(
        r.message.contains("E-DONE-CRITERIA-UNBOUND"),
        "{}",
        r.message
    );
}

// frob:ticket 01M9WGXKN1ND6ZSM40H0N40TFZ
#[test]
fn an_unleased_land_also_reports_the_evidence_and_criteria_problems() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let mut req = NewTicket::new("Idle", TicketType::Task);
    req.scope = vec!["docs/**".to_owned()];
    req.acceptance = vec!["it works".to_owned()];
    let idle = fx.ledger().new_ticket(req).expect("new");
    let err = land(
        &fx.root,
        &LandOptions {
            handle: Some(idle.handle.clone()),
            ..LandOptions::default()
        },
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("not leased");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-NOT-LEASED", "{r:?}");
    assert!(r.message.contains("E-EVIDENCE-MISSING"), "{}", r.message);
    assert!(
        r.message.contains("E-DONE-CRITERIA-UNBOUND"),
        "{}",
        r.message
    );
    assert_eq!(
        r.remedy.as_deref(),
        Some(format!("frob work {}", idle.handle).as_str())
    );
}

// frob:ticket 01M412CMSRCHNXHEEENY8ZYBDW
// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn no_changelog_with_a_reason_lands_without_a_fragment_and_records_the_event() {
    if !git_available() {
        return;
    }
    let fx = Fixture::requiring("changelog_fragment");
    let s = fx.start("Design doc", &["docs/**"]);
    Fixture::commit_in(&s.wt, "docs/d.md", "design\n");
    Fixture::evidence(&s, "docs/d.md");

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("no fragment");
    let r = refusal(&err);
    assert!(
        r.code == "E-DONE-CHANGELOG-FRAGMENT" || r.code == "E-LAND-CHECK-RED",
        "{}",
        r.code
    );

    let opts = LandOptions {
        no_changelog_reason: Some("design only".to_owned()),
        ..Fixture::opts(&s)
    };
    let out = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("exempt land");
    assert!(out.closed);
    assert_eq!(out.changelog_exempt.as_deref(), Some("design only"));
    let events = fx.ledger().events(s.id).expect("events");
    let x = frob_ledger::event::changelog_exemption(&events).expect("changelog-exempt event");
    assert_eq!(x.reason, "design only");
}

// frob:ticket 01M40WS6200M99J09D5XGAS05X
#[test]
fn an_unbound_criterion_refuses_the_land_naming_it_and_the_bypass_and_moves_nothing() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start_with("Add g", &["src/**"], &["g answers"]);
    Fixture::commit_in(&s.wt, "src/g.rs", "fn g() {}\n");
    Fixture::evidence(&s, "src/g.rs");
    let before = fx.main_tip();

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("unbound criterion");
    let r = refusal(&err);
    assert_eq!(r.code, "E-DONE-CRITERIA-UNBOUND");
    assert!(r.message.contains("g answers"), "{}", r.message);
    assert!(
        r.remedy
            .as_deref()
            .is_some_and(|c| c.contains("--no-evidence --reason")),
        "{:?}",
        r.remedy
    );
    assert_eq!(fx.main_tip(), before, "base did not move");
    assert_eq!(
        fx.ledger().show(s.id).expect("show").summary.category,
        Category::InProgress
    );
}

// frob:ticket 01M4FJ57NER0WMX4FPNY7E721R
// frob:tests crates/frob-land/src/land.rs::prepare
#[test]
fn the_close_guards_refuse_before_the_base_is_merged_or_checked() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start_with("Add h", &["src/**"], &["h answers"]);
    Fixture::commit_in(&s.wt, "src/h.rs", "fn h() {}\n");
    Fixture::evidence(&s, "src/h.rs");
    // A code commit on the base: a land that got as far as the merge would move the branch tip.
    move_main(&fx.root, "src/other.rs", "fn other() {}\n");
    let tip = git_out(&s.wt, &["rev-parse", "HEAD"]).1;

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("unbound criterion");
    assert_eq!(refusal(&err).code, "E-DONE-CRITERIA-UNBOUND");
    assert_eq!(
        git_out(&s.wt, &["rev-parse", "HEAD"]).1,
        tip,
        "the base was not merged into the ticket branch"
    );
}

// frob:ticket 01M1T07NXZ5WQR200M5H1NWDN9
// frob:tests crates/frob-evidence/src/done.rs::DoneGuard.check
#[test]
fn a_story_without_criteria_refuses_its_own_land_and_a_chore_without_still_lands() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start_typed("Add h", TicketType::Story, &["src/**"], &[]);
    Fixture::commit_in(&s.wt, "src/h.rs", "fn h() {}\n");
    Fixture::evidence(&s, "src/h.rs");
    let before = fx.main_tip();

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("zero criteria");
    let r = refusal(&err);
    assert_eq!(r.code, "E-DONE-NO-CRITERIA");
    assert!(r.message.contains("story"), "{}", r.message);
    assert_eq!(fx.main_tip(), before, "base did not move");

    let t = fx.start_typed("Add i", TicketType::Chore, &["lib/**"], &[]);
    Fixture::commit_in(&t.wt, "lib/i.rs", "fn i() {}\n");
    Fixture::evidence(&t, "lib/i.rs");
    land(
        &fx.root,
        &Fixture::opts(&t),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("chore is exempt");
}

#[test]
fn an_unleased_ticket_and_another_worktree_are_refused() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let ledger = fx.ledger();
    let mut req = NewTicket::new("Untouched", TicketType::Task);
    req.scope = vec!["docs/**".to_owned()];
    let idle = ledger.new_ticket(req).expect("new");
    let err = land(
        &fx.root,
        &LandOptions {
            handle: Some(idle.handle.clone()),
            ..LandOptions::default()
        },
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("not leased");
    assert_eq!(refusal(&err).code, "E-LAND-NOT-LEASED");

    let a = fx.start("A", &["src/a/**"]);
    let b = fx.start("B", &["src/b/**"]);
    let err = land(
        &b.wt,
        &Fixture::opts(&a),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("wrong worktree");
    assert_eq!(refusal(&err).code, "E-LAND-WRONG-WORKTREE");
}

#[test]
fn landing_from_inside_the_worktree_defaults_to_its_ticket() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add g", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/g.rs", "fn g() {}\n");
    Fixture::evidence(&s, "src/g.rs");

    let out = land(
        &s.wt,
        &LandOptions::default(),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land from the worktree");
    assert_eq!(out.id, s.id);
    assert!(out.closed && !s.wt.exists());
}

/// A retry policy with millisecond backoff that runs `mover(attempt)` before each compare-and-swap.
fn retry_with(budget_ms: u64, mover: impl Fn(u32) + Send + Sync + 'static) -> RetryPolicy {
    RetryPolicy {
        backoff_base: Duration::from_millis(1),
        backoff_max: Duration::from_millis(2),
        budget: Some(Duration::from_millis(budget_ms)),
        before_attempt: Some(Arc::new(mover)),
    }
}

/// Commit `rel` straight onto `main`, the way another agent's ledger or code commit moves the base.
fn move_main(root: &Path, rel: &str, text: &str) {
    let repo = Repo::discover(root).expect("repo");
    repo.commit_paths(
        MAIN,
        &[(
            RelPath::new(rel).expect("path"),
            Some(text.as_bytes().to_vec()),
        )],
        "other agent",
        &CommitOptions::default(),
    )
    .expect("move main");
}

// Covers ~VMHTBE7.
// frob:tests crates/frob-land/src/land.rs::verify_check
// frob:tests crates/frob-land/src/plan.rs::StageTiming
#[test]
fn wait_retries_a_base_that_moved_once_with_ledger_only_commits() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let root = fx.root.clone();
    let mut opts = Fixture::opts(&s);
    opts.wait_secs = 5;
    opts.retry = retry_with(4000, move |n| {
        if n == 1 {
            move_main(&root, "tickets/zz-note.txt", "note\n");
        }
    });

    let out = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land retried");
    assert!(out.closed, "landed without a manual retry");
    assert_eq!(out.attempts, 2);
    // frob:ticket 01M4W7DAHAVC5HDWJJ5NPGXR8M
    let names: Vec<&str> = out.stages.iter().map(|s| s.name.as_str()).collect();
    for want in [
        "lock-wait",
        "merge",
        "check",
        "check:scoped",
        "check:head",
        "check:base-findings",
        "retry-reuse",
        "publish",
    ] {
        assert!(names.contains(&want), "stage {want} timed in {names:?}");
    }
    assert!(
        !names.iter().any(|n| n.starts_with("recheck")),
        "a ledger-only base move reuses the first check: {names:?}"
    );
    let blob = fx.repo().read_blob_at("main", "src/a.rs").expect("read");
    assert_eq!(blob.as_deref(), Some(b"fn a() {}\n".as_slice()));
    let note = fx
        .repo()
        .read_blob_at("main", "tickets/zz-note.txt")
        .expect("read");
    assert!(note.is_some(), "the other agent's commit is kept");
}

// Covers ~VMHTBE7.
#[test]
fn wait_retries_a_base_that_moved_with_a_code_change() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let root = fx.root.clone();
    let mut opts = Fixture::opts(&s);
    opts.wait_secs = 5;
    opts.retry = retry_with(4000, move |n| {
        if n == 1 {
            move_main(&root, "docs/other.md", "other\n");
        }
    });

    let out = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land retried");
    assert!(out.closed);
    assert_eq!(out.attempts, 2);
}

// Covers ~VMHTBE7.
#[test]
fn wait_gives_up_naming_the_attempts_when_the_base_keeps_moving() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let root = fx.root.clone();
    let mut opts = Fixture::opts(&s);
    opts.wait_secs = 1;
    opts.retry = retry_with(30, move |n| {
        move_main(&root, &format!("tickets/zz-note-{n}.txt"), "note\n");
    });

    let err = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("budget spent");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-STALE");
    assert_eq!(r.class, RefusalClass::GuardRetryByWaiting);
    assert!(r.message.contains("gave up after"), "{}", r.message);
    assert!(r.message.contains("attempt"), "{}", r.message);
    assert!(
        fx.leases().live_lease(s.id).expect("lease").is_some(),
        "the lease is kept so `frob land` resumes"
    );
}

// Covers ~XV9V6NR.
// frob:tests crates/frob-land/src/land.rs::Publish
#[test]
fn without_wait_a_ledger_only_base_move_folds() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let root = fx.root.clone();
    let mut opts = Fixture::opts(&s);
    opts.retry = retry_with(4000, move |n| {
        if n == 1 {
            move_main(&root, "tickets/zz-note.txt", "note\n");
        }
    });
    let out = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("folded");
    assert!(out.closed);
    assert_eq!(out.attempts, 2);
}

// Covers ~VMHTBE7.
#[test]
fn without_wait_a_code_moved_base_is_not_retried() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let root = fx.root.clone();
    let mut opts = Fixture::opts(&s);
    opts.retry = retry_with(4000, move |n| {
        if n == 1 {
            move_main(&root, "docs/other.md", "other\n");
        }
    });

    let err = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("stale");
    assert_eq!(refusal(&err).code, "E-LAND-STALE");
    assert!(refusal(&err).message.ends_with("moved while landing"));
    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("rerun resumes");
    assert!(out.closed);
    assert_eq!(out.attempts, 1);
}

const BASE_LOCK: &str = "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"base\"\nversion = \"0.1.0\"\n";

fn cargo_ok(dir: &Path, args: &[&str]) -> bool {
    let spec = Spec {
        program: Program::Cargo,
        args: args.iter().map(|s| (*s).to_owned()).collect(),
        cwd: Some(dir.to_path_buf()),
        env: Vec::new(),
        timeout: Duration::from_secs(120),
        capture: true,
    };
    Runner::new(Limits { jobs: 1 })
        .run(&spec)
        .is_ok_and(|o| o.status == ExecOutcome::Exited(0))
}

/// Add workspace member `crates/<name>` in `wt`, regenerate `Cargo.lock` offline and commit.
fn add_member(wt: &Path, name: &str) {
    Fixture::commit_in(
        wt,
        &format!("crates/{name}/Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    );
    Fixture::commit_in(wt, &format!("crates/{name}/src/lib.rs"), "\n");
    assert!(cargo_ok(
        wt,
        &["metadata", "--offline", "--format-version", "1"]
    ));
    git(wt, &["add", "-A"]);
    git(wt, &["commit", "-q", "-m", &format!("lock {name}")]);
}

// Covers ~CTKE1J4.
#[test]
fn a_conflict_confined_to_cargo_lock_is_regenerated_at_land() {
    if !git_available() || !cargo_ok(Path::new("."), &["--version"]) {
        return;
    }
    let fx = Fixture::new();
    fx.repo()
        .commit_paths(
            MAIN,
            &[
                (
                    RelPath::new("Cargo.toml").expect("path"),
                    Some(b"[workspace]\nmembers = [\"crates/*\"]\nresolver = \"2\"\n".to_vec()),
                ),
                (
                    RelPath::new("crates/base/Cargo.toml").expect("path"),
                    Some(
                        b"[package]\nname = \"base\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
                            .to_vec(),
                    ),
                ),
                (
                    RelPath::new("crates/base/src/lib.rs").expect("path"),
                    Some(b"\n".to_vec()),
                ),
                (
                    RelPath::new("Cargo.lock").expect("path"),
                    Some(BASE_LOCK.as_bytes().to_vec()),
                ),
            ],
            "workspace",
            &CommitOptions::default(),
        )
        .expect("workspace commit");
    let one = fx.start("Add one", &["crates/one/**", "Cargo.lock"]);
    let two = fx.start("Add two", &["crates/two/**", "Cargo.lock"]);
    add_member(&one.wt, "one");
    add_member(&two.wt, "two");
    Fixture::evidence(&one, "crates/one/src/lib.rs");
    Fixture::evidence(&two, "crates/two/src/lib.rs");

    land(
        &fx.root,
        &Fixture::opts(&one),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("first land");
    let out = land(
        &fx.root,
        &Fixture::opts(&two),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("second land regenerates the lockfile");
    assert!(out.closed);
    assert_eq!(
        out.base_merge.as_deref(),
        Some("merged (lockfile regenerated)")
    );
    let lock = fx.repo().read_blob_at("main", "Cargo.lock").expect("read");
    let lock = String::from_utf8(lock.expect("lock")).expect("utf8");
    for name in ["base", "one", "two"] {
        assert!(lock.contains(&format!("name = \"{name}\"")), "{lock}");
    }
    assert!(!lock.contains("<<<<<<<"), "{lock}");
}

// Covers ~CTKE1J4.
#[test]
fn a_conflict_in_a_lockfile_without_a_resolver_refuses_and_aborts() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    fx.repo()
        .commit_paths(
            MAIN,
            &[(
                RelPath::new("uv.lock").expect("path"),
                Some(b"base\n".to_vec()),
            )],
            "uv base",
            &CommitOptions::default(),
        )
        .expect("commit");
    let s = fx.start("Touch uv", &["uv.lock"]);
    Fixture::commit_in(&s.wt, "uv.lock", "ticket\n");
    Fixture::evidence(&s, "uv.lock");
    move_main(&fx.root, "uv.lock", "moved\n");
    let before = fx.main_tip();
    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("no resolver");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-LOCKFILE");
    assert!(r.message.contains("uv.lock"), "{}", r.message);
    assert_eq!(fx.main_tip(), before);
    let (_, status) = git_out(&s.wt, &["status", "--porcelain"]);
    assert!(!status.lines().any(|l| l.starts_with("UU")), "{status}");
}

/// Commit `rel` onto `main` of the fixture (a finding that exists on the base before the ticket starts).
fn commit_on_main(fx: &Fixture, rel: &str, text: &str) {
    fx.repo()
        .commit_paths(
            MAIN,
            &[(
                RelPath::new(rel).expect("path"),
                Some(text.as_bytes().to_vec()),
            )],
            "add base file",
            &CommitOptions::default(),
        )
        .expect("main commit");
}

/// The text of a source file carrying one unfinished-work marker finding.
fn marked(body: &str) -> String {
    format!("// {}: finish this\nfn old() {{}}\n{body}", marker())
}

// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn a_finding_already_on_the_base_lands_and_is_reported_pre_existing() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    commit_on_main(&fx, "src/old.rs", &marked(""));
    let s = fx.start("Touch old", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/old.rs", &marked("fn more() {}\n"));
    Fixture::evidence(&s, "src/old.rs");

    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("pre-existing finding does not block");
    assert!(out.closed);
    assert!(
        out.pre_existing
            .iter()
            .any(|n| n.rule == "TODO001" && n.path.as_deref() == Some("src/old.rs")),
        "{:?}",
        out.pre_existing
    );
    assert!(out.resolved.is_empty(), "{:?}", out.resolved);
}

// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn a_new_finding_refuses_naming_only_the_new_one() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    commit_on_main(&fx, "src/old.rs", &marked(""));
    let s = fx.start("Touch old and add new", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/old.rs", &marked("fn more() {}\n"));
    Fixture::commit_in(&s.wt, "src/new.rs", &marked(""));
    Fixture::evidence(&s, "src/new.rs");
    let before = fx.main_tip();

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("new finding refuses");
    let msg = refusal(&err).message.clone();
    assert_eq!(refusal(&err).code, "E-LAND-CHECK-RED");
    assert!(msg.contains("has 1 new blocking finding(s)"), "{msg}");
    assert!(msg.contains("TODO001 src/new.rs"), "{msg}");
    assert!(!msg.contains("TODO001 src/old.rs"), "{msg}");
    assert_eq!(fx.main_tip(), before, "base did not move");
}

/// A baseline file text listing `key` under `TODO001`.
fn todo_baseline(key: &str) -> String {
    format!(
        "version = 2\n\n[frob.TODO001]\nreason = \"legacy markers\"\nticket = \"~T1\"\nfindings = [\"{key}\"]\n"
    )
}

/// The fingerprint of the `TODO001` finding at `path` in the checkout `dir`.
fn todo_key(dir: &Path, path: &str) -> String {
    let report = frob_check::run(
        dir,
        &frob_check::CheckOptions {
            skip_tools: true,
            skip_telemetry: true,
            ..frob_check::CheckOptions::default()
        },
    )
    .expect("check");
    let f = report
        .findings
        .iter()
        .find(|f| {
            f.rule.as_str() == "TODO001"
                && f.span
                    .and_then(|s| report.files.path(s.file))
                    .is_some_and(|p| p == path)
        })
        .unwrap_or_else(|| panic!("no TODO001 finding at {path}"));
    f.fingerprint.to_hex()
}

// frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
// frob:tests crates/frob-land/src/land.rs::verify_check
#[test]
fn a_baseline_on_the_base_tip_mutes_head_findings_and_the_output_says_so() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a marked file", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/new.rs", &marked(""));
    Fixture::evidence(&s, "src/new.rs");
    let key = todo_key(&s.wt, "src/new.rs");
    commit_on_main(&fx, "frob-baseline.toml", &todo_baseline(&key));

    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("a finding the base tip baselines does not block");
    assert!(out.closed);
    let used = out.baseline.expect("the baseline used is reported");
    assert_eq!((used.from.as_str(), used.keys, used.muted), ("main", 1, 1));
}

// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
// frob:tests crates/frob-land/src/land.rs::verify_check
#[test]
fn a_table_the_branch_adopts_is_honoured_by_land_and_the_output_says_so() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start(
        "Add a marked file and baseline it",
        &["src/**", "frob-baseline.toml"],
    );
    Fixture::commit_in(&s.wt, "src/new.rs", &marked(""));
    let key = todo_key(&s.wt, "src/new.rs");
    let text = todo_baseline(&key).replace("~T1", &s.id.to_string());
    Fixture::commit_in(&s.wt, "frob-baseline.toml", &text);
    Fixture::evidence(&s, "src/new.rs");

    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("a table adopted on the ticket branch is honoured, like frob check --ticket");
    assert!(out.closed);
    let used = out.baseline.expect("the baseline used is reported");
    assert_eq!(used.adopted, vec!["TODO001".to_owned()]);
    assert_eq!((used.keys, used.adopted_keys, used.muted), (0, 1, 1));
    assert!(used.describe().contains("adopted on this ticket branch"));
}

// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
// frob:tests crates/frob-land/src/land.rs::verify_check
#[test]
fn keys_a_branch_adds_to_a_base_table_are_not_honoured_by_land() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    commit_on_main(&fx, "src/old.rs", &marked(""));
    let probe = fx.start("Read the base finding key", &["src/**"]);
    let old = todo_key(&probe.wt, "src/old.rs");
    commit_on_main(&fx, "frob-baseline.toml", &todo_baseline(&old));
    let s = fx.start("Add a marked file", &["src/**", "frob-baseline.toml"]);
    Fixture::commit_in(&s.wt, "src/new.rs", &marked(""));
    let new = todo_key(&s.wt, "src/new.rs");
    let grown =
        todo_baseline(&old).replace(&format!("[\"{old}\"]"), &format!("[\"{new}\", \"{old}\"]"));
    Fixture::commit_in(&s.wt, "frob-baseline.toml", &grown);
    Fixture::evidence(&s, "src/new.rs");
    let before = fx.main_tip();

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("a branch cannot grow a base table to hide its own finding");
    let msg = refusal(&err).message.clone();
    assert_eq!(refusal(&err).code, "E-LAND-CHECK-RED");
    assert!(msg.contains("TODO001 src/new.rs"), "{msg}");
    assert!(!msg.contains("SCOPE001"), "{msg}");
    assert!(!msg.contains("adopted on this ticket branch"), "{msg}");
    assert!(msg.contains("(BASE001)"), "{msg}");
    assert_eq!(fx.main_tip(), before, "base did not move");
}

// frob:ticket 01M9WG2FWK3W8PTCH8T6HA201F
// frob:tests crates/frob-land/src/train_check.rs::GitBackend
#[test]
fn a_baseline_on_the_base_tip_does_not_block_a_train_entry() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a marked file", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/new.rs", &marked(""));
    Fixture::evidence(&s, "src/new.rs");
    let key = todo_key(&s.wt, "src/new.rs");
    commit_on_main(&fx, "frob-baseline.toml", &todo_baseline(&key));
    let clock = Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;
    let lo = LandOptions {
        handle: Some(s.handle.clone()),
        ..LandOptions::default()
    };
    let queued = frob_land::enqueue(&s.wt, &lo, &clock).expect("enqueue");
    assert!(matches!(queued, frob_land::Enqueued::Queued { .. }));
    let opts = frob_land::TrainOptions {
        land: LandOptions::default(),
        runner: None,
        enqueue_only: false,
    };

    let report = frob_land::train_drain(&fx.root, &opts, &clock).expect("drain");
    let landed: usize = report.rounds.iter().map(|r| r.landed.len()).sum();
    assert_eq!(landed, 1, "{report:?}");
}

/// Enqueue the ticket `s` on the train with the system clock.
fn train_enqueue(s: &Started) -> Result<frob_land::Enqueued, LandError> {
    let clock = Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;
    let lo = LandOptions {
        handle: Some(s.handle.clone()),
        ..LandOptions::default()
    };
    frob_land::enqueue(&s.wt, &lo, &clock)
}

// frob:ticket 01MA0VXMW57WGPV4335JXJC05D
// frob:tests crates/frob-land/src/train_check.rs::baselined_base
// frob:tests crates/frob-land/src/train_check.rs::GitBackend
#[test]
fn a_table_the_branch_adopts_does_not_block_a_train_entry() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start(
        "Add a marked file and baseline it",
        &["src/**", "frob-baseline.toml"],
    );
    Fixture::commit_in(&s.wt, "src/new.rs", &marked(""));
    let key = todo_key(&s.wt, "src/new.rs");
    let text = todo_baseline(&key).replace("~T1", &s.id.to_string());
    Fixture::commit_in(&s.wt, "frob-baseline.toml", &text);
    Fixture::evidence(&s, "src/new.rs");
    let queued = train_enqueue(&s).expect("an adopted table is honoured at enqueue, like land");
    assert!(matches!(queued, frob_land::Enqueued::Queued { .. }));
    let opts = frob_land::TrainOptions {
        land: LandOptions::default(),
        runner: None,
        enqueue_only: false,
    };

    let clock = Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;
    let report = frob_land::train_drain(&fx.root, &opts, &clock).expect("drain");
    let landed: usize = report.rounds.iter().map(|r| r.landed.len()).sum();
    assert_eq!(landed, 1, "{report:?}");
}

// frob:ticket 01MA0VXMW57WGPV4335JXJC05D
// frob:tests crates/frob-land/src/train_check.rs::baselined_base
#[test]
fn keys_a_branch_adds_to_a_base_table_do_not_pass_the_train() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    commit_on_main(&fx, "src/old.rs", &marked(""));
    let probe = fx.start("Read the base finding key", &["src/**"]);
    let old = todo_key(&probe.wt, "src/old.rs");
    commit_on_main(&fx, "frob-baseline.toml", &todo_baseline(&old));
    let s = fx.start("Add a marked file", &["src/**", "frob-baseline.toml"]);
    Fixture::commit_in(&s.wt, "src/new.rs", &marked(""));
    let new = todo_key(&s.wt, "src/new.rs");
    let grown =
        todo_baseline(&old).replace(&format!("[\"{old}\"]"), &format!("[\"{new}\", \"{old}\"]"));
    Fixture::commit_in(&s.wt, "frob-baseline.toml", &grown);
    Fixture::evidence(&s, "src/new.rs");

    let err = train_enqueue(&s)
        .err()
        .expect("a grown base table does not hide the finding");
    let msg = refusal(&err).message.clone();
    assert_eq!(refusal(&err).code, "E-LAND-CHECK-RED", "{msg}");
    assert!(msg.contains("TODO001 src/new.rs"), "{msg}");
}

// frob:ticket 01MA0VXMW57WGPV4335JXJC05D
// frob:tests crates/frob-land/src/train_check.rs::baselined_base
#[test]
fn a_branch_baseline_that_does_not_parse_refuses_the_train() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a file", &["src/**", "frob-baseline.toml"]);
    Fixture::commit_in(&s.wt, "src/new.rs", "pub fn f() {}\n");
    Fixture::commit_in(&s.wt, "frob-baseline.toml", "<<<<<<< ours\n");
    Fixture::evidence(&s, "src/new.rs");

    let err = train_enqueue(&s)
        .err()
        .expect("an unreadable branch baseline fails closed");
    assert_eq!(refusal(&err).code, "E-LAND-BASELINE", "{err}");
}

// frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
// frob:tests crates/frob-land/src/land.rs::refuse
#[test]
fn a_red_land_lists_every_new_finding_not_the_first_ten() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add many marked files", &["src/**"]);
    for i in 0..13 {
        Fixture::commit_in(&s.wt, &format!("src/n{i}.rs"), &marked(""));
    }
    Fixture::evidence(&s, "src/n0.rs");

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("new findings refuse");
    let msg = refusal(&err).message.clone();
    assert!(msg.contains("has 13 new blocking finding(s)"), "{msg}");
    for i in 0..13 {
        assert!(msg.contains(&format!("TODO001 src/n{i}.rs")), "{i}: {msg}");
    }
    assert!(!msg.contains("more blocking"), "{msg}");
}

// frob:tests crates/frob-land/src/ratchet.rs::verdict
#[test]
fn a_second_identical_finding_in_the_ticket_refuses_though_the_base_has_one() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    commit_on_main(&fx, "src/old.rs", &marked(""));
    let s = fx.start("Duplicate the marker", &["src/**"]);
    let twice = format!("{}{}", marked(""), marked(""));
    Fixture::commit_in(&s.wt, "src/old.rs", &twice);
    Fixture::evidence(&s, "src/old.rs");
    let before = fx.main_tip();

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("duplicate occurrence refuses");
    let msg = refusal(&err).message.clone();
    assert_eq!(refusal(&err).code, "E-LAND-CHECK-RED");
    assert!(msg.contains("has 1 new blocking finding(s)"), "{msg}");
    assert!(msg.contains("TODO001 src/old.rs"), "{msg}");
    assert_eq!(fx.main_tip(), before, "base did not move");
}

// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn fixing_a_base_finding_is_reported_resolved() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    commit_on_main(&fx, "src/old.rs", &marked(""));
    let s = fx.start("Fix old", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/old.rs", "fn old() {}\n");
    Fixture::evidence(&s, "src/old.rs");

    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land");
    assert!(
        out.resolved
            .iter()
            .any(|n| n.rule == "TODO001" && n.path.as_deref() == Some("src/old.rs")),
        "{:?}",
        out.resolved
    );
    assert!(out.pre_existing.is_empty(), "{:?}", out.pre_existing);
}

/// Make `v0.1.0` a hand-made release tag (no recorded cut): REL001 fires wherever it is checked.
fn stray_tag(fx: &Fixture, name: &str) {
    git(&fx.root, &["tag", name, "main"]);
}

// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn a_repository_level_finding_on_the_base_does_not_block_an_unrelated_ticket() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    stray_tag(&fx, "v0.1.0");
    let s = fx.start("Unrelated", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");

    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("REL001 on the base does not block");
    assert!(out.closed);
    assert!(
        out.pre_existing.iter().any(|n| n.rule == "REL001"),
        "{:?}",
        out.pre_existing
    );
}

// frob:tests crates/frob-land/src/land.rs::land
// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
#[test]
fn a_release_finding_the_ticket_introduces_refuses() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    // Base: only `v0.1.0` is a product tag (it is stray, so REL001 already fires); `app-v0.2.0` is not a product tag yet.
    commit_on_main(
        &fx,
        "frob.toml",
        "[tickets]\nref_mode = \"trunk\"\n[rules]\nramp = false\n[pm]\ndone_requires = [\"criteria_evidenced\"]\n[release]\ntag = \"v{version}\"\n",
    );
    stray_tag(&fx, "v0.1.0");
    stray_tag(&fx, "app-v0.2.0");
    let s = fx.start("Rename tags", &["src/**", "frob.toml"]);
    Fixture::commit_in(
        &s.wt,
        "frob.toml",
        "[tickets]\nref_mode = \"trunk\"\n[rules]\nramp = false\n[pm]\ndone_requires = [\"criteria_evidenced\"]\n[release]\ntag = \"{product}-v{version}\"\nproducts = [\"app\"]\n",
    );
    Fixture::evidence(&s, "frob.toml");
    let before = fx.main_tip();

    let err = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("new REL001 refuses");
    let msg = refusal(&err).message.clone();
    assert_eq!(refusal(&err).code, "E-LAND-CHECK-RED");
    assert!(msg.contains("REL001"), "{msg}");
    assert!(msg.contains("app-v0.2.0"), "names the new tag: {msg}");
    assert!(
        !msg.contains("v0.1.0:") && !msg.contains("`v0.1.0`"),
        "{msg}"
    );
    assert_eq!(fx.main_tip(), before, "base did not move");
}

/// A logged path as plain `/` text: unquoted, with Debug-escaped and native backslashes folded.
fn norm(t: &str) -> String {
    t.trim_matches('"').replace("\\\\", "/").replace('\\', "/")
}

/// Plant a base set no real check would produce for the current main tip, where any land reads it.
fn plant_base_set(fx: &Fixture) -> PathBuf {
    let (tree, key) = base_set_key(fx);
    let planted = shared_state(fx)
        .join("land-base")
        .join(format!("{tree}-{key}.json"));
    write_planted(&planted, &tree, &key);
    planted
}

/// The code-tree key and cache key a land would look the shared base set up under.
fn base_set_key(fx: &Fixture) -> (String, String) {
    let oid = fx.main_tip();
    let cfg = LedgerConfig::default();
    let key = frob_land::cache_key(&cfg);
    let tree = frob_land::code_tree_key(&fx.repo(), &fx.root, &oid, &cfg).expect("tree key");
    (tree, key)
}

/// Write the planted base-set document at `planted`.
fn write_planted(planted: &Path, tree: &str, key: &str) {
    std::fs::create_dir_all(planted.parent().expect("parent")).expect("mkdir");
    let fake = serde_json::json!({"oid": tree, "key": key, "findings": [{
        "fingerprint": "feedface", "rule": "PLANTED", "path": null, "message": "from the cached set"
    }]});
    std::fs::write(planted, fake.to_string()).expect("plant");
}

/// The repository-shared state directory under the git common dir.
fn shared_state(fx: &Fixture) -> PathBuf {
    fx.repo().common_dir().join("frob")
}

// frob:tests crates/frob-land/src/ratchet.rs::base_findings
#[test]
fn a_second_ticket_on_the_same_base_reuses_the_shared_base_set_without_a_base_check() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a file", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    // A set no real base check would produce, planted where any ticket's land reads it.
    plant_base_set(&fx);

    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land");
    assert!(
        out.resolved.iter().any(|n| n.rule == "PLANTED"),
        "the cached set was not used: {:?}",
        out.resolved
    );
    assert!(
        !fx.root.join(".frob").join("land-base").exists(),
        "no per-checkout base set is written any more"
    );
}

// frob:tests crates/frob-land/src/ratchet.rs::base_findings
#[test]
fn a_check_in_a_fresh_worktree_hits_the_cache_the_primary_warmed() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    commit_on_main(&fx, "src/old.rs", "fn old() {}\n");
    let opts = frob_check::CheckOptions {
        skip_telemetry: true,
        ..frob_check::CheckOptions::default()
    };
    frob_check::run(&fx.root, &opts).expect("warm check");
    let shared = gob_cache::shared_dir(&fx.root, ".frob").expect("shared dir");
    let warm = gob_cache::Cache::open(&shared).stats();
    assert!(!warm.null && warm.findings + warm.artifacts > 0, "{warm:?}");
    assert!(!fx.root.join(".frob").join("cache.sqlite").exists());

    let wt = fx.root.parent().expect("tmp").join("base-checkout");
    git(
        &fx.root,
        &[
            "worktree",
            "add",
            "--detach",
            gob_path::Shown::with_home(&wt, None).as_str(),
            "main",
        ],
    );
    frob_check::run(&wt, &opts).expect("base check");
    let after = gob_cache::Cache::open(&shared).stats();
    assert_eq!(
        (after.findings, after.artifacts, after.repo_rule),
        (warm.findings, warm.artifacts, warm.repo_rule),
        "an unchanged tree adds no rows: every lookup in the new worktree hit"
    );
}

/// A clock three hours past now: every two-hour lease taken at real time has expired by it.
#[derive(Debug)]
struct LaterClock;

impl gob_time::Clock for LaterClock {
    fn now(&self) -> frob_ledger::model::Stamp {
        frob_ledger::model::Stamp::from_unix(gob_time::SystemClock.now().unix() + 3 * 3600)
    }
}

// frob:ticket 01M48TNCW1RS4TW9RYDG2Y8E0R
// frob:tests crates/frob-land/src/land.rs::reclaim_expired
#[test]
fn an_expired_lease_is_renewed_and_lands_when_nothing_overlapped_since() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let later: Arc<dyn gob_time::Clock> = Arc::new(LaterClock);
    let out = land(&fx.root, &Fixture::opts(&s), &later).expect("land after expiry");
    assert!(out.closed, "expired lease renewed, then landed");
}

// frob:tests crates/frob-land/src/land.rs::reclaim_expired
#[test]
fn an_expired_lease_is_not_renewed_when_another_holder_took_an_overlap() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let later: Arc<dyn gob_time::Clock> = Arc::new(LaterClock);
    let thief = fx
        .leases()
        .with_clock(later.clone())
        .acquire(
            TicketId::mint(),
            &frob_lease::Holder {
                actor: "bob".to_owned(),
                worktree: fx.root.join("bob-wt"),
            },
            &["src/**".to_owned()],
        )
        .expect("bob takes the scope after the expiry");
    let err = land(&fx.root, &Fixture::opts(&s), &later).expect_err("overlap taken");
    assert_eq!(refusal(&err).code, "E-LAND-NOT-LEASED");
    assert!(
        fx.ledger().show(s.id).expect("show").summary.category != Category::Done,
        "nothing landed"
    );
    drop(thief);
}

// frob:ticket 01M4BH0C9D5X79MFHTAYBHKQGE
// frob:tests crates/frob-land/src/land.rs::ticket_worktree
#[test]
fn a_pruned_expired_lease_is_renewed_for_the_ticket_worktree_when_landing_from_the_primary() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let later: Arc<dyn gob_time::Clock> = Arc::new(LaterClock);
    // Another lease verb prunes the expired file, as happens while the agent is down.
    fx.leases().with_clock(later.clone()).list().expect("prune");
    assert!(
        fx.leases().recorded_lease(s.id).expect("read").is_none(),
        "the expired lease record is gone"
    );
    let out = land(&fx.root, &Fixture::opts(&s), &later).expect("land from the primary");
    assert!(out.closed, "renewed for the ticket worktree, then landed");
}

/// Run one land with the system clock.
fn land_now(fx: &Fixture, s: &Started) -> Result<frob_land::LandOutcome, LandError> {
    land(
        &fx.root,
        &Fixture::opts(s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
}

// frob:ticket 01M4BMRY81T9B3T7SC3BWMVSPZ
// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn two_lands_back_to_back_from_one_primary_both_succeed_without_failure_warnings() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let a = fx.start("Add a", &["src/a/**"]);
    let b = fx.start("Add b", &["src/b/**"]);
    Fixture::commit_in(&a.wt, "src/a/a.rs", "fn a() {}\n");
    Fixture::evidence(&a, "src/a/a.rs");
    Fixture::commit_in(&b.wt, "src/b/b.rs", "fn b() {}\n");
    Fixture::evidence(&b, "src/b/b.rs");
    let first = land_now(&fx, &a).expect("first land");
    assert!(first.closed && first.worktree_removed, "{first:?}");
    let second =
        land_now(&fx, &b).expect("second land exits ok after the first removed its branch");
    assert!(second.closed && second.worktree_removed, "{second:?}");
    assert!(
        second.warnings.iter().all(|w| !w.contains("failed")),
        "{:?}",
        second.warnings
    );
}

/// An unleased ticket (refused by the preconditions) and the options that wait up to two minutes on the lock.
fn unleased_waiting(fx: &Fixture) -> (String, LandOptions) {
    let mut req = NewTicket::new("Idle", TicketType::Task);
    req.scope = vec!["docs/**".to_owned()];
    req.acceptance = vec!["it works".to_owned()];
    let idle = fx.ledger().new_ticket(req).expect("new");
    let opts = LandOptions {
        handle: Some(idle.handle.clone()),
        wait_secs: 120,
        ..LandOptions::default()
    };
    (idle.handle, opts)
}

// frob:ticket 01MA5C1Y5MFENN7SRV9796GTPV
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn a_refusal_returns_at_once_while_an_unrelated_land_holds_the_lock() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let (handle, opts) = unleased_waiting(&fx);
    let held = LandLock::acquire(
        fx.repo().common_dir(),
        Duration::ZERO,
        "someone landing ~OTHER",
    )
    .expect("lock");
    // An unrelated holder cannot settle this ticket, so the refusal does not queue (a queue would
    // hold this test for the whole two-minute wait).
    assert!(!LandLock::holder_may_settle(
        fx.repo().common_dir(),
        &handle
    ));
    let err = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect_err("not leased");
    assert_eq!(refusal(&err).code, "E-LAND-NOT-LEASED");
    drop(held);
}

// frob:ticket 01MA5C1Y5MFENN7SRV9796GTPV
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn a_refusal_still_queues_behind_a_land_of_the_same_ticket() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let (handle, opts) = unleased_waiting(&fx);
    let held = LandLock::acquire(
        fx.repo().common_dir(),
        Duration::ZERO,
        &format!("someone landing {handle}"),
    )
    .expect("lock");
    // A land of the same ticket may settle it, so the refusal queues for the lock before answering.
    assert!(LandLock::holder_may_settle(fx.repo().common_dir(), &handle));
    let err = std::thread::scope(|scope| {
        scope.spawn(move || drop(held));
        land(
            &fx.root,
            &opts,
            &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
        )
        .expect_err("not leased")
    });
    assert_eq!(refusal(&err).code, "E-LAND-NOT-LEASED");
}

/// Land `s`, queueing on the land lock for up to two minutes instead of refusing.
fn land_waiting(fx: &Fixture, s: &Started) -> Result<frob_land::LandOutcome, LandError> {
    let opts = LandOptions {
        wait_secs: 120,
        ..Fixture::opts(s)
    };
    land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
}

// frob:ticket 01M4M27EDCXBRN2HZJXHAZK0F1
// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn racing_lands_of_one_ticket_and_a_late_one_all_exit_ok_with_no_error() {
    if !git_available() {
        return;
    }
    for round in 0..if cfg!(windows) { 2 } else { 8 } {
        let fx = Fixture::new();
        let a = fx.start("Add a", &["src/a/**"]);
        Fixture::commit_in(&a.wt, "src/a/a.rs", "fn a() {}\n");
        Fixture::evidence(&a, "src/a/a.rs");
        let (x, y) = std::thread::scope(|scope| {
            let lx = scope.spawn(|| land_waiting(&fx, &a));
            let ly = scope.spawn(|| land_waiting(&fx, &a));
            (lx.join().expect("land x"), ly.join().expect("land y"))
        });
        let outs: Vec<_> = [x, y]
            .into_iter()
            .map(|r| r.unwrap_or_else(|e| panic!("round {round}: a racing land failed: {e}")))
            .collect();
        assert_eq!(
            outs.iter().filter(|o| o.closed && !o.already).count(),
            1,
            "round {round}: exactly one lander closes: {outs:?}"
        );
        assert!(!a.wt.exists(), "round {round}: worktree removed");
        let late = land_now(&fx, &a).expect("a land after the worktree is gone");
        assert!(late.already && !late.closed, "{late:?}");
    }
}

/// Create, pack and delete scratch branches until `stop` is set: the multi-process ref churn a busy primary sees.
fn churn_refs(root: &Path, stop: &std::sync::atomic::AtomicBool) {
    let run = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .output()
            .ok();
    };
    let mut n = 0_u32;
    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
        let name = format!("churn-{n}");
        run(&["branch", &name, "main"]);
        run(&["pack-refs", "--all"]);
        run(&["branch", "-D", &name]);
        n += 1;
    }
}

// frob:ticket 01M4CXTQ7DM4XEG3F1EAVNARNQ
// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn concurrent_lands_under_branch_delete_and_pack_refs_churn_succeed_or_refuse_cleanly() {
    if !git_available() {
        return;
    }
    for round in 0..if cfg!(windows) { 3 } else { 20 } {
        let fx = Fixture::new();
        let a = fx.start("Add a", &["src/a/**"]);
        let b = fx.start("Add b", &["src/b/**"]);
        Fixture::commit_in(&a.wt, "src/a/a.rs", "fn a() {}\n");
        Fixture::evidence(&a, "src/a/a.rs");
        Fixture::commit_in(&b.wt, "src/b/b.rs", "fn b() {}\n");
        Fixture::evidence(&b, "src/b/b.rs");
        let stop = std::sync::atomic::AtomicBool::new(false);
        let results = std::thread::scope(|scope| {
            let churn = scope.spawn(|| churn_refs(&fx.root, &stop));
            let la = scope.spawn(|| land_now(&fx, &a));
            let lb = scope.spawn(|| land_now(&fx, &b));
            let out = (la.join().expect("land a"), lb.join().expect("land b"));
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
            churn.join().expect("churn");
            out
        });
        for (name, result) in [("a", results.0), ("b", results.1)] {
            match result {
                Ok(out) => assert!(out.closed, "round {round} land {name}: {out:?}"),
                Err(e) => assert!(
                    e.refusal().is_some(),
                    "round {round} land {name} failed uncleanly: {e}"
                ),
            }
        }
    }
}

// frob:ticket 01M4BMRY81T9B3T7SC3BWMVSPZ
// frob:tests crates/frob-land/src/land.rs::land
#[test]
fn the_base_is_resolved_by_full_ref_so_a_same_named_tag_cannot_shadow_it() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Add t", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/t.rs", "fn t() {}\n");
    Fixture::evidence(&s, "src/t.rs");
    // A bare `main` now resolves to the tag (git prefers tags to heads).
    git(&fx.root, &["tag", "main", &fx.main_tip()]);
    let out = land_now(&fx, &s).expect("land with a tag named like the base");
    assert!(out.closed, "{out:?}");
    let blob = fx
        .repo()
        .read_blob_at("refs/heads/main", "src/t.rs")
        .expect("read");
    assert_eq!(blob.as_deref(), Some(b"fn t() {}\n".as_slice()));
}

/// Land a fresh ticket on the current main and report whether the planted base set was used.
fn lands_with_planted_set(fx: &Fixture, title: &str, rel: &str) -> bool {
    let s = fx.start(title, &["src/**"]);
    Fixture::commit_in(&s.wt, rel, "fn x() {}\n");
    Fixture::evidence(&s, rel);
    let out = land_now(fx, &s).expect("land");
    out.resolved.iter().any(|n| n.rule == "PLANTED")
}

// frob:ticket 01M4CTDXHZ5B85NXCN1KJ95784
// frob:tests crates/frob-land/src/ratchet.rs::base_findings
#[test]
fn base_commits_differing_only_under_tickets_share_the_cached_base_set() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    plant_base_set(&fx);
    // A ledger write: a new base commit, the same code tree.
    fx.ledger()
        .new_ticket(NewTicket::new("Unrelated ledger write", TicketType::Task))
        .expect("ticket write");
    assert!(
        lands_with_planted_set(&fx, "Add a", "src/a.rs"),
        "a ledger-only base commit must hit the cache"
    );
}

// frob:ticket 01M4CTDXHZ5B85NXCN1KJ95784
// frob:tests crates/frob-land/src/ratchet.rs::base_findings
#[test]
fn a_base_commit_changing_code_misses_the_cached_base_set() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    plant_base_set(&fx);
    commit_on_main(&fx, "src/new.rs", "fn n() {}\n");
    assert!(
        !lands_with_planted_set(&fx, "Add b", "src/b.rs"),
        "a code change on the base must recompute"
    );
}

/// The message of the base set's PM033 finding at the current main tip, through the cache.
fn pm033_message(fx: &Fixture) -> Option<String> {
    let oid = fx.main_tip();
    let set = frob_land::base_findings(&fx.repo(), &fx.root, &oid, &LedgerConfig::default())
        .expect("base findings");
    set.into_iter()
        .find(|n| n.rule == "PM033")
        .map(|n| n.message)
}

/// Close one cycle in the fixture ledger: PM033 stays silent until a cycle has closed.
fn close_a_cycle(fx: &Fixture) {
    let ledger = fx.ledger();
    let store = frob_pm::PmStore::new(&ledger);
    let today = store.today();
    let applied = store
        .create(frob_pm::NewObject::Cycle {
            start: today.plus_days(-1).expect("in range"),
            end: today,
            goal: "goal".to_owned(),
            capacity_points: None,
        })
        .expect("cycle");
    store
        .transition(
            frob_pm::ObjectKind::Cycle,
            applied.object.id(),
            frob_pm::State::Closed,
            None,
        )
        .expect("close cycle");
}

// frob:ticket 01M6C6NBSPEQC636AKEYZZ5J1Y
// frob:ticket 01M4CTDXHZ5B85NXCN1KJ95784
// frob:tests crates/frob-land/src/ratchet.rs::base_findings
#[test]
fn a_ledger_only_base_commit_changes_a_location_less_pm_finding_on_the_cache_hit_path() {
    if !git_available() {
        return;
    }
    let fx = Fixture::with_ready_queue_rule();
    close_a_cycle(&fx);
    // A bare ticket makes the ledger exist without making anything ready.
    fx.ledger()
        .new_ticket(NewTicket::new("Bare", TicketType::Task))
        .expect("first ticket");
    let before = pm033_message(&fx).expect("a low ready queue trips PM033");
    // A ledger-only commit: a ready ticket changes the PM033 count, never the code tree.
    let mut req = NewTicket::new("Ready work", TicketType::Task);
    req.scope = vec!["src/**".to_owned()];
    req.acceptance = vec!["it works".to_owned()];
    fx.ledger().new_ticket(req).expect("ticket write");
    let cached_dir = shared_state(&fx).join("land-base");
    let files_before = std::fs::read_dir(&cached_dir).expect("cache dir").count();
    let after = pm033_message(&fx);
    assert_eq!(
        std::fs::read_dir(&cached_dir).expect("cache dir").count(),
        files_before,
        "same code tree: the second call reused the cache entry"
    );
    assert_ne!(
        after.as_deref(),
        Some(before.as_str()),
        "PM033 must reflect the new ledger content, not the cached one"
    );
}

/// A canned base-CI reader: returns one state and remembers the sha it was asked about.
#[derive(Debug)]
struct CannedCi {
    state: frob_release::ci::CiState,
    asked: std::sync::Mutex<Vec<String>>,
    runs: Option<Vec<frob_release::culprit::RunRecord>>,
}

impl CannedCi {
    fn new(state: frob_release::ci::CiState) -> Arc<Self> {
        Arc::new(Self {
            state,
            asked: std::sync::Mutex::new(Vec::new()),
            runs: None,
        })
    }

    /// A reader that also lists `runs` for culprit finding.
    fn with_runs(
        state: frob_release::ci::CiState,
        runs: Vec<frob_release::culprit::RunRecord>,
    ) -> Arc<Self> {
        Arc::new(Self {
            state,
            asked: std::sync::Mutex::new(Vec::new()),
            runs: Some(runs),
        })
    }
}

impl frob_land::CiReader for CannedCi {
    fn read(&self, _repo: &Repo, _cwd: &Path, sha: &str) -> frob_release::ci::CiState {
        self.asked.lock().expect("lock").push(sha.to_owned());
        self.state.clone()
    }

    fn runs(
        &self,
        _repo: &Repo,
        _cwd: &Path,
        _branch: &str,
    ) -> Option<Vec<frob_release::culprit::RunRecord>> {
        self.runs.clone()
    }
}

fn failing(name: &str) -> frob_release::ci::CiState {
    frob_release::ci::CiState::Red {
        failures: vec![frob_release::ci::CiFailure {
            name: name.to_owned(),
            conclusion: "failure".to_owned(),
            url: Some(format!(
                "https://github.com/acme/widget/actions/runs/1/{name}"
            )),
        }],
    }
}

/// A ready-to-land ticket plus options carrying `ci`.
fn ci_land(
    fx: &Fixture,
    ci: Arc<CannedCi>,
    tweak: impl FnOnce(&mut LandOptions),
) -> (Started, Result<frob_land::LandOutcome, LandError>) {
    let s = fx.start("Add ci", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/ci.rs", "fn ci() {}\n");
    Fixture::evidence(&s, "src/ci.rs");
    let mut opts = Fixture::opts(&s);
    opts.ci_reader = Some(ci);
    tweak(&mut opts);
    let out = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    );
    (s, out)
}

// frob:ticket 01M4CTDWJRKBC64EBQPGHMWDGG
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn a_red_base_ci_refuses_naming_the_run_and_moves_nothing() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let ci = CannedCi::new(failing("rust (windows-latest)"));
    let (_, out) = ci_land(&fx, ci.clone(), |_| {});
    let err = out.expect_err("refused");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-BASE-RED");
    assert!(r.message.contains("actions/runs/1/"), "{}", r.message);
    assert_eq!(
        fx.main_tip(),
        ci.asked.lock().expect("lock")[0],
        "the base did not move past the commit whose CI was read"
    );
    let blob = fx.repo().read_blob_at(MAIN, "src/ci.rs").expect("read");
    assert!(blob.is_none(), "the ticket's code was not landed");
}

// frob:ticket 01M4CTDWJRKBC64EBQPGHMWDGG
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn a_publish_only_failure_on_the_base_does_not_block_the_land() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let (_, out) = ci_land(&fx, CannedCi::new(failing("dev-publish")), |_| {});
    let out = out.expect("lands");
    assert!(out.closed);
    assert!(
        out.warnings.iter().any(|w| w.contains("dev-publish")),
        "{:?}",
        out.warnings
    );
}

// frob:ticket 01M4CTDWJRKBC64EBQPGHMWDGG
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn an_unreadable_base_ci_is_reported_unresolved_and_the_default_policy_lands() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let unknown = frob_release::ci::CiState::Unknown(frob_release::ci::CiUnknown {
        reason: "gh is not installed".to_owned(),
        remedy: "install gh".to_owned(),
    });
    let (_, out) = ci_land(&fx, CannedCi::new(unknown), |_| {});
    let out = out.expect("lands");
    assert!(
        out.warnings.iter().any(|w| w.starts_with("Unresolved:")),
        "{:?}",
        out.warnings
    );
}

// frob:ticket 01M4CTDWJRKBC64EBQPGHMWDGG
// frob:tests crates/frob-land/src/base_ci.rs::gate
// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
#[test]
fn a_configured_block_on_unknown_refuses_an_unreadable_base_ci() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    commit_on_main(
        &fx,
        "frob.toml",
        "[tickets]\nref_mode = \"trunk\"\n[pm]\ndone_requires = [\"criteria_evidenced\"]\n[land]\nblock_on_unknown_ci = true\n",
    );
    let unknown = frob_release::ci::CiState::Unknown(frob_release::ci::CiUnknown {
        reason: "no network".to_owned(),
        remedy: "restore it".to_owned(),
    });
    let (_, out) = ci_land(&fx, CannedCi::new(unknown), |_| {});
    assert_eq!(
        refusal(&out.expect_err("refused")).code,
        "E-LAND-BASE-CI-UNKNOWN"
    );
}

// frob:ticket 01M4CTDWJRKBC64EBQPGHMWDGG
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn an_override_lands_on_a_red_base_and_records_a_decision_on_the_ticket() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let (s, out) = ci_land(&fx, CannedCi::new(failing("rust (linux)")), |o| {
        o.override_base_ci = Some("hotfix for the red base".to_owned());
    });
    assert!(out.expect("overridden land").closed);
    let events = fx.ledger().events(s.id).expect("events");
    assert!(
        events
            .iter()
            .any(|e| format!("{:?}", e.body).contains("hotfix for the red base")),
        "the override is on the ticket"
    );
}

// frob:ticket 01M7AV6DA56YMV88HFEMM9Z56N
// frob:tests crates/frob-land/src/base_ci.rs::file_fix_ticket
#[test]
fn an_overridden_land_on_a_red_base_still_files_the_culprit_ticket() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let red = vec![frob_release::culprit::RunRecord {
        sha: fx.main_tip(),
        verdict: frob_release::culprit::Verdict::Red,
    }];
    let ci = CannedCi::with_runs(failing("rust (linux)"), red);
    let (_, out) = ci_land(&fx, ci, |o| {
        o.override_base_ci = Some("hotfix for the red base".to_owned());
    });
    assert!(out.expect("overridden land").closed);
    let blockers = fx
        .ledger()
        .list(&frob_ledger::index::ListFilter {
            label: Some("blocks-lands".to_owned()),
            ..Default::default()
        })
        .expect("list")
        .len();
    assert_eq!(blockers, 1, "the culprit fix ticket was filed");
}

// frob:ticket 01M4CTDWJRKBC64EBQPGHMWDGG
// frob:tests crates/frob-land/src/base_ci.rs::gate
// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
#[test]
fn require_base_green_false_skips_the_ci_read_entirely() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    commit_on_main(
        &fx,
        "frob.toml",
        "[tickets]\nref_mode = \"trunk\"\n[pm]\ndone_requires = [\"criteria_evidenced\"]\n[land]\nrequire_base_green = false\n",
    );
    let ci = CannedCi::new(failing("rust (linux)"));
    let (_, out) = ci_land(&fx, ci.clone(), |_| {});
    assert!(out.expect("lands").closed);
    assert!(ci.asked.lock().expect("lock").is_empty());
}

// frob:ticket 01M4GWS3GBJTFXFEGSNFB7J4FQ
// frob:tests crates/frob-land/src/base_ci.rs::with_culprit
#[test]
fn a_red_base_files_one_blocking_fix_ticket_and_later_lands_wait_for_it() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let tip = fx.main_tip();
    let red = vec![frob_release::culprit::RunRecord {
        sha: tip,
        verdict: frob_release::culprit::Verdict::Red,
    }];
    let ci = CannedCi::with_runs(failing("rust (linux)"), red);
    let (_, out) = ci_land(&fx, ci.clone(), |_| {});
    let err = out.expect_err("refused");
    let first = refusal(&err).message.clone();
    assert!(first.contains("fix ticket ~"), "{first}");
    // frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
    let hint = refusal(&err).remedy.clone().expect("hint");
    assert!(hint.contains("`frob ticket show ~"), "{hint}");
    assert!(hint.contains("would hide which change broke it"), "{hint}");
    let blockers = |fx: &Fixture| {
        fx.ledger()
            .list(&frob_ledger::index::ListFilter {
                label: Some("blocks-lands".to_owned()),
                ..Default::default()
            })
            .expect("list")
            .len()
    };
    assert_eq!(blockers(&fx), 1);
    let t = fx.start("Add other", &["lib/**"]);
    Fixture::commit_in(&t.wt, "lib/o.rs", "fn o() {}\n");
    Fixture::evidence(&t, "lib/o.rs");
    let mut opts = Fixture::opts(&t);
    opts.ci_reader = Some(ci);
    let again = land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    );
    let second = refusal(&again.expect_err("still refused")).message.clone();
    assert!(
        second.contains("blocked until the fix ticket closes"),
        "{second}"
    );
    assert_eq!(blockers(&fx), 1, "no second fix ticket");
}

// frob:ticket 01M4CTDWJRKBC64EBQPGHMWDGG
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn the_base_ci_gate_asks_about_the_remote_tracking_tip_when_there_is_one() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let pushed = fx.main_tip();
    // The remote-tracking ref is what GitHub ran CI for; local main has moved on since.
    let remote = fx.root.join(".git/refs/remotes/origin");
    std::fs::create_dir_all(&remote).expect("remote dir");
    std::fs::write(remote.join("main"), format!("{pushed}\n")).expect("remote ref");
    commit_on_main(&fx, "unpushed.txt", "local only\n");
    assert_ne!(fx.main_tip(), pushed, "local main is ahead of the remote");
    let ci = CannedCi::new(failing("rust (linux)"));
    let (_, out) = ci_land(&fx, ci.clone(), |_| {});
    assert_eq!(refusal(&out.expect_err("red")).code, "E-LAND-BASE-RED");
    assert_eq!(
        ci.asked.lock().expect("lock")[0],
        pushed,
        "the pushed tip, not the local one"
    );
}

// frob:ticket 01M4CTDWJRKBC64EBQPGHMWDGG
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn the_base_ci_gate_falls_back_to_the_local_tip_without_a_remote_tracking_ref() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    assert!(
        !fx.root.join(".git/refs/remotes/origin/main").exists(),
        "no remote-tracking ref in the fixture"
    );
    commit_on_main(&fx, "unpushed.txt", "local only\n");
    let ci = CannedCi::new(failing("rust (linux)"));
    let (_, out) = ci_land(&fx, ci.clone(), |_| {});
    assert_eq!(refusal(&out.expect_err("red")).code, "E-LAND-BASE-RED");
    assert_eq!(ci.asked.lock().expect("lock")[0], fx.main_tip());
}

/// Point `refs/remotes/origin/HEAD` of the fixture at `origin/<branch>`, as `git clone` leaves it.
fn origin_head(fx: &Fixture, branch: &str) {
    let remote = fx.root.join(".git/refs/remotes/origin");
    std::fs::create_dir_all(&remote).expect("remote dir");
    std::fs::write(
        remote.join("HEAD"),
        format!("ref: refs/remotes/origin/{branch}\n"),
    )
    .expect("origin HEAD");
}

/// Assert `out` landed with a red-base warning naming the run and `default`.
fn landed_with_red_warning(out: Result<frob_land::LandOutcome, LandError>, names: &str) {
    let out = out.expect("a red base off the blocked branches lands");
    assert!(out.closed);
    let w = out.warnings.join("\n");
    assert!(w.contains("is red (not refused"), "{w}");
    assert!(w.contains("actions/runs/1/rust (linux)"), "{w}");
    assert!(w.contains(names), "{w}");
}

// frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn a_red_default_branch_detected_from_origin_head_refuses_with_a_newcomer_hint() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    origin_head(&fx, "main");
    let (_, out) = ci_land(&fx, CannedCi::new(failing("rust (linux)")), |_| {});
    let err = out.expect_err("refused on the default branch");
    let r = refusal(&err);
    assert_eq!(r.code, "E-LAND-BASE-RED");
    let hint = r.remedy.clone().expect("hint");
    assert!(
        hint.contains(
            "`main` is red, so landing more work on it would hide which change broke it; fix forward first, or land on a separate branch."
        ),
        "{hint}"
    );
    assert!(hint.contains("`frob work <ticket>`"), "{hint}");
    assert!(
        hint.ends_with("rerun with `--override-base-ci --reason <text>`."),
        "the override is the last option: {hint}"
    );
    // The CLI prints the remedy as the refusal's next step; it survives the conversion.
    let CliError::Refusal(cli) = CliError::from(err) else {
        panic!("a refusal");
    };
    let next = cli.remedy.unwrap_or_default();
    assert!(
        next.contains("frob work <ticket>"),
        "the next command is in the output: {next}"
    );
}

// frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn a_red_base_that_is_not_the_detected_default_trunk_warns_and_lands() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    origin_head(&fx, "trunk");
    let (_, out) = ci_land(&fx, CannedCi::new(failing("rust (linux)")), |_| {});
    landed_with_red_warning(out, "default branch `trunk`");
}

// frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn a_master_default_from_init_default_branch_lets_a_red_main_land_with_a_warning() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    git(&fx.root, &["config", "init.defaultBranch", "master"]);
    let (_, out) = ci_land(&fx, CannedCi::new(failing("rust (linux)")), |_| {});
    landed_with_red_warning(out, "default branch `master`");
}

// frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn configured_block_branches_override_the_detected_default() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    commit_on_main(
        &fx,
        "frob.toml",
        "[tickets]\nref_mode = \"trunk\"\n[pm]\ndone_requires = [\"criteria_evidenced\"]\n[land]\nblock_branches = [\"release/*\"]\n",
    );
    let (_, out) = ci_land(&fx, CannedCi::new(failing("rust (linux)")), |_| {});
    landed_with_red_warning(out, "`[land] block_branches` (release/*)");
}

// frob:ticket 01MA65AXQJB58TAX5DZKXSV8M6
// frob:tests crates/frob-land/src/base_ci.rs::gate
#[test]
fn a_red_base_off_the_default_files_no_fix_ticket() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    origin_head(&fx, "trunk");
    let red = vec![frob_release::culprit::RunRecord {
        sha: fx.main_tip(),
        verdict: frob_release::culprit::Verdict::Red,
    }];
    let ci = CannedCi::with_runs(failing("rust (linux)"), red);
    let (_, out) = ci_land(&fx, ci, |_| {});
    landed_with_red_warning(out, "default branch `trunk`");
    let blockers = fx
        .ledger()
        .list(&frob_ledger::index::ListFilter {
            label: Some("blocks-lands".to_owned()),
            ..Default::default()
        })
        .expect("list")
        .len();
    assert_eq!(
        blockers, 0,
        "a non-blocked base files no blocks-lands ticket"
    );
}

/// Whether a directory the probe logged names `wt`, ignoring slash style, verbatim prefix and case.
// frob:accept PATH001 because="verbatim prefix stripping is tested on a literal Windows verbatim marker"
fn same_dir(logged: &str, wt: &Path) -> bool {
    let norm = |s: &str| {
        s.trim()
            .trim_start_matches(r"\\?\")
            .replace('\\', "/")
            .to_lowercase()
    };
    norm(logged) == norm(&gob_path::Shown::with_home(wt, None).to_string())
}

// frob:ticket 01M4MH61ZJD4VYYXPANZ8132AR
// frob:ticket 01M4QDWQN6QM6Q89TG6NXY7BCD
// frob:tests crates/frob-land/src/land.rs::verify_check
#[cfg_attr(
    windows,
    ignore = "frob:todo T-NXY7BCD: the sh tool probe spawns nothing on the Windows runner"
)]
#[test]
fn land_reuses_a_recorded_tool_pass_for_an_unchanged_tree_and_reruns_after_an_input_changes() {
    if !git_available() {
        return;
    }
    let spawns_dir = tempfile::tempdir().expect("tempdir");
    let log = spawns_dir.path().join("spawns.log");
    // The probe is `sh -c`: a process pack refuses `git -c`, and this test is skipped on Windows.
    let extra = format!(
        "[[check.tool]]\nname = \"probe\"\ncommand = \"sh\"\nargs = [\"-c\", \"pwd >> '{}'\", \"probe\"]\ninputs = [\"src/**\"]\n",
        // Forward slashes: backslashes are TOML escapes and sh escapes alike on Windows.
        Shown::with_home(&log, None).to_string().replace('\\', "/")
    );
    // The probe logs its working directory, so spawns in a ticket worktree are told apart from
    // the one land's base-set run makes in the persistent base checkout.
    let spawned_in = |wt: &Path| {
        std::fs::read_to_string(&log)
            .unwrap_or_default()
            .lines()
            .filter(|l| same_dir(l, wt))
            .count()
    };
    let clock = || Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;
    let check = |s: &Started| {
        let opts = frob_check::CheckOptions {
            tool_trust: Some(Arc::new(frob_check::tool_trust::TrustAnyTool)),
            ticket: Some(s.handle.clone()),
            skip_telemetry: true,
            ..frob_check::CheckOptions::default()
        };
        frob_check::run(&s.wt, &opts).expect("check");
    };

    // Same tree checked, then landed: the land runs no tool process.
    let fx = Fixture::configured("criteria_evidenced", &extra);
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let s_wt = gob_exec::canonical(&s.wt).expect("worktree");
    check(&s);
    assert_eq!(spawned_in(&s_wt), 1, "the check ran the tool once");
    land(&fx.root, &Fixture::opts(&s), &clock()).expect("land");
    assert_eq!(spawned_in(&s_wt), 1, "land reused the recorded pass");

    // A tree whose input differs from every recorded pass runs the tool again.
    let t = fx.start("Add b", &["src/**"]);
    Fixture::commit_in(&t.wt, "src/b.rs", "fn b() {}\n");
    Fixture::evidence(&t, "src/b.rs");
    let t_wt = gob_exec::canonical(&t.wt).expect("worktree");
    land(&fx.root, &Fixture::opts(&t), &clock()).expect("land b");
    assert_eq!(
        spawned_in(&t_wt),
        1,
        "a changed input misses and runs the tool"
    );
}

// frob:ticket 01M6812DDVSJ26J6SH1FGKJCXP
// frob:tests crates/frob-land/src/land.rs::verify_check
#[cfg_attr(
    windows,
    ignore = "frob:todo T-NXY7BCD: the sh tool probe spawns nothing on the Windows runner"
)]
#[test]
fn a_base_move_in_an_unrelated_crate_reuses_the_cargo_stage_pass_at_land() {
    if !git_available() {
        return;
    }
    let spawns_dir = tempfile::tempdir().expect("tempdir");
    let log = spawns_dir.path().join("spawns.log");
    // A package-scoped probe, as the clippy and fmt stages are: `{packages}` becomes `-p app`.
    let extra = format!(
        "[[check.tool]]\nname = \"probe\"\ncommand = \"sh\"\nargs = [\"-c\", \"pwd >> '{}' #\", \"probe\", \"{{packages}}\"]\ninputs = [\"**/*.rs\", \"**/Cargo.toml\"]\n",
        Shown::with_home(&log, None).to_string().replace('\\', "/")
    );
    let spawned_in = |wt: &Path| {
        std::fs::read_to_string(&log)
            .unwrap_or_default()
            .lines()
            .filter(|l| same_dir(l, wt))
            .count()
    };
    let clock = Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;
    let fx = Fixture::configured("criteria_evidenced", &extra);
    for name in ["app", "other"] {
        commit_on_main(
            &fx,
            &format!("crates/{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n"),
        );
    }
    let s = fx.start("Add app", &["crates/app/**"]);
    Fixture::commit_in(&s.wt, "crates/app/src/lib.rs", "fn a() {}\n");
    Fixture::evidence(&s, "crates/app/src/lib.rs");
    let s_wt = gob_exec::canonical(&s.wt).expect("worktree");
    let opts = frob_check::CheckOptions {
        tool_trust: Some(Arc::new(frob_check::tool_trust::TrustAnyTool)),
        ticket: Some(s.handle.clone()),
        skip_telemetry: true,
        ..frob_check::CheckOptions::default()
    };
    frob_check::run(&s.wt, &opts).expect("check");
    assert_eq!(spawned_in(&s_wt), 1, "the ticket check ran the stage once");

    // Another agent lands code in an unrelated crate: the merged tree differs, the cone does not.
    move_main(&fx.root, "crates/other/src/lib.rs", "fn other() {}\n");
    land(&fx.root, &Fixture::opts(&s), &clock).expect("land");
    assert_eq!(
        spawned_in(&s_wt),
        1,
        "land reused the recorded pass: no cargo stage reran"
    );
}

// frob:ticket 01M4CXTP6NCCZ7YNQCER0RXNYF
#[test]
fn retrying_the_land_record_after_a_failed_close_leaves_exactly_one_land_event() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Retry record", &["src/**"]);
    let ledger = fx.ledger();
    let body = frob_land::events::LandEvent {
        base_ref: MAIN,
        commit: "0123456789abcdef0123456789abcdef01234567",
        branch: "ticket/retry",
        pushed: false,
    };
    // First attempt records the land, then the close "fails" (never runs); the retry records again.
    frob_land::events::append_land(&ledger, s.id, &body).expect("first");
    frob_land::events::append_land(&ledger, s.id, &body).expect("retry");
    let lands = ledger
        .events(s.id)
        .expect("events")
        .iter()
        .filter(|e| matches!(e.body, frob_ledger::event::EventBody::Land(_)))
        .count();
    assert_eq!(lands, 1, "a retry must not duplicate the land event");
}

/// A train runner that fails any batch holding `poison` and counts its checks.
struct Poison {
    poison: Option<String>,
    calls: std::sync::atomic::AtomicU32,
}

impl frob_land::bisect::Runner for Poison {
    fn check(
        &self,
        subset: &[String],
    ) -> Result<frob_land::bisect::Verdict, frob_land::bisect::CheckFault> {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        match &self.poison {
            Some(p) if subset.contains(p) => Ok(frob_land::bisect::Verdict::Red(format!(
                "{p}: test failed (assertion left != right)"
            ))),
            _ => Ok(frob_land::bisect::Verdict::Green),
        }
    }
}

/// `n` disjoint started tickets, each with one committed and evidenced file, all enqueued.
fn enqueued(fx: &Fixture, n: usize) -> Vec<Started> {
    (0..n)
        .map(|i| {
            let dir = format!("t{i:02}");
            let s = fx.start(&format!("Add {dir}"), &[&format!("{dir}/**")]);
            let rel = format!("{dir}/{dir}.rs");
            Fixture::commit_in(&s.wt, &rel, "fn f() {}\n");
            Fixture::evidence(&s, &rel);
            let clock = Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;
            let lo = LandOptions {
                handle: Some(s.handle.clone()),
                ..LandOptions::default()
            };
            let q = frob_land::enqueue(&s.wt, &lo, &clock).expect("enqueue");
            assert!(matches!(q, frob_land::Enqueued::Queued { .. }));
            s
        })
        .collect()
}

fn train_clock() -> Arc<dyn gob_time::Clock> {
    Arc::new(gob_time::SystemClock)
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
// frob:tests crates/frob-land/src/train.rs::train_drain
#[test]
fn twelve_ready_tickets_with_one_failing_land_eleven_and_return_the_culprit() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let tickets = enqueued(&fx, 12);
    let culprit = &tickets[3];
    let store = frob_land::train_state::TrainStore::new(fx.repo().common_dir());
    store
        .set_batch(&frob_land::train_state::BatchSize { current: 8, max: 8 })
        .expect("batch");
    let runner = Arc::new(Poison {
        poison: Some(culprit.handle.clone()),
        calls: 0.into(),
    });
    let opts = frob_land::TrainOptions {
        land: LandOptions::default(),
        runner: Some(runner),
        enqueue_only: false,
    };
    let report = frob_land::train_drain(&fx.root, &opts, &train_clock()).expect("drain");
    let landed: usize = report.rounds.iter().map(|r| r.landed.len()).sum();
    assert_eq!(landed, 11, "{report:?}");
    assert_eq!(report.remaining, 0);
    for s in &tickets {
        let view = fx.ledger().show(s.id).expect("show");
        if s.id == culprit.id {
            assert_eq!(view.summary.category, Category::InProgress);
            assert!(fx.leases().live_lease(s.id).expect("lease").is_some());
            let res = store.result(&s.id).expect("result").expect("recorded");
            assert_eq!(res.status, frob_land::train_state::MemberStatus::Red);
            // the red result is on the ticket itself, and its lease is back in the WIP count
            assert!(view.ticket.front.labels.contains(&"train-red".to_owned()));
            let comments: Vec<String> = fx
                .ledger()
                .events(s.id)
                .expect("events")
                .iter()
                .filter_map(|e| match &e.body {
                    frob_ledger::event::EventBody::Comment(c) => Some(c.body.clone()),
                    _ => None,
                })
                .collect();
            assert!(
                comments.iter().any(|c| c.contains("test failed")),
                "{comments:?}"
            );
            let lease = fx
                .leases()
                .recorded_lease(s.id)
                .expect("lease")
                .expect("held");
            assert!(!lease.queued, "a red ticket is back with its agent");
            assert!(
                res.reason.as_deref().unwrap_or("").contains("test failed"),
                "failing evidence travels with the culprit: {res:?}"
            );
        } else {
            assert_eq!(view.summary.category, Category::Done);
        }
    }
    let rel = "t00/t00.rs";
    assert!(fx.repo().read_blob_at("main", rel).expect("read").is_some());
    assert!(
        fx.repo()
            .read_blob_at("main", "t03/t03.rs")
            .expect("read")
            .is_none(),
        "the culprit did not land"
    );
    // the culprit's agent gets the evidence when it asks the train again
    let lo = LandOptions {
        handle: Some(culprit.handle.clone()),
        ..LandOptions::default()
    };
    assert!(matches!(
        frob_land::enqueue(&culprit.wt, &lo, &train_clock()).expect("re-enqueue"),
        frob_land::Enqueued::Queued { .. }
    ));
}

// frob:ticket 01M51CKGA207PC030VWRPM3ECA
// frob:tests crates/frob-land/src/train.rs::train_drain
#[test]
fn the_driver_renews_a_queued_members_lease_each_round() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let tickets = enqueued(&fx, 1);
    let s = &tickets[0];
    // age the lease (still live) so a renewal is visible
    let path = fx
        .repo()
        .common_dir()
        .join("frob/leases")
        .join(format!("{}.toml", s.id));
    let text = std::fs::read_to_string(&path).expect("lease file");
    let old = text
        .lines()
        .find(|l| l.starts_with("renewed_at"))
        .expect("renewed_at")
        .to_owned();
    std::fs::write(
        &path,
        text.replace(&old, "renewed_at = \"2020-01-01T00:00:00Z\"")
            .replace("ttl_secs = 7200", "ttl_secs = 99999999999"),
    )
    .expect("age lease");
    let before = fx
        .leases()
        .recorded_lease(s.id)
        .expect("lease")
        .expect("held");
    let runner = Arc::new(Poison {
        poison: Some(s.handle.clone()),
        calls: 0.into(),
    });
    let opts = frob_land::TrainOptions {
        land: LandOptions::default(),
        runner: Some(runner),
        enqueue_only: false,
    };
    frob_land::train_drain(&fx.root, &opts, &train_clock()).expect("drain");
    let after = fx
        .leases()
        .recorded_lease(s.id)
        .expect("lease")
        .expect("held");
    assert!(
        after.renewed_at > before.renewed_at,
        "the round renewed the lease"
    );
    assert!(
        !after.scope.is_empty(),
        "the scope is the lease's, never empty"
    );
}

// frob:ticket 01M51CKG205D0WF5XNGPRK8GZ3
// frob:tests crates/frob-land/src/train.rs::train_drain
#[test]
fn a_member_that_does_not_merge_is_evicted_and_the_rest_land() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let clock = train_clock();
    let tickets: Vec<Started> = (0..3)
        .map(|i| {
            let dir = format!("t{i:02}");
            let s = fx.start(&format!("Add {dir}"), &[&format!("{dir}/**")]);
            let rel = format!("{dir}/{dir}.rs");
            Fixture::commit_in(&s.wt, &rel, "fn f() {}\n");
            Fixture::evidence(&s, &rel);
            let lo = LandOptions {
                handle: Some(s.handle.clone()),
                ..LandOptions::default()
            };
            frob_land::enqueue(&s.wt, &lo, &clock).expect("enqueue");
            s
        })
        .collect();
    let clash = &tickets[1];
    // the base gains the clash member's file with other content after enqueue: an add/add conflict
    // that only shows once the member is merged onto the moving base, so the ticket rules stay green
    Fixture::commit_in(&fx.root, "t01/t01.rs", "fn other() {}\n");
    let store = frob_land::train_state::TrainStore::new(fx.repo().common_dir());
    store
        .set_batch(&frob_land::train_state::BatchSize { current: 8, max: 8 })
        .expect("batch");
    let opts = frob_land::TrainOptions {
        land: LandOptions::default(),
        runner: Some(Arc::new(Poison {
            poison: None,
            calls: 0.into(),
        })),
        enqueue_only: false,
    };
    let report = frob_land::train_drain(&fx.root, &opts, &train_clock()).expect("drain");
    let landed: usize = report.rounds.iter().map(|r| r.landed.len()).sum();
    assert_eq!(landed, 2, "{report:?}");
    let res = store.result(&clash.id).expect("result").expect("recorded");
    assert_eq!(res.status, frob_land::train_state::MemberStatus::Evicted);
    let labels = fx
        .ledger()
        .show(clash.id)
        .expect("show")
        .ticket
        .front
        .labels;
    assert!(labels.contains(&"train-evicted".to_owned()), "{labels:?}");
    assert!(
        res.reason
            .as_deref()
            .unwrap_or("")
            .contains("did not merge"),
        "{res:?}"
    );
    assert_eq!(
        fx.ledger()
            .show(tickets[2].id)
            .expect("show")
            .summary
            .category,
        Category::Done
    );
}

/// A runner that moves a member's branch once, as an agent pushing mid-round would.
struct MovesBranch {
    wt: std::path::PathBuf,
    moved: std::sync::atomic::AtomicBool,
}

impl frob_land::bisect::Runner for MovesBranch {
    fn check(
        &self,
        _subset: &[String],
    ) -> Result<frob_land::bisect::Verdict, frob_land::bisect::CheckFault> {
        if !self.moved.swap(true, std::sync::atomic::Ordering::SeqCst) {
            Fixture::commit_in(&self.wt, "moved.txt", "late\n");
        }
        Ok(frob_land::bisect::Verdict::Green)
    }
}

// frob:ticket 01M52RT3Z0E1SSXA3RHFE8QFTF
// frob:tests crates/frob-land/src/train.rs::train_drain
#[test]
fn a_member_dropped_from_the_final_candidate_is_evicted_not_a_round_fault() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let clock = train_clock();
    let tickets = enqueued(&fx, 3);
    let store = frob_land::train_state::TrainStore::new(fx.repo().common_dir());
    store
        .set_batch(&frob_land::train_state::BatchSize { current: 8, max: 8 })
        .expect("batch");
    let opts = frob_land::TrainOptions {
        land: LandOptions::default(),
        runner: Some(Arc::new(MovesBranch {
            wt: tickets[1].wt.clone(),
            moved: false.into(),
        })),
        enqueue_only: false,
    };
    let report = frob_land::train_drain(&fx.root, &opts, &clock).expect("drain does not fault");
    let res = store
        .result(&tickets[1].id)
        .expect("result")
        .expect("recorded");
    assert_eq!(res.status, frob_land::train_state::MemberStatus::Evicted);
    let landed: usize = report.rounds.iter().map(|r| r.landed.len()).sum();
    assert_eq!(landed, 2, "{report:?}");
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
// frob:tests crates/frob-land/src/train.rs::train_status
#[test]
fn train_status_reports_queue_candidate_and_batch_size_as_an_envelope() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let tickets = enqueued(&fx, 2);
    let st = frob_land::train_status(&fx.root, &train_clock()).expect("status");
    assert_eq!(st.queue.len(), 2);
    assert_eq!(st.queue[0].id, tickets[0].id, "oldest first");
    assert!(st.current.is_none());
    assert_eq!((st.batch.current, st.batch.max), (1, 8));
    assert!(st.enabled);
    assert!(st.dropped.is_empty(), "clean queue has no dropped hunks");
    let json = serde_json::to_value(&st).expect("json");
    for key in [
        "summary", "enabled", "queue", "batch", "live", "stale", "dropped",
    ] {
        assert!(json.get(key).is_some(), "{key} in {json}");
    }
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
// frob:tests crates/frob-land/src/train.rs::train_status
#[test]
fn train_status_reports_queue_candidate_and_batch_size_as_an_envelope_part_2() {
    let schema = schemars::schema_for!(frob_land::TrainStatusReport);
    let text = serde_json::to_string(&schema).expect("schema");
    assert!(text.contains("queue") && text.contains("batch"), "{text}");
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
// frob:tests crates/frob-land/src/train.rs::land_train
#[test]
fn a_lone_ticket_lands_as_a_batch_of_one() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Lone", &["solo/**"]);
    Fixture::commit_in(&s.wt, "solo/solo.rs", "fn f() {}\n");
    Fixture::evidence(&s, "solo/solo.rs");
    let runner = Arc::new(Poison {
        poison: None,
        calls: 0.into(),
    });
    let opts = frob_land::TrainOptions {
        land: LandOptions {
            handle: Some(s.handle.clone()),
            ..LandOptions::default()
        },
        runner: Some(runner.clone()),
        enqueue_only: false,
    };
    let out = frob_land::land_train(&s.wt, &opts, &train_clock()).expect("land --train");
    assert!(out.closed, "{out:?}");
    assert!(
        fx.repo()
            .read_blob_at("main", "solo/solo.rs")
            .expect("read")
            .is_some()
    );
    assert_eq!(
        runner.calls.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the train checked the lone ticket as a batch of one"
    );
    let store = frob_land::train_state::TrainStore::new(fx.repo().common_dir());
    assert!(store.queue().expect("queue").is_empty());
}

// frob:ticket 01M51CKGHR8XECF9SBCZ5TQW0Z
// frob:tests crates/frob-land/src/train.rs::land_train
// frob:tests crates/frob-land/src/train.rs::enqueue
#[test]
fn enqueue_only_queues_the_ticket_and_flags_its_lease_without_driving() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start("Queued", &["solo/**"]);
    Fixture::commit_in(&s.wt, "solo/solo.rs", "fn f() {}\n");
    Fixture::evidence(&s, "solo/solo.rs");
    let mut opts = frob_land::TrainOptions::new(LandOptions {
        handle: Some(s.handle.clone()),
        ..LandOptions::default()
    });
    opts.enqueue_only = true;
    let out = frob_land::land_train(&s.wt, &opts, &train_clock()).expect("enqueue-only");
    assert!(!out.closed, "{out:?}");
    assert!(out.warnings.iter().any(|w| w.contains("queued")), "{out:?}");
    let store = frob_land::train_state::TrainStore::new(fx.repo().common_dir());
    assert_eq!(store.queue().expect("queue").len(), 1);
    assert!(
        fx.repo()
            .read_blob_at("main", "solo/solo.rs")
            .expect("read")
            .is_none(),
        "nothing landed"
    );
    let lease = fx
        .leases()
        .recorded_lease(s.id)
        .expect("lease")
        .expect("held");
    assert!(lease.queued, "a queued ticket's lease leaves the WIP count");
}

// frob:ticket 01M4Z1ND9ZM2NPAFJBF67JHDV6
// frob:tests crates/frob-land/src/train.rs::land_train
#[test]
fn with_the_train_disabled_land_train_behaves_as_plain_land() {
    if !git_available() {
        return;
    }
    let fx = Fixture::configured("criteria_evidenced", "\n[land]\ntrain = false\n");
    let s = fx.start("Plain", &["plain/**"]);
    Fixture::commit_in(&s.wt, "plain/plain.rs", "fn f() {}\n");
    Fixture::evidence(&s, "plain/plain.rs");
    let opts = frob_land::TrainOptions::new(LandOptions {
        handle: Some(s.handle.clone()),
        ..LandOptions::default()
    });
    let out = frob_land::land_train(&s.wt, &opts, &train_clock()).expect("land --train");
    assert!(out.closed, "{out:?}");
    let err = frob_land::train_run(&fx.root, &opts, &train_clock()).expect_err("off");
    assert_eq!(
        err.refusal().map(|r| r.code.as_str()),
        Some("E-LAND-TRAIN-OFF")
    );
}

// frob:ticket 01M4D6NTFHJT2BRA8VCRD8WDJ4
// frob:tests crates/frob-land/src/ratchet.rs::base_findings
#[test]
fn a_cache_miss_checks_out_the_base_once_for_both_passes() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let oid = fx.main_tip();
    frob_land::base_findings(&fx.repo(), &fx.root, &oid, &LedgerConfig::default())
        .expect("base findings on a miss");
    // Hooks are disabled for every git spawn, so count the base worktree's HEAD reflog instead: one
    // line per checkout (worktree creation writes none, a move to the tip one).
    let worktrees = fx.repo().common_dir().join("worktrees");
    let checkouts: usize = std::fs::read_dir(&worktrees)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().ends_with("land-checkout"))
        .map(|e| {
            std::fs::read_to_string(e.path().join("logs").join("HEAD"))
                .unwrap_or_default()
                .lines()
                .count()
        })
        .sum();
    assert!(
        checkouts <= 1,
        "one checkout serves the exact and full passes, saw {checkouts}"
    );
}

// frob:ticket 01M51CKH0VJ2AVAWHG8WA6YETF
// frob:tests crates/frob-land/src/train.rs::train_drop
#[test]
fn train_drop_removes_one_entry_with_a_reason_and_refuses_an_unqueued_ticket() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let tickets = enqueued(&fx, 2);
    let report = frob_land::train_drop(&fx.root, &tickets[0].handle, "superseded", &train_clock())
        .expect("drop");
    assert_eq!(report.remaining, 1);
    let st = frob_land::train_status(&fx.root, &train_clock()).expect("status");
    assert_eq!(st.queue.len(), 1);
    assert_eq!(st.queue[0].id, tickets[1].id);
    let store = frob_land::train_state::TrainStore::new(fx.repo().common_dir());
    let res = store.result(&tickets[0].id).expect("result").expect("some");
    assert!(
        res.reason.as_deref().unwrap_or("").contains("superseded"),
        "{res:?}"
    );
    let again = frob_land::train_drop(&fx.root, &tickets[0].handle, "x", &train_clock())
        .expect_err("not queued");
    assert_eq!(refusal(&again).code, "E-TRAIN-NOT-QUEUED");
}

/// Land a ticket with its branch kept, then make `origin/main` a commit that diverged from the land (a file the land lacks).
fn landed_locally_with_a_diverged_origin(fx: &Fixture) -> Started {
    git(&fx.root, &["branch", "side", "main"]);
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");
    let mut opts = Fixture::opts(&s);
    opts.keep_worktree = true;
    land(
        &fx.root,
        &opts,
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land");
    fx.repo()
        .commit_paths(
            "refs/heads/side",
            &[(
                RelPath::new("remote.txt").expect("path"),
                Some(b"from origin\n".to_vec()),
            )],
            "origin moved",
            &CommitOptions::default(),
        )
        .expect("side commit");
    git(
        &fx.root,
        &["update-ref", "refs/remotes/origin/main", "refs/heads/side"],
    );
    s
}

// frob:ticket 01M5CW05WX0TMSBKDFTPEHB5R3
// frob:tests crates/frob-land/src/relaunch.rs::relaunch
#[test]
fn relaunch_merges_the_remote_base_into_the_kept_branch_and_leaves_the_local_base() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = landed_locally_with_a_diverged_origin(&fx);
    let main_before = fx.main_tip();
    let clock = Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;
    let out =
        frob_land::relaunch::relaunch(&fx.root, &Fixture::opts(&s), &clock).expect("relaunch");
    assert_eq!(out.base_merge.as_deref(), Some("merged"));
    assert_eq!(fx.main_tip(), main_before, "the local base is untouched");
    let branch = out.branch.expect("branch");
    let blob = fx.repo().read_blob_at(&branch, "remote.txt").expect("read");
    assert_eq!(blob.as_deref(), Some(b"from origin\n".as_slice()));
    let again = frob_land::relaunch::relaunch(&fx.root, &Fixture::opts(&s), &clock).expect("again");
    assert_eq!(again.base_merge.as_deref(), Some("up-to-date"));
}

// frob:ticket 01M5CW05WX0TMSBKDFTPEHB5R3
// frob:ticket 01M5DRXHC16AATVXYDWY7BTP5S
// frob:tests crates/frob-land/src/relaunch.rs::relaunch
#[test]
fn relaunch_follows_the_configured_sync_remote_and_pushes_only_when_asked() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = landed_locally_with_a_diverged_origin(&fx);
    let bare = fx.root.join("up.git");
    git(&fx.root, &["init", "--bare", "-q", "up.git"]);
    let bare_s = gob_path::Shown::of(&bare).to_string();
    git(&fx.root, &["remote", "add", "up", &bare_s]);
    git(&fx.root, &["push", "-q", "up", "side:main"]);
    git(&fx.root, &["fetch", "-q", "up"]);
    git(&fx.root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    let toml = fx.root.join("frob.toml");
    let mut cfg = std::fs::read_to_string(&toml).unwrap_or_default();
    cfg.push_str("\n[sync]\nremote = \"up\"\n");
    std::fs::write(&toml, cfg).expect("write frob.toml");
    let clock = Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;

    let plain = frob_land::relaunch::relaunch(&fx.root, &Fixture::opts(&s), &clock).expect("plain");
    assert!(!plain.pushed);
    assert!(
        plain.warnings.iter().any(|w| w.contains("to up")),
        "{:?}",
        plain.warnings
    );
    let mut opts = Fixture::opts(&s);
    opts.push = true;
    let out = frob_land::relaunch::relaunch(&fx.root, &opts, &clock).expect("push");
    assert!(out.pushed, "{:?}", out.warnings);
}

// frob:tests crates/frob-land/src/relaunch.rs::relaunch
#[test]
fn relaunch_refuses_an_unlanded_ticket_and_is_a_no_op_when_origin_has_the_land() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let clock = Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;
    let open = fx.start("Open", &["docs/**"]);
    let err = frob_land::relaunch::relaunch(&fx.root, &Fixture::opts(&open), &clock)
        .expect_err("not landed");
    assert_eq!(refusal(&err).code, "E-RELAUNCH-NOT-LANDED");

    let s = landed_locally_with_a_diverged_origin(&fx);
    git(
        &fx.root,
        &["update-ref", "refs/remotes/origin/main", "refs/heads/main"],
    );
    let out = frob_land::relaunch::relaunch(&fx.root, &Fixture::opts(&s), &clock).expect("noop");
    assert!(out.already);
}

// frob:ticket 01MA2P3J5F357YRGMZ9638TWC6
// frob:tests crates/frob-land/src/hostland.rs::record_host_lands
#[test]
fn a_hosting_side_squash_with_the_ticket_trailer_is_recorded_as_a_land_and_closes_the_ticket() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start_typed("hosted", TicketType::Docs, &["src/**"], &[]);
    Fixture::commit_in(&s.wt, "src/h.rs", "fn h() {}\n");
    Fixture::evidence(&s, "src/h.rs");
    let ledger = fx.ledger();
    let none = frob_land::hostland::record_host_lands(&ledger, "main", MAIN).expect("scan");
    assert!(none.is_empty(), "no trailer yet: {none:?}");
    git(
        &fx.root,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            &format!("squash\n\nFrob-Ticket: {}", s.id),
        ],
    );
    let tip = fx.main_tip();
    let found = frob_land::hostland::record_host_lands(&ledger, "main", MAIN).expect("record");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].commit, tip);
    assert_eq!(
        ledger.show(s.id).expect("show").summary.category,
        Category::Done
    );
    let again = frob_land::hostland::record_host_lands(&ledger, "main", MAIN).expect("again");
    assert!(again.is_empty(), "a done ticket is not recorded twice");
}

// frob:ticket 01MA2P3J5F357YRGMZ9638TWC6
// frob:tests record_host_lands
#[test]
fn a_landed_todo_ticket_named_in_a_subject_is_closed_and_a_guarded_one_gets_one_comment() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let ledger = fx.ledger();
    let todo = |title: &str, ty: TicketType| {
        let mut req = NewTicket::new(title, ty);
        req.acceptance = Vec::new();
        ledger.new_ticket(req).expect("new").ticket.front.id
    };
    let closable = todo("never leased", TicketType::Docs);
    let guarded = todo("needs criteria", TicketType::Task);
    for id in [closable, guarded] {
        git(
            &fx.root,
            &[
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                &format!("do the thing (ticket {id})"),
            ],
        );
    }
    let found = frob_land::hostland::record_host_lands(&ledger, "main", MAIN).expect("record");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].id, closable);
    let cat = |id| ledger.show(id).expect("show").summary.category;
    assert_eq!(cat(closable), Category::Done);
    assert_eq!(cat(guarded), Category::Todo, "a guard refused the close");
    let notes = |id| {
        ledger
            .events(id)
            .expect("events")
            .iter()
            .filter(|e| matches!(e.body, frob_ledger::event::EventBody::Comment(_)))
            .count()
    };
    assert_eq!(notes(guarded), 1);
    frob_land::hostland::record_host_lands(&ledger, "main", MAIN).expect("again");
    assert_eq!(notes(guarded), 1, "the refusal is explained once");
}

/// Stage `src/h.rs`, the file a host squash carries.
// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
fn stage_host_source(fx: &Fixture) {
    std::fs::create_dir_all(fx.root.join("src")).expect("mkdir");
    std::fs::write(fx.root.join("src/h.rs"), "fn h() {}\n").expect("write");
    git(&fx.root, &["add", "-A"]);
}

/// A ticket of type `ty` with `acceptance`, scoped to `src/**`, landed by a host squash of `src/<name>` that carries its trailer.
// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
fn host_squashed(fx: &Fixture, ty: TicketType, acceptance: &[&str]) -> frob_ledger::TicketId {
    let mut req = NewTicket::new("host squashed", ty);
    req.scope = vec!["src/**".to_owned()];
    req.acceptance = acceptance.iter().map(|s| (*s).to_owned()).collect();
    let id = fx.ledger().new_ticket(req).expect("new").ticket.front.id;
    stage_host_source(fx);
    git(
        &fx.root,
        &[
            "commit",
            "-q",
            "-m",
            &format!("squash\n\nFrob-Ticket: {id}"),
        ],
    );
    id
}

// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
// frob:tests crates/frob-land/src/hostland.rs::scan_host_lands
#[test]
fn host_land_writes_the_commit_record_and_closes_when_the_floor_is_landed() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let id = host_squashed(&fx, TicketType::Docs, &["the page exists"]);
    let ledger = fx.ledger();
    let report = frob_land::hostland::scan_host_lands(&ledger, "main", MAIN).expect("scan");
    assert_eq!(report.closed.len(), 1, "{report:?}");
    assert!(report.left_open.is_empty(), "{report:?}");
    let have = frob_evidence::events::list(&ledger, id).expect("evidence");
    assert_eq!(have.len(), 1);
    assert_eq!(
        have[0].record.provider,
        frob_evidence::record::Provider::Commit
    );
    assert_eq!(have[0].record.accepts, vec![1]);
    assert_eq!(
        ledger.show(id).expect("show").summary.category,
        Category::Done
    );
}

// frob:ticket 01MAMTBKKAD7FFY0ZH8SVSH6NS
// frob:tests crates/frob-land/src/hostland.rs::scan_host_lands
#[test]
fn host_land_leaves_a_ticket_open_whose_criterion_needs_more_than_landed_and_says_what() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let id = host_squashed(&fx, TicketType::Bug, &["the crash is gone"]);
    let ledger = fx.ledger();
    let report = frob_land::hostland::scan_host_lands(&ledger, "main", MAIN).expect("scan");
    assert!(report.closed.is_empty(), "{report:?}");
    assert_eq!(report.left_open.len(), 1, "{report:?}");
    let why = &report.left_open[0].why;
    assert!(why.contains("measured"), "names the class it needs: {why}");
    assert!(
        why.contains("frob ticket evidence add"),
        "names the command: {why}"
    );
    assert_ne!(
        ledger.show(id).expect("show").summary.category,
        Category::Done
    );
    let waived = frob_evidence::events::list(&ledger, id).expect("evidence");
    assert!(
        waived
            .iter()
            .all(|e| e.record.provider != frob_evidence::record::Provider::Attestation),
        "never a waiver or attestation"
    );
}

// frob:ticket 01M5DT8FKY9HJW3R9Q4CZB283M
// frob:tests record_host_lands
#[test]
fn a_hosting_side_squash_without_a_trailer_is_matched_by_patch_id() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = fx.start_typed("hosted by patch", TicketType::Docs, &["src/**"], &[]);
    let ledger = fx.ledger();
    Fixture::commit_in(&s.wt, "src/a.txt", "one\n");
    Fixture::evidence(&s, "src/a.txt");
    let none = frob_land::hostland::record_host_lands(&ledger, "main", MAIN).expect("scan");
    assert!(none.is_empty(), "branch not merged yet: {none:?}");
    // The host squashes the same change onto main with no trailer.
    std::fs::create_dir_all(fx.root.join("src")).expect("mkdir");
    std::fs::write(fx.root.join("src/a.txt"), "one\n").expect("write");
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-q", "-m", "squash without trailer"]);
    let tip = fx.main_tip();
    let found = frob_land::hostland::record_host_lands(&ledger, "main", MAIN).expect("record");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].commit, tip);
    assert_eq!(
        ledger.show(s.id).expect("show").summary.category,
        Category::Done
    );
}

// frob:ticket 01M5DRXH9KKWX3W0A99VESJVC8
// frob:tests crates/frob-land/src/divergence.rs::diverged_lands
// frob:tests crates/frob-land/src/divergence.rs::summary
#[test]
fn diverged_lands_counts_local_lands_origin_lacks_and_clears_after_relaunch_is_pushed() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = landed_locally_with_a_diverged_origin(&fx);
    let ledger = fx.ledger();
    let mut d = frob_land::divergence::diverged_lands(&ledger, "refs/remotes/origin/main")
        .expect("diverged");
    assert_eq!(d.lands.len(), 1, "{d:?}");
    assert_eq!(d.lands[0].id, s.id);
    d.conflicts = 2;
    assert_eq!(
        frob_land::divergence::summary(&d, "origin").as_deref(),
        Some("1 local lands not on origin; 0 claims evicted; 2 conflicts")
    );
    git(
        &fx.root,
        &["update-ref", "refs/remotes/origin/main", "refs/heads/main"],
    );
    let after =
        frob_land::divergence::diverged_lands(&ledger, "refs/remotes/origin/main").expect("after");
    assert!(after.lands.is_empty());
    assert_eq!(frob_land::divergence::summary(&after, "origin"), None);
    let gone =
        frob_land::divergence::diverged_lands(&ledger, "refs/remotes/nope/main").expect("gone");
    assert!(gone.lands.is_empty());
}

// frob:ticket 01M4H1QJWECA2N5P2F28RET6B0
// frob:tests crates/frob-land/src/verb.rs::land_batch
#[test]
fn a_batch_lands_in_order_reports_every_outcome_and_continues_past_a_refusal() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let a = fx.start("Add a", &["src/a.rs"]);
    Fixture::commit_in(&a.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&a, "src/a.rs");
    let b = fx.start("Add b", &["src/b.rs"]);
    Fixture::commit_in(&b.wt, "src/b.rs", "fn b() {}\n");
    Fixture::evidence(&b, "src/b.rs");
    let x = fx.start_with("Add x", &["src/x.rs"], &["x answers"]);
    Fixture::commit_in(&x.wt, "src/x.rs", "fn x() {}\n");
    Fixture::evidence(&x, "src/x.rs");
    let c = fx.start("Add c", &["src/c.rs"]);
    Fixture::commit_in(&c.wt, "src/c.rs", "fn c() {}\n");
    Fixture::evidence(&c, "src/c.rs");

    let handles: Vec<String> = [&a, &b, &x, &c].iter().map(|s| s.handle.clone()).collect();
    let clock = Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;
    let err = frob_land::verb::land_batch(&fx.root, &handles, &LandOptions::default(), &clock)
        .expect_err("one ticket is refused, so the batch gate fails");
    let CliError::Gate { data, .. } = err else {
        panic!("expected a gate failure carrying the report");
    };
    assert_eq!(data["landed"], 3);
    assert_eq!(data["refused"], 1);
    let statuses: Vec<&str> = data["tickets"]
        .as_array()
        .expect("tickets")
        .iter()
        .map(|t| t["status"].as_str().expect("status"))
        .collect();
    assert_eq!(statuses, ["landed", "landed", "refused", "landed"]);
    assert_eq!(data["tickets"][2]["code"], "E-DONE-CRITERIA-UNBOUND");
    for (rel, text) in [
        ("src/a.rs", "fn a() {}\n"),
        ("src/b.rs", "fn b() {}\n"),
        ("src/c.rs", "fn c() {}\n"),
    ] {
        let blob = fx.repo().read_blob_at("main", rel).expect("read");
        assert_eq!(blob.as_deref(), Some(text.as_bytes()), "{rel} landed");
    }
    assert_eq!(
        fx.repo().read_blob_at("main", "src/x.rs").expect("read"),
        None
    );
    assert_eq!(
        fx.ledger().show(x.id).expect("show").summary.category,
        Category::InProgress
    );
}

// frob:ticket 01M66G70CZQMQ6Y55Y5QJPFKV3
// frob:tests crates/frob-land/src/baseline_prune.rs::prune_on_merge_tree
#[test]
fn land_prunes_dead_baseline_keys_on_the_merge_tree_and_commits_the_result() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    // Any rule the full run evaluates will do: the key below matches no finding of it.
    let report = frob_check::run(
        &fx.root,
        &frob_check::CheckOptions {
            skip_tools: true,
            skip_telemetry: true,
            ..frob_check::CheckOptions::default()
        },
    )
    .expect("check");
    let rule = frob_check::baseline_prune::prune_input(&report)
        .evaluated
        .into_iter()
        .next()
        .expect("the fixture evaluates at least one rule");
    let dead = "0".repeat(64);
    let baseline = format!(
        "version = 2\n\n[frob.{rule}]\nreason = \"legacy\"\nticket = \"~T1\"\nfindings = [\"{dead}\"]\n"
    );
    fx.repo()
        .commit_paths(
            MAIN,
            &[(
                RelPath::new("frob-baseline.toml").expect("path"),
                Some(baseline.into_bytes()),
            )],
            "adopt",
            &CommitOptions::default(),
        )
        .expect("baseline commit");
    let s = fx.start("Add a", &["src/**"]);
    Fixture::commit_in(&s.wt, "src/a.rs", "fn a() {}\n");
    Fixture::evidence(&s, "src/a.rs");

    let out = land(
        &fx.root,
        &Fixture::opts(&s),
        &(Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>),
    )
    .expect("land");
    assert!(
        out.warnings.iter().any(|w| w.contains("pruned 1 dead")),
        "{:?}",
        out.warnings
    );
    let blob = fx
        .repo()
        .read_blob_at("main", "frob-baseline.toml")
        .expect("read")
        .expect("baseline still tracked");
    let text = String::from_utf8(blob).expect("utf8");
    assert!(!text.contains(&dead), "dead key survived:\n{text}");
    let (_, log) = git_out(&fx.root, &["log", "--format=%s", "main"]);
    assert!(log.contains("chore(baseline): prune 1 dead keys"), "{log}");
}

/// The backfill plan of every open ticket the base names.
// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
fn backfill_plan(fx: &Fixture) -> Vec<frob_land::backfill::Planned> {
    let ledger = fx.ledger();
    let clock: std::sync::Arc<dyn gob_time::Clock> = std::sync::Arc::new(gob_time::SystemClock);
    let ws = frob_evidence::Workspace::open_repo(ledger.repo().clone(), clock).expect("ws");
    let found = frob_land::backfill::candidates(&ledger, MAIN, &[]).expect("candidates");
    frob_land::backfill::plan(&ledger, &ws, found, false).expect("plan")
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
// frob:tests crates/frob-land/src/backfill.rs::plan
#[test]
fn backfill_plans_without_writing_and_lists_what_a_ticket_still_needs() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let docs = host_squashed(&fx, TicketType::Docs, &["the page exists"]);
    let plan = backfill_plan(&fx);
    assert_eq!(plan.len(), 1);
    assert_eq!(plan[0].candidate.id, docs);
    assert_eq!(plan[0].verdict, frob_land::backfill::Verdict::Closable);
    assert!(frob_land::backfill::actionable(&plan[0]));
    let ledger = fx.ledger();
    assert!(
        frob_evidence::events::list(&ledger, docs)
            .expect("ev")
            .is_empty()
    );
    assert_ne!(
        ledger.show(docs).expect("show").summary.category,
        Category::Done
    );
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
// frob:tests crates/frob-land/src/backfill.rs::actionable
#[test]
fn backfill_lists_a_ticket_needing_measured_and_writes_nothing_for_it() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let bug = host_squashed(&fx, TicketType::Bug, &["the crash is gone"]);
    let plan = backfill_plan(&fx);
    assert!(matches!(
        plan[0].verdict,
        frob_land::backfill::Verdict::Needs(_)
    ));
    assert!(!frob_land::backfill::actionable(&plan[0]));
    let ledger = fx.ledger();
    assert!(
        frob_evidence::events::list(&ledger, bug)
            .expect("ev")
            .is_empty()
    );
    assert_ne!(
        ledger.show(bug).expect("show").summary.category,
        Category::Done
    );
}

/// A local run summary of `rows` at `commit`, stored in the clone's blob store.
// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
fn store_summary(fx: &Fixture, commit: &str, rows: &[(&str, frob_evidence::summary::Outcome)]) {
    let ledger = fx.ledger();
    let clock: std::sync::Arc<dyn gob_time::Clock> = std::sync::Arc::new(gob_time::SystemClock);
    let ws = frob_evidence::Workspace::open_repo(ledger.repo().clone(), clock).expect("ws");
    let mut manifest = frob_evidence::summary::Manifest::default();
    for (id, o) in rows {
        manifest.note(id, *o);
    }
    let (_, tree) = git_out(&fx.root, &["rev-parse", &format!("{commit}^{{tree}}")]);
    let identity = frob_evidence::summary::Identity {
        commit: commit.to_owned(),
        tree: tree.trim().to_owned(),
        suite: "nextest".to_owned(),
        platform: "x86_64-test".to_owned(),
        toolchain: "unknown".to_owned(),
        source: frob_evidence::summary::Source::Local,
        partial: false,
        recorded_at: "2026-12-24T00:00:00Z".to_owned(),
    };
    frob_evidence::summary::write(&ws.store, &identity, &manifest).expect("write summary");
}

/// The hints of the current backfill plan.
// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
fn backfill_hints(
    fx: &Fixture,
) -> Vec<(frob_land::backfill::Candidate, frob_land::backfill::Hint)> {
    let plan = backfill_plan(fx);
    let ledger = fx.ledger();
    let clock: std::sync::Arc<dyn gob_time::Clock> = std::sync::Arc::new(gob_time::SystemClock);
    let ws = frob_evidence::Workspace::open_repo(ledger.repo().clone(), clock).expect("ws");
    frob_land::backfill::hints(&ws, &plan).expect("hints")
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
// frob:tests crates/frob-land/src/backfill.rs::hints
#[test]
fn backfill_hints_refuse_without_a_summary_then_offer_the_tests_the_work_added() {
    use frob_evidence::summary::Outcome;
    use frob_land::backfill::Hint;
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let bug = host_squashed(&fx, TicketType::Bug, &["the crash is gone"]);
    let hints = backfill_hints(&fx);
    let Hint::Refused { code, remedy, .. } = &hints[0].1 else {
        panic!("no summary must refuse: {hints:?}");
    };
    assert_eq!(code, "E-EVIDENCE-SUMMARY-MISSING");
    assert!(remedy.contains("frob test run"), "{remedy}");
    let (_, head) = git_out(&fx.root, &["rev-parse", "HEAD"]);
    let head = head.trim().to_owned();
    store_summary(
        &fx,
        &head,
        &[
            ("pkg it::h", Outcome::Pass),
            ("pkg it::other", Outcome::Pass),
        ],
    );
    let hints = backfill_hints(&fx);
    let Hint::Tests { commands, omitted } = &hints[0].1 else {
        panic!("a summary with the added test must offer it: {hints:?}");
    };
    assert_eq!(*omitted, 0);
    assert_eq!(commands.len(), 1, "{commands:?}");
    assert!(
        commands[0].contains("--ref 'test(=pkg it::h)'"),
        "{commands:?}"
    );
    assert!(
        commands[0].contains(&format!("--from-summary {head}")),
        "{commands:?}"
    );
    assert!(!commands[0].contains("other"), "{commands:?}");
    let ledger = fx.ledger();
    assert!(events::list(&ledger, bug).expect("ev").is_empty());
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
// frob:tests crates/frob-land/src/backfill.rs::hints
#[test]
fn backfill_hints_say_so_when_the_summary_lists_none_of_the_added_tests() {
    use frob_evidence::summary::Outcome;
    use frob_land::backfill::Hint;
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    host_squashed(&fx, TicketType::Bug, &["the crash is gone"]);
    let (_, head) = git_out(&fx.root, &["rev-parse", "HEAD"]);
    store_summary(&fx, head.trim(), &[("pkg it::other", Outcome::Pass)]);
    assert_eq!(backfill_hints(&fx)[0].1, Hint::NoTests);
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
// frob:tests crates/frob-land/src/backfill.rs::hints
#[test]
fn backfill_hints_skip_closable_tickets() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    host_squashed(&fx, TicketType::Docs, &["the page exists"]);
    assert!(
        backfill_hints(&fx).is_empty(),
        "a closable ticket needs no tests"
    );
}

/// A task or bug the base names with a trailer, with `acceptance` and optional points.
// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
fn named_on_base(
    fx: &Fixture,
    ty: TicketType,
    points: Option<u8>,
    acceptance: &[&str],
) -> frob_ledger::TicketId {
    let mut req = NewTicket::new("named work", ty);
    req.scope = vec!["src/**".to_owned()];
    req.points = points.map(|p| frob_ledger::model::Points::new(p).expect("points"));
    req.acceptance = acceptance.iter().map(|s| (*s).to_owned()).collect();
    req.labels = vec!["no-criteria".to_owned()];
    let id = fx.ledger().new_ticket(req).expect("new").ticket.front.id;
    std::fs::create_dir_all(fx.root.join("src")).expect("mkdir");
    std::fs::write(fx.root.join("src/t.rs"), "fn t() {}\n").expect("write");
    git(&fx.root, &["add", "-A"]);
    git(
        &fx.root,
        &["commit", "-q", "-m", &format!("work\n\nFrob-Ticket: {id}")],
    );
    id
}

// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
// frob:tests crates/frob-land/src/backfill.rs::plan
#[test]
fn backfill_lists_a_bug_no_commit_record_can_bind_as_needing_a_measured_record_and_apply_agrees() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let id = named_on_base(&fx, TicketType::Bug, None, &[]);
    let plan = backfill_plan(&fx);
    assert_eq!(plan.len(), 1);
    let frob_land::backfill::Verdict::NeedsRecord(need) = &plan[0].verdict else {
        panic!("expected NeedsRecord, got {:?}", plan[0].verdict);
    };
    assert_eq!(need.code, "E-EVIDENCE-MISSING");
    assert!(
        need.remedy.as_deref().is_some_and(|r| r.contains("frob")),
        "{need:?}"
    );
    assert!(!frob_land::backfill::actionable(&plan[0]));
    // What the dry run says is what the real close does: forced through the same path it is refused.
    let ledger = fx.ledger();
    let done = frob_land::backfill::apply(&ledger, "main", MAIN, &plan).expect("apply");
    assert!(done.closed.is_empty(), "{done:?}");
    assert_ne!(
        ledger.show(id).expect("show").summary.category,
        Category::Done
    );
}

// frob:ticket 01MAN6PBDADACMCYJ6979RCDVV
// frob:tests crates/frob-land/src/backfill.rs::plan
#[test]
fn backfill_keeps_a_small_task_closable_because_its_commit_record_binds_its_criterion() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let id = named_on_base(&fx, TicketType::Task, Some(1), &["the helper exists"]);
    let plan = backfill_plan(&fx);
    assert_eq!(plan[0].verdict, frob_land::backfill::Verdict::Closable);
    let ledger = fx.ledger();
    let done = frob_land::backfill::apply(&ledger, "main", MAIN, &plan).expect("apply");
    assert_eq!(done.closed.len(), 1, "{done:?}");
    assert_eq!(
        ledger.show(id).expect("show").summary.category,
        Category::Done
    );
}

// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
// frob:tests crates/frob-land/src/backfill.rs::apply
#[test]
fn backfill_apply_closes_a_docs_ticket_through_the_commit_record() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let docs = host_squashed(&fx, TicketType::Docs, &["the page exists"]);
    let plan = backfill_plan(&fx);
    let ledger = fx.ledger();
    let done = frob_land::backfill::apply(&ledger, "main", MAIN, &plan).expect("apply");
    assert_eq!(done.closed.len(), 1, "{done:?}");
    assert_eq!(
        ledger.show(docs).expect("show").summary.category,
        Category::Done
    );
    assert!(
        backfill_plan(&fx).is_empty(),
        "closed tickets are no longer candidates"
    );
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// A started ticket whose only evidence is a `--defer` record naming criterion 1.
fn deferred_ticket(fx: &Fixture) -> Started {
    let s = fx.start_with("Deferred", &["d/**"], &["it works"]);
    Fixture::commit_in(&s.wt, "d/d.rs", "fn d() {}\n#[test]\nfn works() {}\n");
    let ws = frob_evidence::Workspace::open(&s.wt, Arc::new(gob_time::SystemClock)).expect("ws");
    let rec = frob_evidence::commit::defer::deferred_record(
        &ws,
        &s.handle,
        frob_evidence::record::Provider::Nextest,
        "test(=works)",
        &[1],
    )
    .expect("deferred record");
    frob_evidence::events::append(&ws.ledger, s.id, &rec).expect("append");
    s
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
// frob:tests crates/frob-land/src/land.rs::build_guards
#[test]
fn a_deferred_criterion_blocks_a_plain_land_but_the_train_admits_it_at_enqueue() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = deferred_ticket(&fx);
    let clock = Arc::new(gob_time::SystemClock) as Arc<dyn gob_time::Clock>;
    let err = land(&fx.root, &Fixture::opts(&s), &clock).expect_err("a promise binds nothing");
    assert!(
        refusal(&err).message.contains("unbound") || refusal(&err).message.contains("evidence"),
        "{err}"
    );
    let queued = train_enqueue(&s).expect("the train admits a deferred criterion");
    assert!(matches!(queued, frob_land::Enqueued::Queued { .. }));
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
// frob:tests crates/frob-land/src/train.rs::resolve_deferred
#[test]
fn a_train_with_no_stored_run_evicts_a_deferred_member_instead_of_landing_it() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = deferred_ticket(&fx);
    train_enqueue(&s).expect("enqueue");
    let opts = frob_land::TrainOptions {
        land: LandOptions::default(),
        runner: None,
        enqueue_only: false,
    };
    let report = frob_land::train_drain(&fx.root, &opts, &train_clock()).expect("drain");
    let landed: usize = report.rounds.iter().map(|r| r.landed.len()).sum();
    assert_eq!(landed, 0, "{report:?}");
    let store = frob_land::train_state::TrainStore::new(fx.repo().common_dir());
    let res = store.result(&s.id).expect("result").expect("recorded");
    assert_eq!(
        res.status,
        frob_land::train_state::MemberStatus::Evicted,
        "{res:?}"
    );
    assert!(res.reason.unwrap_or_default().contains("deferred evidence"));
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// A train test runner that answers with a fixed manifest (or a fixed failure) and remembers what it was asked.
#[derive(Debug)]
struct FakeTests {
    outcomes: Vec<(&'static str, frob_evidence::summary::Outcome)>,
    refuse: Option<&'static str>,
    asked: std::sync::Mutex<Vec<String>>,
}

impl frob_land::train_tests::TrainTestRunner for FakeTests {
    fn run(
        &self,
        req: &frob_land::train_tests::TrainTestRequest<'_>,
    ) -> Result<frob_evidence::summary::Manifest, String> {
        self.asked
            .lock()
            .expect("asked")
            .extend(req.filters.iter().map(|(_, f)| f.clone()));
        if let Some(why) = self.refuse {
            return Err(why.to_owned());
        }
        let mut m = frob_evidence::summary::Manifest::default();
        for (id, outcome) in &self.outcomes {
            m.note(id, *outcome);
        }
        Ok(m)
    }
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// Drain the train with `fake` as its test runner; the drain result and the runner.
fn drain_with(
    fx: &Fixture,
    fake: FakeTests,
) -> (Result<frob_land::TrainRunReport, LandError>, Arc<FakeTests>) {
    let fake = Arc::new(fake);
    let opts = frob_land::TrainOptions {
        land: LandOptions {
            train_tests: Some(fake.clone()),
            ..LandOptions::default()
        },
        runner: None,
        enqueue_only: false,
    };
    (
        frob_land::train_drain(&fx.root, &opts, &train_clock()),
        fake,
    )
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// The recorded result of `s` in the train store.
fn train_result(fx: &Fixture, s: &Started) -> frob_land::train_state::TicketResult {
    let store = frob_land::train_state::TrainStore::new(fx.repo().common_dir());
    store.result(&s.id).expect("result").expect("recorded")
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
// frob:tests crates/frob-land/src/train.rs::run_train_tests
#[test]
fn a_red_named_test_in_the_trains_own_run_sends_the_member_back_with_the_test_name_and_stores_the_run()
 {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = deferred_ticket(&fx);
    train_enqueue(&s).expect("enqueue");
    let fake = FakeTests {
        outcomes: vec![("works", frob_evidence::summary::Outcome::Fail)],
        refuse: None,
        asked: std::sync::Mutex::default(),
    };
    let (report, fake) = drain_with(&fx, fake);
    let report = report.expect("drain");
    let landed: usize = report.rounds.iter().map(|r| r.landed.len()).sum();
    assert_eq!(landed, 0, "{report:?}");
    assert_eq!(
        fake.asked.lock().expect("asked").as_slice(),
        ["test(=works)"]
    );
    let res = train_result(&fx, &s);
    assert_eq!(
        res.status,
        frob_land::train_state::MemberStatus::Red,
        "{res:?}"
    );
    assert!(res.reason.unwrap_or_default().contains("works"));
    let ws = frob_evidence::Workspace::open(&fx.root, Arc::new(gob_time::SystemClock)).expect("ws");
    let stored = frob_evidence::summary::all(&ws.store);
    assert!(
        stored
            .iter()
            .any(|h| h.source == frob_evidence::summary::Source::Train && h.counts.total() == 1),
        "the train stored its run: {stored:?}"
    );
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
// frob:tests crates/frob-land/src/train.rs::run_train_tests
#[test]
fn a_failed_test_no_member_named_refuses_the_round_and_keeps_the_member_queued() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = deferred_ticket(&fx);
    train_enqueue(&s).expect("enqueue");
    let fake = FakeTests {
        outcomes: vec![
            ("works", frob_evidence::summary::Outcome::Pass),
            ("other::broken", frob_evidence::summary::Outcome::Fail),
        ],
        refuse: None,
        asked: std::sync::Mutex::default(),
    };
    let (report, _) = drain_with(&fx, fake);
    let err = report.expect_err("an unowned failure fails closed");
    assert_eq!(refusal(&err).code, "E-LAND-TRAIN-UNNAMED-FAILURE", "{err}");
    assert!(refusal(&err).message.contains("other::broken"), "{err}");
    let store = frob_land::train_state::TrainStore::new(fx.repo().common_dir());
    assert_eq!(store.queue().expect("queue").len(), 1, "still queued");
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
// frob:tests crates/frob-land/src/train.rs::run_train_tests
#[test]
fn a_runner_that_cannot_run_the_deferred_tests_evicts_the_member_with_the_reason() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = deferred_ticket(&fx);
    train_enqueue(&s).expect("enqueue");
    let fake = FakeTests {
        outcomes: Vec::new(),
        refuse: Some("no cargo here"),
        asked: std::sync::Mutex::default(),
    };
    let (report, _) = drain_with(&fx, fake);
    let report = report.expect("drain");
    let warned: Vec<&String> = report.rounds.iter().flat_map(|r| &r.warnings).collect();
    assert!(
        warned.iter().any(|w| w.contains("no cargo here")),
        "{warned:?}"
    );
    let res = train_result(&fx, &s);
    assert_eq!(
        res.status,
        frob_land::train_state::MemberStatus::Evicted,
        "{res:?}"
    );
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
// frob:tests crates/frob-land/src/train.rs::run_train_tests
#[test]
fn a_green_train_run_resolves_the_deferred_record_instead_of_evicting_the_member() {
    if !git_available() {
        return;
    }
    let fx = Fixture::new();
    let s = deferred_ticket(&fx);
    train_enqueue(&s).expect("enqueue");
    let fake = FakeTests {
        outcomes: vec![("works", frob_evidence::summary::Outcome::Pass)],
        refuse: None,
        asked: std::sync::Mutex::default(),
    };
    let (report, _) = drain_with(&fx, fake);
    let report = report.expect("drain");
    let landed: usize = report.rounds.iter().map(|r| r.landed.len()).sum();
    assert_eq!(landed, 1, "{report:?}");
    let ws = frob_evidence::Workspace::open(&fx.root, Arc::new(gob_time::SystemClock)).expect("ws");
    let pending = frob_evidence::commit::defer::pending(&ws.ledger, s.id).expect("pending");
    assert!(pending.is_empty(), "the record was written as measured");
}
