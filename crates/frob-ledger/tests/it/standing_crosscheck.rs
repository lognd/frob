//! The read-only standing fold of `gob-ticket-standing` (what grimble judges `accept ... ticket=` by) must
//! agree with the full `frob-ledger` replay for a ledger built through frob's real ticket verbs.

// frob:ticket 01M9ZZN1VR5RXV8NKHA9DFRWW1

use std::collections::BTreeSet;

use frob_ledger::model::{Category, Outcome, TicketType};
use frob_ledger::ops::{NewTicket, Patch};
use frob_ledger::{Layout, Ledger, LedgerConfig, RefMode, TicketId, fold};
use gob_git::{CommitOptions, RelPath, Repo};
use gob_ticket_standing::Lookup;

fn orphan_ledger() -> (tempfile::TempDir, Ledger) {
    let dir = tempfile::tempdir().expect("tempdir");
    let repo = Repo::init(dir.path()).expect("init");
    std::fs::write(repo.git_dir().join("HEAD"), "ref: refs/heads/main\n").expect("head");
    let cfg = std::fs::read_to_string(repo.git_dir().join("config")).expect("config");
    std::fs::write(
        repo.git_dir().join("config"),
        format!("{cfg}[user]\n\tname = Test User\n\temail = test@example.com\n"),
    )
    .expect("identity");
    drop(repo);
    let repo = Repo::discover(dir.path()).expect("discover");
    let cfg = LedgerConfig {
        mode: RefMode::Orphan,
        branch: "frob-tickets".to_owned(),
        ..LedgerConfig::default()
    };
    let ledger = Ledger::open(repo, cfg, std::sync::Arc::new(gob_time::SystemClock))
        .with_layout(Layout::Branch);
    frob_ledger::branch::init_branch(ledger.repo(), "frob-tickets", 5).expect("init branch");
    (dir, ledger)
}

/// What the full replay says about `id`, in the vocabulary of the lightweight fold.
fn replayed(ledger: &Ledger, tip: &str, id: TicketId) -> Lookup {
    match ledger.read_events_at(tip, id) {
        Err(e) => Lookup::Unreadable(e.to_string()),
        Ok(events) if events.is_empty() => Lookup::Missing,
        Ok(events) => match fold::fold(id, &events) {
            Err(e) => Lookup::Unreadable(e.to_string()),
            Ok(f) if f.ticket.front.category == Category::Done => Lookup::Closed(
                f.ticket
                    .front
                    .outcome
                    .map_or("done", Outcome::as_str)
                    .to_owned(),
            ),
            Ok(_) => Lookup::Open,
        },
    }
}

/// Collapse an unreadable standing's message: only the kind must agree.
fn kind(l: &Lookup) -> Lookup {
    match l {
        Lookup::Unreadable(_) => Lookup::Unreadable(String::new()),
        other => other.clone(),
    }
}

// frob:tests crates/gob-ticket-standing/src/lib.rs::read
#[test]
fn the_light_standing_fold_agrees_with_the_full_replay_for_every_verb() {
    let (dir, ledger) = orphan_ledger();
    let new = |title: &str| {
        ledger
            .new_ticket(NewTicket::new(title, TicketType::Task))
            .expect("new")
            .ticket
            .front
            .id
    };
    let patch = Patch {
        sets: vec![("priority".into(), Some(toml::Value::String("high".into())))],
        add_labels: vec!["x".into()],
        ..Patch::default()
    };

    let fresh = new("fresh");
    let updated = new("updated");
    ledger.update(updated, &patch).expect("update");
    let moving = new("moving");
    ledger
        .transition(moving, Category::InProgress, None, None)
        .expect("in progress");
    let done = new("done");
    ledger
        .close(done, Some(Outcome::Done), None, &[])
        .expect("close done");
    let fixed = new("fixed");
    ledger.update(fixed, &patch).expect("update");
    ledger
        .close(fixed, Some(Outcome::Fixed), Some("shipped".into()), &[])
        .expect("close fixed");
    let dropped = new("dropped");
    ledger.drop_ticket(dropped, "not needed").expect("drop");
    let reopened = new("reopened");
    ledger
        .close(reopened, Some(Outcome::Done), None, &[])
        .expect("close");
    ledger.reopen(reopened, "came back").expect("reopen");
    let reclosed = new("reclosed");
    ledger.drop_ticket(reclosed, "no").expect("drop");
    ledger.reopen(reclosed, "yes").expect("reopen");
    ledger
        .close(reclosed, Some(Outcome::Fixed), None, &[])
        .expect("close again");

    // A ticket that was never written, and one whose only event file is corrupt.
    let missing: TicketId = "01M9ZZN1VR5RXV8NKHA9DFRWW9".parse().expect("ulid");
    let broken: TicketId = "01M9ZZN1VR5RXV8NKHA9DFRWWA".parse().expect("ulid");
    ledger
        .repo()
        .commit_paths(
            "refs/heads/frob-tickets",
            &[(
                RelPath::new(format!(".events/{broken}/01M9ZZN1VR5RXV8NKHA9DFRWWB.toml"))
                    .expect("path"),
                Some(b"kind = \"create\"\nthis is not toml".to_vec()),
            )],
            "corrupt",
            &CommitOptions::default(),
        )
        .expect("corrupt event");

    let tip = ledger
        .repo()
        .rev_parse("frob-tickets")
        .expect("tip")
        .to_string();
    let all = [
        (fresh, Lookup::Open),
        (updated, Lookup::Open),
        (moving, Lookup::Open),
        (done, Lookup::Closed("done".into())),
        (fixed, Lookup::Closed("fixed".into())),
        (dropped, Lookup::Closed("wont-fix".into())),
        (reopened, Lookup::Open),
        (reclosed, Lookup::Closed("fixed".into())),
        (missing, Lookup::Missing),
        (broken, Lookup::Unreadable(String::new())),
    ];
    let wanted: BTreeSet<String> = all.iter().map(|(id, _)| id.to_string()).collect();
    let light = gob_ticket_standing::read(dir.path(), "frob-tickets", &wanted).expect("read");
    for (id, expected) in &all {
        let full = replayed(&ledger, &tip, *id);
        let lite = light.lookup(&id.to_string());
        assert_eq!(kind(&full), *expected, "full replay of {id}");
        assert_eq!(kind(&lite), *expected, "light fold of {id}");
        assert_eq!(kind(&lite), kind(&full), "the two folds disagree on {id}");
    }
}
