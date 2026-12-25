//! The ticket-branch layout: files at computed paths, events under `.events/<ULID>/`.

use frob_ledger::branch::init_branch;
use frob_ledger::model::TicketType;
use frob_ledger::ops::{NewTicket, Patch, ReindexPlan};
use frob_ledger::{Layout, Ledger, LedgerConfig, TicketId};
use gob_git::{Repo, TreeRef};

const BRANCH: &str = "frob-tickets";
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// A fixture repository with an orphan ticket branch and a ledger reading the branch layout.
fn fixture() -> (tempfile::TempDir, Ledger) {
    let dir = tempfile::tempdir().expect("tempdir");
    let repo = Repo::init(dir.path()).expect("init");
    let cfg = std::fs::read_to_string(repo.git_dir().join("config")).expect("config");
    std::fs::write(
        repo.git_dir().join("config"),
        format!("{cfg}[user]\n\tname = Test User\n\temail = test@example.com\n"),
    )
    .expect("identity");
    drop(repo);
    let repo = Repo::discover(dir.path()).expect("discover");
    init_branch(&repo, BRANCH, 5).expect("branch init");
    let cfg = LedgerConfig {
        ref_name: BRANCH.to_owned(),
        ..LedgerConfig::default()
    };
    let ledger = Ledger::open(repo, cfg, std::sync::Arc::new(gob_time::SystemClock))
        .with_layout(Layout::Branch);
    (dir, ledger)
}

/// Every file path on the ticket branch tip, sorted.
fn files(ledger: &Ledger) -> Vec<String> {
    let repo = ledger.repo();
    let empty = EMPTY_TREE.parse().expect("oid");
    let mut out: Vec<String> = repo
        .diff_names(&TreeRef::Oid(empty), &TreeRef::Ref(BRANCH.to_owned()))
        .expect("diff")
        .into_iter()
        .map(|c| c.path)
        .collect();
    out.sort();
    out
}

// frob:ticket 01M3ZX82Q2N145P3DWVVY4E868
#[test]
fn a_ticket_under_an_epic_lands_in_the_epic_directory_with_events_under_dot_events() {
    let (_dir, ledger) = fixture();
    let epic = ledger
        .new_ticket(NewTicket::new("Parser Rewrite!", TicketType::Epic))
        .expect("epic");
    let mut req = NewTicket::new("Lex the input", TicketType::Task);
    req.parent = Some(epic.ticket.front.id);
    let child = ledger.new_ticket(req).expect("child");
    let id = child.ticket.front.id;
    let epic_id = epic.ticket.front.id;
    let ev = child.events[0].to_string();
    let all = files(&ledger);
    assert!(
        all.contains(&"parser-rewrite/EPIC.md".to_owned()),
        "{all:?}"
    );
    assert!(
        all.contains(&"parser-rewrite/lex-the-input.md".to_owned()),
        "{all:?}"
    );
    assert!(all.contains(&format!(".events/{id}/{ev}.toml")), "{all:?}");
    assert!(
        all.iter()
            .any(|p| p.starts_with(&format!(".events/{epic_id}/")))
    );
    assert!(all.iter().all(|p| !p.starts_with("tickets/")), "{all:?}");
}

// frob:ticket 01M3ZX82Q2N145P3DWVVY4E868
#[test]
fn a_ticket_without_an_epic_lands_in_unfiled() {
    let (_dir, ledger) = fixture();
    ledger
        .new_ticket(NewTicket::new("Loose end", TicketType::Task))
        .expect("ticket");
    assert!(files(&ledger).contains(&"_unfiled/loose-end.md".to_owned()));
}

// frob:ticket 01M3ZX82Q2N145P3DWVVY4E868
#[test]
fn sub_epics_are_flattened_and_a_title_change_does_not_move_the_file() {
    let (_dir, ledger) = fixture();
    let top = ledger
        .new_ticket(NewTicket::new("Top", TicketType::Epic))
        .expect("top");
    let mut sub = NewTicket::new("Sub", TicketType::Epic);
    sub.parent = Some(top.ticket.front.id);
    let sub = ledger.new_ticket(sub).expect("sub");
    let mut leaf = NewTicket::new("Leaf", TicketType::Task);
    leaf.parent = Some(sub.ticket.front.id);
    let leaf = ledger.new_ticket(leaf).expect("leaf");
    let all = files(&ledger);
    assert!(all.contains(&"top/sub.md".to_owned()), "{all:?}");
    assert!(all.contains(&"top/leaf.md".to_owned()), "{all:?}");
    let patch = Patch {
        sets: vec![(
            "title".to_owned(),
            Some(toml::Value::String("Renamed".into())),
        )],
        ..Patch::default()
    };
    ledger.update(leaf.ticket.front.id, &patch).expect("update");
    let after = files(&ledger);
    assert!(after.contains(&"top/leaf.md".to_owned()), "{after:?}");
    assert!(!after.contains(&"top/renamed.md".to_owned()), "{after:?}");
    let events = ledger.events(leaf.ticket.front.id).expect("events");
    assert_eq!(events.len(), 2);
}

