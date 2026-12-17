//! BASE001 and BASE002 run in `frob check`: the head baseline against the `[check] base` file and the ledger.

use std::path::Path;

use frob_check::{CheckOptions, run};

const KEY_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const KEY_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn git(root: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .current_dir(root)
        .args(["-c", "user.name=T", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

fn options() -> CheckOptions {
    CheckOptions {
        skip_telemetry: true,
        skip_tools: true,
        ..CheckOptions::default()
    }
}

fn baseline(keys: &[&str]) -> String {
    let list: Vec<String> = keys.iter().map(|k| format!("\"{k}\"")).collect();
    format!(
        "version = 1\n\n[rules.DOC001]\nreason = \"burn down\"\nticket = \"~NOPE\"\nfindings = [{}]\n",
        list.join(", ")
    )
}

/// A repository on `main` whose committed baseline lists `committed` (when any) and whose working tree lists `working`.
fn fixture(committed: Option<&[&str]>, working: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join("frob.toml"), "").expect("write");
    if let Some(keys) = committed {
        std::fs::write(root.join("frob-baseline.toml"), baseline(keys)).expect("write");
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "init"]);
    std::fs::write(root.join("frob-baseline.toml"), baseline(working)).expect("write");
    dir
}

fn fired(dir: &tempfile::TempDir, rule: &str) -> usize {
    let report = run(dir.path(), &options()).expect("run");
    report
        .findings
        .iter()
        .filter(|f| f.rule.to_string() == rule)
        .count()
}

// frob:ticket 01M7KME88Y8N7JD506Y0WRG2MX
// frob:tests crates/frob-check/src/snapshot.rs::FrobInputs
#[test]
fn base001_fires_when_the_working_baseline_grew_against_the_base_ref() {
    let dir = fixture(Some(&[KEY_A]), &[KEY_A, KEY_B]);
    assert_eq!(fired(&dir, "BASE001"), 1);
}

// frob:ticket 01M7KME88Y8N7JD506Y0WRG2MX
// frob:tests crates/frob-check/src/snapshot.rs::FrobInputs
#[test]
fn base001_is_silent_when_the_base_ref_has_no_baseline_file() {
    let dir = fixture(None, &[KEY_A, KEY_B]);
    assert_eq!(fired(&dir, "BASE001"), 0);
}

// frob:ticket 01M7KME88Y8N7JD506Y0WRG2MX
// frob:tests crates/frob-check/src/snapshot.rs::FrobInputs
#[test]
fn base002_reports_a_ticket_missing_from_the_ledger_as_unresolved() {
    let dir = fixture(None, &[KEY_A]);
    assert_eq!(fired(&dir, "BASE002"), 1);
}

// frob:ticket 01M96BPDBJ3YXT5T4252WZ518X
// frob:tests crates/frob-check/src/host.rs::life_in
#[test]
fn base002_reports_an_unreadable_ticket_as_unresolved_never_clean() {
    use frob_ledger::model::TicketType;
    use frob_ledger::ops::NewTicket;
    use frob_ledger::{Ledger, LedgerConfig};
    use gob_git::{CommitOptions, RelPath, Repo};

    let dir = fixture(None, &[KEY_A]);
    git(dir.path(), &["config", "user.name", "T"]);
    git(dir.path(), &["config", "user.email", "t@example.com"]);
    let repo = Repo::discover(dir.path()).expect("discover");
    let ledger = Ledger::open(
        repo,
        LedgerConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    );
    let id = ledger
        .new_ticket(NewTicket::new("Burn down", TicketType::Task))
        .expect("ticket")
        .ticket
        .front
        .id;
    std::fs::write(
        dir.path().join("frob-baseline.toml"),
        baseline(&[KEY_A]).replace("~NOPE", &id.to_string()),
    )
    .expect("write");
    ledger
        .repo()
        .commit_paths(
            "refs/heads/main",
            &[(
                RelPath::new(format!("tickets/{id}/ticket.md")).expect("path"),
                Some(
                    b"+++
this is = not [valid
"
                    .to_vec(),
                ),
            )],
            "corrupt the ticket",
            &CommitOptions::default(),
        )
        .expect("corrupt");
    assert_eq!(fired(&dir, "BASE002"), 1, "unknown liveness is Unresolved");
}

/// The `frob.toml` of a ledger kept on the trunk, so the fixture's tickets are on `main`.
const TRUNK_TOML: &str = "[tickets]\nref_mode = \"trunk\"\n";

/// A repository whose base baseline names a closed ticket superseded by an open one, and whose
/// working baseline names `working_ticket` (`None` = the open successor).
// frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
fn swapped_fixture(working_ticket: Option<&str>) -> tempfile::TempDir {
    use frob_ledger::model::{LinkKind, Outcome, TicketType};
    use frob_ledger::ops::NewTicket;
    use frob_ledger::{Ledger, LedgerConfig};
    use gob_git::{CommitOptions, RelPath, Repo};

    let dir = fixture(None, &[KEY_A]);
    git(dir.path(), &["config", "user.name", "T"]);
    git(dir.path(), &["config", "user.email", "t@example.com"]);
    let repo = Repo::discover(dir.path()).expect("discover");
    let ledger = Ledger::open(
        repo,
        LedgerConfig::default(),
        std::sync::Arc::new(gob_time::SystemClock),
    );
    let new = |title| {
        ledger
            .new_ticket(NewTicket::new(title, TicketType::Task))
            .expect("ticket")
            .ticket
            .front
            .id
    };
    let (old, succ) = (new("Old burn down"), new("New burn down"));
    ledger
        .close(old, Some(Outcome::Done), None, &[])
        .expect("close");
    ledger
        .link(old, LinkKind::SupersededBy, succ)
        .expect("link");
    let base_text = baseline(&[KEY_A]).replace("~NOPE", &old.to_string());
    std::fs::remove_file(dir.path().join("frob-baseline.toml")).expect("clear the working file");
    ledger
        .repo()
        .commit_paths(
            "refs/heads/main",
            &[
                (
                    RelPath::new("frob-baseline.toml").expect("path"),
                    Some(base_text.into_bytes()),
                ),
                (
                    RelPath::new("frob.toml").expect("path"),
                    Some(TRUNK_TOML.as_bytes().to_vec()),
                ),
            ],
            "base baseline",
            &CommitOptions::default(),
        )
        .expect("commit");
    std::fs::write(dir.path().join("frob.toml"), TRUNK_TOML).expect("write");
    let now = working_ticket.map_or_else(|| succ.to_string(), str::to_owned);
    std::fs::write(
        dir.path().join("frob-baseline.toml"),
        baseline(&[KEY_A]).replace("~NOPE", &now),
    )
    .expect("write");
    dir
}

// frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
// frob:tests crates/frob-check/src/host.rs::closed_in
#[test]
fn base001_allows_swapping_a_closed_ticket_for_its_live_successor() {
    let dir = swapped_fixture(None);
    assert_eq!(
        fired(&dir, "BASE001"),
        0,
        "the closed ticket may be swapped"
    );
    assert_eq!(fired(&dir, "BASE002"), 0, "the successor is live");
}

// frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
// frob:tests crates/frob-check/src/host.rs::view_of
#[test]
fn base001_judges_only_the_old_ticket_and_base002_the_new_one() {
    // Swapping away from a closed ticket is allowed, but a ledger-unknown new ticket is BASE002's.
    let dir = swapped_fixture(Some("~NOPE"));
    assert_eq!(fired(&dir, "BASE001"), 0);
    assert_eq!(fired(&dir, "BASE002"), 1);
}
