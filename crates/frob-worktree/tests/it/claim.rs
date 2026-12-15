//! Publishing the claim on `work`: create-only push, loser refusal and the offline warning (system git required).
// frob:ticket 01M5CW04QCRZ860BZMT46BECG2

use std::path::{Path, PathBuf};
use std::time::Duration;

use frob_lease::{LeaseConfig, LeaseStore};
use frob_ledger::model::TicketType;
use frob_ledger::ops::NewTicket;
use frob_ledger::{Ledger, LedgerConfig};
use frob_worktree::anyway::{Anyway, land_notices};
use frob_worktree::claim::{
    E_CLAIM_LOST, W_CLAIM_UNPUBLISHED, remote_claim, republish_unpublished,
};
use frob_worktree::{WorkOptions, Workspace, WorktreeConfig, WorktreeError};
use gob_exec::{Limits, Outcome, Program, Runner, Spec};
use gob_git::{CommitOptions, RelPath, Repo};

const MAIN: &str = "refs/heads/main";

fn git(cwd: &Path, args: &[&str]) -> bool {
    let spec = Spec {
        program: Program::Git,
        args: args.iter().map(|s| (*s).to_owned()).collect(),
        cwd: Some(cwd.to_path_buf()),
        env: Vec::new(),
        timeout: Duration::from_secs(30),
        capture: true,
    };
    matches!(
        Runner::new(Limits { jobs: 1 }).run(&spec),
        Ok(o) if o.status == Outcome::Exited(0)
    )
}

/// A repository on `main` with a root commit and, optionally, an `origin` bare repository.
struct Fixture {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    bare: PathBuf,
}

impl Fixture {
    fn new(remote_url: Option<&str>) -> Option<Self> {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("repo");
        let bare = tmp.path().join("origin.git");
        std::fs::create_dir(&root).expect("mkdir");
        std::fs::create_dir(&bare).expect("mkdir bare");
        if !git(&bare, &["init", "--bare", "--quiet"]) {
            return None;
        }
        let repo = Repo::init(&root).expect("init");
        std::fs::write(repo.git_dir().join("HEAD"), "ref: refs/heads/main\n").expect("head");
        let cfg = std::fs::read_to_string(repo.git_dir().join("config")).expect("config");
        std::fs::write(
            repo.git_dir().join("config"),
            format!("{cfg}[user]\n\tname = Test User\n\temail = test@example.com\n"),
        )
        .expect("identity");
        drop(repo);
        let repo = Repo::discover(&root).expect("discover");
        repo.commit_paths(
            MAIN,
            &[(
                RelPath::new("README.md").expect("path"),
                Some(b"hi\n".to_vec()),
            )],
            "root",
            &CommitOptions::default(),
        )
        .expect("root commit");
        let url = remote_url.map_or_else(
            || gob_path::Shown::with_home(&bare, None).to_string(),
            str::to_owned,
        );
        assert!(git(&root, &["remote", "add", "origin", &url]));
        Some(Self {
            _tmp: tmp,
            root,
            bare,
        })
    }

    fn ledger(&self) -> Ledger {
        Ledger::open(
            Repo::discover(&self.root).expect("repo"),
            LedgerConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        )
    }

    fn leases(&self) -> LeaseStore {
        let repo = Repo::discover(&self.root).expect("repo");
        LeaseStore::open(
            &repo,
            LeaseConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        )
        .expect("leases")
    }
}

fn new_ticket(ledger: &Ledger) -> (String, String) {
    let mut req = NewTicket::new("Claim me", TicketType::Task);
    req.scope = vec!["crates/x/**".to_owned()];
    let id = ledger.new_ticket(req).expect("new").ticket.front.id;
    let handle = ledger.show(id).expect("show").summary.handle;
    (id.to_string(), handle.trim_start_matches('~').to_owned())
}

/// Commit options authored by someone other than the fixture's `Test User`.
fn rival_options() -> CommitOptions {
    CommitOptions {
        author: Some(("Rival".to_owned(), "rival@example.com".to_owned())),
        ..CommitOptions::default()
    }
}

