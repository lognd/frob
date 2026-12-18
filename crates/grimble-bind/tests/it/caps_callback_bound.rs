//! Declared callback bounds (docs/design/grimble/callback-bounds.md): a `callback P bound ...` row
//! lets a call through a function parameter contribute exactly the declared atoms to the invoker,
//! is verified against every creation site the checker can see, and stays a reported unverified
//! claim where it cannot see them.

// frob:ticket 01MA47BVQD5JWEAD49N429W1R8

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const RUN: &str = "pub fn run(f: fn()) {\n    f();\n}\n";
const OPAQUE: &str = "unbounded-effect/opaque-value";
const EXCEEDS: &str = "unbounded-effect/callback-bound";

fn bind(src: &str, extra: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("src/lib.rs"), src).unwrap();
    let model = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  {extra}\n}}\n"
    );
    std::fs::write(dir.path().join("design/model.grmb"), &model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new().with_file("design/model.grmb", model.into_bytes());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &mf,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

fn naming(b: &Binding, needle: &str) -> Vec<String> {
    b.findings
        .iter()
        .filter(|f| f.rule == "CAP001" && f.message.contains(needle))
        .map(|f| f.message.clone())
        .collect()
}

fn row(param: &str, atoms: &str) -> String {
    format!("callback {param} bound {atoms} at \"src/lib.rs::run\" because=\"test\";")
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::scan_function_values
#[test]
fn a_none_bound_makes_the_call_contribute_nothing() {
    let src = format!("{RUN}pub fn go() {{\n    run(|| ());\n}}\n");
    let b = bind(&src, &row("f", "none"));
    assert!(naming(&b, OPAQUE).is_empty(), "{:?}", b.findings);
    assert!(naming(&b, EXCEEDS).is_empty(), "{:?}", b.findings);
    assert!(
        b.findings
            .iter()
            .all(|f| f.severity != gob_rules::Severity::Error),
        "nothing is charged to the invoker: {:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::scan_function_values
#[test]
fn a_bound_with_atoms_contributes_exactly_those_to_the_invoker() {
    let src = format!("{RUN}pub fn go() {{\n    run(|| ());\n}}\n");
    let b = bind(&src, &row("f", "fs.write"));
    let m = naming(&b, "fs.write");
    assert!(
        m.iter().any(|m| m.contains("callback bound of run")),
        "the invoker carries the declared atom: {m:?}"
    );
    assert!(naming(&b, OPAQUE).is_empty(), "{:?}", b.findings);
    let granted = bind(&src, &format!("may fs.write;\n  {}", row("f", "fs.write")));
    assert!(
        naming(&granted, "callback bound of run").is_empty(),
        "a grant at the invoker clears it"
    );
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::verify_bounds
#[test]
fn a_closure_creator_that_exceeds_the_bound_is_an_error() {
    let src = format!(
        "{RUN}pub fn go() {{\n    run(|| {{\n        std::fs::write(\"x\", \"y\").unwrap();\n    }});\n}}\n"
    );
    let b = bind(&src, &row("f", "none"));
    let m = naming(&b, EXCEEDS);
    assert!(
        m.iter().any(|m| m.contains("fs.write")),
        "the creator's excess is named: {m:?}"
    );
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::verify_bounds
#[test]
fn a_creator_within_the_bound_is_not_a_finding() {
    let src = format!(
        "{RUN}pub fn go() {{\n    run(|| {{\n        std::fs::write(\"x\", \"y\").unwrap();\n    }});\n}}\n"
    );
    let b = bind(&src, &row("f", "fs.write"));
    assert!(naming(&b, EXCEEDS).is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::verify_bounds
#[test]
fn a_fn_item_creator_that_exceeds_the_bound_is_an_error() {
    let src = format!(
        "{RUN}fn writer() {{\n    std::fs::write(\"x\", \"y\").unwrap();\n}}\npub fn go() {{\n    run(writer);\n}}\n"
    );
    let b = bind(&src, &row("f", "none"));
    assert!(
        naming(&b, EXCEEDS).iter().any(|m| m.contains("fs.write")),
        "{:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::emit_bound_notes
#[test]
fn a_site_the_checker_cannot_see_is_an_unverified_note_not_a_silent_accept() {
    let src = format!("{RUN}pub fn go(g: fn()) {{\n    run(g);\n}}\n");
    let b = bind(&src, &row("f", "none"));
    let m = naming(&b, "unverified callback bound");
    assert!(m.iter().any(|m| m.contains("`f` of `run`")), "{m:?}");
    assert!(
        b.findings
            .iter()
            .any(|f| f.message.contains("unverified callback bound")
                && f.severity == gob_rules::Severity::Unresolved),
        "{:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/caps/silent.rs::scan_function_values
#[test]
fn an_unbounded_parameter_keeps_its_opaque_value_finding() {
    let src = format!("{RUN}pub fn go() {{\n    run(|| ());\n}}\n");
    let b = bind(&src, &row("other", "none"));
    assert!(!naming(&b, OPAQUE).is_empty(), "{:?}", b.findings);
}
