//! The baseline store, adopt/prune, BASE001/BASE002 and the ratchet migration (~7FDF275).

// frob:ticket 01M5XMJH35MV9Z2PFF27FDF275

use std::collections::BTreeSet;

use gob_rules::rules::Catalog;
use gob_rules::rules::base001::Base001;
use gob_rules::rules::base002::Base002;
use gob_rules::{
    BASELINE_FILE, Baseline, BaselineError, BaselineHost, BoundRule, Finding, Hosted, Measured,
    PruneInput, RuleDecl, RuleId, RuleSet, Severity, TicketLife, bind_kind, dead_tables, growth,
    migrate_ratchet_lock, run_repo,
};

fn rid(s: &str) -> RuleId {
    s.parse().unwrap()
}

fn finding(rule: &str, anchor: &str, sev: Severity) -> Finding {
    Finding::new(rid(rule), sev, None, "msg", anchor)
}

fn adopted(rule: &str, anchors: &[&str], ticket: &str) -> Baseline {
    let fs: Vec<Finding> = anchors
        .iter()
        .map(|a| finding(rule, a, Severity::Error))
        .collect();
    let mut b = Baseline::default();
    b.adopt("frob", &rid(rule), "adopting the rule", ticket, &fs)
        .unwrap();
    b
}

#[test]
fn adopt_writes_sorted_toml_keyed_by_fingerprint_and_round_trips() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let b = adopted("PM009", &["b", "a", "c"], "~61BXXNJ");
    let text = b.render();
    assert!(text.contains("\nversion = 2\n\n[frob.PM009]\nreason = "));
    assert!(text.contains("  msg\""), "subject text follows the key");
    let keys = &b.rules["PM009"].findings;
    assert_eq!(keys.len(), 3);
    assert!(keys.windows(2).all(|w| w[0] < w[1]), "sorted and unique");
    assert!(keys.contains(&finding("PM009", "a", Severity::Error).fingerprint.to_hex()));
    assert_eq!(Baseline::parse(&text).unwrap(), b);
    assert_eq!(Baseline::parse(&text).unwrap().render(), text);
}

#[test]
fn adopt_refuses_an_existing_table_and_an_empty_pool() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let mut b = adopted("PM009", &["a"], "~T1");
    let f = [finding("PM009", "z", Severity::Error)];
    assert_eq!(
        b.adopt("frob", &rid("PM009"), "r", "~T1", &f),
        Err(BaselineError::AlreadyAdopted("PM009".into()))
    );
    let unresolved = [finding("PM010", "z", Severity::Unresolved)];
    assert!(matches!(
        b.adopt("frob", &rid("PM010"), "r", "~T1", &unresolved),
        Err(BaselineError::NothingToAdopt(_))
    ));
    assert!(matches!(
        b.adopt("frob", &rid("PM010"), " ", "~T1", &f),
        Err(BaselineError::Missing {
            field: "reason",
            ..
        })
    ));
}

#[test]
fn a_conflicted_or_malformed_file_is_a_hard_error() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let text = adopted("PM009", &["a"], "~T1").render();
    let conflicted = text.replace("version = 2\n", "version = 2\n<<<<<<< HEAD\n");
    assert!(matches!(
        Baseline::parse(&conflicted),
        Err(BaselineError::Conflict { line: 3 })
    ));
    assert!(matches!(
        Baseline::parse("version = 1\n"),
        Err(BaselineError::Version(1))
    ));
    assert!(matches!(
        Baseline::parse(
            "version = 2\n[frob.PM009]\nreason = \"r\"\nticket = \"\"\nfindings = []\n"
        ),
        Err(BaselineError::Missing {
            field: "ticket",
            ..
        })
    ));
    assert!(matches!(
        Baseline::parse(
            "version = 2\n[frob.PM009]\nreason = \"r\"\nticket = \"t\"\nfindings = [\"xyz\"]\n"
        ),
        Err(BaselineError::BadKey { .. })
    ));
}

