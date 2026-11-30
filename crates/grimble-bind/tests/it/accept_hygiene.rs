//! An `accept` of a capability rule must silence something and must not be expired
//! (audit 16 F3, ticket ~39CKVKD): unused is CAP009, expired is CAP007.

// frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const WRITE: &str = "pub fn go(p: &str) {\n    let _ = std::fs::write(p, \"x\");\n}\n";

fn bind_with(model_text: &str, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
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