fn remote_tip(fx: &Fixture, handle: &str) -> Option<String> {
    let repo = Repo::discover(&fx.root).expect("repo");
    remote_claim(
        &repo,
        "origin",
        &format!("ticket/{handle}"),
        Duration::from_secs(30),
    )
    .expect("spawn")
    .expect("answer")
}

// frob:tests crates/frob-worktree/src/claim.rs::publish
#[test]
fn work_publishes_the_claim_branch_with_a_create_only_push() {
    let Some(fx) = Fixture::new(None) else { return };
    let (ledger, leases) = (fx.ledger(), fx.leases());
    let cfg = WorktreeConfig::load(&fx.root).expect("config");
    let ws = Workspace {
        ledger: &ledger,
        leases: &leases,
        config: &cfg,
    };
    let (id, handle) = new_ticket(&ledger);
    let base = Repo::discover(&fx.root)
        .expect("repo")
        .rev_parse(MAIN)
        .expect("main");
    let started = ws.work(&id, &WorkOptions::default()).expect("work");
    assert!(
        started
            .warnings
            .iter()
            .all(|w| !w.contains(W_CLAIM_UNPUBLISHED))
    );
    assert_eq!(remote_tip(&fx, &handle), Some(base.to_string()));
}

// frob:tests crates/frob-worktree/src/claim.rs::classify_rejection
#[test]
fn a_branch_already_on_the_remote_loses_the_claim_and_releases_the_lease() {
    let Some(fx) = Fixture::new(None) else { return };
    let (ledger, leases) = (fx.ledger(), fx.leases());
    let (id, handle) = new_ticket(&ledger);
    let repo = Repo::discover(&fx.root).expect("repo");
    repo.commit_paths(
        "refs/heads/rival",
        &[(
            RelPath::new("rival.txt").expect("path"),
            Some(b"x\n".to_vec()),
        )],
        "rival work",
        &rival_options(),
    )
    .expect("rival commit");
    let dst = format!("refs/heads/rival:refs/heads/ticket/{handle}");
    assert!(git(&fx.root, &["push", "--quiet", "origin", &dst]));
    let cfg = WorktreeConfig::load(&fx.root).expect("config");
    let ws = Workspace {
        ledger: &ledger,
        leases: &leases,
        config: &cfg,
    };
    let err = ws.work(&id, &WorkOptions::default()).expect_err("lost");
    match &err {
        WorktreeError::Refused(r) => assert_eq!(r.code, E_CLAIM_LOST),
        other => panic!("not a refusal: {other}"),
    }
    assert!(
        leases
            .live_lease(ledger.resolve(&id).expect("id"))
            .expect("lease")
            .is_none()
    );
    assert!(fx.bare.exists());
}

// frob:tests crates/frob-worktree/src/claim_park.rs::handle_loss
#[test]
fn a_lost_claim_parks_local_commits_and_names_the_winner() {
    let Some(fx) = Fixture::new(None) else { return };
    let (ledger, leases) = (fx.ledger(), fx.leases());
    let (id, handle) = new_ticket(&ledger);
    let repo = Repo::discover(&fx.root).expect("repo");
    assert!(git(
        &fx.root,
        &["branch", &format!("ticket/{handle}"), "main"]
    ));
    let local = format!("refs/heads/ticket/{handle}");
    repo.commit_paths(
        &local,
        &[(
            RelPath::new("mine.txt").expect("path"),
            Some(b"m\n".to_vec()),
        )],
        "my work",
        &CommitOptions::default(),
    )
    .expect("local commit");
    repo.commit_paths(
        "refs/heads/rival",
        &[(
            RelPath::new("rival.txt").expect("path"),
            Some(b"x\n".to_vec()),
        )],
        "rival work",
        &rival_options(),
    )
    .expect("rival commit");
    let dst = format!("refs/heads/rival:refs/heads/ticket/{handle}");
    assert!(git(&fx.root, &["push", "--quiet", "origin", &dst]));
    let cfg = WorktreeConfig::load(&fx.root).expect("config");
    let ws = Workspace {
        ledger: &ledger,
        leases: &leases,
        config: &cfg,
    };
    let err = ws.work(&id, &WorkOptions::default()).expect_err("lost");
    let WorktreeError::Refused(r) = &err else {
        panic!("not a refusal: {err}")
    };
    assert_eq!(r.code, E_CLAIM_LOST);
    let text = r.message.clone();
    assert!(text.contains("claim lost to Rival at"), "{text}");
    assert!(text.contains(&format!("parked/{handle}-1")), "{text}");
    let parked = remote_claim(
        &repo,
        "origin",
        &format!("parked/{handle}-1"),
        Duration::from_secs(30),
    )
    .expect("spawn")
    .expect("answer");
    assert_eq!(
        parked,
        Some(repo.rev_parse(&local).expect("local tip").to_string())
    );
}

