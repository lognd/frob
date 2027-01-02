#[test]
fn a_trailing_slash_in_the_ledger_dir_gives_one_separator() {
    assert_eq!(ledger_prefix("tickets/"), "tickets/");
    assert_eq!(ledger_prefix("tickets"), "tickets/");
}

use std::path::PathBuf;
use std::sync::Arc;

use frob_ledger::LedgerConfig;
use frob_ledger::model::{Category, TicketType};
use frob_ledger::ops::NewTicket;

use super::*;
use crate::train_state::Member;

const MAIN: &str = "refs/heads/main";

/// A repository with `main` unchecked-out, an open ledger and an empty train store.
struct Fix {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    repo: Repo,
    ledger: Ledger,
    store: TrainStore,
}

impl Fix {
    fn new() -> Self {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("repo");
        std::fs::create_dir(&root).expect("mkdir");
        let repo = Repo::init(&root).expect("init");
        std::fs::write(repo.git_dir().join("HEAD"), "ref: refs/heads/scratch\n").expect("head");
        let cfg = std::fs::read_to_string(repo.git_dir().join("config")).expect("config");
        std::fs::write(
            repo.git_dir().join("config"),
            format!("{cfg}[user]\n\tname = Test User\n\temail = test@example.com\n"),
        )
        .expect("identity");
        drop(repo);
        let repo = Repo::discover(&root).expect("discover");
        commit(&repo, MAIN, "README.md", "hello\n");
        std::fs::write(root.join("frob.toml"), "[pm]\ndone_requires = []\n").expect("frob.toml");
        let ledger = open_ledger(&root);
        let store = TrainStore::new(repo.common_dir());
        Self {
            _tmp: tmp,
            root,
            repo,
            ledger,
            store,
        }
    }

    fn ticket(&self, title: &str, ty: TicketType) -> TicketId {
        self.ledger
            .new_ticket(NewTicket::new(title, ty))
            .expect("new ticket")
            .ticket
            .front
            .id
    }

    /// A candidate branch one code commit ahead of the current base.
    // frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
    /// `n` docs tickets titled `t0`, `t1`, and so on.
    fn tickets(&self, n: usize) -> Vec<TicketId> {
        (0..n)
            .map(|i| self.ticket(&format!("t{i}"), TicketType::Docs))
            .collect()
    }

    // frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
    /// One docs ticket, its candidate branch and the train run over them.
    fn single(&self) -> (TicketId, String, TrainRun) {
        let id = self.ticket("t", TicketType::Docs);
        let cand = self.candidate();
        let run = self.run(&cand, &[id]);
        (id, cand, run)
    }

    // frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
    /// Closing `run` over `opts` refuses as stale.
    fn assert_stale(&self, id: TicketId, run: &mut TrainRun, opts: &LandOptions) {
        let err = self
            .closer(opts)
            .close_run(run, &self.members(&[id]))
            .expect_err("stale");
        assert_eq!(refusal_code(err), CODE_STALE);
    }

    fn candidate(&self) -> String {
        let cwd = &self.root;
        let r = git(&self.repo, cwd, &["update-ref", "refs/heads/cand", MAIN]).expect("git");
        assert!(r.ok(), "{}", r.text);
        commit(&self.repo, "refs/heads/cand", "feature.txt", "feature\n");
        self.repo
            .rev_parse("refs/heads/cand")
            .expect("cand")
            .to_string()
    }

    fn run(&self, cand: &str, ids: &[TicketId]) -> TrainRun {
        let base = self.repo.rev_parse(MAIN).expect("main").to_string();
        let members = ids
            .iter()
            .map(|id| Member {
                id: *id,
                head_oid: cand.to_owned(),
                status: MemberStatus::Green,
                reason: None,
            })
            .collect();
        let mut run = TrainRun::new("RUN1", base, members);
        run.phase = Phase::Checking;
        run.candidate_oid = Some(cand.to_owned());
        self.store.save_run(&mut run).expect("save");
        run
    }

