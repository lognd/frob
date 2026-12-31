//! CAP005 end to end over real temp repositories: a new or widened `may` grant is a finding
//! until an attester's approval is in `grimble.grants.toml`; narrowing and removal need none.

// frob:ticket 01M4GYBNW01DT1MJ6NJN2GX6NN
// frob:ticket 01M5XNNHN8RQ6486GS073YMCSS
// frob:ticket 01M8NH6QQZN15N9CAGQNR265YA

use std::path::Path;

use grimble_bind::grant_ack::{self, Approval, Kind};
use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const ME: &str = "me@example.com";
const AT: &str = "2026-10-02T00:00:00Z";

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    std::fs::write(p, text).expect("write");
}

/// A repository with a model `body` for node `a` (owning `src/**`) and three source files.
fn repo(body: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    for f in ["src/lib.rs", "src/loose.rs", "src/deep/x.rs"] {
        write(root, f, "pub fn f() {}\n");
    }
    write(
        root,
        "frob.toml",
        &format!("[evidence]\nattesters = [\"{ME}\"]\n"),
    );
    write(
        root,
        "design/m.grmb",
        &format!(
            "grimble = \"2\";\nmodule m;\n{body}\nnode d : trusted {{ owns \"design/**\"; }}\n"
        ),
    );
    dir
}

