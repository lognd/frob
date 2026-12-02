//! `TICK004`: the home-path byte scan and its ledger walk. (folded into the one `it` test binary)
// frob:ticket 01M41PM9TCJ8MJQREJ733PZ67A

use frob_ledger::model::TicketType;
use frob_ledger::ops::NewTicket;
use frob_ledger::privacy::{find_home_path, find_home_root, tick004};
use frob_ledger::{Layout, Ledger, LedgerConfig};
use gob_git::{CommitOptions, RelPath, Repo};

/// Every documented spelling is found; relative lookalikes are not.
#[test]
// frob:accept PATH001 because="the ledger privacy detector is tested on host-path text in every platform style"
fn spellings_and_lookalikes() {
    let hits: &[(&str, &str)] = &[
        ("at /home/name/projects", "/home/<name>/"),
        ("x=\"/Users/Bob Smith/\"", ""),
        ("/Users/bob/Library", "/Users/<name>/"),
        ("cd /root/work", "/root/"),
        ("C:\\Users\\bob\\proj", "C:\\Users\\<name>\\"),
        ("C:\\\\Users\\\\bob\\\\proj", "C:\\\\Users\\\\<name>\\\\"),
        ("d:/Users/bob/proj", "C:/Users/<name>/"),
        ("\"/home/x.y-z/\"", "/home/<name>/"),
    ];
    for (text, kind) in hits {
        let got = find_home_path(text.as_bytes()).map(|(_, k)| k);
        if kind.is_empty() {
            assert_eq!(got, None, "{text}");
        } else {
            assert_eq!(got, Some(*kind), "{text}");
        }
    }
    for clean in [
        "crates/root/x",
        "../home/ann/x",
        "/home/<user>/x",
        "/homework/x/",
        "/home/ann",
        "~/projects",
        "frob-v2-wt/33PZ67A",
        "a /Users/ only",
        "",
    ] {
        assert_eq!(find_home_path(clean.as_bytes()), None, "{clean}");
    }
}

/// A file with a home path yields one finding with a remedy; a clean file yields none.
#[test]
fn finding_names_file_and_remedy() {
    let f = tick004(
        "tickets/X/events/E.toml",
        b"reason = \"lease: a in /home/name/p\"\n",
    )
    .expect("finding");
    assert_eq!(f.rule.as_str(), "TICK004");
    assert!(
        f.message.contains("tickets/X/events/E.toml"),
        "{}",
        f.message
    );
    assert!(f.message.contains("~/"), "remedy: {}", f.message);
    assert!(
        tick004(
            "tickets/X/events/E.toml",
            b"reason = \"lease: a in repo-wt/X\"\n"
        )
        .is_none()
    );
}

/// The ledger walk reports the committed file that holds a home path and nothing for a clean ledger.
// frob:tests crates/frob-ledger/src/privacy.rs::Ledger.home_path_findings
#[test]
fn ledger_walk_reports_only_dirty_files() {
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
    repo.commit_paths(
        "refs/heads/main",
        &[(
            RelPath::new("README.md").expect("path"),
            Some(b"hello\n".to_vec()),
        )],
        "root",
        &CommitOptions::default(),
    )
    .expect("root commit");
    let ledger = Ledger::open(
        repo,
        LedgerConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    );
    ledger
        .new_ticket(NewTicket::new("Clean", TicketType::Task))
        .expect("clean");
    assert!(ledger.home_path_findings().expect("scan").is_empty());
    let mut dirty = NewTicket::new("Dirty", TicketType::Task);
    dirty.body = "see /home/name/projects/x".to_owned();
    let id = ledger.new_ticket(dirty).expect("dirty").ticket.front.id;
    let found = ledger.home_path_findings().expect("scan");
    assert_eq!(
        found.len(),
        2,
        "the creation event and ticket.md: {found:?}"
    );
    for f in &found {
        assert_eq!(f.rule.as_str(), "TICK004");
        assert!(f.message.contains(&id.to_string()), "{}", f.message);
    }
}