    fn members(&self, ids: &[TicketId]) -> Vec<CloseMember> {
        ids.iter()
            .map(|id| CloseMember {
                id: *id,
                branch: format!("ticket/{id}"),
                evidence: EvidenceGuard::default(),
                done: DoneGuard::for_ticket(&self.ledger, *id, &self.root).expect("done guard"),
                bypass: Bypass::default(),
            })
            .collect()
    }

    fn closer<'a>(&'a self, opts: &'a LandOptions) -> TrainCloser<'a> {
        TrainCloser {
            repo: &self.repo,
            primary: &self.root,
            ledger: &self.ledger,
            store: &self.store,
            base: "main",
            opts,
        }
    }

    fn close_commits(&self) -> usize {
        let r = git(&self.repo, &self.root, &["log", "--format=%s", MAIN]).expect("log");
        r.text
            .lines()
            .filter(|l| l.starts_with("tickets(close)"))
            .count()
    }

    fn done(&self, id: TicketId) -> bool {
        self.ledger.show(id).expect("show").ticket.front.category == Category::Done
    }
}

// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
/// A ledger write from another process, landing while a close is waiting.
fn race_ledger(root: &Path) {
    open_ledger(root)
        .new_ticket(NewTicket::new("racer", TicketType::Docs))
        .expect("racing ledger write");
}

fn open_ledger(root: &Path) -> Ledger {
    Ledger::open(
        Repo::discover(root).expect("discover"),
        LedgerConfig::default(),
        Arc::new(gob_time::SystemClock),
    )
}

/// Runs plumbing git commands against a bare git dir with a separate throwaway work tree.
struct Plumb<'a> {
    repo: &'a Repo,
    gd: &'a str,
    wt: &'a str,
    dir: &'a Path,
}

impl Plumb<'_> {
    /// Run `git` with `args`, asserting success; the trimmed output.
    fn run(&self, args: &[&str]) -> String {
        let mut full = vec!["--git-dir", self.gd, "--work-tree", self.wt];
        full.extend_from_slice(args);
        let r = git(self.repo, self.dir, &full).expect("git");
        assert!(r.ok(), "git {args:?}: {}", r.text);
        r.text.trim().to_owned()
    }
}

/// Commit `path` = `body` on top of ref `name` with plumbing and a throwaway work tree.
fn commit(repo: &Repo, name: &str, path: &str, body: &str) {
    let gd = repo.git_dir().to_path_buf();
    let gd_s = Shown::with_home(&gd, None).to_string();
    let tmp = tempfile::tempdir().expect("tempdir");
    let wt = Shown::with_home(tmp.path(), None).to_string();
    let plumb = Plumb {
        repo,
        gd: &gd_s,
        wt: &wt,
        dir: tmp.path(),
    };
    let parent = repo.rev_parse(name).ok().map(|o| o.to_string());
    let index = gd.join("index");
    std::fs::remove_file(&index).ok();
    if let Some(p) = &parent {
        plumb.run(&["read-tree", p]);
    }
    let file = tmp.path().join(path);
    std::fs::write(&file, body).expect("write");
    plumb.run(&["add", path]);
    let tree = plumb.run(&["write-tree"]);
    let mut args = vec!["commit-tree", tree.as_str(), "-m", "change"];
    if let Some(p) = &parent {
        args.extend(["-p", p.as_str()]);
    }
    let c = plumb.run(&args);
    plumb.run(&["update-ref", name, &c]);
    std::fs::remove_file(&index).ok();
}

fn refusal_code(e: LandError) -> String {
    match e {
        LandError::Refused(r) => r.code.clone(),
        other => panic!("expected a refusal, got {other}"),
    }
}