// frob:tests land_notices
// frob:tests record
#[test]
fn anyway_works_over_a_lost_claim_and_land_shows_the_reason() {
    let Some(fx) = Fixture::new(None) else { return };
    let (ledger, leases) = (fx.ledger(), fx.leases());
    let (id, handle) = new_ticket(&ledger);
    let repo = Repo::discover(&fx.root).expect("repo");
    repo.commit_paths(
        "refs/heads/rival",
        &[(
            RelPath::new("rival.txt").expect("path"),
            Some(b"x\n".to_vec()),
        )],
        "rival work",
        &rival_options(),
    )
    .expect("rival commit");
    let dst = format!("refs/heads/rival:refs/heads/ticket/{handle}");
    assert!(git(&fx.root, &["push", "--quiet", "origin", &dst]));
    let rival_tip = remote_tip(&fx, &handle);
    let cfg = WorktreeConfig::load(&fx.root).expect("config");
    let ws = Workspace {
        ledger: &ledger,
        leases: &leases,
        config: &cfg,
    };
    let opts = WorkOptions {
        anyway: Some(Anyway {
            reason: "owner is away".to_owned(),
            scope: vec!["crates/y/**".to_owned()],
            expiry_days: 3,
        }),
        ..WorkOptions::default()
    };
    let started = ws.work(&id, &opts).expect("worked over the claim");
    assert!(
        started
            .warnings
            .iter()
            .any(|w| w.contains("worked over the claim"))
    );
    assert_eq!(started.lease.scope, vec!["crates/y/**".to_owned()]);
    assert_eq!(remote_tip(&fx, &handle), rival_tip, "nothing was pushed");
    let notices = land_notices(&ledger, ledger.resolve(&id).expect("id"));
    assert_eq!(notices.len(), 1);
    assert!(notices[0].contains("owner is away"));
    assert!(!notices[0].contains("expired"));
}

// frob:tests crates/frob-worktree/src/claim.rs::publish
#[test]
fn an_unreachable_remote_warns_and_proceeds_with_an_unpublished_claim() {
    let Some(fx) = Fixture::new(Some("/nonexistent/frob-claim-remote.git")) else {
        return;
    };
    let (ledger, leases) = (fx.ledger(), fx.leases());
    let cfg = WorktreeConfig::load(&fx.root).expect("config");
    let ws = Workspace {
        ledger: &ledger,
        leases: &leases,
        config: &cfg,
    };
    let (id, _) = new_ticket(&ledger);
    let started = ws
        .work(&id, &WorkOptions::default())
        .expect("work proceeds offline");
    assert!(started.created_worktree);
    assert!(
        started
            .warnings
            .iter()
            .any(|w| w.starts_with(W_CLAIM_UNPUBLISHED)),
        "{:?}",
        started.warnings
    );
}

