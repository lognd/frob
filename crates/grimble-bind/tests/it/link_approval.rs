//! VMOD023 `link-invalid` (links.md 4.2, K2): an unapproved link and a test-code end.

// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind(model_text: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    let model = ModelFiles::new().with_file("design/m.grmb", model_text.as_bytes().to_vec());
    let p = dir.path().join("design/m.grmb");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, model_text).unwrap();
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
