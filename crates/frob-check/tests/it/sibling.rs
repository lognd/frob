#![allow(
    clippy::disallowed_methods,
    reason = "a test reads fixtures and outputs, not a walked snapshot"
)]
//! The sibling stage end to end: a fake `grimble` binary driven through `frob check`.
//!
//! The real grimble cannot be a dev-dependency binary of this crate (cargo builds
//! only the bins of the package under test, and frob never depends on a grimble
//! crate), so the fake in `crates/gob-testsupport/src/bin/fake_sibling.rs` speaks the contract and the
//! workspace-level run against the built grimble is recorded on the ticket.
// frob:ticket 01M422D5YRH5TG4499Z24K7SMT

use std::path::{Path, PathBuf};

use frob_check::{CheckOptions, CheckReport, run};
use frob_ledger::model::TicketType;
use frob_ledger::ops::NewTicket;
use frob_ledger::{Ledger, LedgerConfig};
use gob_diagnostics::{ExitCode, RequiredReason};
use gob_git::{CommitOptions, RelPath, Repo};
use gob_rules::Severity;

/// The fake sibling binary, built once by the test-support crate.
fn fake() -> PathBuf {
    gob_testsupport::fake_sibling()
}

fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
    std::fs::write(full, text).expect("write");
}

fn opts() -> CheckOptions {
    CheckOptions {
        skip_telemetry: true,
        skip_tools: true,
        sibling_programs: vec![("grimble".to_owned(), fake())],
        ..CheckOptions::default()
    }
}

/// A configured-grimble repository whose fake sibling runs in `mode`.
fn repo(mode: &str, frob_toml: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), ".fake-sibling", mode);
    write(dir.path(), "a.txt", "aaa\n");
    write(dir.path(), "b.txt", "bbb\n");
    write(dir.path(), "model/a.grmb", "node x {}\n");
    configure_grimble(dir.path(), frob_toml);
    dir
}

/// Configure grimble the host way: a `[grimble] models` row in `frob.toml` naming `model/a.grmb`.
fn configure_grimble(root: &Path, frob_toml: &str) {
    write(
        root,
        "frob.toml",
        &format!("{frob_toml}\n[grimble]\nmodels = [\"model/a.grmb\"]\n"),
    );
}

fn of_rule<'a>(r: &'a CheckReport, rule: &str) -> Vec<&'a gob_rules::Finding> {
    r.findings
        .iter()
        .filter(|f| f.rule.as_str() == rule)
        .collect()
}

// frob:tests crates/frob-check/src/sibling/mod.rs::Siblings
#[test]
fn a_valid_document_is_merged_namespaced_and_gated_on_its_marks() {
    let dir = repo("valid -", "");
    let r = run(dir.path(), &opts()).expect("run");
    assert!(of_rule(&r, "SIB001").is_empty());
    let warn = of_rule(&r, "SYS006");
    assert_eq!(warn.len(), 1);
    assert_eq!(warn[0].severity, Severity::Error);
    assert!(
        warn[0].message.contains("--base main"),
        "base passed: {}",
        warn[0].message
    );
    assert_eq!(
        r.fingerprint_of(warn[0]),
        format!("grimble:{}", "a".repeat(64))
    );
    let un = of_rule(&r, "SYS003");
    assert_eq!(un[0].severity, Severity::Unresolved);
    assert!(matches!(
        un[0].required,
        Some(RequiredReason::AnnotationRequired { .. })
    ));
    assert_eq!(
        r.suppressed.len(),
        1,
        "the sibling's suppressed list is carried"
    );
    assert_eq!(
        r.fingerprint_of(&r.suppressed[0].0),
        format!("grimble:{}", "c".repeat(64))
    );
    let row = &r.fidelity.languages["grimble:grmb"];
    assert_eq!(row.fidelity, "F3");
    assert_eq!(row.not_applicable.get("SYS"), Some(&1));
    let stage = r
        .timing
        .stages
        .iter()
        .find(|s| s.name == "sibling:grimble")
        .expect("timed");
    assert!(
        !stage.budgeted,
        "sibling time stays outside frob's own budget"
    );
    assert_eq!(
        r.exit_code(),
        ExitCode::Negative,
        "the required mark fails the default gate"
    );
}

// frob:tests crates/frob-check/src/sibling/mod.rs::Siblings
#[test]
fn frob_applies_its_own_gate_to_the_merged_marks() {
    let dir = repo(
        "valid -",
        "[check]\nfail_on = \"none\"\nfail_on_unresolved = \"never\"\n",
    );
    let r = run(dir.path(), &opts()).expect("run");
    assert_eq!(
        r.exit_code(),
        ExitCode::Ok,
        "the gate is off, so a mark cannot fail it"
    );
}