// frob:ticket 01M4Z1N93S11HX3DGGKBJF5WGP
// frob:tests crates/frob-land/src/train_close.rs::TrainCloser.close_run
#[test]
fn green_batch_lands_and_closes_in_one_ledger_commit() {
    let f = Fix::new();
    let ids = f.tickets(3);
    let cand = f.candidate();
    let mut run = f.run(&cand, &ids);
    let opts = LandOptions::default();
    let before = f.close_commits();
    let report = f
        .closer(&opts)
        .close_run(&mut run, &f.members(&ids))
        .expect("close");
    assert_eq!(report.landed.len(), 3, "{:?}", report.pending);
    assert!(report.pending.is_empty());
    assert!(!report.resumed);
    assert_eq!(
        f.repo.merge_base(MAIN, &cand).expect("mb"),
        Some(f.repo.rev_parse(&cand).expect("c"))
    );
    assert!(ids.iter().all(|id| f.done(*id)));
    assert_eq!(
        f.close_commits() - before,
        1,
        "one ledger commit closes every member"
    );
    assert!(f.store.load_run().expect("load").is_none(), "state cleared");
}

// frob:ticket 01M7ATYF0JJPY1SV1VP0BGSKE1
// frob:tests crates/frob-land/src/train_close.rs::TrainCloser.close_run
#[test]
fn queued_ticket_never_inherits_another_entries_bypass() {
    let f = Fix::new();
    let ids = f.tickets(2);
    let cand = f.candidate();
    let mut run = f.run(&cand, &ids);
    let mut members = f.members(&ids);
    members[0].bypass.override_base_ci = Some("ci is down".to_owned());
    let opts = LandOptions::default();
    f.closer(&opts)
        .close_run(&mut run, &members)
        .expect("close");
    let noted = |id: TicketId| {
        f.ledger
            .events(id)
            .expect("events")
            .iter()
            .any(|e| matches!(&e.body, EventBody::Comment(c) if c.body == "ci is down"))
    };
    assert!(noted(ids[0]), "the overriding entry is audited");
    assert!(
        !noted(ids[1]),
        "the other entry never inherits the override"
    );
}

// frob:ticket 01M4Z1N93S11HX3DGGKBJF5WGP
// frob:tests crates/frob-land/src/train_close.rs::TrainCloser.close_run
#[test]
fn ledger_only_base_move_is_folded_when_waiting() {
    let f = Fix::new();
    let (id, cand, mut run) = f.single();
    let root = f.root.clone();
    let mut opts = LandOptions {
        wait_secs: 5,
        ..LandOptions::default()
    };
    opts.retry.before_attempt = Some(Arc::new(move |attempt| {
        if attempt == 1 {
            race_ledger(&root);
        }
    }));
    let report = f
        .closer(&opts)
        .close_run(&mut run, &f.members(&[id]))
        .expect("close");
    assert_eq!(report.landed, vec![id]);
    assert!(f.done(id));
    let tip = f.repo.rev_parse(MAIN).expect("main");
    assert!(
        f.repo.merge_base(MAIN, &cand).expect("mb") == Some(f.repo.rev_parse(&cand).expect("cand")),
        "the original candidate is in the base after the fold, tip {tip}"
    );
}

// frob:ticket 01M4Z1N93S11HX3DGGKBJF5WGP
// frob:tests crates/frob-land/src/train_close.rs::TrainCloser.close_run
#[test]
fn a_spent_budget_stops_the_ledger_fold_loop() {
    let f = Fix::new();
    let (id, _, mut run) = f.single();
    let root = f.root.clone();
    let mut opts = LandOptions {
        wait_secs: 5,
        ..LandOptions::default()
    };
    opts.retry.budget = Some(Duration::ZERO);
    opts.retry.before_attempt = Some(Arc::new(move |attempt| {
        if attempt == 1 {
            race_ledger(&root);
        }
    }));
    f.assert_stale(id, &mut run, &opts);
}

// frob:ticket 01M4Z1N93S11HX3DGGKBJF5WGP
// frob:tests crates/frob-land/src/train_close.rs::TrainCloser.close_run
#[test]
fn moved_base_without_wait_is_stale() {
    let f = Fix::new();
    let (id, _, mut run) = f.single();
    let root = f.root.clone();
    let mut opts = LandOptions::default();
    opts.retry.before_attempt = Some(Arc::new(move |_| {
        commit(
            &Repo::discover(&root).expect("repo"),
            MAIN,
            "other.txt",
            "x\n",
        );
    }));
    f.assert_stale(id, &mut run, &opts);
    assert!(!f.done(id));
    assert_eq!(
        f.store.load_run().expect("load").expect("kept").phase,
        Phase::Checking
    );
}