#[test]
fn covers_mutes_only_decided_errors_of_a_listed_fingerprint() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let b = adopted("PM009", &["a"], "~T1");
    let hit = finding("PM009", "a", Severity::Error);
    let new = finding("PM009", "other", Severity::Error);
    let unresolved = finding("PM009", "a", Severity::Unresolved);
    let (live, muted) = b.partition(vec![hit, new.clone(), unresolved.clone()]);
    assert_eq!(muted.len(), 1);
    assert_eq!(live, vec![new, unresolved]);
    assert_eq!(b.remaining()["PM009"], 1);
}

#[test]
fn prune_removes_gone_keys_deletes_empty_tables_and_never_adds() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let mut b = adopted("PM009", &["a", "b"], "~T1");
    let keep = finding("PM009", "a", Severity::Error).fingerprint.to_hex();
    let mut input = PruneInput {
        live: BTreeSet::from([keep.clone(), "f".repeat(64)]),
        subjects: std::collections::BTreeMap::new(),
        evaluated: BTreeSet::from(["PM009".to_owned()]),
        full_run: true,
    };
    let before = b.clone();
    let r = b.prune("frob", &input);
    assert_eq!(r.removed.len(), 1);
    assert_eq!(b.rules["PM009"].findings, vec![keep]);
    assert!(b.key_count() <= before.key_count(), "prune never adds");
    input.live.clear();
    let r = b.prune("frob", &input);
    assert_eq!(r.tables_deleted, vec!["PM009".to_owned()]);
    assert!(b.rules.is_empty());
}

#[test]
fn prune_skips_scoped_runs_unevaluated_rules_and_unresolved_sites() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let mut b = adopted("PM009", &["a"], "~T1");
    let scoped = PruneInput {
        full_run: false,
        evaluated: BTreeSet::from(["PM009".to_owned()]),
        ..PruneInput::default()
    };
    assert!(b.prune("frob", &scoped).removed.is_empty());
    let skipped = PruneInput {
        full_run: true,
        ..PruneInput::default()
    };
    assert!(b.prune("frob", &skipped).removed.is_empty());
    let unresolved_live = PruneInput {
        full_run: true,
        evaluated: BTreeSet::from(["PM009".to_owned()]),
        live: BTreeSet::from([finding("PM009", "a", Severity::Unresolved)
            .fingerprint
            .to_hex()]),
        ..PruneInput::default()
    };
    assert!(b.prune("frob", &unresolved_live).removed.is_empty());
    assert_eq!(b.key_count(), 1);
}

#[test]
fn intersect_base_drops_keys_the_base_already_pruned() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let base = adopted("PM009", &["a"], "~T1");
    let mut head = adopted("PM009", &["a", "b"], "~T1");
    head.intersect_base(&base);
    assert_eq!(head, base);
}

#[test]
fn growth_flags_added_keys_and_ticket_changes_but_not_removals_or_new_tables() {
    // frob:tests crates/gob-rules/src/baseline.rs::growth
    let base = adopted("PM009", &["a", "b"], "~T1");
    assert!(growth(&base, &adopted("PM009", &["a"], "~T1")).is_empty());
    let mut with_new_table = base.clone();
    with_new_table
        .rules
        .extend(adopted("PM010", &["x"], "~T2").rules);
    assert!(growth(&base, &with_new_table).is_empty());
    let g = growth(&base, &adopted("PM009", &["a", "b", "c"], "~T1"));
    assert_eq!((g.len(), g[0].added.len()), (1, 1));
    let g = growth(&base, &adopted("PM009", &["a", "b"], "~T9"));
    assert_eq!(g[0].ticket_changed, Some(("~T1".into(), "~T9".into())));
}