// frob:tests crates/frob-worktree/src/claim.rs::publishes_claims
#[test]
fn publish_claims_off_keeps_the_claim_local_without_a_warning() {
    let Some(fx) = Fixture::new(Some("/nonexistent/frob-claim-remote.git")) else {
        return;
    };
    Repo::discover(&fx.root)
        .expect("repo")
        .commit_paths(
            MAIN,
            &[(
                RelPath::new("frob.toml").expect("path"),
                Some(b"[sync]\npublish_claims = false\n".to_vec()),
            )],
            "config",
            &CommitOptions::default(),
        )
        .expect("commit config");
    std::fs::write(
        fx.root.join("frob.toml"),
        "[sync]\npublish_claims = false\n",
    )
    .expect("config");
    let (ledger, leases) = (fx.ledger(), fx.leases());
    let cfg = WorktreeConfig::load(&fx.root).expect("config");
    let ws = Workspace {
        ledger: &ledger,
        leases: &leases,
        config: &cfg,
    };
    let (id, _) = new_ticket(&ledger);
    let started = ws.work(&id, &WorkOptions::default()).expect("work");
    assert!(started.created_worktree);
    assert!(
        started
            .warnings
            .iter()
            .all(|w| !w.contains(W_CLAIM_UNPUBLISHED)),
        "{:?}",
        started.warnings
    );
}

// frob:tests crates/frob-worktree/src/claim.rs::republish_unpublished
#[test]
fn a_later_sync_publishes_the_claim_that_work_left_unpublished() {
    let Some(fx) = Fixture::new(Some("/nonexistent/frob-claim-remote.git")) else {
        return;
    };
    let (ledger, leases) = (fx.ledger(), fx.leases());
    let cfg = WorktreeConfig::load(&fx.root).expect("config");
    let ws = Workspace {
        ledger: &ledger,
        leases: &leases,
        config: &cfg,
    };
    let (id, handle) = new_ticket(&ledger);
    ws.work(&id, &WorkOptions::default()).expect("work offline");
    let still_down = republish_unpublished(&ledger, &leases).expect("republish");
    assert_eq!(still_down, 0);

    let bare = gob_path::Shown::with_home(&fx.bare, None).to_string();
    assert!(git(&fx.root, &["remote", "set-url", "origin", &bare]));
    assert_eq!(remote_tip(&fx, &handle), None);
    let published = republish_unpublished(&ledger, &leases).expect("republish");
    assert_eq!(published, 1);
    assert!(remote_tip(&fx, &handle).is_some());
}

// frob:tests crates/frob-worktree/src/claim.rs::moved_by
// frob:tests crates/frob-worktree/src/claim.rs::classify_rejection
// frob:tests crates/frob-worktree/src/claim.rs::publish
#[test]
fn the_same_actor_resumes_a_claim_made_on_another_clone() {
    let Some(fx) = Fixture::new(None) else { return };
    let (ledger, leases) = (fx.ledger(), fx.leases());
    let (id, handle) = new_ticket(&ledger);
    let repo = Repo::discover(&fx.root).expect("repo");
    // Another clone, same actor (the fixture identity), pushed work on the claim branch.
    assert!(git(&fx.root, &["branch", "elsewhere", "main"]));
    repo.commit_paths(
        "refs/heads/elsewhere",
        &[(
            RelPath::new("elsewhere.txt").expect("path"),
            Some(b"x\n".to_vec()),
        )],
        "work from the other clone",
        &CommitOptions::default(),
    )
    .expect("commit");
    let dst = format!("refs/heads/elsewhere:refs/heads/ticket/{handle}");
    assert!(git(&fx.root, &["push", "--quiet", "origin", &dst]));
    let tip = remote_tip(&fx, &handle).expect("remote tip");
    let cfg = WorktreeConfig::load(&fx.root).expect("config");
    let ws = Workspace {
        ledger: &ledger,
        leases: &leases,
        config: &cfg,
    };
    ws.work(&id, &WorkOptions::default()).expect("resumed");
    assert!(
        leases
            .live_lease(ledger.resolve(&id).expect("id"))
            .expect("lease")
            .is_some()
    );
    let local = repo
        .rev_parse(&format!("refs/heads/ticket/{handle}"))
        .expect("local branch");
    assert!(
        repo.merge_base(&tip, &local.to_string())
            .expect("mb")
            .is_some_and(|mb| mb == tip),
        "the local branch descends from the remote tip"
    );
    let events = ledger
        .events(ledger.resolve(&id).expect("id"))
        .expect("events");
    let moved = events.iter().any(|e| {
        matches!(&e.body, frob_ledger::event::EventBody::Lease(l)
            if l.op == frob_ledger::event::LeaseOp::Move && l.tip.as_deref() == Some(tip.as_str()))
    });
    assert!(moved, "a lease move event was recorded");
    assert_eq!(remote_tip(&fx, &handle), Some(tip), "nothing was pushed");
}

