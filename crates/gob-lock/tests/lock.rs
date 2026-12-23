//! Round trip, atomic save, missing file and diff behavior of `gob-lock`.

use gob_lock::{
    Current, CurrentFlow, CurrentSymbol, EntryKind, Facet, FacetSet, FlowEnd, FlowEntry, LockEntry,
    LockError, LockFile, LockTarget, PlanError, PlanOptions, ReviewEntry, ReviewVerdict, diff,
    file_name, plan,
};

fn entry(sig: &str) -> LockEntry {
    LockEntry::new(sig, "b", "d", "Me <me@example.com>", "2026-10-02T00:00:00Z")
}

#[test]
fn file_name_is_product_dot_lock() {
    assert_eq!(file_name("frob"), "frob.lock");
    assert_eq!(file_name("grimble"), "grimble.lock");
}

#[test]
fn save_load_round_trips_and_is_sorted_and_stable() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frob.lock");
    let mut lock = LockFile::default();
    lock.entries.insert("z.rs::z".to_owned(), entry("1"));
    let mut a = entry("2");
    a.reason = Some("reviewed the contract".to_owned());
    a.targets.push(LockTarget {
        target: "docs/a.md#intro".to_owned(),
        digest: "ff".to_owned(),
    });
    lock.entries.insert("a.rs::a".to_owned(), a);
    lock.save(&path).unwrap();
    let first = std::fs::read_to_string(&path).unwrap();
    assert!(first.find("a.rs::a").unwrap() < first.find("z.rs::z").unwrap());
    assert!(first.ends_with('\n'));
    let back = LockFile::load(&path).unwrap();
    assert_eq!(back, lock);
    back.save(&path).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), first);
    assert!(!dir.path().join("frob.lock.tmp").exists());
}

#[test]
fn missing_file_is_empty_and_garbage_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frob.lock");
    assert!(LockFile::load(&path).unwrap().entries.is_empty());
    std::fs::write(&path, "not = [toml").unwrap();
    assert!(LockFile::load(&path).is_err());
    std::fs::write(&path, "version = 99\n").unwrap();
    assert!(LockFile::load(&path).is_err());
}

#[test]
fn diff_reports_added_removed_and_changed_facets() {
    let mut old = LockFile::default();
    old.entries.insert("a".to_owned(), entry("1"));
    old.entries.insert("gone".to_owned(), entry("1"));
    let mut new = old.clone();
    new.entries.remove("gone");
    new.entries.insert("new".to_owned(), entry("1"));
    new.entries.get_mut("a").unwrap().sig = "2".to_owned();
    let d = diff(&old, &new);
    assert_eq!(d.added, ["new"]);
    assert_eq!(d.removed, ["gone"]);
    assert_eq!(d.changed, [("a".to_owned(), vec![Facet::Sig])]);
    assert!(diff(&new, &new).is_empty());
}

const V1: &str = r#"version = 1

[entries."a.rs::a"]
sig = "11"
body = "22"
doc = "33"
acked_by = "Me"
acked_at = "2026-10-01T00:00:00Z"
reason = "old"

[[entries."a.rs::a".targets]]
ref = "docs/a.md#intro"
digest = "44"
"#;

// frob:tests crates/gob-lock/src/file.rs::LockFile
#[test]
fn version_one_file_loads_and_every_entry_needs_reattest() {
    let lock = LockFile::from_toml(V1).unwrap();
    assert_eq!((lock.version, lock.digest_scheme), (1, 1));
    assert_eq!(lock.entries["a.rs::a"].targets.len(), 1);
    assert!(lock.is_stale());
    let r = lock.reattest();
    assert_eq!(r.len(), 1);
    assert_eq!(
        (r[0].key.as_str(), r[0].kind),
        ("a.rs::a", EntryKind::Symbol)
    );
    assert!(r[0].why().contains("file version 1"), "{}", r[0].why());
    assert!(r[0].why().contains("digest scheme 1"), "{}", r[0].why());
    assert!(
        lock.to_toml().is_err(),
        "an unmigrated lock is never rewritten as is"
    );
}

