//! `PM047` over a real ledger: a `done` ticket implementing an entity that still owes evidence.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9

use frob_ledger::design::DesignGraph;
use frob_ledger::model::{Outcome, TicketType};
use frob_ledger::ops::NewTicket;
use frob_ledger::{Ledger, LedgerConfig};
use frob_pm::eval::verified::evaluate_pm047;
use gob_git::{CommitOptions, RelPath, Repo};

const GRAPH: &str = r#"{"schema":"grimble.graph/1","entities":[{"anchor":"scenario/a.s","kind":"scenario","name":"S"},{"anchor":"scenario/a.u","kind":"scenario","name":"U"}],"obligations":[{"rule":"PLAN005","kind":"unverified","anchor":"scenario/a.s","detail":"d"},{"rule":"PLAN001","kind":"unrealized","anchor":"scenario/a.u","detail":"d"}],"edges":[]}"#;

/// A fresh repo at `dir` whose `HEAD` is `main` and whose config carries a committer identity.
// frob:ticket 01MAHEQABBWTM486XE73VNX4FP
fn identified_repo(dir: &std::path::Path) -> Repo {
    let repo = Repo::init(dir).expect("init");
    std::fs::write(repo.git_dir().join("HEAD"), "ref: refs/heads/main\n").expect("head");
    let cfg = std::fs::read_to_string(repo.git_dir().join("config")).expect("config");
    std::fs::write(
        repo.git_dir().join("config"),
        format!("{cfg}[user]\n\tname = Test User\n\temail = test@example.com\n"),
    )
    .expect("identity");
    Repo::discover(dir).expect("discover")
}

/// A fresh repo at `dir` with one root commit and a committer identity.
// frob:ticket 01MAHEQABBWTM486XE73VNX4FP
fn rooted_repo(dir: &std::path::Path) -> Repo {
    let repo = identified_repo(dir);
    repo.commit_paths(
        "refs/heads/main",
        &[(
            RelPath::new("README.md").expect("path"),
            Some(b"hi\n".to_vec()),
        )],
        "root",
        &CommitOptions::default(),
    )
    .expect("root commit");
    repo
}

/// A ledger over a fresh repo at `dir` holding one root commit and no tickets.
fn empty_ledger(dir: &std::path::Path) -> Ledger {
    Ledger::open(
        rooted_repo(dir),
        LedgerConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    )
}

/// A ledger holding one ticket that implements `anchor`, closed `done` when `done`.
fn ledger_with(dir: &std::path::Path, anchor: &str, done: bool) -> Ledger {
    let ledger = empty_ledger(dir);
    let mut t = NewTicket::new("implement it", TicketType::Task);
    t.implements = vec![format!("design:{anchor}")];
    let id = ledger.new_ticket(t).expect("ticket").ticket.front.id;
    if done {
        ledger
            .close(id, Some(Outcome::Done), None, &[])
            .expect("close");
    }
    ledger
}

// frob:tests crates/frob-pm/src/eval/verified.rs::evaluate_pm047
#[test]
fn done_over_an_owing_entity_fires_and_an_open_ticket_or_a_clear_entity_does_not() {
    let graph = DesignGraph::from_json(GRAPH).expect("graph");
    let d = tempfile::tempdir().expect("tempdir");
    let fired = evaluate_pm047(&ledger_with(d.path(), "scenario/a.s", true), &graph).expect("ok");
    assert_eq!(fired.len(), 1);
    let d = tempfile::tempdir().expect("tempdir");
    let open = evaluate_pm047(&ledger_with(d.path(), "scenario/a.s", false), &graph).expect("ok");
    assert!(open.is_empty());
    let d = tempfile::tempdir().expect("tempdir");
    let clear = evaluate_pm047(&ledger_with(d.path(), "scenario/a.u", true), &graph).expect("ok");
    assert!(clear.is_empty());
}