fn lease_events(ledger: &Ledger, id: &str) -> Vec<frob_ledger::event::LeaseData> {
    ledger
        .events(ledger.resolve(id).expect("id"))
        .expect("events")
        .into_iter()
        .filter_map(|e| match e.body {
            frob_ledger::event::EventBody::Lease(l) => Some(l),
            _ => None,
        })
        .collect()
}

// frob:ticket 01M5DBVSNP24G2WVGGSHP5YGDE
// frob:tests crates/frob-worktree/src/claim_record.rs::record
// frob:tests crates/frob-worktree/src/work.rs::record_claim
#[test]
fn work_records_a_take_event_with_actor_clone_branch_and_oid() {
    let Some(fx) = Fixture::new(None) else { return };
    let (ledger, leases) = (fx.ledger(), fx.leases());
    let cfg = WorktreeConfig::load(&fx.root).expect("config");
    let ws = Workspace {
        ledger: &ledger,
        leases: &leases,
        config: &cfg,
    };
    let (id, handle) = new_ticket(&ledger);
    let base = Repo::discover(&fx.root)
        .expect("repo")
        .rev_parse(MAIN)
        .expect("main")
        .to_string();
    ws.work(&id, &WorkOptions::default()).expect("work");
    let takes: Vec<_> = lease_events(&ledger, &id)
        .into_iter()
        .filter(|l| l.op == frob_ledger::event::LeaseOp::Take)
        .collect();
    assert_eq!(takes.len(), 1, "one take event");
    let take = &takes[0];
    assert_eq!(take.holder.as_deref(), Some("Test User"));
    assert_eq!(
        take.branch.as_deref(),
        Some(format!("ticket/{handle}").as_str())
    );
    assert_eq!(take.observed.as_deref(), Some(base.as_str()));
    let repo = Repo::discover(&fx.root).expect("repo");
    assert_eq!(
        take.clone_id.as_deref(),
        Some(frob_worktree::claim_record::clone_id(&repo).as_str()),
        "the clone id is stable"
    );
}

// frob:ticket 01M5DBVSNP24G2WVGGSHP5YGDE
// frob:tests crates/frob-worktree/src/claim_record.rs::push_ledger
#[test]
fn the_orphan_ledger_is_pushed_after_the_claim() {
    let Some(fx) = Fixture::new(None) else { return };
    let cfg_ledger = LedgerConfig {
        mode: frob_ledger::RefMode::Orphan,
        ..LedgerConfig::default()
    };
    let repo = Repo::discover(&fx.root).expect("repo");
    frob_ledger::branch::init_branch(&repo, &cfg_ledger.branch, 5).expect("init branch");
    let ledger = Ledger::open(
        repo,
        cfg_ledger.clone(),
        std::sync::Arc::new(gob_time::SystemClock),
    );
    let leases = fx.leases();
    let cfg = WorktreeConfig::load(&fx.root).expect("config");
    let ws = Workspace {
        ledger: &ledger,
        leases: &leases,
        config: &cfg,
    };
    let (id, _) = new_ticket(&ledger);
    let started = ws.work(&id, &WorkOptions::default()).expect("work");
    assert!(
        started.warnings.iter().all(|w| !w.contains("ledger")),
        "{:?}",
        started.warnings
    );
    let repo = Repo::discover(&fx.root).expect("repo");
    let local = repo
        .rev_parse(&format!("refs/heads/{}", cfg_ledger.branch))
        .expect("local ledger");
    let remote = remote_claim(&repo, "origin", &cfg_ledger.branch, Duration::from_secs(30))
        .expect("spawn")
        .expect("answer");
    // The `in-progress` transition is appended after the claim step, so the remote may trail by it.
    let remote = remote.expect("the ledger branch reached the remote");
    assert!(
        git(
            &fx.root,
            &["merge-base", "--is-ancestor", &remote, &local.to_string()]
        ),
        "the remote ledger {remote} is an ancestor of the local {local}"
    );
}