/// `TICK004` is an Error, and its message names the repair verb.
// frob:tests crates/frob-ledger/src/privacy.rs::tick004
#[test]
fn tick004_is_an_error_naming_the_repair() {
    let f = tick004("tickets/X/ticket.md", b"in /home/name/p").expect("finding");
    assert_eq!(f.severity, gob_rules::Severity::Error);
    assert!(f.message.contains("ticket doctor --fix"), "{}", f.message);
}

/// The root range covers `/home/<name>` and its Windows and `/root` spellings, not the rest of the path.
// frob:tests crates/frob-ledger/src/privacy.rs::find_home_root
#[test]
// frob:accept PATH001 because="the ledger privacy detector is tested on host-path text in every platform style"
fn home_root_range_stops_after_the_user_name() {
    for (text, root) in [
        ("at /home/ann/projects/x", "/home/ann"),
        ("/Users/bob.k/Library", "/Users/bob.k"),
        ("cd /root/work", "/root"),
        ("C:\\Users\\bo\\proj", "C:\\Users\\bo"),
        (
            "C:\\Users\\bo\\proj".replace("\\\\", "\\").as_str(),
            "C:\\Users\\bo",
        ),
        ("d:/Users/bo/proj", "d:/Users/bo"),
    ] {
        let r = find_home_root(text.as_bytes()).expect(text);
        assert_eq!(&text[r], root, "{text}");
    }
    assert!(find_home_root(b"~/projects /home/<user>/x").is_none());
}

// frob:ticket 01M41VT71KGG1AXT491SKCPWMA
/// Angle-bracket placeholders in both styles, and a bare `/root/`, are documentation, not home paths.
#[test]
// frob:accept PATH001 because="the ledger privacy detector is tested on host-path text in every platform style"
fn placeholder_account_names_are_not_hits() {
    for clean in [
        "/home/<n>/x",
        "/home/<name>/",
        "/Users/<user>/",
        "/Users/<>/",
        "C:\\Users\\<n>\\",
        "C:\\\\Users\\\\<name>\\\\",
        "C:/Users/<user>/",
        "roots /home/<n>/, /Users/<n>/, /root/, C:\\Users\\<n>\\ and C:/Users/<n>/",
    ] {
        assert_eq!(find_home_path(clean.as_bytes()), None, "{clean}");
    }
}

/// A sibling worktree directory is found in either style, with mixed or doubled separators, and only at a boundary.
#[test]
// frob:accept PATH001 because="the ledger privacy detector is tested on host-path text in every platform style"
fn worktree_dir_matches_both_styles() {
    use frob_ledger::privacy::find_worktree_dir;
    let cases: &[(&str, Option<&str>)] = &[
        (
            "in /home/ann/projects/app-wt/T2;",
            Some("/home/ann/projects/app-wt"),
        ),
        (
            "C:\\Users\\bo\\p\\app-wt\\T3",
            Some("C:\\Users\\bo\\p\\app-wt"),
        ),
        (
            "C:\\Users\\RUNNER~1\\Temp/app-wt/T1",
            Some("C:\\Users\\RUNNER~1\\Temp/app-wt"),
        ),
        ("D:/w/app-wt/T1", Some("D:/w/app-wt")),
        ("/home/ann/app-wt-x/T1", None),
        ("/home/ann/my-app-wt/T1", None),
        ("rel/app-wt/T1", None),
        ("app-wt/T1", None),
    ];
    for (text, want) in cases {
        let got = find_worktree_dir(text.as_bytes(), "app-wt").map(|r| &text[r]);
        assert_eq!(got, *want, "{text}");
    }
}