// frob:tests crates/frob-check/src/sibling/mod.rs::Siblings
#[test]
fn frob_applies_its_own_gate_to_the_merged_marks_part_2() {
    let dir = repo("valid -", "[check]\nfail_on = \"error\"\n");
    assert_eq!(
        run(dir.path(), &opts()).expect("run").exit_code(),
        ExitCode::Negative
    );
}

/// The mode, frob.toml and the `SIB001` reason code each failure must report.
const FAILURES: &[(&str, &str, &str)] = &[
    ("incompatible", "", "incompatible"),
    ("badproduct", "", "incompatible"),
    ("baddigest", "", "incompatible"),
    ("malformed", "", "malformed"),
    ("flood", "[check]\noutput_cap_bytes = 100000\n", "malformed"),
    ("nomark", "", "malformed"),
    ("exit3", "", "failed"),
    ("failenv", "", "failed"),
    ("hang", "[check]\nsibling_timeout_secs = 1\n", "timeout"),
];

// frob:ticket 01MAFY8J81GSF02B94AZ5XZ8EV
// frob:tests crates/frob-check/src/sibling/merge.rs::stage
#[test]
fn an_accept_parks_an_unresolved_finding_only_with_a_known_reason_code() {
    let dir = repo("vouch unresolved-edge", "");
    let r = run(dir.path(), &opts()).expect("run");
    assert!(
        of_rule(&r, "SIB001").is_empty(),
        "a vouching accept is merged"
    );
    assert_eq!(r.suppressed.len(), 1, "the parked finding is carried");
    for mode in ["vouch -", "vouch trust-me"] {
        let dir = repo(mode, "");
        let r = run(dir.path(), &opts()).expect("run");
        let sib = of_rule(&r, "SIB001");
        assert_eq!(sib.len(), 1, "{mode}");
        assert!(
            sib[0].message.contains("EXC016"),
            "{mode}: {}",
            sib[0].message
        );
    }
}

// frob:tests crates/frob-check/src/sibling/mod.rs::Sib001
#[test]
fn every_failure_is_one_required_sib001_with_its_reason_and_fails_the_gate() {
    for (mode, toml, code) in FAILURES {
        let dir = repo(mode, toml);
        let r = run(dir.path(), &opts()).expect("run");
        let sib = of_rule(&r, "SIB001");
        assert_eq!(sib.len(), 1, "{mode}: exactly one SIB001");
        // frob:ticket 01MA0G54TP2HXWKZSK8VV5AKB4
        let want = if matches!(*code, "malformed" | "timeout") {
            Severity::Error
        } else {
            Severity::Unresolved
        };
        assert_eq!(sib[0].severity, want, "{mode}");
        assert_eq!(
            sib[0].required,
            Some(RequiredReason::SiblingMissing {
                product: "grimble".to_owned()
            }),
            "{mode}"
        );
        assert!(
            sib[0].message.contains(&format!("({code})")),
            "{mode}: {}",
            sib[0].message
        );
        assert!(
            of_rule(&r, "SYS006").is_empty(),
            "{mode}: no findings read from a bad document"
        );
        assert_eq!(r.exit_code(), ExitCode::Negative, "{mode}");
    }
}

// frob:tests crates/frob-check/src/sibling/mod.rs::Sib001
#[test]
fn an_absent_sibling_is_required_and_a_failure_envelope_remedy_is_kept() {
    let dir = repo("valid -", "");
    let mut o = opts();
    o.sibling_programs = vec![("grimble".to_owned(), dir.path().join("no-such-binary"))];
    let r = run(dir.path(), &o).expect("run");
    let sib = of_rule(&r, "SIB001");
    assert_eq!(sib.len(), 1);
    assert!(sib[0].message.contains("(absent)") && sib[0].message.contains("uv tool install frob"));
    assert_eq!(r.exit_code(), ExitCode::Negative);
}

// frob:tests crates/frob-check/src/sibling/mod.rs::Sib001
#[test]
fn an_absent_sibling_is_required_and_a_failure_envelope_remedy_is_kept_part_2() {
    let dir = repo("failenv", "");
    let r = run(dir.path(), &opts()).expect("run");
    assert!(
        of_rule(&r, "SIB001")[0]
            .message
            .contains("remedy: grimble fmt --check")
    );
}

