//! An `accept` of a capability rule must silence something and must not be expired
//! (audit 16 F3, ticket ~39CKVKD): unused is CAP009, expired is CAP007.

// frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const WRITE: &str = "pub fn go(p: &str) {\n    let _ = std::fs::write(p, \"x\");\n}\n";

fn bind_with(model_text: &str, files: &[(&str, &str)]) -> Binding {
    bind_with_tickets(model_text, files, &[])
}

/// As [`bind_with`], with ticket files `(id, category, outcome)` written under the `tickets` ledger dir.
fn bind_with_tickets(
    model_text: &str,
    files: &[(&str, &str)],
    tickets: &[(&str, &str, &str)],
) -> Binding {
    bind_in_repo(model_text, files, tickets, |_| {})
}

/// As [`bind_with_tickets`], first letting `setup` prepare the repository root (a `frob.toml`, a ledger ref).
fn bind_in_repo(
    model_text: &str,
    files: &[(&str, &str)],
    tickets: &[(&str, &str, &str)],
    setup: impl FnOnce(&std::path::Path),
) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    setup(dir.path());
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    std::fs::write(dir.path().join("design/model.grmb"), model_text).unwrap();
    for (id, category, outcome) in tickets {
        let p = dir.path().join(format!("tickets/{id}.md"));
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        let outcome = if outcome.is_empty() {
            String::new()
        } else {
            format!("outcome = \"{outcome}\"\n")
        };
        std::fs::write(
            p,
            format!("+++\nid = \"{id}\"\ncategory = \"{category}\"\n{outcome}+++\nbody\n"),
        )
        .unwrap();
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let model = ModelFiles::new().with_file("design/model.grmb", model_text.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

fn model(accept: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  {accept}\n}}\n"
    )
}

fn count(b: &Binding, rule: &str) -> usize {
    b.findings.iter().filter(|f| f.rule == rule).count()
}