fn bind(root: &Path) -> Binding {
    let walked = gob_walk::walk(root, &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new().with_file(
        "design/m.grmb",
        std::fs::read(root.join("design/m.grmb")).expect("read"),
    );
    grimble_bind::bind(&BindInput {
        root,
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

fn cap005(b: &Binding) -> Vec<String> {
    b.findings
        .iter()
        .filter(|f| f.rule == "CAP005")
        .map(|f| f.message.clone())
        .collect()
}

/// Record an ack as `grimble approve grants` does: approve everything pending, write the ledger.
fn ack(root: &Path, who: &str) {
    let b = bind(root);
    let old = grant_ack::load(root).expect("load").unwrap_or_default();
    let next = grant_ack::approve(&b.grants, &old, who, "reviewed", AT);
    write(root, grant_ack::LEDGER_FILE, &grant_ack::render(&next));
}

// frob:ticket 01M9N1MMYQ9B2SH1BY760HR8Z0
// frob:tests crates/grimble-bind/src/lib.rs::note_ungated_grants
#[test]
fn grants_without_a_ledger_are_pending_though_cap005_stays_off() {
    let dir = repo("node a : trusted { owns \"src/**\";\nmay fs.read at \"src/lib.rs\"; }");
    let b = bind(dir.path());
    assert_eq!(
        b.grants.pending.len(),
        1,
        "the grant is pending for a dry run"
    );
    assert!(
        cap005(&b).is_empty(),
        "CAP005 stays opt-in until a ledger exists"
    );
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::evaluate
#[test]
fn grant_changes_need_a_human_ack() {
    let dir = repo("node a : trusted { owns \"src/**\";\nmay fs.read at \"src/lib.rs\"; }");
    let root = dir.path();
    assert!(cap005(&bind(root)).is_empty(), "no ledger means opted out");

    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty(), "acked grant is quiet");

    // A new atom on the same node.
    write(
        root,
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\nnode a : trusted { owns \"src/**\";\nmay fs.read at \"src/lib.rs\";\nmay fs.write at \"src/lib.rs\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    let found = cap005(&bind(root));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("fs.write"), "{found:?}");
    assert!(found[0].contains("grimble approve grants"), "{found:?}");
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty());

    // A broader `at`.
    write(
        root,
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\nnode a : trusted { owns \"src/**\";\nmay fs.read at \"src/**\";\nmay fs.write at \"src/lib.rs\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    let b = bind(root);
    assert_eq!(cap005(&b).len(), 1);
    assert_eq!(b.grants.pending[0].kind, Kind::Widened);
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty());

    // Narrowing needs no ack.
    write(
        root,
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\nnode a : trusted { owns \"src/**\";\nmay fs.read at \"src/lib.rs\";\nmay fs.write at \"src/lib.rs\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    assert!(cap005(&bind(root)).is_empty(), "narrowing is quiet");

    // A new node grant.
    write(
        root,
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\nnode a : trusted { owns \"src/**\";\nmay fs.read at \"src/lib.rs\";\nmay fs.write at \"src/lib.rs\"; }\nnode b : trusted { owns \"src/deep/**\";\nmay net.connect; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    let found = cap005(&bind(root));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("node/b"), "{found:?}");
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty());

    // Removing a grant needs no ack, and the next ack prunes its approval.
    write(
        root,
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\nnode a : trusted { owns \"src/**\";\nmay fs.read at \"src/lib.rs\"; }\nnode b : trusted { owns \"src/deep/**\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    assert!(cap005(&bind(root)).is_empty(), "removal is quiet");
    ack(root, ME);
    let left = grant_ack::load(root).expect("load").expect("ledger");
    assert_eq!(left.len(), 1, "{left:?}");
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::pending
#[test]
fn an_approval_by_a_non_attester_is_no_approval() {
    let dir = repo("node a : trusted { owns \"src/**\";\nmay fs.read at \"src/lib.rs\"; }");
    let root = dir.path();
    ack(root, "stranger@example.com");
    let found = cap005(&bind(root));
    assert_eq!(found.len(), 1, "{found:?}");
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::pending
#[test]
fn a_renamed_node_is_a_new_identity_and_reack_is_idempotent() {
    let dir = repo("node a : trusted { owns \"src/**\";\nmay fs.read at \"src/lib.rs\"; }");
    let root = dir.path();
    ack(root, ME);
    let first = std::fs::read_to_string(root.join(grant_ack::LEDGER_FILE)).expect("ledger");
    ack(root, ME);
    let again = std::fs::read_to_string(root.join(grant_ack::LEDGER_FILE)).expect("ledger");
    assert_eq!(
        first, again,
        "re-ack with nothing pending rewrites the same bytes"
    );

    write(
        root,
        "design/m.grmb",
        "grimble = \"2\";\nmodule m;\nnode renamed : trusted { owns \"src/**\";\nmay fs.read at \"src/lib.rs\"; }\nnode d : trusted { owns \"design/**\"; }\n",
    );
    assert_eq!(cap005(&bind(root)).len(), 1);
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::render
#[test]
fn the_ledger_round_trips() {
    let dir = tempfile::tempdir().expect("tempdir");
    let rows = vec![Approval {
        node: "node/a".into(),
        atom: "fs.read".into(),
        args: vec!["x".into()],
        rule: String::new(),
        until: "2030-01-01".into(),
        profiles: vec!["test".into()],
        selectors: vec!["\"src/**\"".into()],
        attester: ME.into(),
        reason: "why \"quoted\"".into(),
        at: AT.into(),
        reviewer: String::new(),
        reviewed: String::new(),
        verdict: String::new(),
        model: String::new(),
    }];
    write(
        dir.path(),
        grant_ack::LEDGER_FILE,
        &grant_ack::render(&rows),
    );
    assert_eq!(grant_ack::load(dir.path()).expect("load"), Some(rows));
}

fn exc_model(until: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ owns \"src/**\";\naccept CAP001 for exec owner=lognd until={until} because=\"x\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\n"
    )
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::evaluate
#[test]
fn a_cap_exception_needs_an_ack_and_widening_it_needs_another() {
    let dir = repo("");
    let root = dir.path();
    write(root, "design/m.grmb", &exc_model("2999-01-01"));
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty());
    let rows = grant_ack::load(root).expect("load").expect("ledger");
    assert_eq!(
        rows[0].atom, "process.spawn",
        "ledger holds the canonical atom"
    );
    assert_eq!(rows[0].rule, "CAP001");

    // Same exception written with the canonical name is the same identity.
    write(
        root,
        "design/m.grmb",
        &exc_model("2999-01-01").replace("exec", "process.spawn"),
    );
    assert!(
        cap005(&bind(root)).is_empty(),
        "alias and canonical are one identity"
    );

    // Later expiry is a widening.
    write(root, "design/m.grmb", &exc_model("3000-01-01"));
    let b = bind(root);
    assert_eq!(cap005(&b).len(), 1, "{:?}", cap005(&b));
    assert_eq!(b.grants.pending[0].kind, Kind::Widened);
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty());

    // A brand new exception is pending.
    write(
        root,
        "design/m.grmb",
        &exc_model("3000-01-01").replace("exec", "net.listen"),
    );
    let found = cap005(&bind(root));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("exception"), "{found:?}");
}

/// A node `a` holding `clauses`, for the window and profile tests.
fn with(clauses: &str) -> String {
    format!(
        "grimble = \"2\";
module m;
node a : trusted {{ owns \"src/**\";
{clauses} }}
node d : trusted {{ owns \"design/**\"; }}
"
    )
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::pending
#[test]
fn a_later_until_or_a_dropped_profile_needs_a_new_ack() {
    let dir = repo("");
    let root = dir.path();
    write(
        root,
        "design/m.grmb",
        &with("may net.listen until=2030-01-01 profile=test;"),
    );
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty());

    for widened in [
        "may net.listen until=2031-01-01 profile=test;",
        "may net.listen profile=test;",
        "may net.listen until=2030-01-01;",
        "may net.listen until=2030-01-01 profile=[test, prod];",
    ] {
        write(root, "design/m.grmb", &with(widened));
        let b = bind(root);
        assert_eq!(cap005(&b).len(), 1, "{widened}: {:?}", cap005(&b));
        assert_eq!(b.grants.pending[0].kind, Kind::Widened, "{widened}");
    }
    for narrowed in [
        "may net.listen until=2029-06-01 profile=test;",
        "may net.listen until=2030-01-01 profile=test;",
    ] {
        write(root, "design/m.grmb", &with(narrowed));
        assert!(cap005(&bind(root)).is_empty(), "{narrowed} narrows");
    }
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::approve
#[test]
fn one_atom_granted_at_two_selectors_converges_after_one_ack() {
    let dir = repo("");
    let root = dir.path();
    write(
        root,
        "design/m.grmb",
        &with(
            "may fs.read at \"src/lib.rs\";
may fs.read at \"src/loose.rs\";",
        ),
    );
    write(root, grant_ack::LEDGER_FILE, &grant_ack::render(&[]));
    assert_eq!(cap005(&bind(root)).len(), 2);
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty(), "one ack approves both");
    let first = std::fs::read_to_string(root.join(grant_ack::LEDGER_FILE)).expect("ledger");
    ack(root, ME);
    let again = std::fs::read_to_string(root.join(grant_ack::LEDGER_FILE)).expect("ledger");
    assert_eq!(first, again, "a re-ack is a no-op");

    // Widen only one of the two; acking it must keep the other approved.
    write(
        root,
        "design/m.grmb",
        &with(
            "may fs.read at \"src/lib.rs\";
may fs.read at \"src/**\";",
        ),
    );
    assert_eq!(cap005(&bind(root)).len(), 1);
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty(), "converges");
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty(), "stays converged");
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::pending_exceptions
#[test]
fn a_wider_exception_at_needs_a_new_ack() {
    let dir = repo("");
    let root = dir.path();
    let exc = |at: &str| {
        with(&format!(
            "accept CAP001 for exec{at} owner=lognd until=2030-01-01 because=\"x\";"
        ))
    };
    write(root, "design/m.grmb", &exc(" at \"src/lib.rs\""));
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty());
    write(root, "design/m.grmb", &exc(" at \"src/**\""));
    assert_eq!(cap005(&bind(root)).len(), 1, "{:?}", cap005(&bind(root)));
    write(root, "design/m.grmb", &exc(""));
    assert_eq!(cap005(&bind(root)).len(), 1, "unrestricted is wider");
    ack(root, ME);
    assert!(cap005(&bind(root)).is_empty());
}

/// Run `git args` in `root`, asserting success.
fn git(root: &std::path::Path, args: &[&str]) {
    let st = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .status()
        .expect("git");
    assert!(st.success(), "git {args:?}");
}

/// Init a git repo at `root` and commit everything.
fn commit_all(root: &std::path::Path) {
    git(root, &["init", "-q"]);
    git(
        root,
        &["-c", "user.email=a@b.c", "-c", "user.name=a", "add", "-A"],
    );
    git(
        root,
        &[
            "-c",
            "user.email=a@b.c",
            "-c",
            "user.name=a",
            "commit",
            "-qm",
            "x",
        ],
    );
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::evaluate
#[test]
fn a_ledger_deleted_after_it_existed_is_reported() {
    let dir = repo("");
    let root = dir.path();
    write(root, "design/m.grmb", &exc_model("2999-01-01"));
    ack(root, ME);
    commit_all(root);
    assert!(cap005(&bind(root)).is_empty());
    std::fs::remove_file(root.join(grant_ack::LEDGER_FILE)).expect("rm");
    let found = cap005(&bind(root));
    assert!(
        found.iter().any(|m| m.contains("gone")),
        "removal reported: {found:?}"
    );
    assert!(found.iter().any(|m| m.contains("exception")), "{found:?}");
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::load
#[test]
fn an_oversized_ledger_is_an_error_not_a_read() {
    let dir = tempfile::tempdir().expect("tempdir");
    let big = "#".repeat(usize::try_from(gob_symbols::MAX_MANIFEST_BYTES).expect("cap") + 1);
    write(dir.path(), grant_ack::LEDGER_FILE, &big);
    assert!(grant_ack::load(dir.path()).is_err());
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::load
#[test]
fn a_ledger_that_is_a_directory_is_an_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(dir.path().join(grant_ack::LEDGER_FILE)).expect("mkdir");
    assert!(grant_ack::load(dir.path()).is_err());
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::load
#[cfg(unix)]
#[test]
fn a_symlinked_ledger_is_an_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "elsewhere.toml", "");
    std::os::unix::fs::symlink(
        dir.path().join("elsewhere.toml"),
        dir.path().join(grant_ack::LEDGER_FILE),
    )
    .expect("link");
    assert!(grant_ack::load(dir.path()).is_err());
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::require_ledger
#[test]
fn an_oversized_grimble_toml_cannot_switch_the_ledger_marker_off() {
    let dir = tempfile::tempdir().expect("tempdir");
    let big = "#".repeat(usize::try_from(gob_symbols::MAX_MANIFEST_BYTES).expect("cap") + 1);
    write(dir.path(), "grimble.toml", &big);
    assert!(grant_ack::require_ledger(dir.path()).is_err());
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::require_ledger
#[test]
fn a_grimble_toml_that_is_a_directory_is_an_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(dir.path().join("grimble.toml")).expect("mkdir");
    assert!(grant_ack::require_ledger(dir.path()).is_err());
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::attesters
#[test]
fn an_oversized_frob_toml_names_no_attesters() {
    let dir = tempfile::tempdir().expect("tempdir");
    let big = "#".repeat(usize::try_from(gob_symbols::MAX_MANIFEST_BYTES).expect("cap") + 1);
    write(
        dir.path(),
        "frob.toml",
        &format!("[evidence]\nattesters = [\"{ME}\"]\n{big}"),
    );
    assert!(grant_ack::attesters(dir.path()).is_empty());
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::Approval
#[test]
fn a_grant_row_reads_as_a_human_tier_approval_row() {
    let a = Approval {
        node: "node/a".into(),
        atom: "exec".into(),
        args: vec!["x".into(), "y".into()],
        rule: String::new(),
        until: "2030-01-01".into(),
        profiles: vec!["test".into()],
        selectors: vec!["\"src/**\"".into()],
        attester: ME.into(),
        reason: "needed".into(),
        at: AT.into(),
        reviewer: String::new(),
        reviewed: String::new(),
        verdict: String::new(),
        model: String::new(),
    };
    let row = a.to_approval_entry();
    assert_eq!(row.subject, "grant:node/a::process.spawn(x,y)");
    assert_eq!(row.class, "grant");
    assert_eq!(row.approved_by, format!("human:{ME}"));
    assert_eq!(row.tier, gob_lock::Tier::Human);
    assert_eq!(row.fingerprint, a.fingerprint());
    assert_eq!(row.at, AT);
}

// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
// frob:tests crates/grimble-bind/src/grant_ack.rs::parse_approval
#[test]
fn an_old_name_grant_row_reads_as_legacy_and_is_rewritten_in_the_one_schema() {
    let dir = tempfile::tempdir().unwrap();
    let old = "[[grant]]\nnode = \"n\"\natom = \"fs.read\"\nargs = [\"x\"]\nselectors = [\"s\"]\nattester = \"agent:rev\"\nreason = \"r\"\nat = \"t\"\nreviewed_digest = \"abc\"\n";
    write(dir.path(), grant_ack::LEDGER_FILE, old);
    let rows = grant_ack::load(dir.path()).unwrap().unwrap();
    let row = &rows[0];
    assert_eq!(
        (
            row.attester.as_str(),
            row.reviewer.as_str(),
            row.reviewed.as_str()
        ),
        ("", "agent:rev", "abc")
    );
    assert!(row.verdict.is_empty(), "a legacy row carries no verdict");
    let text = grant_ack::render(&rows);
    assert!(text.contains("reviewer = \"agent:rev\"") && text.contains("reviewed = \"abc\""));
    assert!(
        !text.contains("reviewed_digest") && !text.contains("attester"),
        "{text}"
    );
    write(dir.path(), grant_ack::LEDGER_FILE, &text);
    assert_eq!(grant_ack::load(dir.path()).unwrap().unwrap(), rows);
}

fn agent_row(reviewer: &str) -> Approval {
    Approval {
        node: "node/a".into(),
        atom: "exec".into(),
        args: vec![],
        rule: String::new(),
        until: String::new(),
        profiles: vec![],
        selectors: vec![],
        attester: String::new(),
        reason: "r".into(),
        at: AT.into(),
        reviewer: reviewer.into(),
        reviewed: "abc123".into(),
        verdict: String::new(),
        model: String::new(),
    }
}

// frob:ticket 01MB70B006HKQDTQ9NW9RRJ8WG
// frob:tests crates/grimble-bind/src/grant_ack.rs::agent_approved
#[test]
fn agent_approved_lists_only_rows_of_a_reviewer_the_base_ref_names() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    let rows = [agent_row("agent:rev"), agent_row("agent:other")];
    // No repository: no reviewer is listed, so no agent row counts.
    assert!(grant_ack::agent_approved(root, &rows).is_empty());

    write(
        root,
        "frob.toml",
        "[evidence]\nreviewer_agents = [\"rev\"]\n[review]\nrequire_verdict = false\n",
    );
    commit_all(root);
    git(root, &["branch", "-M", "main"]);
    let human = Approval {
        reviewer: String::new(),
        reviewed: String::new(),
        attester: ME.into(),
        ..agent_row("")
    };
    let listed = grant_ack::agent_approved(root, &[rows[0].clone(), rows[1].clone(), human]);
    assert_eq!(listed, ["node/a: exec by agent:rev (reviewed abc123)"]);
}