// frob:tests crates/gob-lock/src/file.rs::LockFile
#[test]
fn scheme_one_file_under_version_two_is_all_reattest() {
    let mut lock = LockFile::default();
    lock.entries.insert("a".to_owned(), entry("1"));
    lock.flows.insert("f".to_owned(), flow());
    lock.digest_scheme = 1;
    let back = LockFile::from_toml(&lock.to_toml().unwrap()).unwrap();
    assert_eq!(back.digest_scheme, 1);
    let keys: Vec<_> = back
        .reattest()
        .into_iter()
        .map(|r| (r.key, r.kind))
        .collect();
    assert_eq!(
        keys,
        [
            ("a".to_owned(), EntryKind::Symbol),
            ("f".to_owned(), EntryKind::Flow)
        ]
    );
    assert!(LockFile::default().reattest().is_empty());
}

fn flow() -> FlowEntry {
    FlowEntry {
        producer: FlowEnd {
            identity: "web/api.ts::get".to_owned(),
            contract: "aa".to_owned(),
            shape_contract: Some("sh".to_owned()),
        },
        consumer: FlowEnd {
            identity: "src/client.rs::call".to_owned(),
            contract: "aa".to_owned(),
            shape_contract: Some("sh".to_owned()),
        },
        acked_by: "Me".to_owned(),
        acked_at: "2026-10-02T00:00:00Z".to_owned(),
        reason: Some("contracts agree".to_owned()),
    }
}

// frob:tests crates/gob-lock/src/file.rs::FlowEntry
#[test]
fn flow_and_five_facet_symbol_entries_round_trip_in_stable_text() {
    let mut lock = LockFile::default();
    lock.flows.insert("orders.get".to_owned(), flow());
    let mut e = entry("1");
    e.attr = "at".to_owned();
    e.contract = "ct".to_owned();
    e.identity = Some("stable:1".to_owned());
    lock.entries.insert("a.rs::a".to_owned(), e);
    let text = lock.to_toml().unwrap();
    assert!(
        text.starts_with("version = 2\ndigest_scheme = 2\n"),
        "{text}"
    );
    assert!(text.contains("[[symbol]]") && text.contains("[[flow]]"));
    assert!(text.contains("identity = \"stable:1\""));
    let back = LockFile::from_toml(&text).unwrap();
    assert_eq!(back, lock);
    assert_eq!(back.to_toml().unwrap(), text);
    assert!(back.reattest().is_empty());
    let mut changed = back.clone();
    changed
        .flows
        .get_mut("orders.get")
        .unwrap()
        .consumer
        .contract = "bb".to_owned();
    changed.entries.get_mut("a.rs::a").unwrap().attr = "zz".to_owned();
    let d = diff(&back, &changed);
    assert_eq!(d.flows_changed, ["orders.get"]);
    assert_eq!(d.changed, [("a.rs::a".to_owned(), vec![Facet::Attr])]);
}

#[test]
fn empty_lock_is_just_the_header() {
    let text = LockFile::default().to_toml().unwrap();
    assert_eq!(text, "version = 2\ndigest_scheme = 2\n");
}

fn facets(tag: &str) -> FacetSet {
    FacetSet {
        sig: format!("s{tag}"),
        body: format!("b{tag}"),
        doc: format!("d{tag}"),
        attr: format!("a{tag}"),
        contract: format!("c{tag}"),
    }
}

fn current(items: &[(&str, &str)]) -> Current {
    let mut c = Current::default();
    for (k, tag) in items {
        c.symbols.insert(
            (*k).to_owned(),
            CurrentSymbol {
                identity: None,
                facets: facets(tag),
                targets: Vec::new(),
            },
        );
    }
    c
}