// frob:tests crates/frob-check/src/sibling/mod.rs::unavailable
#[test]
fn require_siblings_false_drops_the_mark_but_all_still_fails() {
    let dir = repo("malformed", "[check]\nrequire_siblings = false\n");
    let r = run(dir.path(), &opts()).expect("run");
    let sib = of_rule(&r, "SIB001");
    assert_eq!(sib.len(), 1);
    assert_eq!(sib[0].required, None);
    assert_eq!(r.exit_code(), ExitCode::Ok);
}

// frob:tests crates/frob-check/src/sibling/mod.rs::unavailable
#[test]
fn require_siblings_false_drops_the_mark_but_all_still_fails_part_2() {
    let dir = repo(
        "malformed",
        "[check]\nrequire_siblings = false\nfail_on_unresolved = \"all\"\n",
    );
    assert_eq!(
        run(dir.path(), &opts()).expect("run").exit_code(),
        ExitCode::Negative
    );
}

// frob:tests crates/frob-check/src/sibling/mod.rs::wanted
#[test]
fn only_sib_keeps_the_stage_and_other_families_skip_it() {
    let dir = repo("malformed", "");
    let only = |name: &str| CheckOptions {
        only: vec![name.to_owned()],
        ..opts()
    };
    let r = run(dir.path(), &only("SIB")).expect("run");
    assert_eq!(of_rule(&r, "SIB001").len(), 1);
    let r = run(dir.path(), &only("TODO")).expect("run");
    assert!(of_rule(&r, "SIB001").is_empty());
    assert!(r.timing.stages.iter().all(|s| s.name != "sibling:grimble"));
    let dir = repo("valid -", "");
    let r = run(dir.path(), &only("SIB")).expect("run");
    assert!(
        r.findings.is_empty(),
        "sibling findings obey --only: {:?}",
        r.findings
    );
}

// frob:ticket 01M9PBFHB6C980H137F22KCZ5T
// frob:tests crates/frob-check/src/sibling/spawn.rs::exec
#[test]
fn a_document_that_looks_like_it_holds_a_secret_is_parsed_as_printed() {
    let dir = repo("secretish", "");
    let r = run(dir.path(), &opts()).expect("run");
    assert!(of_rule(&r, "SIB001").is_empty(), "{:?}", r.findings);
    let warn = of_rule(&r, "SYS006");
    assert_eq!(warn.len(), 1);
    assert!(
        warn[0].message.contains("key=\"a b\""),
        "{}",
        warn[0].message
    );
}

// frob:tests crates/frob-check/src/sibling/mod.rs::Siblings
#[test]
fn an_unconfigured_sibling_is_not_run_and_says_nothing() {
    let dir = repo("malformed", "");
    std::fs::remove_file(dir.path().join("model/a.grmb")).expect("remove");
    let r = run(dir.path(), &opts()).expect("run");
    assert!(of_rule(&r, "SIB001").is_empty());
    assert!(r.timing.stages.iter().all(|s| s.name != "sibling:grimble"));
}

// frob:tests crates/frob-check/src/sibling/mod.rs::Siblings
#[test]
fn crunk_runs_only_when_crunk_toml_exists() {
    let mut options = opts();
    options.sibling_programs.push(("crunk".to_owned(), fake()));
    let dir = repo("valid -", "");
    let r = run(dir.path(), &options).expect("run");
    assert!(r.timing.stages.iter().all(|s| s.name != "sibling:crunk"));
    assert!(of_rule(&r, "SIB001").is_empty());
    write(dir.path(), "crunk.toml", "");
    let r = run(dir.path(), &options).expect("run");
    assert!(r.timing.stages.iter().any(|s| s.name == "sibling:crunk"));
    let sib = of_rule(&r, "SIB001");
    assert_eq!(
        sib.len(),
        1,
        "the fake answers as grimble, so crunk is incompatible"
    );
    assert!(
        sib[0]
            .message
            .starts_with("crunk is configured but unusable (incompatible)")
    );
}

/// A copy of the fake sibling named `crunk` inside `dir`, so it answers as crunk.
fn fake_crunk(dir: &Path) -> PathBuf {
    let path = dir.join("crunk");
    std::fs::copy(fake(), &path).expect("copy fake as crunk");
    path
}

/// Options that run only a crunk program (no grimble configured in the repository).
fn crunk_opts(program: PathBuf) -> CheckOptions {
    CheckOptions {
        sibling_programs: vec![("crunk".to_owned(), program)],
        ..opts()
    }
}

/// A repository configured for crunk alone, its fake in `mode`.
fn crunk_repo(mode: &str) -> tempfile::TempDir {
    let dir = repo(mode, "");
    std::fs::remove_file(dir.path().join("model/a.grmb")).expect("remove");
    write(dir.path(), "crunk.toml", "");
    dir
}