// frob:ticket 01M3ZX82Q2N145P3DWVVY4E868
#[test]
fn two_tickets_with_one_slug_do_not_overwrite_each_other() {
    let (_dir, ledger) = fixture();
    let a = ledger
        .new_ticket(NewTicket::new("Same", TicketType::Task))
        .expect("a");
    let b = ledger
        .new_ticket(NewTicket::new("Same", TicketType::Task))
        .expect("b");
    let all = files(&ledger);
    let md: Vec<_> = all.iter().filter(|p| p.starts_with("_unfiled/")).collect();
    assert_eq!(md.len(), 2, "{all:?}");
    assert_ne!(a.ticket.front.id, b.ticket.front.id);
}

/// Move the file of `id` to `to` in one ledger commit, as a reindex does.
fn move_card(ledger: &Ledger, from: &str, to: &str) {
    let repo = ledger.repo();
    let text = repo
        .read_blob_at(BRANCH, from)
        .expect("read")
        .expect("present");
    repo.commit_paths(
        BRANCH,
        &[
            (gob_git::RelPath::new(from).expect("from"), None),
            (gob_git::RelPath::new(to).expect("to"), Some(text)),
        ],
        "tickets(reindex): move",
        &gob_git::CommitOptions::default(),
    )
    .expect("move");
}

// frob:ticket 01M3ZX82TWWY2616S1Q5N48KNK
#[test]
fn a_moved_ticket_file_resolves_through_its_ulid_and_still_equals_the_fold() {
    let (_dir, ledger) = fixture();
    let made = ledger
        .new_ticket(NewTicket::new("Wander", TicketType::Task))
        .expect("new");
    let id = made.ticket.front.id;
    let other = ledger
        .new_ticket(NewTicket::new("Stay", TicketType::Task))
        .expect("other")
        .ticket
        .front
        .id;
    move_card(
        &ledger,
        "_unfiled/wander.md",
        "elsewhere/renamed-by-reindex.md",
    );
    let before = ledger.show(id).expect("show");
    assert_eq!(before.ticket.front.title, "Wander");
    let tip = ledger.repo().rev_parse(BRANCH).expect("tip").to_string();
    let events = ledger.read_events_at(&tip, id).expect("events");
    assert_eq!(
        frob_ledger::fold::fold(id, &events).expect("fold").ticket,
        before.ticket
    );
    let ids = ledger.ticket_ids_at(&tip).expect("ids");
    assert!(ids.contains(&id) && ids.contains(&other), "{ids:?}");
    assert!(
        ledger
            .ticket_exists_at(BRANCH, &id.to_string())
            .expect("exists")
    );
    assert!(
        !ledger
            .ticket_exists_at(BRANCH, &TicketId::mint().to_string())
            .expect("exists")
    );
    assert!(ledger.doctor(false).expect("doctor").is_clean());

    // A later write rewrites the file where it now is instead of recreating the old path.
    ledger
        .comment(id, frob_ledger::model::CommentSubtype::Note, "hi")
        .expect("comment");
    let all = files(&ledger);
    assert!(
        all.contains(&"elsewhere/renamed-by-reindex.md".to_owned()),
        "{all:?}"
    );
    assert!(!all.contains(&"_unfiled/wander.md".to_owned()), "{all:?}");
    assert!(ledger.doctor(false).expect("doctor").is_clean());
}

