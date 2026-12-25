//! VMOD023 `link-invalid` (links.md 4.2, K2): an unapproved link, a test-code end, a data-file end
//! (`not-an-edge`) and a link over an existing Must call path (`redundant`).

// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind(model_text: &str) -> Binding {
    bind_with(model_text, &[])
}

fn bind_with(model_text: &str, code: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    let model = ModelFiles::new().with_file("design/m.grmb", model_text.as_bytes().to_vec());
    for (rel, text) in [("design/m.grmb", model_text)].iter().chain(code.iter()) {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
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

fn repo(link: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ kind component; owns \"a/**\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\n{link}\n"
    )
}

const LINK: &str = "link q : queue { from \"a/p.py::publish\"; to \"a/c.py::consume\"; key \"jobs\"; assumed because=\"the broker routes jobs\" owner=lognd; }";

fn vmod023(b: &Binding) -> Vec<String> {
    b.findings
        .iter()
        .filter(|f| f.rule == "VMOD023")
        .map(|f| f.message.clone())
        .collect()
}

// frob:tests crates/grimble-bind/src/link_approval.rs::evaluate
#[test]
fn a_link_with_no_approval_row_is_unapproved() {
    let got = vmod023(&bind(&repo(LINK)));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("unapproved"), "{got:?}");
    assert!(
        got[0].contains("link:queue:a/p.py::publish:a/c.py::consume:jobs"),
        "{got:?}"
    );
}

// frob:tests crates/grimble-bind/src/link_approval.rs::evaluate
#[test]
fn a_link_ending_in_test_code_is_end_not_product() {
    let link = LINK.replace("a/p.py::publish", "tests/test_p.py::publish");
    let got = vmod023(&bind(&repo(&link)));
    assert!(got.iter().any(|m| m.contains("end-not-product")), "{got:?}");
}

// frob:tests crates/grimble-bind/src/link_approval.rs::vmod023_inapplicable
#[test]
fn a_model_without_links_has_no_vmod023_subject() {
    let got = vmod023(&bind(&repo("")));
    assert!(got.is_empty(), "{got:?}");
}

// frob:tests crates/grimble-bind/src/link_approval.rs::evaluate
#[test]
fn a_link_end_naming_a_data_file_is_not_an_edge() {
    for (from, to) in [
        ("a/state.json", "a/c.py::consume"),
        ("a/p.py::publish", "a/cache.SQLITE"),
    ] {
        let link = LINK
            .replace("a/p.py::publish", from)
            .replace("a/c.py::consume", to);
        let got = vmod023(&bind(&repo(&link)));
        assert!(got.iter().any(|m| m.contains("not-an-edge")), "{got:?}");
    }
}

// frob:tests crates/grimble-bind/src/link_approval.rs::evaluate
#[test]
fn code_ends_are_not_flagged_not_an_edge() {
    let got = vmod023(&bind(&repo(LINK)));
    assert!(!got.iter().any(|m| m.contains("not-an-edge")), "{got:?}");
    let sql = LINK.replace("a/c.py::consume", "a/trigger.sql");
    let got = vmod023(&bind(&repo(&sql)));
    assert!(!got.iter().any(|m| m.contains("not-an-edge")), "{got:?}");
}

const DIRECT: &[(&str, &str)] = &[
    ("a/__init__.py", ""),
    ("a/c.py", "def consume():\n    return 1\n"),
    (
        "a/p.py",
        "from a.c import consume\n\n\ndef publish():\n    return consume()\n",
    ),
];

const INDIRECT: &[(&str, &str)] = &[
    ("a/__init__.py", ""),
    ("a/c.py", "def consume():\n    return 1\n"),
    ("a/p.py", "def publish(q):\n    return q.send(1)\n"),
];

// frob:tests crates/grimble-bind/src/link_approval.rs::must_path
#[test]
fn a_link_over_a_direct_call_is_redundant() {
    let got = vmod023(&bind_with(&repo(LINK), DIRECT));
    assert!(got.iter().any(|m| m.contains("redundant")), "{got:?}");
}

// frob:tests crates/grimble-bind/src/link_approval.rs::must_path
#[test]
fn a_link_over_a_call_the_graph_cannot_see_is_not_redundant() {
    let got = vmod023(&bind_with(&repo(LINK), INDIRECT));
    assert!(!got.iter().any(|m| m.contains("redundant")), "{got:?}");
    assert!(got.iter().any(|m| m.contains("unapproved")), "{got:?}");
}

const REFLECTIVE: &[(&str, &str)] = &[
    ("a/__init__.py", ""),
    ("a/c.py", "def consume():\n    return 1\n"),
    (
        "a/p.py",
        "def publish(obj, name):\n    return getattr(obj, name)()\n",
    ),
];

// frob:tests crates/grimble-bind/src/link_approval.rs::unfounded
#[test]
fn a_reflect_link_from_a_function_with_a_dynamic_call_is_founded() {
    let link = LINK.replace(": queue", ": reflect");
    let got = vmod023(&bind_with(&repo(&link), REFLECTIVE));
    assert!(!got.iter().any(|m| m.contains("unfounded")), "{got:?}");
}

// frob:tests crates/grimble-bind/src/link_approval.rs::unfounded
#[test]
fn a_reflect_link_from_a_function_with_no_dynamic_call_is_unfounded() {
    let link = LINK.replace(": queue", ": reflect");
    let code: &[(&str, &str)] = &[
        ("a/__init__.py", ""),
        ("a/c.py", "def consume():\n    return 1\n"),
        ("a/p.py", "def publish():\n    return 1\n"),
    ];
    for l in [link.clone(), link.replace(": reflect", ": other")] {
        let got = vmod023(&bind_with(&repo(&l), code));
        assert!(got.iter().any(|m| m.contains("unfounded")), "{got:?}");
    }
}

// frob:tests crates/grimble-bind/src/link_approval.rs::unfounded
#[test]
fn unfounded_is_not_judged_for_a_queue_link_with_code() {
    let code: &[(&str, &str)] = &[
        ("a/__init__.py", ""),
        ("a/p.py", "def publish():\n    return 1\n"),
    ];
    let got = vmod023(&bind_with(&repo(LINK), code));
    assert!(!got.iter().any(|m| m.contains("unfounded")), "{got:?}");
}

// frob:tests crates/grimble-bind/src/link_approval.rs::unfounded
#[test]
fn unfounded_is_not_judged_for_another_mechanism() {
    let gone = LINK.replace(": queue", ": reflect");
    let got = vmod023(&bind_with(&repo(&gone), &[]));
    assert!(!got.iter().any(|m| m.contains("unfounded")), "{got:?}");
}