// frob:ticket 01M43ARWKFWVZZAR84NF50FAHB
// frob:tests crates/frob-check/src/sibling/mod.rs::Siblings
#[test]
fn crunk_findings_are_merged_under_crunks_namespace() {
    let bin = tempfile::tempdir().expect("tempdir");
    let dir = crunk_repo("valid -");
    let r = run(dir.path(), &crunk_opts(fake_crunk(bin.path()))).expect("run");
    assert!(of_rule(&r, "SIB001").is_empty(), "{:?}", r.findings);
    let warn = of_rule(&r, "SYS006");
    assert_eq!(warn.len(), 1, "{:?}", r.findings);
    assert_eq!(
        r.fingerprint_of(warn[0]),
        format!("crunk:{}", "a".repeat(64))
    );
    assert!(r.timing.stages.iter().any(|s| s.name == "sibling:crunk"));
    assert!(r.fidelity.languages.contains_key("crunk:grmb"));
}

// frob:ticket 01M43ARWKFWVZZAR84NF50FAHB
// frob:tests crates/frob-check/src/sibling/mod.rs::Sib001
// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
#[test]
fn a_crunk_with_another_schema_version_is_a_required_unresolved_and_exit_one() {
    let bin = tempfile::tempdir().expect("tempdir");
    let dir = crunk_repo("incompatible");
    let r = run(dir.path(), &crunk_opts(fake_crunk(bin.path()))).expect("run");
    let sib = of_rule(&r, "SIB001");
    assert_eq!(sib.len(), 1, "{:?}", r.findings);
    assert_eq!(sib[0].severity, Severity::Unresolved);
    assert_eq!(
        sib[0].required,
        Some(RequiredReason::SiblingMissing {
            product: "crunk".to_owned()
        })
    );
    assert!(
        sib[0].message.contains("(incompatible)"),
        "{}",
        sib[0].message
    );
    assert_eq!(r.exit_code(), ExitCode::Negative);
}

/// A repository with a ledger holding an open ticket scoped to `src/a/**` and a dropped one.
// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
fn ledger_repo(mode_for: impl Fn(&str, &str) -> String) -> (tempfile::TempDir, String, String) {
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
        &[
            (
                RelPath::new(".gitignore").expect("path"),
                Some(b".frob/\n".to_vec()),
            ),
            (
                RelPath::new("frob.toml").expect("path"),
                Some(b"[tickets]\nref_mode = \"trunk\"\n".to_vec()),
            ),
        ],
        "root",
        &CommitOptions::default(),
    )
    .expect("root commit");
    let ledger = Ledger::open(
        repo,
        LedgerConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    );
    let mut open = NewTicket::new("Open work", TicketType::Task);
    open.scope = vec!["src/a/**".to_owned()];
    let open = ledger.new_ticket(open).expect("ticket").ticket.front.id;
    let done = ledger
        .new_ticket(NewTicket::new("Dead work", TicketType::Task))
        .expect("ticket")
        .ticket
        .front
        .id;
    ledger.drop_ticket(done, "not needed").expect("drop");
    let (open, done) = (open.to_string(), done.to_string());
    let existing = std::fs::read_to_string(dir.path().join("frob.toml")).unwrap_or_default();
    configure_grimble(dir.path(), &existing);
    write(dir.path(), ".fake-sibling", &mode_for(&open, &done));
    write(dir.path(), "src/a/lib.rs", "//! A.\n");
    write(dir.path(), "model/a.grmb", "node x {}\n");
    (dir, open, done)
}

// frob:tests crates/frob-obligations/src/sibling.rs::sibling_exception_findings
#[test]
fn ticket_bound_sibling_exceptions_get_frobs_exits() {
    let (dir, _, _) = ledger_repo(|_, done| format!("valid {done}"));
    let r = run(dir.path(), &opts()).expect("run");
    let exc = of_rule(&r, "EXC003");
    assert_eq!(exc.len(), 1, "defer on a terminal ticket: {:?}", r.findings);
    assert!(exc[0].message.contains("grimble") && exc[0].message.contains("SYS006"));
    let at = exc[0].span.and_then(|s| r.files.path(s.file));
    assert_eq!(at, Some("model/a.grmb"), "located at the exception's file");
    assert_eq!(
        r.suppressed.len(),
        1,
        "the sibling's suppression stands; the EXC finding fails the gate"
    );
}

// frob:tests crates/frob-obligations/src/sibling.rs::sibling_exception_findings
#[test]
fn a_sibling_exception_naming_an_unknown_ticket_fires_exc007() {
    let (dir, _, _) = ledger_repo(|_, _| "valid 01ARZ3NDEKTSV4RRFFQ69G5FAV".to_owned());
    let r = run(dir.path(), &opts()).expect("run");
    assert_eq!(of_rule(&r, "EXC007").len(), 1);
    assert!(of_rule(&r, "EXC003").is_empty());
}