/// A long run of relative path bytes with a directory name at every step is scanned in bounded time.
#[test]
// frob:tests crates/frob-ledger/src/privacy.rs::find_worktree_dir
fn a_hostile_run_of_relative_segments_does_not_rescan_quadratically() {
    use frob_ledger::privacy::find_worktree_dir;
    let hostile = "x/app-wt/".repeat(25_000);
    assert_eq!(find_worktree_dir(hostile.as_bytes(), "app-wt"), None);
}

/// After a clean scan is recorded, a later scan reads only the files written since, and still reports a dirty one.
// frob:ticket 01M4DPJHJG8CH9J2H24S030HC7
// frob:tests crates/frob-ledger/src/privacy.rs::Ledger.home_path_scan
#[test]
fn clean_scan_makes_the_next_scan_incremental() {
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
    repo.commit_paths(
        "refs/heads/main",
        &[(
            RelPath::new("README.md").expect("path"),
            Some(b"hello\n".to_vec()),
        )],
        "root",
        &CommitOptions::default(),
    )
    .expect("root commit");
    let ledger = Ledger::open(
        repo,
        LedgerConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    );
    for title in ["One", "Two", "Three"] {
        ledger
            .new_ticket(NewTicket::new(title, TicketType::Task))
            .expect("ticket");
    }
    let (found, first) = ledger.home_path_scan().expect("full scan");
    assert!(
        found.is_empty() && first >= 6,
        "first scan reads all: {first}"
    );
    ledger
        .new_ticket(NewTicket::new("Four", TicketType::Task))
        .expect("ticket");
    let (found, second) = ledger.home_path_scan().expect("incremental scan");
    assert!(found.is_empty());
    assert_eq!(second, 2, "only the new ticket's two files");
    let mut dirty = NewTicket::new("Dirty", TicketType::Task);
    dirty.body = "see /home/name/projects/x".to_owned();
    ledger.new_ticket(dirty).expect("dirty");
    let (found, third) = ledger.home_path_scan().expect("dirty scan");
    assert_eq!(found.len(), 2);
    assert_eq!(third, 2);
    let (found, fourth) = ledger.home_path_scan().expect("rescan");
    assert_eq!(found.len(), 2, "a dirty ledger is never recorded clean");
    assert_eq!(fourth, 2);
}

/// The home-path and private-term walks find dirty ticket files and events in either layout.
// frob:ticket 01M4A61GY4Z5H9C0W92BGHBJ66
// frob:tests crates/frob-ledger/src/privacy.rs::Ledger.home_path_findings
// frob:tests crates/frob-ledger/src/privacy.rs::Ledger.private_term_findings
#[test]
fn walks_find_ticket_files_and_events_in_both_layouts() {
    for layout in [Layout::Dir, Layout::Branch] {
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
        repo.commit_paths(
            "refs/heads/main",
            &[(
                RelPath::new("README.md").expect("path"),
                Some(b"hello\n".to_vec()),
            )],
            "root",
            &CommitOptions::default(),
        )
        .expect("root commit");
        let ledger = Ledger::open(
            repo,
            LedgerConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        )
        .with_layout(layout);
        ledger
            .new_ticket(NewTicket::new("Clean", TicketType::Task))
            .expect("clean");
        assert!(
            ledger.home_path_findings().expect("scan").is_empty(),
            "{layout:?}"
        );
        let mut dirty = NewTicket::new("Dirty", TicketType::Task);
        dirty.body = "see /home/name/projects/x".to_owned();
        ledger.new_ticket(dirty).expect("dirty");
        let (found, scanned) = ledger.home_path_scan().expect("scan");
        assert_eq!(
            found.len(),
            2,
            "{layout:?}: ticket file and event: {found:?}"
        );
        assert_eq!(
            scanned, 2,
            "{layout:?}: only the new ticket after the clean scan"
        );
        assert!(
            found.iter().all(|f| f.rule.as_str() == "TICK004"),
            "{layout:?}"
        );
        assert!(
            ledger.private_term_findings().expect("terms").is_empty(),
            "{layout:?}: no private rules, nothing reported"
        );
    }
}