fn opts(all: bool, reason: Option<&str>) -> PlanOptions {
    PlanOptions {
        actor: "Me".to_owned(),
        at: "2026-10-02T00:00:00Z".to_owned(),
        reason: reason.map(str::to_owned),
        all,
        ..PlanOptions::default()
    }
}

// frob:tests crates/gob-lock/src/plan.rs::plan
#[test]
fn plan_records_changes_skips_unchanged_and_rejects_empty() {
    let cur = current(&[("a", "1"), ("b", "1")]);
    let p = plan(
        &LockFile::default(),
        &cur,
        &["a".to_owned()],
        &opts(false, None),
    )
    .unwrap();
    assert_eq!(p.acked, ["a"]);
    assert_eq!(p.lock.entries["a"].attr, "a1");
    let again = plan(&p.lock, &cur, &["a".to_owned()], &opts(false, None)).unwrap();
    assert!(again.acked.is_empty());
    let moved = current(&[("a", "2"), ("b", "1")]);
    let all = plan(&p.lock, &moved, &[], &opts(true, None)).unwrap();
    assert_eq!(all.acked, ["a"], "--all re-acks only tracked entries");
    assert!(matches!(
        plan(&LockFile::default(), &cur, &[], &opts(false, None)),
        Err(PlanError::NothingToAck)
    ));
}

// frob:ticket 01MA5DE7VZ6XPRTG5Q2SYJ016Y
// frob:tests crates/gob-lock/src/plan.rs::plan
#[test]
fn a_review_upgrades_a_self_ack_and_a_self_ack_never_downgrades_a_review() {
    let cur = current(&[("a", "1")]);
    let keys = ["a".to_owned()];
    let selfack = plan(&LockFile::default(), &cur, &keys, &opts(false, None)).unwrap();
    assert_eq!(selfack.lock.entries["a"].reviewer, None);
    let reviewed_opts = PlanOptions {
        reviewer: Some("agent:rev".to_owned()),
        reviewed: Some("dig".to_owned()),
        ..opts(false, None)
    };
    let up = plan(&selfack.lock, &cur, &keys, &reviewed_opts).unwrap();
    assert_eq!(up.acked, ["a"], "same digests, but now reviewed");
    let row = &up.lock.entries["a"];
    assert_eq!(row.reviewer.as_deref(), Some("agent:rev"));
    assert_eq!(row.reviewed.as_deref(), Some("dig"));
    let again = plan(&up.lock, &cur, &keys, &opts(false, None)).unwrap();
    assert!(again.acked.is_empty(), "a self-ack leaves the review alone");
    let text = up.lock.to_toml().unwrap();
    assert_eq!(LockFile::from_toml(&text).unwrap(), up.lock);
    assert!(text.contains("reviewer = \"agent:rev\""), "{text}");
    assert!(!selfack.lock.to_toml().unwrap().contains("reviewer"));
}

// frob:tests crates/gob-lock/src/plan.rs::plan
#[test]
fn plan_refuses_to_migrate_without_all_and_reason_then_reattests_and_drops() {
    let mut old = LockFile::from_toml(V1).unwrap();
    old.entries.insert("gone".to_owned(), entry("9"));
    let cur = current(&[("a.rs::a", "1")]);
    for o in [opts(false, Some("r")), opts(true, None)] {
        let e = plan(&old, &cur, &["a.rs::a".to_owned()], &o).unwrap_err();
        assert!(
            matches!(e, PlanError::MigrationRequired { entries: 2, .. }),
            "{e}"
        );
    }
    let p = plan(&old, &cur, &[], &opts(true, Some("scheme 2"))).unwrap();
    assert_eq!(p.acked, ["a.rs::a"]);
    assert_eq!(p.dropped, ["gone"]);
    assert_eq!(p.reattested.len(), 1);
    assert_eq!((p.lock.version, p.lock.digest_scheme), (2, 2));
    assert!(p.lock.reattest().is_empty());
    assert!(!p.lock.entries.contains_key("gone"));
}