// frob:tests crates/frob-obligations/src/sibling.rs::sibling_exception_findings
#[test]
fn a_sibling_exception_on_an_open_ticket_fires_neither_exc003_nor_exc007() {
    let (dir, open, _) = ledger_repo(|open, _| format!("valid {open}"));
    let r = run(dir.path(), &opts()).expect("run");
    assert!(
        of_rule(&r, "EXC003").is_empty() && of_rule(&r, "EXC007").is_empty(),
        "{open}"
    );
}

// frob:tests crates/frob-check/src/product.rs::start_external
#[test]
fn the_ticket_scope_is_passed_through_to_the_sibling() {
    let (dir, open, _) = ledger_repo(|open, _| format!("valid {open}"));
    let r = run(
        dir.path(),
        &CheckOptions {
            ticket: Some(open),
            ..opts()
        },
    )
    .expect("run");
    let warn = of_rule(&r, "SYS006");
    assert_eq!(warn.len(), 1);
    assert!(
        warn[0].message.contains("--ticket-scope src/a/lib.rs"),
        "scope paths forwarded: {}",
        warn[0].message
    );
}

/// The sibling findings of `r` as (rule, namespaced fingerprint), sorted.
fn sibling_marks(r: &CheckReport) -> Vec<(String, String)> {
    let mut marks: Vec<(String, String)> = r
        .findings
        .iter()
        .map(|f| (f.rule.to_string(), r.fingerprint_of(f)))
        .filter(|(_, fp)| fp.starts_with("grimble:"))
        .collect();
    marks.sort();
    marks
}

/// How many times the fake sibling ran, from its counter file.
fn runs(counter: &Path) -> usize {
    std::fs::read_to_string(counter)
        .unwrap_or_default()
        .lines()
        .count()
}

/// A [`ledger_repo`] whose fake sibling is valid on the open ticket and counts its runs in `counter`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn counted_ledger_repo(counter: &Path) -> (tempfile::TempDir, String, String) {
    ledger_repo(|open, _| format!("valid {open} {}", counter.display()))
}

// frob:ticket 01MA0KCFEF38XHNK7M3XZ08D7A
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/frob-check/src/product.rs::sibling_request
#[test]
fn a_land_ticket_run_asks_what_the_head_run_asks_so_the_head_run_reuses_the_document() {
    let counts = tempfile::tempdir().expect("tempdir");
    let counter = counts.path().join("runs");
    let (dir, open, _) = counted_ledger_repo(&counter);
    let scoped = run(
        dir.path(),
        &CheckOptions {
            ticket: Some(open),
            sibling_unscoped: true,
            ..opts()
        },
    )
    .expect("ticket run");
    let warn = of_rule(&scoped, "SYS006");
    assert_eq!(warn.len(), 1);
    assert!(
        warn[0].message.contains("--base main") && !warn[0].message.contains("--ticket-scope"),
        "asked as an unscoped run: {}",
        warn[0].message
    );
    assert_eq!(runs(&counter), 1);
    let head = run(dir.path(), &opts()).expect("head run");
    assert_eq!(
        runs(&counter),
        1,
        "the head run read the ticket run's document from the cache"
    );
    assert_eq!(
        sibling_marks(&scoped),
        sibling_marks(&head),
        "the ticket run and the full run agree on the sibling findings"
    );
}

// frob:ticket 01MA0KCFEF38XHNK7M3XZ08D7A
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
// frob:tests crates/frob-check/src/product.rs::sibling_request
#[test]
fn a_plain_ticket_run_still_scopes_the_sibling_and_the_full_run_runs_it_again() {
    let counts = tempfile::tempdir().expect("tempdir");
    let counter = counts.path().join("runs");
    let (dir, open, _) = counted_ledger_repo(&counter);
    let scoped = run(
        dir.path(),
        &CheckOptions {
            ticket: Some(open),
            ..opts()
        },
    )
    .expect("ticket run");
    let head = run(dir.path(), &opts()).expect("head run");
    assert_eq!(
        runs(&counter),
        2,
        "a different request is never served another's document"
    );
    assert_eq!(sibling_marks(&scoped), sibling_marks(&head));
}