// frob:ticket 01M4Z1N93S11HX3DGGKBJF5WGP
// frob:tests crates/frob-land/src/train_close.rs::TrainCloser.close_run
#[test]
fn code_move_gives_up_when_the_budget_is_spent() {
    let f = Fix::new();
    let (id, _, mut run) = f.single();
    let root = f.root.clone();
    let mut opts = LandOptions {
        wait_secs: 1,
        ..LandOptions::default()
    };
    opts.retry.budget = Some(Duration::from_millis(100));
    opts.retry.backoff_base = Duration::from_millis(5);
    opts.retry.before_attempt = Some(Arc::new(move |attempt| {
        if attempt == 1 {
            commit(
                &Repo::discover(&root).expect("repo"),
                MAIN,
                "other.txt",
                "x\n",
            );
        }
    }));
    f.assert_stale(id, &mut run, &opts);
}

// frob:ticket 01M4Z1N93S11HX3DGGKBJF5WGP
// frob:tests crates/frob-land/src/train_close.rs::TrainCloser.close_run
#[test]
fn resume_after_the_fast_forward_closes_only_the_remaining_members() {
    let f = Fix::new();
    let ids = f.tickets(3);
    let cand = f.candidate();
    let mut run = f.run(&cand, &ids);
    // The crash: the base advanced, the first member was already closed, the rest were not.
    let r = git(&f.repo, &f.root, &["update-ref", MAIN, &cand]).expect("git");
    assert!(r.ok(), "{}", r.text);
    let opts = LandOptions::default();
    let first = f.members(&ids[..1]);
    f.ledger
        .close_batch(&[BatchClose {
            id: ids[0],
            before: Vec::new(),
            outcome: opts.outcome,
            reason: None,
            guards: Vec::new(),
        }])
        .expect("first close");
    drop(first);
    run.members[0].status = MemberStatus::Landed;
    run.phase = Phase::Advanced;
    f.store.save_run(&mut run).expect("save");
    let loaded = f.store.load_run().expect("load").expect("run");
    let mut run = loaded;
    let before = f.close_commits();
    let report = f
        .closer(&opts)
        .close_run(&mut run, &f.members(&ids))
        .expect("resume");
    assert!(report.resumed);
    assert_eq!(report.landed, vec![ids[1], ids[2]]);
    assert!(ids.iter().all(|id| f.done(*id)));
    assert_eq!(f.close_commits() - before, 1);
    assert!(f.store.load_run().expect("load").is_none());
}

// frob:ticket 01M4Z1N93S11HX3DGGKBJF5WGP
// frob:tests crates/frob-land/src/train_close.rs::TrainCloser.close_run
#[test]
fn a_member_that_cannot_close_stays_pending_in_the_train_state() {
    let f = Fix::new();
    let good = f.ticket("good", TicketType::Docs);
    let bad = f.ticket("bad", TicketType::Task);
    let cand = f.candidate();
    let ids = [good, bad];
    let mut run = f.run(&cand, &ids);
    let opts = LandOptions::default();
    let report = f
        .closer(&opts)
        .close_run(&mut run, &f.members(&ids))
        .expect("close");
    assert_eq!(report.landed, vec![good]);
    assert_eq!(report.pending.len(), 1);
    assert_eq!(report.pending[0].0, bad);
    assert!(f.done(good) && !f.done(bad));
    let kept = f.store.load_run().expect("load").expect("kept");
    assert_eq!(kept.phase, Phase::Closing);
    let m = kept.members.iter().find(|m| m.id == bad).expect("member");
    assert_eq!(m.status, MemberStatus::Green);
    assert!(m.reason.is_some());
    assert_eq!(
        f.repo.merge_base(MAIN, &cand).expect("mb"),
        Some(f.repo.rev_parse(&cand).expect("cand")),
        "the base stays advanced"
    );
}