#[test]
fn dead_tables_lists_every_non_live_ticket() {
    // frob:tests crates/gob-rules/src/baseline.rs::dead_tables
    let mut b = adopted("PM009", &["a"], "~DEAD");
    b.rules.extend(adopted("PM010", &["a"], "~LIVE").rules);
    b.rules.extend(adopted("PM011", &["a"], "~??").rules);
    let out = dead_tables(&b, |t| match t {
        "~LIVE" => TicketLife::Live,
        "~DEAD" => TicketLife::Dead,
        _ => TicketLife::Unknown,
    });
    let got: Vec<_> = out.iter().map(|(r, _, l)| (r.as_str(), *l)).collect();
    assert_eq!(
        got,
        [("PM009", TicketLife::Dead), ("PM011", TicketLife::Unknown)]
    );
}

#[test]
fn the_ratchet_lock_migrates_once_keeping_its_keys() {
    // frob:tests crates/gob-rules/src/baseline.rs::migrate_ratchet_lock
    let k = "a".repeat(64);
    let lock = format!(r#"{{"pools": {{"PM009": ["{k}"], "PM010": []}}}}"#);
    let b = migrate_ratchet_lock(&lock, None, "migrated from the ratchet lock", "~T1").unwrap();
    assert_eq!(b.rules.len(), 1);
    assert_eq!(b.rules["PM009"].findings, vec![k]);
    assert_eq!(
        migrate_ratchet_lock(&lock, Some(&b), "r", "~T1"),
        Err(BaselineError::AlreadyMigrated)
    );
    assert!(matches!(
        migrate_ratchet_lock("[1]", None, "r", "~T1"),
        Err(BaselineError::BadLock(_))
    ));
}

struct Host {
    head: Option<Baseline>,
    base: Option<Baseline>,
    dead: &'static str,
}

impl BaselineHost for Host {
    fn baseline_head(&self) -> Option<&Baseline> {
        self.head.as_ref()
    }
    fn baseline_base(&self) -> Option<&Baseline> {
        self.base.as_ref()
    }
    fn ticket_life(&self, ticket: &str) -> TicketLife {
        if ticket == self.dead {
            TicketLife::Dead
        } else {
            TicketLife::Live
        }
    }
    // frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
    fn ticket_closed(&self, ticket: &str) -> Option<bool> {
        match ticket {
            "~UNKNOWN" => None,
            t => Some(t == self.dead || t.starts_with("~CLOSED")),
        }
    }
}

impl gob_rules::RefactorHost for Host {
    fn hand_moves(&self) -> &[gob_rules::HandMove] {
        &[]
    }
}

#[test]
fn base001_fails_key_growth_versus_the_base_tip() {
    // frob:tests crates/gob-rules/src/rules/base001.rs::Base001
    let host = Host {
        head: Some(adopted("PM009", &["a", "b"], "~T1")),
        base: Some(adopted("PM009", &["a"], "~T1")),
        dead: "",
    };
    let out = run_repo(&Base001, &host);
    assert_eq!(out.len(), 1);
    assert_eq!(
        (out[0].rule, out[0].path.as_deref()),
        ("BASE001", Some(BASELINE_FILE))
    );
    let shrunk = Host {
        head: host.base.clone(),
        base: host.head.clone(),
        dead: "",
    };
    assert!(run_repo(&Base001, &shrunk).is_empty());
    let no_base = Host {
        head: host.head.clone(),
        base: None,
        dead: "",
    };
    assert!(run_repo(&Base001, &no_base).is_empty());
    assert_eq!(Base001::DEF.id, "BASE001");
}

// frob:ticket 01M9P8YM11WQ98DYVCPT73CSA6
#[test]
fn base001_allows_retargeting_a_dead_ticket_but_not_a_live_one() {
    // frob:tests crates/gob-rules/src/rules/base001.rs::Base001
    let retarget = |dead| Host {
        head: Some(adopted("PM009", &["a"], "~T9")),
        base: Some(adopted("PM009", &["a"], "~T1")),
        dead,
    };
    assert!(run_repo(&Base001, &retarget("~T1")).is_empty());
    assert_eq!(run_repo(&Base001, &retarget("")).len(), 1);
}

// frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
#[test]
fn base001_allows_swapping_away_from_a_closed_ticket_with_a_successor() {
    // frob:tests crates/gob-rules/src/rules/base001.rs::Base001
    // "~CLOSED-SUCC" is closed but live through a successor: BASE002 is satisfied, the swap is too.
    let host = Host {
        head: Some(adopted("PM009", &["a"], "~T9")),
        base: Some(adopted("PM009", &["a"], "~CLOSED-SUCC")),
        dead: "",
    };
    assert_eq!(host.ticket_life("~CLOSED-SUCC"), TicketLife::Live);
    assert!(run_repo(&Base001, &host).is_empty());
}

// frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
#[test]
fn base001_keeps_a_swap_from_an_unknown_ticket_a_finding() {
    // frob:tests crates/gob-rules/src/rules/base001.rs::Base001
    let host = Host {
        head: Some(adopted("PM009", &["a"], "~T9")),
        base: Some(adopted("PM009", &["a"], "~UNKNOWN")),
        dead: "",
    };
    assert_eq!(run_repo(&Base001, &host).len(), 1);
}

// frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
#[test]
fn base001_still_fails_key_growth_alongside_an_allowed_swap() {
    // frob:tests crates/gob-rules/src/rules/base001.rs::Base001
    let host = Host {
        head: Some(adopted("PM009", &["a", "b"], "~T9")),
        base: Some(adopted("PM009", &["a"], "~CLOSED")),
        dead: "",
    };
    let out = run_repo(&Base001, &host);
    assert_eq!(out.len(), 1);
    assert!(out[0].message.contains("grew"), "{}", out[0].message);
}

#[test]
fn base002_fails_a_table_without_a_live_ticket() {
    // frob:tests crates/gob-rules/src/rules/base002.rs::Base002
    let host = Host {
        head: Some(adopted("PM009", &["a"], "~T1")),
        base: None,
        dead: "~T1",
    };
    let out = run_repo(&Base002, &host);
    assert_eq!(out.len(), 1);
    assert!(!out[0].unresolved);
    let live = Host {
        dead: "~other",
        ..host
    };
    assert!(run_repo(&Base002, &live).is_empty());
    assert_eq!(Base002::DEF.id, "BASE002");
}

// frob:tests crates/gob-rules/src/baseline.rs::Baseline.mute
#[test]
fn mute_splits_baselined_findings_from_live_ones() {
    let b = adopted("PM009", &["a"], "~T1");
    let f = finding("PM009", "a", Severity::Error);
    let (live, muted) = b.mute(vec![f.clone()], |_| "a".to_owned());
    assert_eq!((live.len(), muted.len()), (0, 1));
    assert_eq!(muted[0].1.ticket.as_deref(), Some("~T1"));
    let (live, muted) = b.mute(vec![f.clone()], |_| "elsewhere".to_owned());
    assert_eq!((live.len(), muted.len()), (1, 0));
    let (live, muted) = Baseline::default().mute(vec![f], |_| "a".to_owned());
    assert_eq!((live.len(), muted.len()), (1, 0));
}

// frob:tests crates/gob-rules/src/baseline.rs::BaselineHost.baseline_head
// frob:tests crates/gob-rules/src/baseline.rs::BaselineHost.baseline_base
// frob:tests crates/gob-rules/src/baseline.rs::BaselineHost.ticket_life
// frob:tests crates/gob-rules/src/baseline.rs::BaselineHost.ticket_closed
#[test]
fn a_baseline_host_exposes_both_sides_and_ticket_liveness() {
    let host = Host {
        head: Some(adopted("PM009", &["a"], "~T1")),
        base: None,
        dead: "~T9",
    };
    assert!(host.baseline_head().is_some());
    assert!(host.baseline_base().is_none());
    assert_eq!(host.ticket_life("~T9"), TicketLife::Dead);
    assert_eq!(host.ticket_life("~T1"), TicketLife::Live);
    assert_eq!(host.ticket_closed("~T9"), Some(true));
    assert_eq!(host.ticket_closed("~T1"), Some(false));
    assert_eq!(host.ticket_closed("~UNKNOWN"), None);
}

// frob:tests crates/gob-rules/src/rule_set.rs::rule_crate
#[test]
fn bind_yields_one_bound_rule_per_declared_rule() {
    assert_eq!(gob_rules::rules::bind::<Host>().len(), 3);
}

fn adopted_host() -> Host {
    Host {
        head: Some(adopted("PM009", &["a", "b"], "~T1")),
        base: None,
        dead: "",
    }
}

// frob:tests crates/gob-rules/src/decl.rs::Measured.subjects
#[test]
fn measured_subjects_counts_the_head_tables_compared() {
    assert_eq!(Measured::<Host>::subjects(&Base001, &adopted_host()), 1);
    let empty = Host {
        head: None,
        base: None,
        dead: "",
    };
    assert_eq!(Measured::<Host>::subjects(&Base001, &empty), 0);
}

// frob:tests crates/gob-rules/src/index.rs::BoundRule.measured
#[test]
fn bound_rule_measured_carries_the_rule_and_its_subject_counter() {
    let bound = BoundRule::<Host>::measured(Base001);
    assert_eq!(bound.def.id, "BASE001");
    let counter = bound.subjects.expect("a measured rule reports a count");
    assert_eq!(counter(&adopted_host()), Some(1));
}

// frob:tests crates/gob-rules/src/rule_set.rs::Hosted.bound
#[test]
fn hosted_bound_binds_a_measured_rule_for_the_host() {
    let bound = <Base002 as Hosted<Host, bind_kind::Measured>>::bound(Base002);
    assert_eq!(bound.def.id, "BASE002");
    assert!(bound.subjects.is_some());
}

// frob:tests crates/gob-rules/src/rule_set.rs::RuleSet.bound
#[test]
fn rule_set_bound_lists_one_bound_rule_per_declared_rule_in_order() {
    let bound = <Catalog as RuleSet<Host>>::bound();
    let ids: Vec<&str> = bound.iter().map(|b| b.def.id).collect();
    assert_eq!(ids, ["BASE001", "BASE002", "REFAC001"]);
}

// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
const KEY_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const KEY_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn two_tools() -> String {
    format!(
        "version = 2\n\n[crunk.CRN001]\nreason = \"r\"\nticket = \"~T2\"\nfindings = [\n  \"{KEY_B}  other   spacing\",\n]\n\n[frob.PM009]\nreason = \"r\"\nticket = \"~T1\"\nfindings = [\n  \"{KEY_A}\",\n]\n"
    )
}

#[test]
fn baseline_other_version_is_an_error() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    for v in ["0", "1", "3"] {
        assert!(matches!(
            Baseline::parse(&format!("version = {v}\n")),
            Err(BaselineError::Version(_))
        ));
    }
    assert!(matches!(
        Baseline::parse("[frob.PM009]\n"),
        Err(BaselineError::Parse(_))
    ));
    // the old shape `[rules.X]` is not a tool table
    assert!(matches!(
        Baseline::parse("version = 2\n[rules.PM009]\nreason = \"r\"\nticket = \"t\"\nfindings = []\n"),
        Err(BaselineError::BadTool(t)) if t == "rules"
    ));
}