// frob:ticket 01M4GTQHDX66EA94YZGJMHTP2N
// frob:tests crates/frob-check/src/sibling/spawn.rs::probe
#[cfg(unix)]
#[test]
fn a_v1_sibling_is_probed_and_never_sent_v2_flags() {
    use std::os::unix::fs::PermissionsExt;
    let bin = tempfile::tempdir().expect("tempdir");
    let script = bin.path().join("grimble");
    let called = bin.path().join("check-was-called");
    let called_arg = called.to_string_lossy();
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'grimble 0.1.1'; exit 0; fi\ntouch '{called_arg}'\necho 'unrecognized arguments: --base' >&2\nexit 2\n"
        ),
    )
    .expect("write script");
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let dir = repo("valid -", "");
    let mut o = opts();
    o.sibling_programs = vec![("grimble".to_owned(), script.clone())];
    let r = run(dir.path(), &o).expect("run");
    let sib = of_rule(&r, "SIB001");
    assert_eq!(sib.len(), 1, "{:?}", r.findings);
    let msg = &sib[0].message;
    assert!(msg.contains("(incompatible)"), "{msg}");
    assert!(
        msg.contains(&script.display().to_string()),
        "binary named: {msg}"
    );
    assert!(msg.contains("grimble 0.1.1"), "version named: {msg}");
    assert!(msg.contains("gob.sibling/1"), "contract named: {msg}");
    assert!(
        msg.contains("remedy: uv tool install --upgrade grimble"),
        "{msg}"
    );
    assert!(
        !called.exists(),
        "the check verb must never be invoked on a v1 sibling"
    );
    assert_eq!(r.exit_code(), ExitCode::Negative);
}

/// Options restricting the run to the rule id or family `name`.
fn only(name: &str) -> CheckOptions {
    CheckOptions {
        only: vec![name.to_owned()],
        ..opts()
    }
}

// frob:ticket 01M4FH7QN0DHJD45C4HC8N7M9Q
// frob:tests crates/gob-check/src/pipeline.rs::validate_only
#[test]
fn only_selects_a_sibling_rule_id_or_family_and_still_refuses_an_unknown_name() {
    let dir = repo("valid -", "");
    let r = run(dir.path(), &only("SYS006")).expect("a sibling rule id is accepted");
    assert_eq!(of_rule(&r, "SYS006").len(), 1, "{:?}", r.findings);
    assert!(
        r.findings.iter().all(|f| f.rule.as_str() == "SYS006"),
        "other rules are skipped: {:?}",
        r.findings
    );
    let r = run(dir.path(), &only("sys")).expect("a sibling family is accepted");
    assert!(!of_rule(&r, "SYS006").is_empty());
    assert!(r.findings.iter().all(|f| f.rule.family() == "SYS"));
    let err = run(dir.path(), &only("ZZZ999")).expect_err("unknown to every product");
    assert!(err.to_string().contains("ZZZ999"), "{err}");
}

// frob:ticket 01M4FH7QN0DHJD45C4HC8N7M9Q
// frob:tests crates/gob-check/src/pipeline.rs::validate_only
#[test]
fn only_a_sibling_name_is_unknown_when_no_sibling_is_configured() {
    let bare = tempfile::tempdir().expect("tempdir");
    write(bare.path(), "a.txt", "aaa\n");
    assert!(
        run(bare.path(), &only("SYS006")).is_err(),
        "no sibling configured, so the name is unknown"
    );
}

// frob:ticket 01M6BDWBY1XVHFBVCMK8P8875B
// frob:tests crates/frob-check/src/sibling/mod.rs::version_mismatch_warning
#[test]
fn a_sibling_of_another_version_than_frob_warns() {
    // The fake always answers as version 0.0.0, which is never frob's own.
    let dir = repo("valid -", "");
    let r = run(dir.path(), &opts()).expect("run");
    assert!(
        r.warnings
            .iter()
            .any(|w| w.contains("grimble 0.0.0") && w.contains("differs from frob")),
        "{:?}",
        r.warnings
    );
}

// frob:ticket 01M6BNZXEFBGVYDGB19VK378CC
// frob:tests crates/frob-check/src/sibling/mod.rs::build_mismatch_warning
#[test]
fn a_sibling_of_another_build_at_frobs_version_warns_only_when_the_ids_differ() {
    // The fake answers at frob's own version (the workspace shares one), so only the build id can differ.
    let differing = repo("build not-the-frob-build", "");
    let r = run(differing.path(), &opts()).expect("run");
    let warned = r
        .warnings
        .iter()
        .any(|w| w.contains("build not-the-frob-build") && w.contains("stale binary"));
    // A frob built without a git checkout has no id, and an absent id is never compared.
    assert_eq!(
        warned,
        gob_check::build_id::build_id().is_some(),
        "{:?}",
        r.warnings
    );
    assert!(
        !r.warnings.iter().any(|w| w.contains("differs from frob 0")),
        "the version must match: {:?}",
        r.warnings
    );
}

