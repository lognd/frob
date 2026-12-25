//! Grants on flows (language-v2.md 8, slice L10): FLOW011 op-against-verb, FLOW019 grant off the
//! flow, FLOW020 offer outside the surface, and the flow grant reaching its subject node.

// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// Bind a repository made of `files`; the model is `design/m.grmb`.
fn bind(files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    let mut model = ModelFiles::new();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        if std::path::Path::new(rel)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("grmb"))
        {
            model = model.with_file(rel, text.as_bytes().to_vec());
        }
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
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

fn of<'b>(b: &'b Binding, rule: &str) -> Vec<&'b grimble_bind::BindFinding> {
    b.findings.iter().filter(|f| f.rule == rule).collect()
}

fn model(a_extra: &str, flow: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ kind component; owns \"a/**\"; {a_extra}}}\nnode b : trusted {{ kind component; owns \"b/**\"; surface \"b/api.py::*\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\n{flow}\n"
    )
}

fn repo(m: &str) -> Vec<(&str, &str)> {
    vec![
        ("design/m.grmb", m),
        ("a/__init__.py", ""),
        ("a/api.py", "def route():\n    return 1\n"),
        ("a/inner.py", "def helper():\n    return 1\n"),
        ("b/__init__.py", ""),
        ("b/api.py", "def route():\n    return 1\n"),
    ]
}

fn run(a_extra: &str, flow: &str) -> Binding {
    bind(&repo(&model(a_extra, flow)))
}

// frob:tests crates/grimble-bind/src/flow_grants.rs::op_against_verb
#[test]
fn a_reads_flow_with_a_state_changing_grant_fires() {
    let f = run("", "flow f : a reads b { sends Public; may fs.write; }");
    let hits = of(&f, "FLOW011");
    assert_eq!(hits.len(), 1, "{:?}", f.findings);
    assert!(
        hits[0].message.contains("op-against-verb"),
        "{}",
        hits[0].message
    );
}

// frob:tests crates/grimble-bind/src/flow_grants.rs::op_against_verb
#[test]
fn a_reads_flow_with_a_bare_parent_atom_fires() {
    // a bare parent atom contains a write child
    let f = run("", "flow f : a reads b { sends Public; may fs; }");
    assert_eq!(of(&f, "FLOW011").len(), 1);
}

// frob:tests crates/grimble-bind/src/flow_grants.rs::op_against_verb
#[test]
fn a_reads_flow_with_a_read_grant_is_clean() {
    let f = run("", "flow f : a reads b { sends Public; may fs.read; }");
    assert!(of(&f, "FLOW011").is_empty(), "{:?}", of(&f, "FLOW011"));
}

// frob:tests crates/grimble-bind/src/flow_grants.rs::op_against_verb
#[test]
fn a_writes_flow_with_only_read_grants_fires_and_a_calls_flow_is_never_checked() {
    let f = run(
        "",
        "flow f : a writes b { sends Public; may fs.read; may env.read; }",
    );
    assert_eq!(of(&f, "FLOW011").len(), 1, "{:?}", f.findings);
    let f = run(
        "",
        "flow f : a writes b { sends Public; may fs.read; may fs.write; }",
    );
    assert!(of(&f, "FLOW011").is_empty());
    let f = run("", "flow f : a calls b { sends Public; may fs.write; }");
    assert!(of(&f, "FLOW011").is_empty());
}

// frob:tests crates/grimble-bind/src/flow_grants.rs::op_against_verb
#[test]
fn a_flow_grant_of_an_unnamed_atom_is_unresolved_not_clean() {
    let f = run("", "flow f : a reads b { sends Public; may zzz.unknown; }");
    let hits = of(&f, "FLOW011");
    assert!(hits.iter().any(|h| h.reason.is_some()), "{:?}", f.findings);
}

