//! FLOW017 `flow-double-drift` (language-v2.md L18): a `double`'s unit against the crossing callee.

// frob:ticket 01MACVB571YM1F9SA4MYJS39PD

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

fn fired<'b>(b: &'b Binding, rule: &str) -> Vec<&'b grimble_bind::BindFinding> {
    of(b, rule)
        .into_iter()
        .filter(|f| f.reason.is_none())
        .collect()
}

fn unresolved<'b>(b: &'b Binding, rule: &str) -> Vec<&'b grimble_bind::BindFinding> {
    of(b, rule)
        .into_iter()
        .filter(|f| f.reason.is_some())
        .collect()
}

/// A repository where `a/run.py` calls `b/svc.py::put` and `t/fake.py` is the double's unit.
fn repo(put: &str, fake: &str, double: &str) -> Binding {
    let model = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ kind component; owns \"a/**\"; }}\nnode b : trusted {{ kind component; owns \"b/**\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\nflow f : a calls b {{ sends Public; }}\n{double}\n"
    );
    bind(&[
        ("design/m.grmb", &model),
        ("a/__init__.py", ""),
        (
            "a/run.py",
            "from b.svc import put\n\n\ndef run():\n    return put(1)\n",
        ),
        ("b/__init__.py", ""),
        ("b/svc.py", put),
        ("t/fake.py", fake),
    ])
}

const DOUBLE: &str = "double fake_b { unit \"t/fake.py::put\"; stands_for f; }";