#[test]
fn subject_text_is_ignored_when_matching() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let b = Baseline::parse(&two_tools()).unwrap();
    assert!(b.covers_key("CRN001", KEY_B));
    assert_eq!(b.rules["CRN001"].subjects[KEY_B], "other spacing");
}

#[test]
fn a_subject_edit_is_not_growth() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let b = Baseline::parse(&two_tools()).unwrap();
    let edited = two_tools().replace("other   spacing", "totally different words");
    let c = Baseline::parse(&edited).unwrap();
    assert!(c.covers_key("CRN001", KEY_B));
    assert!(growth(&b, &c).is_empty(), "a subject edit is not growth");
}

#[test]
fn a_bare_key_with_no_subject_text_is_read_too() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let b = Baseline::parse(&two_tools()).unwrap();
    assert!(b.covers_key("PM009", KEY_A));
}

// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
// frob:tests crates/gob-rules/src/baseline.rs::baseline_file_name
#[test]
fn the_baseline_file_is_named_for_the_first_host_config_present() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        gob_rules::baseline_file_name(dir.path()),
        "frob-baseline.toml"
    );
    std::fs::write(dir.path().join("crunk.toml"), "").unwrap();
    assert_eq!(
        gob_rules::baseline_file_name(dir.path()),
        "crunk-baseline.toml"
    );
    std::fs::write(dir.path().join("grimble.toml"), "").unwrap();
    assert_eq!(
        gob_rules::baseline_file_name(dir.path()),
        "grimble-baseline.toml"
    );
}