// frob:tests crates/grimble-bind/src/caps.rs::cap009
#[test]
fn an_accept_that_silences_a_use_is_clean() {
    let b = bind_with(
        &model("accept CAP001 atom=\"fs.write\" owner=lognd until=2999-01-01 because=\"legacy\";"),
        &[("src/w.rs", WRITE)],
    );
    assert_eq!(count(&b, "CAP009"), 0, "{:?}", b.findings);
    assert_eq!(count(&b, "CAP001"), 0, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/caps.rs::cap009
#[test]
fn an_accept_that_silences_nothing_is_cap009() {
    let b = bind_with(
        &model(
            "accept CAP001 atom=\"net.connect\" owner=lognd until=2999-01-01 because=\"legacy\";",
        ),
        &[("src/w.rs", WRITE)],
    );
    assert_eq!(count(&b, "CAP009"), 1, "{:?}", b.findings);
}

// frob:ticket 01M8MYGK6VP15DVFY43D3DG495
// frob:tests crates/grimble-bind/src/caps.rs::cap009
#[test]
fn an_accept_for_a_use_a_grant_already_covers_is_still_cap009() {
    let b = bind_with(
        &model(
            "may fs.write;\n  accept CAP001 atom=\"fs.write\" owner=lognd until=2999-01-01 because=\"legacy\";",
        ),
        &[("src/w.rs", WRITE)],
    );
    assert_eq!(count(&b, "CAP009"), 1, "{:?}", b.findings);
    assert_eq!(count(&b, "CAP001"), 0, "{:?}", b.findings);
}

const TWO: &str = "pub fn go(p: &str) {\n    let _ = std::fs::write(p, \"x\");\n}\n\npub fn other(p: &str) {\n    let _ = std::fs::write(p, \"y\");\n}\n";

fn at_model(at: &str) -> String {
    model(&format!(
        "accept CAP001 atom=\"fs.write\" at=\"{at}\" owner=lognd until=2999-01-01 because=\"legacy\";"
    ))
}

// frob:ticket 01M9ZKKYV2S83R0S9V8C88H88X
// frob:tests crates/grimble-bind/src/model.rs::silenced
#[test]
fn a_symbol_at_silences_only_the_use_in_that_symbol() {
    let b = bind_with(&at_model("src/w.rs::go"), &[("src/w.rs", TWO)]);
    assert_eq!(count(&b, "CAP009"), 0, "{:?}", b.findings);
    assert!(
        b.findings.iter().any(|f| f.rule == "CAP001"
            && f.message.contains("1 use(s)")
            && f.message.contains("src/w.rs:6")),
        "{:?}",
        b.findings
    );
}

// frob:ticket 01M9ZKKYV2S83R0S9V8C88H88X
// frob:tests crates/grimble-bind/src/model.rs::silenced
#[test]
fn a_symbol_at_naming_the_wrong_symbol_silences_nothing() {
    let b = bind_with(&at_model("src/w.rs::nope"), &[("src/w.rs", TWO)]);
    assert_eq!(count(&b, "CAP009"), 1, "{:?}", b.findings);
    assert!(
        b.findings
            .iter()
            .any(|f| f.rule == "CAP001" && f.message.contains("2 use(s)")),
        "{:?}",
        b.findings
    );
}

// frob:ticket 01M9ZKKYV2S83R0S9V8C88H88X
// frob:tests crates/grimble-bind/src/model.rs::silenced
#[test]
fn a_file_only_at_still_covers_every_use_of_the_file() {
    let b = bind_with(&at_model("src/w.rs"), &[("src/w.rs", TWO)]);
    assert_eq!(count(&b, "CAP009"), 0, "{:?}", b.findings);
    assert_eq!(count(&b, "CAP001"), 0, "{:?}", b.findings);
}

// frob:ticket 01M9ZKKYV2S83R0S9V8C88H88X
// frob:tests crates/grimble-bind/src/model.rs::silenced
#[test]
fn a_wildcard_symbol_at_is_ambiguous_and_silences_nothing() {
    let b = bind_with(&at_model("src/w.rs::*"), &[("src/w.rs", TWO)]);
    assert_eq!(count(&b, "CAP009"), 1, "{:?}", b.findings);
    assert!(
        b.findings
            .iter()
            .any(|f| f.rule == "CAP001" && f.message.contains("2 use(s)")),
        "{:?}",
        b.findings
    );
}

// frob:ticket 01M9ZKKYV2S83R0S9V8C88H88X
// frob:tests crates/grimble-bind/src/model.rs::silenced
#[test]
fn a_symbol_at_never_silences_a_module_level_use() {
    let src = "static X: std::sync::LazyLock<()> = std::sync::LazyLock::new(|| {\n    let _ = std::fs::write(\"a\", \"x\");\n});\n";
    let b = bind_with(&at_model("src/w.rs::go"), &[("src/w.rs", src)]);
    assert_eq!(count(&b, "CAP009"), 1, "{:?}", b.findings);
}

const TK: &str = "01M9ZS7Y3X3FTAXK25GNHG4F3T";

fn ticket_accept(extra: &str) -> String {
    model(&format!(
        "accept CAP001 atom=\"fs.write\" owner=lognd {extra} because=\"legacy\";"
    ))
}

fn msg(b: &Binding, rule: &str) -> String {
    b.findings
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| f.message.clone())
        .collect::<Vec<_>>()
        .join("\n")
}

// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn a_ticket_only_accept_silences_while_the_ticket_is_open() {
    let b = bind_with_tickets(
        &ticket_accept(&format!("ticket=\"{TK}\"")),
        &[("src/w.rs", WRITE)],
        &[(TK, "todo", "")],
    );
    assert_eq!(count(&b, "CAP007"), 0, "{:?}", b.findings);
    assert_eq!(count(&b, "CAP001"), 0, "{:?}", b.findings);
    assert_eq!(count(&b, "CAP009"), 0, "{:?}", b.findings);
}

// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn a_closed_ticket_stops_the_accept_and_is_an_error() {
    for (category, outcome) in [("done", "fixed"), ("done", "wont-fix")] {
        let b = bind_with_tickets(
            &ticket_accept(&format!("ticket=\"{TK}\"")),
            &[("src/w.rs", WRITE)],
            &[(TK, category, outcome)],
        );
        assert_eq!(count(&b, "CAP007"), 1, "{:?}", b.findings);
        assert!(
            msg(&b, "CAP007").contains("closed"),
            "{}",
            msg(&b, "CAP007")
        );
        assert!(count(&b, "CAP001") >= 1, "the use is enforced again");
    }
}

// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn a_missing_ticket_does_not_silence() {
    let b = bind_with_tickets(
        &ticket_accept(&format!("ticket=\"{TK}\"")),
        &[("src/w.rs", WRITE)],
        &[("01M9ZS7Y3X3FTAXK25GNHG4F00", "todo", "")],
    );
    assert_eq!(count(&b, "CAP007"), 1, "{:?}", b.findings);
    assert!(msg(&b, "CAP007").contains("does not hold"));
    assert!(count(&b, "CAP001") >= 1, "{:?}", b.findings);
}

// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn an_unreadable_ledger_fails_closed() {
    let b = bind_with(
        &ticket_accept(&format!("ticket=\"{TK}\"")),
        &[("src/w.rs", WRITE)],
    );
    assert_eq!(count(&b, "CAP007"), 1, "{:?}", b.findings);
    assert!(msg(&b, "CAP007").contains("fails closed"));
    assert!(count(&b, "CAP001") >= 1, "{:?}", b.findings);
}

// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn an_accept_with_no_exit_never_silences() {
    let b = bind_with(&ticket_accept(""), &[("src/w.rs", WRITE)]);
    assert_eq!(count(&b, "CAP007"), 1, "{:?}", b.findings);
    assert!(count(&b, "CAP001") >= 1, "{:?}", b.findings);
}

// frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn with_both_exits_the_earlier_one_wins() {
    let open = [(TK, "todo", "")];
    let closed = [(TK, "done", "fixed")];
    let live = ticket_accept(&format!("until=2999-01-01 ticket=\"{TK}\""));
    let both = bind_with_tickets(&live, &[("src/w.rs", WRITE)], &open);
    assert_eq!(count(&both, "CAP007"), 0, "{:?}", both.findings);
    assert_eq!(count(&both, "CAP001"), 0, "{:?}", both.findings);
    // The ticket closes before the date: the ticket wins.
    let ticket_first = bind_with_tickets(&live, &[("src/w.rs", WRITE)], &closed);
    assert_eq!(
        count(&ticket_first, "CAP007"),
        1,
        "{:?}",
        ticket_first.findings
    );
    // The date passes while the ticket is still open: the date wins.
    let dated = ticket_accept(&format!("until=2020-01-01 ticket=\"{TK}\""));
    let date_first = bind_with_tickets(&dated, &[("src/w.rs", WRITE)], &open);
    assert_eq!(count(&date_first, "CAP007"), 1, "{:?}", date_first.findings);
    assert!(count(&date_first, "CAP001") >= 1);
}

// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn an_expired_accept_is_cap007_and_the_use_is_enforced_again() {
    let b = bind_with(
        &model("accept CAP001 atom=\"fs.write\" owner=lognd until=2020-01-01 because=\"legacy\";"),
        &[("src/w.rs", WRITE)],
    );
    assert_eq!(count(&b, "CAP007"), 1, "{:?}", b.findings);
    assert!(count(&b, "CAP001") >= 1, "{:?}", b.findings);
    assert_eq!(count(&b, "CAP009"), 0, "{:?}", b.findings);
}

/// Initialize a repository at `root` whose config names a committer.
fn init_with_committer(root: &std::path::Path) {
    let repo = gob_git::Repo::init(root).unwrap();
    let cfg = std::fs::read_to_string(repo.git_dir().join("config")).unwrap();
    std::fs::write(
        repo.git_dir().join("config"),
        format!("{cfg}[user]\n\tname = T\n\temail = t@example.com\n"),
    )
    .unwrap();
}