// frob:tests crates/gob-lock/src/plan.rs::plan
#[test]
fn plan_acks_flows_by_key() {
    let mut cur = Current::default();
    let f = flow();
    cur.flows.insert(
        "orders.get".to_owned(),
        CurrentFlow {
            producer: f.producer.clone(),
            consumer: f.consumer.clone(),
        },
    );
    let p = plan(
        &LockFile::default(),
        &cur,
        &["orders.get".to_owned()],
        &opts(false, Some("x")),
    )
    .unwrap();
    assert_eq!(p.acked, ["orders.get"]);
    assert_eq!(p.lock.flows["orders.get"].producer, f.producer);
    let again = plan(
        &p.lock,
        &cur,
        &["orders.get".to_owned()],
        &opts(false, None),
    )
    .unwrap();
    assert!(again.acked.is_empty());
}

// frob:ticket 01M3Z714820D1SK6X44T9R1B70
// frob:tests crates/gob-lock/src/file.rs::LockFile
#[test]
fn rename_rekeys_entry_and_flow_ends_and_records_the_chain() {
    let mut lock = LockFile::default();
    lock.entries.insert("a.rs::old".to_owned(), entry("1"));
    lock.flows.insert("flow/x".to_owned(), flow());
    let old = lock.flows["flow/x"].producer.identity.clone();
    lock.entries.insert(old.clone(), entry("p"));
    assert!(lock.rename(&old, "b.rs::new"));
    assert!(!lock.entries.contains_key(&old));
    assert_eq!(lock.entries["b.rs::new"].sig, "p");
    assert_eq!(lock.flows["flow/x"].producer.identity, "b.rs::new");
    assert_eq!(lock.renamed[&old], "b.rs::new");
    assert!(!lock.rename("missing", "z"));
    assert!(
        !lock.rename("a.rs::old", "b.rs::new"),
        "target already keyed"
    );
    let text = lock.to_toml().unwrap();
    assert_eq!(LockFile::from_toml(&text).unwrap(), lock);
}

// frob:ticket 01M3ZPNT7KCE66E6SAKV4E149M
// frob:tests crates/gob-lock/src/file.rs::LockFile
#[test]
fn rename_log_and_absent_shape_contract_round_trip() {
    let mut lock = LockFile::default();
    let mut f = flow();
    f.producer.shape_contract = None;
    lock.flows.insert("orders.get".to_owned(), f);
    lock.log_rename(
        "a.rs::old",
        "a.rs::new",
        "Me <m@x>",
        "2026-10-02T00:00:00Z",
        "moved",
    );
    let text = lock.to_toml().unwrap();
    assert!(
        text.contains("[[ack_log]]") && text.contains("kind = \"rename\""),
        "{text}"
    );
    assert_eq!(text.matches("shape_contract").count(), 1, "{text}");
    let back = LockFile::from_toml(&text).unwrap();
    assert_eq!(back, lock);
    assert_eq!(back.ack_log[0].target.as_deref(), Some("a.rs::new"));
}

// frob:ticket 01M4GK4M8KKRE7X7JCP6YJ5K96
#[test]
fn a_v1_frob_lock_is_named_as_such_with_the_remedy() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frob.lock");
    for text in [
        "{\"entries\": {}}\n",
        "[pins]\nkey = \"x\"\n",
        "version = 0\n",
    ] {
        std::fs::write(&path, text).unwrap();
        let err = LockFile::load(&path).unwrap_err();
        assert!(matches!(err, LockError::LegacyV1 { .. }), "{text}: {err}");
        let msg = err.to_string();
        assert!(
            msg.contains(&gob_path::Shown::with_home(&path, None).to_string()),
            "{msg}"
        );
        assert!(msg.contains("v1"), "{msg}");
        assert!(msg.contains("delete it and run `frob ack"), "{msg}");
    }
    std::fs::write(&path, "not = [toml").unwrap();
    assert!(
        matches!(LockFile::load(&path), Err(LockError::Parse { .. })),
        "plain garbage stays a parse error"
    );
}