#[test]
fn writer_keeps_other_products_bytes() {
    // frob:tests crates/gob-rules/src/baseline.rs::Baseline
    let mut b = Baseline::parse(&two_tools()).unwrap();
    let before = b.rules["CRN001"].clone();
    let report = b.prune(
        "frob",
        &PruneInput {
            live: BTreeSet::new(),
            subjects: std::collections::BTreeMap::new(),
            evaluated: BTreeSet::from(["PM009".to_owned(), "CRN001".to_owned()]),
            full_run: true,
        },
    );
    assert_eq!(report.tables_deleted, vec!["PM009".to_owned()]);
    assert_eq!(b.rules["CRN001"], before, "the crunk table is untouched");
    let text = b.render();
    assert!(text.contains(&format!("\"{KEY_B}  other spacing\"")));
    assert!(!text.contains("[frob."));
    // adopt for one tool adds only that tool's table and leaves the rest as parsed
    let f = [finding("PM010", "x", Severity::Error)];
    b.adopt("grimble", &rid("PM010"), "r", "~T3", &f).unwrap();
    assert_eq!(b.rules["PM010"].tool, "grimble");
    assert_eq!(b.rules["CRN001"], before);
    assert!(b.render().contains("[grimble.PM010]"));
}

#[test]
fn table_of_unknown_rule_is_an_error() {
    // frob:tests crates/gob-rules/src/baseline.rs::check_known
    let b = Baseline::parse(&two_tools()).unwrap();
    assert!(b.check_known("frob", |r| r == "PM009").is_ok());
    assert!(
        b.check_known("crunk", |r| r == "PM009").is_err(),
        "a crunk table for a rule crunk lacks"
    );
    assert!(
        b.check_known("frob", |_| false).is_err(),
        "a frob table for a rule frob lacks"
    );
    let dup = format!(
        "{}\n[grimble.PM009]\nreason = \"r\"\nticket = \"t\"\nfindings = []\n",
        two_tools()
    );
    assert!(matches!(
        Baseline::parse(&dup),
        Err(BaselineError::DuplicateRule(_))
    ));
}

#[test]
fn base001_growth_still_fails() {
    // frob:tests crates/gob-rules/src/baseline.rs::growth
    let base = Baseline::parse(&two_tools()).unwrap();
    let grown = two_tools().replace(
        &format!("\"{KEY_B}  other   spacing\",\n"),
        &format!("\"{KEY_B}\",\n  \"{KEY_A}\",\n"),
    );
    let head = Baseline::parse(&grown).unwrap();
    let g = growth(&base, &head);
    assert_eq!(
        (g.len(), g[0].tool.as_str(), g[0].added.len()),
        (1, "crunk", 1)
    );
}
