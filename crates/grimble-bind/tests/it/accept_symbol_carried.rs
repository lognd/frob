//! A symbol `at=` pin on a use carried across a call into another node silences exactly the use in
//! that symbol (a private free fn, a fn nested in `mod tests`), and a decided use is parked only by an
//! accept with no `reason=` (ticket 01MA0FCEBK7MC7STV32W98ZZSZ).

// frob:ticket 01MA0FCEBK7MC7STV32W98ZZSZ

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const CALLEE: &str = "use std::collections::hash_map::RandomState;\n\npub struct Repo;\n\nimpl Repo {\n    pub fn open() -> Result<Repo, ()> {\n        Ok(Repo)\n    }\n\n    pub fn commit_paths(&self, _r: &str) -> RandomState {\n        RandomState::new()\n    }\n}\n";

/// A second `Repo` with the same method: the receiver type no longer proves which one is called.
const OTHER: &str =
    "pub struct Repo;\n\nimpl Repo {\n    pub fn commit_paths(&self, _r: &str) {}\n}\n";

/// Uses on lines 5 (`helper`), 10 (`shipped`) and 19 (`tests.event_sourced`).
const CALLER: &str = "use b::repo::Repo;\n\nfn helper() {\n    let repo = Repo::open().unwrap();\n    repo.commit_paths(\"a\");\n}\n\npub fn shipped() {\n    let repo = Repo::open().unwrap();\n    repo.commit_paths(\"b\");\n}\n\n#[cfg(test)]\nmod tests {\n    use b::repo::Repo;\n\n    fn event_sourced() {\n        let repo = Repo::open().unwrap();\n        repo.commit_paths(\"c\");\n    }\n}\n";

const FILE: &str = "crates/a/src/w.rs";

fn at_model(at: &str, reason: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"crates/a/**\";\n  accept CAP001 atom=\"rng\" at=\"{at}\" {reason} owner=lognd until=2999-01-01 because=\"x\";\n}}\nnode b : trusted {{\n  owns \"crates/b/**\";\n  may rng because=\"x\";\n}}\n"
    )
}

fn bind(model_text: &str, ambiguous: bool) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    let files = [
        (
            "crates/b/Cargo.toml",
            "[package]\nname = \"b\"\nversion = \"0.1.0\"\n",
        ),
        (
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\n\n[dependencies]\nb = { path = \"../b\" }\n",
        ),
        ("crates/b/src/lib.rs", "pub mod other;\npub mod repo;\n"),
        ("crates/a/src/lib.rs", "mod w;\n"),
        ("crates/b/src/repo.rs", CALLEE),
        ("crates/b/src/other.rs", if ambiguous { OTHER } else { "" }),
        (FILE, CALLER),
    ];
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    std::fs::write(dir.path().join("design/model.grmb"), model_text).unwrap();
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

fn text(b: &Binding, rule: &str) -> String {
    b.findings
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| f.message.clone())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Pin `at` with `reason` and assert exactly the uses on `gone` lines are silenced, `kept` remain.
fn pins(at: &str, reason: &str, ambiguous: bool, gone: &[u32], kept: &[u32]) {
    let b = bind(&at_model(at, reason), ambiguous);
    let (c1, c9) = (text(&b, "CAP001"), text(&b, "CAP009"));
    assert!(c9.is_empty(), "`{at}` silenced nothing: {c9}\n{c1}");
    for l in gone {
        assert!(!c1.contains(&format!("{FILE}:{l} ")), "{at} left {l}: {c1}");
    }
    for l in kept {
        assert!(c1.contains(&format!("{FILE}:{l} ")), "{at} lost {l}: {c1}");
    }
}

const NONE: &str = "";
const UNRESOLVED: &str = "reason=\"unresolved-edge\"";

// frob:tests crates/grimble-bind/src/model.rs::silenced
#[test]
fn a_symbol_pin_on_a_private_fn_silences_its_decided_carried_use() {
    pins(&format!("{FILE}::helper"), NONE, false, &[5], &[10, 19]);
}

// frob:tests crates/grimble-bind/src/model.rs::silenced
#[test]
fn a_symbol_pin_on_a_fn_in_mod_tests_silences_its_decided_carried_use() {
    pins(
        &format!("{FILE}::tests.event_sourced"),
        NONE,
        false,
        &[19],
        &[5, 10],
    );
}

// frob:tests crates/grimble-bind/src/model.rs::silenced_undecided
#[test]
fn a_symbol_pin_silences_an_undecidable_carried_use_with_its_reason() {
    pins(
        &format!("{FILE}::helper"),
        UNRESOLVED,
        true,
        &[5],
        &[10, 19],
    );
    pins(
        &format!("{FILE}::tests.event_sourced"),
        UNRESOLVED,
        true,
        &[19],
        &[5, 10],
    );
}

// frob:tests crates/grimble-bind/src/model.rs::silenced
#[test]
fn a_wrong_symbol_pin_on_a_carried_use_still_silences_nothing() {
    for at in [format!("{FILE}::nope"), format!("{FILE}::event_sourced")] {
        let b = bind(&at_model(&at, NONE), false);
        assert_eq!(text(&b, "CAP009").lines().count(), 1, "{at}");
        assert!(text(&b, "CAP001").contains("3 use(s)"), "{at}");
    }
}

// frob:tests crates/grimble-bind/src/caps.rs::decided_hint
#[test]
fn a_reason_accept_never_parks_a_decided_use_and_the_finding_says_so() {
    let b = bind(&at_model(FILE, UNRESOLVED), false);
    assert_eq!(text(&b, "CAP009").lines().count(), 1, "{:?}", b.findings);
    let c1 = text(&b, "CAP001");
    assert!(c1.contains("3 use(s)"), "{c1}");
    assert!(c1.contains("no `reason=`"), "{c1}");
}
