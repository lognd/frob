//! `never NODE uses ATOM except via SEL` (CLAIM004 excuses the route, CLAIM006 `carve-unused`) and
//! premise `E1` of the dependency claims (CLAIM003), language-v2 slice L6.

// frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind_model(text: &str, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (rel, body) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }
    std::fs::write(dir.path().join("design/model.grmb"), text).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes().to_vec());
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

/// `(rule, certain)` of every finding of `rule`.
fn of(b: &Binding, rule: &str) -> Vec<(String, bool)> {
    b.findings
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| (f.message.clone(), f.reason.is_none()))
        .collect()
}

fn model(claim: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/a/**\";\n  may fs.write;\n}}\nnode b : trusted {{\n  owns \"src/b/**\";\n  may fs.write;\n}}\nclaim c {{\n  {claim}\n}}\n"
    )
}

const WRITE: &str = "pub fn write() {\n    let _ = std::fs::write(\"x\", \"y\");\n}\n";
const IDLE: &str = "pub fn idle() -> u32 {\n    1\n}\n";

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_use_inside_the_carve_out_is_the_allowed_route() {
    let m = model("never a uses fs.write except via \"src/a/store.rs\";");
    let b = bind_model(&m, &[("src/a/store.rs", WRITE), ("src/a/x.rs", IDLE)]);
    assert!(of(&b, "CLAIM004").is_empty(), "{:?}", of(&b, "CLAIM004"));
    assert!(of(&b, "CLAIM006").is_empty(), "{:?}", of(&b, "CLAIM006"));
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_use_outside_the_carve_out_refutes_the_claim() {
    let m = model("never a uses fs.write except via \"src/a/store.rs\";");
    let b = bind_model(&m, &[("src/a/store.rs", WRITE), ("src/a/x.rs", WRITE)]);
    let f = of(&b, "CLAIM004");
    assert!(
        f.iter()
            .any(|(m, c)| *c && m.contains("src/a/x.rs") && m.contains("except via")),
        "{f:?}"
    );
    assert!(of(&b, "CLAIM006").is_empty());
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_use_carried_through_the_carve_out_is_excused() {
    let m = model("never a uses fs.write except via \"src/b/**\";");
    let b = bind_model(
        &m,
        &[
            ("src/b/store.rs", WRITE),
            (
                "src/a/x.rs",
                "use crate::b::store::write;\n\npub fn go() {\n    write();\n}\n",
            ),
        ],
    );
    assert!(of(&b, "CLAIM004").is_empty(), "{:?}", of(&b, "CLAIM004"));
    assert!(of(&b, "CLAIM006").is_empty(), "{:?}", of(&b, "CLAIM006"));
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_carve_out_nothing_needs_is_claim006() {
    let m = model("never a uses fs.write except via \"src/a/store.rs\";");
    let b = bind_model(&m, &[("src/a/store.rs", IDLE), ("src/a/x.rs", IDLE)]);
    let f = of(&b, "CLAIM006");
    assert!(f.iter().any(|(_, c)| *c), "{f:?}");
    assert!(of(&b, "CLAIM004").is_empty());
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_carve_out_whose_use_is_only_a_may_use_is_unresolved_never_a_finding() {
    let m = model("never a uses net.connect(\"api.example.com:443\") except via \"src/a/x.rs\";");
    let b = bind_model(
        &m,
        &[(
            "src/a/x.rs",
            "pub fn go(h: &str) {\n    let _ = std::net::TcpStream::connect(h);\n}\n",
        )],
    );
    let f = of(&b, "CLAIM006");
    assert!(!f.is_empty() && f.iter().all(|(_, c)| !*c), "{f:?}");
}

// frob:tests crates/grimble-bind/src/dep_claims.rs::evaluate
#[test]
fn a_dependency_claim_over_a_node_with_an_unplaced_edge_is_claim003() {
    let m = model("never a depends on b;");
    let b = bind_model(
        &m,
        &[
            ("src/a/__init__.py", ""),
            (
                "src/a/x.py",
                "def route(client):\n    return client.open_session()\n",
            ),
            ("src/b/__init__.py", ""),
            (
                "src/b/y.py",
                "class S:\n    def open_session(self):\n        return 1\n",
            ),
        ],
    );
    let f = of(&b, "CLAIM003");
    assert!(
        f.iter().any(|(m, c)| !*c && m.contains("edge-closed")),
        "{f:?}"
    );
}

// frob:ticket 01MAFBSYVE3CB8Y3VM60Q6QT2T
// frob:tests crates/grimble-bind/src/dep_claims.rs::evaluate
#[test]
fn an_unplaced_edge_that_cannot_end_in_the_object_leaves_the_claim_closed() {
    let m = model("never a depends on b;");
    let b = bind_model(
        &m,
        &[
            ("src/a/__init__.py", ""),
            (
                "src/a/x.py",
                "def route(client):\n    return client.open_session()\n",
            ),
            ("src/b/y.rs", IDLE),
        ],
    );
    // the Python call names no Rust code, and b owns only Rust
    assert!(of(&b, "CLAIM003").is_empty(), "{:?}", of(&b, "CLAIM003"));
}

// frob:tests crates/grimble-bind/src/dep_claims.rs::evaluate
#[test]
fn a_dependency_claim_over_readable_nodes_holds_with_no_finding() {
    let m = model("never a depends on b;");
    let b = bind_model(&m, &[("src/a/x.rs", IDLE), ("src/b/y.rs", IDLE)]);
    assert!(of(&b, "CLAIM003").is_empty(), "{:?}", of(&b, "CLAIM003"));
}

// frob:tests crates/grimble-bind/src/model.rs::load
#[test]
fn never_and_only_via_sentences_are_derived_critical() {
    let m = format!(
        "{}claim d {{\n  never a flows to b;\n}}\n",
        model("never a uses fs.write;")
    );
    let files = ModelFiles::new().with_file("design/model.grmb", m.as_bytes().to_vec());
    let loaded = grimble_bind::model::load(&files);
    let crit = |n: &str| {
        loaded
            .entities
            .get(&format!("claim/{n}"))
            .map(|e| (e.derived_critical, e.critical))
    };
    assert_eq!(crit("c"), Some((true, true)));
    assert_eq!(crit("d"), Some((true, true)));
}