// frob:ticket 01M6BNZXEFBGVYDGB19VK378CC
// frob:tests crates/frob-check/src/sibling/mod.rs::build_mismatch_warning
#[test]
fn a_sibling_of_another_build_at_frobs_version_warns_only_when_the_ids_differ_part_2() {
    let same = gob_check::build_id::build_id().unwrap_or("none");
    let matching = repo(&format!("build {same}"), "");
    let r = run(matching.path(), &opts()).expect("run");
    assert!(
        !r.warnings.iter().any(|w| w.contains("stale binary")),
        "{:?}",
        r.warnings
    );
}

// frob:ticket 01M9PFW87TDN39B2V2H3X2C22G
// frob:tests crates/frob-check/src/sibling/spawn.rs::exec
#[test]
fn a_nine_megabyte_sibling_document_is_read_whole_every_time() {
    for round in 0..8 {
        let dir = repo("big 9000000", "[check]\nfail_on_unresolved = \"never\"\n");
        let r = run(dir.path(), &opts()).expect("run");
        let sib: Vec<String> = of_rule(&r, "SIB001")
            .iter()
            .map(|f| f.message.chars().take(200).collect())
            .collect();
        assert!(
            sib.is_empty(),
            "round {round}: a complete document is not malformed: {sib:?}"
        );
        assert_eq!(of_rule(&r, "SYS006").len(), 1, "round {round}");
    }
}

// frob:ticket 01M9PFW87TDN39B2V2H3X2C22G
// frob:tests crates/frob-check/src/sibling/mod.rs::unavailable
#[test]
fn an_unparseable_sibling_gates_even_under_never() {
    let never = "[check]\nfail_on_unresolved = \"never\"\n";
    let bad = repo("malformed", never);
    assert_eq!(
        run(bad.path(), &opts()).expect("run").exit_code(),
        ExitCode::Negative
    );
}

// frob:ticket 01MA0G54TP2HXWKZSK8VV5AKB4
// frob:tests crates/frob-check/src/sibling/mod.rs::unavailable
// frob:tests crates/frob-check/src/sibling/mod.rs::fails_closed
#[test]
fn a_timed_out_sibling_fails_the_gate_even_under_never() {
    let dir = repo(
        "hang",
        "[check]\nsibling_timeout_secs = 1\nfail_on_unresolved = \"never\"\n",
    );
    let r = run(dir.path(), &opts()).expect("run");
    let sib = of_rule(&r, "SIB001");
    assert_eq!(sib.len(), 1);
    assert_eq!(sib[0].severity, Severity::Error, "{}", sib[0].message);
    assert!(sib[0].message.contains("(timeout)"), "{}", sib[0].message);
    assert_eq!(r.exit_code(), ExitCode::Negative);
}

// frob:ticket 01MA0G54TP2HXWKZSK8VV5AKB4
// frob:tests crates/frob-check/src/sibling/mod.rs::unavailable
#[test]
fn a_truncated_sibling_document_fails_the_gate_even_under_never() {
    let dir = repo(
        "big 3000000",
        "[check]\noutput_cap_bytes = 1000000\nfail_on_unresolved = \"never\"\n",
    );
    let r = run(dir.path(), &opts()).expect("run");
    let sib = of_rule(&r, "SIB001");
    assert_eq!(sib[0].severity, Severity::Error, "{}", sib[0].message);
    assert_eq!(r.exit_code(), ExitCode::Negative);
}

// frob:ticket 01MA0G54TP2HXWKZSK8VV5AKB4
// frob:tests crates/frob-check/src/sibling/mod.rs::unavailable
#[test]
fn a_timed_out_optional_sibling_does_not_gate() {
    // Negative twin: `require_siblings = false` opts out of the sibling mark, as for a malformed one.
    let dir = repo(
        "hang",
        "[check]\nsibling_timeout_secs = 1\nfail_on_unresolved = \"never\"\nrequire_siblings = false\n",
    );
    let r = run(dir.path(), &opts()).expect("run");
    assert_eq!(of_rule(&r, "SIB001")[0].severity, Severity::Unresolved);
    assert_eq!(r.exit_code(), ExitCode::Ok);
}

// frob:ticket 01M9PFW87TDN39B2V2H3X2C22G
// frob:tests crates/frob-check/src/sibling/mod.rs::unavailable
#[test]
fn a_failed_sibling_stays_unresolved_under_never() {
    // Negative twin: a sibling that exited with a failure stays an Unresolved the `never` policy waves through.
    let failed = repo("exit3", "[check]\nfail_on_unresolved = \"never\"\n");
    assert_eq!(
        run(failed.path(), &opts()).expect("run").exit_code(),
        ExitCode::Ok
    );
}