// frob:ticket 01M3ZX82TWWY2616S1Q5N48KNK
#[test]
fn the_doctor_flags_events_whose_ticket_file_is_gone() {
    let (_dir, ledger) = fixture();
    let id = ledger
        .new_ticket(NewTicket::new("Doomed", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let repo = ledger.repo();
    repo.commit_paths(
        BRANCH,
        &[(
            gob_git::RelPath::new("_unfiled/doomed.md").expect("p"),
            None,
        )],
        "drop the card",
        &gob_git::CommitOptions::default(),
    )
    .expect("drop");
    let report = ledger.doctor(false).expect("doctor");
    assert_eq!(report.issues.len(), 1, "{report:?}");
    assert_eq!(report.issues[0].code, "E-DOCTOR-ORPHAN-EVENTS");
    assert_eq!(report.issues[0].ticket, id);
}

// frob:ticket 01M3ZX82TWWY2616S1Q5N48KNK
#[test]
fn the_merge_driver_finds_a_branch_ticket_by_its_frontmatter_id_and_unions_events() {
    use frob_ledger::event::{CommentData, Event, EventBody};
    let (_dir, ledger) = fixture();
    let made = ledger
        .new_ticket(NewTicket::new("Shared", TicketType::Task))
        .expect("new");
    let real = made.ticket.front.id;
    let tip = ledger.repo().rev_parse(BRANCH).expect("tip").to_string();
    let disk = tempfile::tempdir().expect("disk");
    let events_dir = disk.path().join(format!(".events/{real}"));
    std::fs::create_dir_all(&events_dir).expect("mkdir");
    for e in ledger.read_events_at(&tip, real).expect("events") {
        std::fs::write(events_dir.join(e.file_name()), e.to_toml().expect("toml")).expect("w");
    }
    let theirs = Event::new(
        gob_time::Clock::now(&gob_time::SystemClock),
        "b",
        EventBody::Comment(CommentData {
            subtype: frob_ledger::model::CommentSubtype::Note,
            body: "from the other side".into(),
        }),
    );
    let out = disk.path().join("ours.md");
    std::fs::write(
        &out,
        format!("+++\nid = \"{real}\"\n<<<<<<< ours\ntitle = \"a\"\n=======\ntitle = \"b\"\n>>>>>>> theirs\n+++\n"),
    )
    .expect("seed");
    let report = frob_ledger::merge::resolve(disk.path(), "_unfiled/shared.md", &out, vec![theirs])
        .expect("resolve");
    assert_eq!(
        (report.ticket, report.events, report.from_extra),
        (real, 2, 1)
    );
    let text = std::fs::read_to_string(&out).expect("read");
    assert!(!text.contains("<<<<<<<"), "{text}");
    let mut left: Vec<_> = std::fs::read_dir(disk.path())
        .expect("ls")
        .map(|e| e.expect("entry").file_name())
        .collect();
    left.sort();
    assert_eq!(
        left,
        [".events", "ours.md"],
        "the atomic write leaves no temp file"
    );
    let doc = frob_ledger::doc::parse("m", &text).expect("parse");
    assert_eq!(doc.front.id, real);
    // A path in a ULID directory still names its ticket without reading any document.
    let (layout, got) =
        frob_ledger::merge::locate(&format!("tickets/{real}/ticket.md"), &[]).expect("locate");
    assert_eq!((layout, got), (Layout::Dir, real));
    assert!(frob_ledger::merge::locate("a/b.md", &["no id here"]).is_err());
}

// frob:ticket 01M4M85N13CXXPTEE7PYVCV0NS
#[test]
fn the_ledger_reports_the_current_branch_path_of_a_ticket() {
    let (_dir, ledger) = fixture();
    let epic = ledger
        .new_ticket(NewTicket::new("Parser Rewrite!", TicketType::Epic))
        .expect("epic");
    let mut req = NewTicket::new("Lex the input", TicketType::Task);
    req.parent = Some(epic.ticket.front.id);
    let child = ledger.new_ticket(req).expect("child").ticket.front.id;
    assert_eq!(
        ledger.ticket_path(child).expect("path").as_deref(),
        Some("parser-rewrite/lex-the-input.md")
    );
    assert_eq!(
        ledger
            .ticket_path(epic.ticket.front.id)
            .expect("path")
            .as_deref(),
        Some("parser-rewrite/EPIC.md")
    );
}

// frob:ticket 01M4M85N13CXXPTEE7PYVCV0NS
#[test]
fn a_mirrored_ticket_reports_its_issue_number_and_an_unmirrored_one_none() {
    let (_dir, ledger) = fixture();
    let mirrored = ledger
        .new_ticket(NewTicket::new("Mirrored", TicketType::Task))
        .expect("t")
        .ticket
        .front
        .id;
    let plain = ledger
        .new_ticket(NewTicket::new("Plain", TicketType::Task))
        .expect("t")
        .ticket
        .front
        .id;
    assert_eq!(ledger.mirror_issue(mirrored).expect("read"), None);
    ledger
        .repo()
        .commit_paths(
            &format!("refs/heads/{BRANCH}"),
            &[(
                gob_git::RelPath::new(frob_ledger::mirror_map::shard_path(mirrored)).expect("path"),
                Some(b"issue = 17\n".to_vec()),
            )],
            "mirror: bind issue",
            &gob_git::CommitOptions::default(),
        )
        .expect("commit shard");
    assert_eq!(ledger.mirror_issue(mirrored).expect("read"), Some(17));
    assert_eq!(ledger.mirror_issue(plain).expect("read"), None);
}

// frob:ticket 01M5HYRXMB54SZ7KN3W6EQFB65
// frob:tests crates/frob-ledger/src/branch.rs::init_branch
#[test]
fn an_orphan_branch_made_under_autocrlf_pins_ledger_text_to_lf_and_a_second_init_changes_nothing() {
    let dir = tempfile::tempdir().expect("tempdir");
    let repo = Repo::init(dir.path()).expect("init");
    let cfg = std::fs::read_to_string(repo.git_dir().join("config")).expect("config");
    std::fs::write(
        repo.git_dir().join("config"),
        format!("{cfg}[core]\n\tautocrlf = true\n[user]\n\tname = T\n\temail = t@example.com\n"),
    )
    .expect("config write");
    drop(repo);
    let repo = Repo::discover(dir.path()).expect("discover");
    let first = init_branch(&repo, BRANCH, 5).expect("first init");
    assert!(matches!(first, frob_ledger::branch::BranchInit::Created(_)));
    let tip = repo.rev_parse(BRANCH).expect("tip");
    let attrs = repo
        .read_blob_at(BRANCH, ".gitattributes")
        .expect("read")
        .expect("present");
    let text = String::from_utf8(attrs).expect("utf8");
    assert!(text.lines().any(|l| l == "*.md text eol=lf"), "{text}");
    assert!(text.lines().any(|l| l == "*.toml text eol=lf"), "{text}");
    assert!(text.contains("merge=frob-ledger"), "{text}");
    let second = init_branch(&repo, BRANCH, 5).expect("second init");
    assert!(matches!(second, frob_ledger::branch::BranchInit::Already(t) if t == tip));
    assert_eq!(repo.rev_parse(BRANCH).expect("tip again"), tip);
}

// frob:ticket 01M5J931Y2JCF9J0XFVRP71BER
// frob:tests crates/frob-ledger/src/layout.rs::missing_eol_pins
#[test]
fn missing_eol_pins_lists_only_unsettled_globs() {
    use frob_ledger::layout::missing_eol_pins;
    assert_eq!(missing_eol_pins("").len(), 2);
    assert!(missing_eol_pins("*.md text eol=lf\n*.toml -text eol=crlf\n").is_empty());
    assert_eq!(
        missing_eol_pins("*.md text eol=lf\n"),
        ["*.toml text eol=lf"]
    );
}

// frob:ticket 01M3ZX85X37W6QSQSJD1WYVKZG
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.reindex_plan
// frob:tests crates/frob-ledger/src/ops.rs::ReindexPlan.diff
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.reindex_commit
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.event_strings
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.tip
// frob:tests crates/frob-ledger/src/misfiled.rs::Ledger.misfiled_ticket_findings
// frob:tests crates/frob-ledger/src/replay.rs::Ledger.reindex_replay_findings
#[test]
fn reindex_plans_commits_and_settles_a_misfiled_ticket() {
    let (_dir, ledger) = fixture();
    assert!(ledger.tip().expect("tip").is_some());
    let made = ledger
        .new_ticket(NewTicket::new("Wander", TicketType::Task))
        .expect("new");
    let id = made.ticket.front.id;
    assert_eq!(
        Ledger::event_strings(&made.events),
        made.events
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
    assert!(ledger.misfiled_ticket_findings().expect("scan").is_empty());

    move_card(&ledger, "_unfiled/wander.md", "elsewhere/misfiled.md");
    let findings = ledger.misfiled_ticket_findings().expect("scan");
    assert_eq!(findings.len(), 1, "{findings:?}");

    let plan = ledger.reindex_plan().expect("plan");
    assert_eq!(plan.moves.len(), 1);
    let diff = plan.diff(10);
    assert!(
        diff.contains("move elsewhere/misfiled.md -> _unfiled/wander.md"),
        "{diff}"
    );
    let capped = plan.diff(0);
    assert!(capped.ends_with("more"), "{capped}");

    let before = ledger.tip().expect("tip");
    let oid = ledger
        .reindex_commit(Some(made.events[0]))
        .expect("commit")
        .expect("a commit");
    assert_ne!(Some(oid), before);
    assert_eq!(ledger.tip().expect("tip"), Some(oid));
    assert!(files(&ledger).contains(&"_unfiled/wander.md".to_owned()));
    assert!(
        ledger.reindex_replay_findings().expect("replay").is_empty(),
        "a faithful reindex commit replays clean"
    );
    assert!(ledger.misfiled_ticket_findings().expect("scan").is_empty());
    assert!(ledger.reindex_commit(None).expect("settled").is_none());
    assert_eq!(ledger.show(id).expect("show").ticket.front.title, "Wander");
}

// frob:ticket 01MAGHJP0293X049D36TJ8ACCK
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.reindex_plan
#[test]
fn a_current_tip_is_remembered_and_a_moved_tip_is_replanned() {
    let (_dir, ledger) = fixture();
    ledger
        .new_ticket(NewTicket::new("Wander", TicketType::Task))
        .expect("new");
    ledger.reindex_commit(None).expect("settle");
    let memo = ledger
        .repo()
        .common_dir()
        .join("frob")
        .join("reindex-current");
    if memo.exists() {
        std::fs::remove_file(&memo).expect("remove the memo");
    }
    let first = ledger.reindex_plan().expect("plan");
    assert!(first.changes.is_empty(), "{:?}", first.changes);
    assert!(memo.exists(), "a current plan leaves the memo");
    let second = ledger.reindex_plan().expect("memoised plan");
    assert_eq!(second, ReindexPlan::default());
    // A memo from another tip or version never hides drift: moving a card changes the tip.
    move_card(&ledger, "_unfiled/wander.md", "elsewhere/misfiled.md");
    assert_eq!(ledger.reindex_plan().expect("plan").moves.len(), 1);
    // A stale or garbled memo is ignored.
    std::fs::write(&memo, "garbage").expect("write memo");
    assert_eq!(ledger.reindex_plan().expect("plan").moves.len(), 1);
}

// frob:ticket 01M4P8M16T2T3Y311ER1Z77KSE
// frob:tests crates/frob-ledger/src/hand_written.rs::Ledger.hand_written_texts
#[test]
fn hand_written_texts_lists_ticket_bodies_but_not_generated_pages() {
    let (_dir, ledger) = fixture();
    let mut req = NewTicket::new("Body holder", TicketType::Task);
    req.body = "Hand written words.\n".into();
    ledger.new_ticket(req).expect("new");
    let texts = ledger.hand_written_texts().expect("texts");
    assert!(
        texts.iter().any(|(_, t)| t.contains("Hand written words.")),
        "{texts:?}"
    );
    assert!(texts.iter().all(|(p, _)| !p.starts_with("indexes/")));
}

// frob:tests crates/frob-ledger/src/replay.rs::reindex_trailer
#[test]
fn reindex_trailer_reads_the_last_trailer_value() {
    use frob_ledger::replay::reindex_trailer;
    assert_eq!(
        reindex_trailer("tickets(reindex): after X\n\nFrob-Reindex: 1.2.3\n"),
        Some("1.2.3")
    );
    assert_eq!(reindex_trailer("plain commit"), None);
}

/// Commit `bytes` as `_unfiled/stray.md` on the ticket branch, a file in a ticket position that is no ticket.
fn commit_stray_card(ledger: &Ledger, bytes: Vec<u8>) {
    ledger
        .repo()
        .commit_paths(
            BRANCH,
            &[(
                gob_git::RelPath::new("_unfiled/stray.md").expect("p"),
                Some(bytes),
            )],
            "stray card",
            &gob_git::CommitOptions::default(),
        )
        .expect("stray");
}

// frob:ticket 01M93KJFD7VSH94YRXAGQPNVZH
// frob:tests crates/frob-ledger/src/ledger.rs::skip_bad_file
#[test]
fn a_non_utf8_card_does_not_stop_the_list() {
    let (_dir, ledger) = fixture();
    ledger
        .new_ticket(NewTicket::new("Real one", TicketType::Task))
        .expect("ticket");
    commit_stray_card(&ledger, vec![0xff, 0xfe, 0x00]);
    let rows = ledger
        .list(&frob_ledger::index::ListFilter::default())
        .expect("list");
    assert_eq!(rows.len(), 1);
}

// frob:ticket 01M93KJFD7VSH94YRXAGQPNVZH
// frob:tests crates/frob-ledger/src/ledger.rs::Ledger.branch_scan_at
#[test]
fn a_non_utf8_card_does_not_hide_the_other_ticket_ids() {
    let (_dir, ledger) = fixture();
    let id = ledger
        .new_ticket(NewTicket::new("Real one", TicketType::Task))
        .expect("ticket")
        .ticket
        .front
        .id;
    commit_stray_card(&ledger, vec![0xff, 0xfe, 0x00]);
    assert_eq!(ledger.ticket_ids_at(BRANCH).expect("ids"), vec![id]);
}

// frob:ticket 01M93KVTTXBF18PF13KK3KJH81
// frob:tests crates/frob-ledger/src/slug.rs::is_reserved_device_name
#[test]
fn a_ticket_titled_index_is_listed() {
    let (_dir, ledger) = fixture();
    ledger
        .new_ticket(NewTicket::new("Index", TicketType::Task))
        .expect("ticket");
    let rows = ledger
        .list(&frob_ledger::index::ListFilter::default())
        .expect("list");
    assert_eq!(rows.len(), 1);
}

// frob:ticket 01M9QH9NG67GDG7N47D8X8ABV2
// frob:tests crates/frob-ledger/src/doctor.rs::doctor_visiting
// frob:tests crates/frob-ledger/src/ledger.rs::Ledger.read_tickets_many_at
#[test]
fn doctor_parses_each_ticket_card_once() {
    let (dir, ledger) = fixture();
    for title in ["One", "Two", "Three", "Four"] {
        ledger
            .new_ticket(NewTicket::new(title, TicketType::Task))
            .expect("ticket");
    }
    // A fresh handle has no cached scan, so its first doctor run does every parse itself.
    let cfg = LedgerConfig {
        ref_name: BRANCH.to_owned(),
        ..LedgerConfig::default()
    };
    let fresh = Ledger::open(
        Repo::discover(dir.path()).expect("discover"),
        cfg,
        std::sync::Arc::new(gob_time::SystemClock),
    )
    .with_layout(Layout::Branch);
    assert_eq!(fresh.ticket_parses(), 0);
    let report = fresh.doctor(false).expect("doctor");
    assert_eq!(report.tickets, 4);
    assert_eq!(
        fresh.ticket_parses(),
        4,
        "one parse per card, not one in the scan and another in the bulk read"
    );
}

// frob:ticket 01MA2P3JPFHZCPJAKQJZRKTPH7
// frob:tests crates/frob-ledger/src/doctor_open.rs::done_blocker_issues
// frob:tests crates/frob-ledger/src/doctor_open.rs::closable_epic_issues
#[test]
fn the_doctor_flags_a_done_blocker_and_an_epic_whose_children_are_all_done() {
    use frob_ledger::model::{Category, LinkKind, Outcome};
    let (_dir, ledger) = fixture();
    let new = |t: &str, ty: TicketType, parent: Option<TicketId>| {
        let mut req = NewTicket::new(t, ty);
        req.parent = parent;
        ledger.new_ticket(req).expect("new").ticket.front.id
    };
    let epic = new("An epic", TicketType::Epic, None);
    let gate = new("Blocker", TicketType::Task, Some(epic));
    let waiting = new("Blocked", TicketType::Task, Some(epic));
    ledger
        .link(waiting, LinkKind::BlockedBy, gate)
        .expect("link");
    assert!(ledger.doctor(false).expect("doctor").is_clean());
    ledger
        .transition(gate, Category::Done, Some(Outcome::Done), None)
        .expect("done");
    let report = ledger.doctor(false).expect("doctor");
    let codes: Vec<(&str, TicketId)> = report
        .issues
        .iter()
        .map(|i| (i.code.as_str(), i.ticket))
        .collect();
    assert_eq!(codes, [("E-DOCTOR-DONE-BLOCKER", waiting)], "{report:?}");
    ledger
        .transition(waiting, Category::Done, Some(Outcome::Done), None)
        .expect("done");
    let report = ledger.doctor(false).expect("doctor");
    let codes: Vec<(&str, TicketId)> = report
        .issues
        .iter()
        .map(|i| (i.code.as_str(), i.ticket))
        .collect();
    assert_eq!(codes, [("E-DOCTOR-EPIC-CLOSABLE", epic)], "{report:?}");
}