// frob:ticket 01M4M52WDAB9VH3PJ2VDF2JFRY
// frob:tests crates/gob-lock/src/file.rs::DIGEST_SCHEME
#[test]
fn gob_lock_does_not_depend_on_gob_ir() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("gob-lock manifest");
    let table: toml::Table = manifest.parse().expect("manifest parses");
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        let deps = table.get(section).and_then(toml::Value::as_table);
        assert!(
            deps.is_none_or(|d| !d.contains_key("gob-ir")),
            "gob-lock [{section}] must not name gob-ir: the lock only needs the scheme number, which gob-caps owns"
        );
    }
    assert_eq!(gob_lock::DIGEST_SCHEME, gob_caps::DIGEST_SCHEME);
}

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4
// frob:tests crates/gob-lock/src/file.rs::ReviewEntry
#[test]
fn review_entries_round_trip_sorted_with_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("crunk.lock");
    let mut lock = LockFile::default();
    for subject in ["screen/z/default", "screen/a/default"] {
        let mut inputs = std::collections::BTreeMap::new();
        inputs.insert("token:--color-bg".to_owned(), "abc".to_owned());
        inputs.insert("source:src/a.tsx".to_owned(), "def".to_owned());
        lock.reviews.insert(
            subject.to_owned(),
            ReviewEntry {
                digest: "d1".to_owned(),
                verdict: ReviewVerdict::Approved,
                reviewer: "Me <me@example.com>".to_owned(),
                at: "2026-10-13T00:00:00Z".to_owned(),
                note: Some("looks right".to_owned()),
                render: None,
                non_interactive: subject.ends_with("z/default"),
                inputs,
            },
        );
    }
    lock.save(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.find("screen/a/default").unwrap() < text.find("screen/z/default").unwrap());
    assert_eq!(text.matches("non_interactive").count(), 1);
    let back = LockFile::load(&path).unwrap();
    assert_eq!(back, lock);
    lock.save(&path).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
}

// frob:tests crates/gob-lock/src/file.rs::LockEntry.target_digest
#[test]
fn target_digest_finds_a_bound_section() {
    let mut e = entry("s");
    assert_eq!(e.target_digest("docs/a.md#x"), None);
    e.targets.push(LockTarget {
        target: "docs/a.md#x".to_owned(),
        digest: "abc".to_owned(),
    });
    assert_eq!(e.target_digest("docs/a.md#x"), Some("abc"));
    assert_eq!(e.target_digest("docs/a.md#y"), None);
}

// frob:tests crates/gob-lock/src/diff.rs::Facet.name
#[test]
fn facet_names_are_lowercase_words() {
    use gob_lock::Facet;
    assert_eq!(Facet::Sig.name(), "sig");
    assert_eq!(Facet::Body.name(), "body");
    assert_eq!(Facet::Doc.name(), "doc");
}

#[test]
fn an_oversized_frob_lock_is_refused_unread() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frob.lock");
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(gob_fs::MAX_CONFIG_BYTES + 1).unwrap();
    let err = LockFile::load(&path).unwrap_err();
    assert!(matches!(err, LockError::Io { .. }), "{err}");
}

#[test]
fn a_directory_named_frob_lock_is_an_io_error_not_an_empty_lock() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frob.lock");
    std::fs::create_dir(&path).unwrap();
    let err = LockFile::load(&path).unwrap_err();
    assert!(matches!(err, LockError::Io { .. }), "{err}");
}