// frob:tests crates/grimble-bind/src/model.rs::Model
#[test]
fn a_flow_grant_is_the_grant_of_its_subject_node() {
    let f = run("", "flow f : a writes b { sends Public; may fs.write; }");
    // the subject node `a` holds the grant, so CAP001 judges it as a node grant
    assert!(
        f.cells
            .iter()
            .any(|c| c.node.ends_with('a') && c.atom == "fs.write"),
        "{:?}",
        f.cells
    );
}

// frob:tests crates/grimble-bind/src/flow_grants.rs::grant_off_flow
#[test]
fn a_node_grant_naming_a_declared_node_fires_and_a_foreign_object_is_clean() {
    let f = run(
        "may process.spawn(program=\"b\") because=\"x\"; ",
        "flow f : a calls b { sends Public; }",
    );
    let hits = of(&f, "FLOW019");
    assert_eq!(hits.len(), 1, "{:?}", f.findings);
    assert!(
        hits[0].message.contains("belongs on the flow"),
        "{}",
        hits[0].message
    );
    assert!(
        hits[0].message.contains("write it in flow"),
        "{}",
        hits[0].message
    );
    assert!(!hits[0].message.contains("no node named"));
    let f = run(
        "may process.spawn(program=\"git\") because=\"x\"; ",
        "flow f : a calls b { sends Public; }",
    );
    assert!(of(&f, "FLOW019").is_empty());
}

// frob:tests crates/grimble-bind/src/flow_grants.rs::grant_off_flow
// frob:tests crates/grimble-bind/src/model.rs::collect
#[test]
fn a_slot_value_naming_a_node_by_its_key_fires_and_an_unrelated_value_is_clean() {
    let m = |extra: &str, prog: &str| {
        let text = model(
            &format!("may process.spawn(program=\"{prog}\") because=\"x\"; "),
            "flow f : a calls b { sends Public; }",
        )
        .replace(
            "node b : trusted { ",
            &format!("node b : trusted {{ {extra}"),
        );
        bind(&repo(&text))
    };
    let f = m("key \"b-bin\"; ", "b-bin");
    assert_eq!(of(&f, "FLOW019").len(), 1, "{:?}", f.findings);
    let f = m("", "b-bin");
    assert!(of(&f, "FLOW019").is_empty(), "{:?}", f.findings);
    let f = m("key \"other\"; ", "b-bin");
    assert!(of(&f, "FLOW019").is_empty(), "{:?}", f.findings);
}

// frob:tests crates/grimble-bind/src/flow_grants.rs::grant_off_flow
#[test]
fn a_wildcard_object_that_could_name_a_node_is_unresolved_never_no_node_named() {
    let f = run(
        "may process.spawn(program=\"*\") because=\"x\"; ",
        "flow f : a calls b { sends Public; }",
    );
    let hits = of(&f, "FLOW019");
    assert_eq!(hits.len(), 1, "{:?}", f.findings);
    assert!(hits[0].reason.is_some());
    assert!(!hits[0].message.contains("no node named"));
}

// frob:tests crates/grimble-bind/src/flow_grants.rs::offer_outside_surface
#[test]
fn an_offer_outside_the_surface_fires() {
    let outside = "surface \"a/api.py::*\"; offers net.listen via \"a/inner.py::helper\"; ";
    let f = run(outside, "flow f : a calls b { sends Public; }");
    let hits = of(&f, "FLOW020");
    assert_eq!(hits.len(), 1, "{:?}", f.findings);
    assert!(
        hits[0].message.contains("outside its `surface`"),
        "{}",
        hits[0].message
    );
}

// frob:tests crates/grimble-bind/src/flow_grants.rs::offer_outside_surface
#[test]
fn an_offer_inside_the_surface_is_clean() {
    let inside = "surface \"a/api.py::*\"; offers net.listen via \"a/api.py::route\"; ";
    let f = run(inside, "flow f : a calls b { sends Public; }");
    assert!(of(&f, "FLOW020").is_empty(), "{:?}", of(&f, "FLOW020"));
}