// frob:tests crates/grimble-bind/src/flow_double.rs::compare
#[test]
fn a_fake_with_a_different_return_type_fires_signature() {
    let b = repo(
        "def put(x: int) -> int:\n    return x\n",
        "def put(x: int) -> str:\n    return \"\"\n",
        DOUBLE,
    );
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("signature"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::compare
#[test]
fn a_fake_with_a_different_parameter_fires_signature() {
    let b = repo(
        "def put(x: int) -> int:\n    return x\n",
        "def put(x: str) -> int:\n    return 1\n",
        DOUBLE,
    );
    assert_eq!(fired(&b, "FLOW017").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::compare
#[test]
fn a_fake_that_matches_the_callee_is_clean() {
    let b = repo(
        "def put(x: int) -> int:\n    return x\n",
        "def put(x: int) -> int:\n    return 0\n",
        DOUBLE,
    );
    assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::compare
#[test]
fn an_unannotated_fake_is_unresolved_never_clean() {
    let b = repo(
        "def put(x: int) -> int:\n    return x\n",
        "def put(x):\n    return x\n",
        DOUBLE,
    );
    assert!(fired(&b, "FLOW017").is_empty(), "{:?}", b.findings);
    assert_eq!(unresolved(&b, "FLOW017").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::no_counterpart
#[test]
fn a_dynamic_fake_that_pairs_with_no_callee_is_unresolved_never_clean() {
    let b = repo(
        "def put(x: int) -> int:\n    return x\n",
        "from unittest.mock import MagicMock\n\n\ndef make() -> int:\n    return MagicMock()\n",
        "double fake_b { unit \"t/fake.py::make\"; stands_for f; }",
    );
    assert!(fired(&b, "FLOW017").is_empty(), "{:?}", b.findings);
    let u = unresolved(&b, "FLOW017");
    assert_eq!(u.len(), 1, "{:?}", b.findings);
    assert!(u[0].message.contains("no-counterpart"), "{}", u[0].message);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::no_counterpart
#[test]
fn a_fake_with_a_matching_unit_and_a_helper_is_clean() {
    let b = repo(
        "def put(x: int) -> int:\n    return x\n",
        "def helper() -> int:\n    return 1\n\n\ndef put(x: int) -> int:\n    return 0\n",
        "double fake_b { unit \"t/fake.py\"; stands_for f; }",
    );
    assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::double_units
#[test]
fn a_unit_that_selects_no_file_is_unresolved() {
    let b = repo(
        "def put(x: int) -> int:\n    return x\n",
        "",
        "double fake_b { unit \"t/none.py::put\"; stands_for f; }",
    );
    assert_eq!(unresolved(&b, "FLOW017").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::evaluate
#[test]
fn a_double_standing_for_a_unit_is_not_read() {
    let b = repo(
        "def put(x: int) -> int:\n    return x\n",
        "def put(x: str) -> int:\n    return 1\n",
        "double fake_b { unit \"t/fake.py::put\"; stands_for \"b/svc.py::put\"; }",
    );
    assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
}

/// A repository whose flow returns the contract `doc` (`b/types.py::Doc`) and whose fake declares
/// its own `Doc` with `fake_members`.
fn shape_repo(fake_members: &str) -> Binding {
    let model = "grimble = \"2\";\nmodule m;\nnode a : trusted { kind component; owns \"a/**\"; }\nnode b : trusted { kind component; owns \"b/**\"; }\nnode d : trusted { owns \"design/**\"; }\nflow f : a calls b { returns Data contract doc; }\ncontract doc { shape \"b/types.py::Doc\"; }\ndouble fake_b { unit \"t/fake.py::put\"; stands_for f; }\n";
    let fake =
        format!("class Doc:\n{fake_members}\n\n\ndef put(x: int) -> Doc:\n    return Doc()\n");
    bind(&[
        ("design/m.grmb", model),
        ("a/__init__.py", ""),
        (
            "a/run.py",
            "from b.svc import put\n\n\ndef run():\n    return put(1)\n",
        ),
        ("b/__init__.py", ""),
        (
            "b/types.py",
            "from dataclasses import dataclass\n\n\n@dataclass\nclass Doc:\n    state: str\n    n: int = 0\n",
        ),
        (
            "b/svc.py",
            "from b.types import Doc\n\n\ndef put(x: int) -> Doc:\n    return Doc('a')\n",
        ),
        ("t/fake.py", &fake),
    ])
}

// frob:tests crates/grimble-bind/src/flow_double.rs::shape
#[test]
fn a_fake_type_with_a_member_the_contract_lacks_fires_shape() {
    let b = shape_repo("    state: str\n    status: str\n");
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.starts_with("shape"), "{}", hits[0].message);
    assert!(hits[0].message.contains("status"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::shape
#[test]
fn a_fake_type_missing_a_required_member_fires_shape() {
    let b = shape_repo("    n: int\n");
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.contains("state"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::shape
#[test]
fn a_fake_type_with_the_contract_members_is_clean() {
    let b = shape_repo("    state: str\n    n: int = 0\n");
    assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::shape
#[test]
fn a_fake_type_with_no_readable_members_is_unresolved_never_clean() {
    let b = shape_repo("    pass\n");
    assert!(fired(&b, "FLOW017").is_empty(), "{:?}", b.findings);
    assert_eq!(unresolved(&b, "FLOW017").len(), 1, "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn a_fake_raising_an_error_the_real_never_raises_fires_error_invented() {
    let b = repo(
        "def put(x: int) -> int:\n    if x:\n        raise Gone('a')\n    return x\n",
        "def put(x: int) -> int:\n    raise Gone('a')\n    raise Boom('b')\n",
        DOUBLE,
    );
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.starts_with("error-invented"));
    assert!(hits[0].message.contains("Boom") && !hits[0].message.contains("Gone,"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn an_unknown_real_error_set_is_silent_for_error_invented() {
    let b = repo(
        "def put(x: int) -> int:\n    return other(x)\n",
        "def put(x: int) -> int:\n    raise Boom('b')\n",
        DOUBLE,
    );
    assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn a_fake_omitting_a_real_error_fires_error_missing() {
    let b = repo(
        "def put(x: int) -> int:\n    if x:\n        raise Gone('a')\n    raise Full('b')\n",
        "def put(x: int) -> int:\n    raise Gone('a')\n",
        DOUBLE,
    );
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.starts_with("error-missing"));
    assert!(hits[0].message.contains("Full"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn matching_errors_builtins_and_happy_path_fakes_are_clean() {
    let real =
        "def put(x: int) -> int:\n    if x:\n        raise Gone('a')\n    raise ValueError('v')\n";
    for fake in [
        "def put(x: int) -> int:\n    raise Gone('a')\n",
        "def put(x: int) -> int:\n    return x\n",
    ] {
        let b = repo(real, fake, DOUBLE);
        assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
    }
}

/// A Rust repository where `src/a/mod.rs` calls `src/b/mod.rs::put` and `src/t/mod.rs` is the double.
// frob:ticket 01MADXQHEJQ4AMQBT10SFK80PM
fn rs_repo(put: &str, fake: &str) -> Binding {
    let model = "grimble = \"2\";\nmodule m;\nnode a : trusted { kind component; owns \"src/a/**\"; }\nnode b : trusted { kind component; owns \"src/b/**\"; }\nnode d : trusted { owns \"design/**\"; }\nflow f : a calls b { sends Public; }\ndouble fake_b { unit \"src/t/mod.rs::put\"; stands_for f; }\n";
    bind(&[
        ("design/m.grmb", model),
        (
            "Cargo.toml",
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("src/lib.rs", "pub mod a;\npub mod b;\npub mod t;\n"),
        (
            "src/a/mod.rs",
            "use crate::b::put;\n\npub fn run() {\n    let _ = put(1);\n}\n",
        ),
        ("src/b/mod.rs", put),
        ("src/t/mod.rs", fake),
    ])
}

const RS_REAL: &str = "pub fn put(x: i32) -> Result<i32, E> {\n    if x == 0 {\n        return Err(E::Gone);\n    }\n    Ok(x)\n}\n";

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn a_rust_fake_returning_an_error_the_real_never_returns_fires_error_invented() {
    let b = rs_repo(
        RS_REAL,
        "pub fn put(x: i32) -> Result<i32, E> {\n    if x == 0 {\n        return Err(E::Gone);\n    }\n    Err(E::Boom(x))\n}\n",
    );
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.starts_with("error-invented"));
    assert!(hits[0].message.contains("Boom") && !hits[0].message.contains("Gone"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn a_rust_fake_omitting_a_real_error_fires_error_missing() {
    let b = rs_repo(
        "pub fn put(x: i32) -> Result<i32, E> {\n    if x == 0 {\n        return Err(E::Gone);\n    }\n    Err(E::Full)\n}\n",
        "pub fn put(x: i32) -> Result<i32, E> {\n    Err(E::Gone)\n}\n",
    );
    let hits = fired(&b, "FLOW017");
    assert_eq!(hits.len(), 1, "{:?}", b.findings);
    assert!(hits[0].message.starts_with("error-missing"));
    assert!(hits[0].message.contains("Full"));
}

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn an_open_rust_real_body_is_silent_for_error_invented() {
    let b = rs_repo(
        "pub fn put(x: i32) -> Result<i32, E> {\n    let v = other(x)?;\n    Ok(v)\n}\n",
        "pub fn put(x: i32) -> Result<i32, E> {\n    Err(E::Boom(x))\n}\n",
    );
    assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
}

// frob:tests crates/grimble-bind/src/flow_double.rs::errors
#[test]
fn a_rust_happy_path_fake_is_not_read_for_errors() {
    let b = rs_repo(
        RS_REAL,
        "pub fn put(x: i32) -> Result<i32, E> {\n    Ok(x)\n}\n",
    );
    assert!(of(&b, "FLOW017").is_empty(), "{:?}", b.findings);
}