fn approval_row(subject: &str, by: &str, at: &str) -> gob_lock::ApprovalEntry {
    gob_lock::ApprovalEntry {
        subject: subject.to_owned(),
        class: "link".to_owned(),
        fingerprint: "b3:f1".to_owned(),
        claim: "b3:c1".to_owned(),
        reviewed: None,
        decision: gob_lock::ApprovalVerdict::Approved,
        tier: gob_lock::Tier::Review,
        authors: vec!["human:h@x".to_owned()],
        approved_by: by.to_owned(),
        model: Some("m1".to_owned()),
        session: None,
        assurance: gob_lock::Assurance::Process,
        verdict: None,
        attempts: 1,
        at: at.to_owned(),
        sig: None,
        self_override: None,
        adoption: None,
    }
}

// frob:ticket 01M9XEZ8TM4X1Z6YS5S2M48WSH
// frob:tests crates/gob-lock/src/file.rs::LockFile.to_toml
#[test]
fn approval_rows_round_trip_byte_stable_and_sort_on_write() {
    let mut lock = LockFile::default();
    lock.approvals
        .push(approval_row("z", "reviewer:b", "2026-12-15T10:00:00Z"));
    lock.approvals
        .push(approval_row("a", "reviewer:a", "2026-12-15T09:00:00Z"));
    let text = lock.to_toml().unwrap();
    assert!(text.find("subject = \"a\"").unwrap() < text.find("subject = \"z\"").unwrap());
    let back = LockFile::from_toml(&text).unwrap();
    assert_eq!(back.approvals[0].subject, "a");
    assert_eq!(back.to_toml().unwrap(), text);
}

// frob:ticket 01M9XEZ8TM4X1Z6YS5S2M48WSH
// frob:tests crates/gob-lock/src/file.rs::LockFile.to_toml
#[test]
fn a_lock_with_no_approvals_writes_no_approval_table_and_clearing_them_keeps_the_rest() {
    let mut lock = LockFile::default();
    lock.entries.insert("a.rs::f".to_owned(), entry("1"));
    let without = lock.to_toml().unwrap();
    assert!(!without.contains("approval"));
    lock.approvals
        .push(approval_row("s", "reviewer:a", "2026-12-15T09:00:00Z"));
    let mut cleared = LockFile::from_toml(&lock.to_toml().unwrap()).unwrap();
    cleared.approvals.clear();
    assert_eq!(cleared.to_toml().unwrap(), without);
    assert_eq!(cleared.entries, lock.entries);
}

// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
#[test]
fn a_second_review_round_trips_and_is_absent_when_unset() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frob.lock");
    let mut lock = LockFile::default();
    let mut e = entry("1");
    e.reviewer = Some("agent:rev-a".to_owned());
    e.reviewed = Some("s".to_owned());
    e.verdict = Some("v1".to_owned());
    e.second_review = Some(gob_lock::SecondReview {
        reviewer: "agent:rev-b".to_owned(),
        reviewed: "s".to_owned(),
        verdict: "v2".to_owned(),
    });
    lock.entries.insert("a.rs::a".to_owned(), e.clone());
    lock.entries.insert("b.rs::b".to_owned(), entry("2"));
    lock.save(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches("second_review").count(), 1, "{text}");
    let back = LockFile::load(&path).unwrap();
    assert_eq!(back.entries["a.rs::a"], e);
    assert!(back.entries["b.rs::b"].second_review.is_none());
}

// frob:tests crates/gob-lock/src/file.rs::LockEntry
#[test]
fn ticket_and_revocation_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frob.lock");
    let mut lock = LockFile::default();
    let mut e = entry("1");
    e.ticket = Some("01MA2Z3E50NFKXH6Y9Q6P66K5V".to_owned());
    e.revoked = Some(gob_lock::Revocation {
        by: "Me <me@example.com>".to_owned(),
        at: "2026-12-23T00:00:00Z".to_owned(),
        reason: "misread".to_owned(),
        tier: "review".to_owned(),
    });
    lock.entries.insert("a.rs::a".to_owned(), e);
    lock.save(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("ticket = ") && text.contains("[symbol.revoked]"),
        "{text}"
    );
    assert_eq!(LockFile::load(&path).unwrap(), lock);
}