// frob:ticket 01M9PFW87TDN39B2V2H3X2C22G
// frob:tests crates/frob-check/src/sibling/mod.rs::unavailable
#[test]
fn an_unparseable_optional_sibling_does_not_gate() {
    // Negative twin: with siblings not required, an unparseable one does not gate.
    let optional = repo(
        "malformed",
        "[check]\nfail_on_unresolved = \"never\"\nrequire_siblings = false\n",
    );
    assert_eq!(
        run(optional.path(), &opts()).expect("run").exit_code(),
        ExitCode::Ok
    );
}

// frob:ticket 01M9PFW87TDN39B2V2H3X2C22G
// frob:tests crates/frob-check/src/sibling/spawn.rs::exec
#[test]
fn a_sibling_document_over_the_cap_is_a_loud_malformed_not_a_truncated_read() {
    let dir = repo("big 3000000", "[check]\noutput_cap_bytes = 1000000\n");
    let r = run(dir.path(), &opts()).expect("run");
    let sib = of_rule(&r, "SIB001");
    assert_eq!(sib.len(), 1);
    assert!(sib[0].message.contains("(malformed)"), "{}", sib[0].message);
    assert!(sib[0].message.contains("cap"), "{}", sib[0].message);
}

// frob:ticket 01M9QZ61VC1X6171JVHJY2RH04
// frob:tests crates/frob-check/src/sibling/mod.rs::failure_message
#[test]
fn a_sibling_that_hits_the_timeout_is_reported_as_having_run_and_been_killed() {
    let dir = repo("hang", "[check]\nsibling_timeout_secs = 1\n");
    let r = run(dir.path(), &opts()).expect("run");
    let sib = of_rule(&r, "SIB001");
    assert_eq!(sib.len(), 1);
    let m = &sib[0].message;
    eprintln!("SIB001 message: {m}");
    assert!(m.contains("ran but did not finish (timeout)"), "{m}");
    assert!(m.contains("killed after 1s"), "{m}");
    assert!(!m.contains("unusable"), "{m}");
    assert!(m.contains("none of its findings are in this report"), "{m}");
}

// frob:ticket 01MA4SS8BBT2ZRPPB94RQ8ZQV6
// frob:tests crates/frob-check/src/sibling/spawn.rs::run
#[test]
fn a_sibling_killed_at_the_bound_is_retried_once_with_a_longer_bound() {
    let dir = repo("slow 2", "[check]\nsibling_timeout_secs = 1\n");
    let r = run(dir.path(), &opts()).expect("run");
    assert!(
        of_rule(&r, "SIB001").is_empty(),
        "the retry at 3x finished: {:?}",
        of_rule(&r, "SIB001")
    );
}

// frob:ticket 01MA4SS8BBT2ZRPPB94RQ8ZQV6
// frob:tests crates/frob-check/src/sibling/spawn.rs::run
#[test]
fn a_sibling_that_also_times_out_on_the_retry_still_fails_closed_naming_both_attempts() {
    let dir = repo(
        "hang",
        "[check]\nsibling_timeout_secs = 1\nsibling_retry_factor = 2\n",
    );
    let r = run(dir.path(), &opts()).expect("run");
    let sib = of_rule(&r, "SIB001");
    assert_eq!(sib.len(), 1);
    assert_eq!(sib[0].severity, Severity::Error, "timeout stays closed");
    let m = &sib[0].message;
    assert!(m.contains("attempt 1"), "{m}");
    assert!(m.contains("attempt 2"), "{m}");
    assert!(m.contains("2s bound"), "{m}");
}

// frob:ticket 01MA4SS8BBT2ZRPPB94RQ8ZQV6
// frob:tests crates/frob-check/src/sibling/spawn.rs::run
#[test]
fn a_retry_factor_of_one_turns_the_retry_off_and_the_option_sets_the_bound() {
    let dir = repo(
        "slow 2",
        "[check]\nsibling_timeout_secs = 1\nsibling_retry_factor = 1\n",
    );
    let r = run(dir.path(), &opts()).expect("run");
    let sib = of_rule(&r, "SIB001");
    assert_eq!(sib.len(), 1, "no retry, so the slow run is killed");
    assert!(!sib[0].message.contains("attempt 2"), "{}", sib[0].message);
    let wide = CheckOptions {
        sibling_timeout_secs: Some(10),
        ..opts()
    };
    let r = run(dir.path(), &wide).expect("run");
    assert!(of_rule(&r, "SIB001").is_empty(), "the per-run bound of 10s");
}