/// A repository whose `frob-tickets` ref holds `TK` open, event-sourced, with nothing checked out.
fn with_open_ledger_ref(root: &std::path::Path) {
    init_with_committer(root);
    let repo = gob_git::Repo::discover(root).unwrap();
    let create = "kind = \"create\"\ntitle = \"t\"\ntype = \"task\"\ncategory = \"todo\"\nat = \"2026-12-16T15:58:53Z\"\nactor = \"a\"\nrev = 1\n";
    repo.commit_paths(
        "refs/heads/frob-tickets",
        &[(
            gob_git::RelPath::new(format!(".events/{TK}/01M9ZS7Y3X3FTAXK25GNHG4F3V.toml")).unwrap(),
            Some(create.as_bytes().to_vec()),
        )],
        "events",
        &gob_git::CommitOptions::default(),
    )
    .unwrap();
}

fn mode_toml(mode: &str) -> impl FnOnce(&std::path::Path) {
    let text = format!("[tickets]\nref_mode = \"{mode}\"\n");
    move |root| std::fs::write(root.join("frob.toml"), text).unwrap()
}

// frob:ticket 01M9ZZN1VR5RXV8NKHA9DFRWW1
// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn trunk_mode_reads_the_ticket_files_on_the_trunk() {
    let accept = ticket_accept(&format!("ticket=\"{TK}\""));
    let open = bind_in_repo(
        &accept,
        &[("src/w.rs", WRITE)],
        &[(TK, "todo", "")],
        mode_toml("trunk"),
    );
    assert_eq!(count(&open, "CAP007"), 0, "{:?}", open.findings);
    assert_eq!(count(&open, "CAP001"), 0, "{:?}", open.findings);
    let closed = bind_in_repo(
        &accept,
        &[("src/w.rs", WRITE)],
        &[(TK, "done", "fixed")],
        mode_toml("trunk"),
    );
    assert_eq!(count(&closed, "CAP007"), 1, "{:?}", closed.findings);
    assert!(msg(&closed, "CAP007").contains("closed"));
}

// frob:ticket 01M9ZZN1VR5RXV8NKHA9DFRWW1
// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn trunk_mode_ignores_a_frob_tickets_ref() {
    let accept = ticket_accept(&format!("ticket=\"{TK}\""));
    let b = bind_in_repo(&accept, &[("src/w.rs", WRITE)], &[], |root| {
        mode_toml("trunk")(root);
        with_open_ledger_ref(root);
    });
    assert_eq!(count(&b, "CAP007"), 1, "{:?}", b.findings);
    assert!(msg(&b, "CAP007").contains("fails closed"));
    assert!(count(&b, "CAP001") >= 1, "{:?}", b.findings);
    // The same repository in orphan mode does read the ref: the ref is what was ignored.
    let orphan = bind_in_repo(&accept, &[("src/w.rs", WRITE)], &[], |root| {
        mode_toml("orphan")(root);
        with_open_ledger_ref(root);
    });
    assert_eq!(count(&orphan, "CAP007"), 0, "{:?}", orphan.findings);
}

// frob:ticket 01M9ZZN1VR5RXV8NKHA9DFRWW1
// frob:tests crates/grimble-bind/src/caps.rs::cap007
#[test]
fn branch_and_orphan_mode_with_no_ref_and_no_directory_fail_closed() {
    let accept = ticket_accept(&format!("ticket=\"{TK}\""));
    for mode in ["branch", "orphan"] {
        let b = bind_in_repo(&accept, &[("src/w.rs", WRITE)], &[], mode_toml(mode));
        assert_eq!(count(&b, "CAP007"), 1, "{mode}: {:?}", b.findings);
        assert!(msg(&b, "CAP007").contains("fails closed"), "{mode}");
        assert!(count(&b, "CAP001") >= 1, "{mode}: {:?}", b.findings);
    }
}
