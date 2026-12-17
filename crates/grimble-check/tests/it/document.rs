//! `grimble-check` on its own: the compute digest and the shape of the document.

use std::path::Path;

use grimble_check::config::{ComputeTable, blake3_tagged, compute_digest};
use grimble_check::{CheckOptions, run, sibling_document};

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// frob:tests crates/gob-config/src/compute.rs::ComputeTable
#[test]
fn the_default_compute_digest_is_the_blake3_of_the_canonical_object() {
    let table = gob_config_default();
    assert_eq!(
        table.canonical_json(),
        r#"{"dynamic_calls":"warn-unresolved","effects":"warn-unresolved","expansion_steps":1000,"normalization":"warn-unresolved","notebook_order":"warn-unresolved","public_signatures":"warn-unresolved"}"#
    );
    // Recomputed independently with python blake3 over the same bytes.
    assert_eq!(
        compute_digest(&table),
        "blake3:d2159af7d6267882f0176e553b7db75cd7ce68c9d1cd6dcc2b9a3a35a059f5eb"
    );
    assert_eq!(
        blake3_tagged(b"[]"),
        "blake3:d53d18c23212ea7b6300594bb89bce60218f6eff2b9d628b8cc42d3e79bbd5ab"
    );
}

fn gob_config_default() -> ComputeTable {
    let dir = tempfile::tempdir().unwrap();
    ComputeTable::load_for_product(dir.path(), "grimble")
        .unwrap()
        .0
}

// frob:tests crates/gob-config/src/compute.rs::ComputeTable
#[test]
fn the_host_config_or_standalone_grimble_toml_gives_the_compute_knobs() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "frob.toml", "[compute]\nexpansion_steps = 7\n");
    let (table, source) = ComputeTable::load_for_product(dir.path(), "grimble").unwrap();
    assert_eq!((table.expansion_steps, source), (7, "frob"));
    std::fs::remove_file(dir.path().join("frob.toml")).unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[compute]\nexpansion_steps = 5\n",
    );
    let (table, source) = ComputeTable::load_for_product(dir.path(), "grimble").unwrap();
    assert_eq!((table.expansion_steps, source), (5, "grimble"));
    assert_ne!(
        compute_digest(&table),
        compute_digest(&gob_config_default())
    );
}

// frob:tests crates/grimble-check/src/sibling.rs::sibling_document
#[test]
fn the_document_lists_the_languages_the_walk_saw() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "grimble.toml", "");
    write(dir.path(), "src/lib.rs", "pub fn f() {}\n");
    write(dir.path(), "README.md", "# t\n");
    let doc = sibling_document(&run(dir.path(), &CheckOptions::default()).unwrap());
    let langs: Vec<&str> = doc["fidelity"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["language"].as_str().unwrap())
        .collect();
    assert_eq!(langs, ["grmb", "markdown", "opaque", "rust"]);
    assert_eq!(doc["invocation"]["root"], ".");
    assert!(doc["bindings"].as_array().unwrap().is_empty());
}

fn rules_of(doc: &serde_json::Value) -> Vec<String> {
    doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["rule"].as_str().unwrap().to_owned())
        .collect()
}

// frob:ticket 01M3ZP159QB9VT8D4MBB5XVMKR
// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn only_the_declared_roots_tree_is_the_model_and_an_orphan_warns() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/model.grmb\"]\n",
    );
    write(
        dir.path(),
        "design/model.grmb",
        "grimble = \"2\";\nmodule m;\nnode a : trusted { }\n",
    );
    write(
        dir.path(),
        "design/extra.grmb",
        "grimble = \"2\";\nmodule extra;\nnode ghost : trusted { }\n",
    );
    let r = run(dir.path(), &CheckOptions::default()).unwrap();
    let doc = sibling_document(&r);
    let rules = rules_of(&doc);
    assert!(rules.contains(&"MDL019".to_owned()), "{rules:?}");
    let names: Vec<String> = doc["entities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["name"].to_string())
        .collect();
    assert!(names.iter().all(|n| !n.contains("ghost")), "{names:?}");
    assert!(names.iter().any(|n| n.contains('a')), "{names:?}");
}

// frob:ticket 01M3ZP159QB9VT8D4MBB5XVMKR
// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn a_climbing_include_without_the_marker_is_an_mdl_error_and_no_root_is_required() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/model.grmb\"]\n",
    );
    write(
        dir.path(),
        "design/model.grmb",
        "grimble = \"2\";\nmodule m;\ninclude \"sub/a.grmb\";\n",
    );
    write(
        dir.path(),
        "design/sub/a.grmb",
        "grimble = \"2\";\npart of m;\ninclude \"../shared.grmb\";\n",
    );
    write(
        dir.path(),
        "design/shared.grmb",
        "grimble = \"2\";\npart of m;\n",
    );
    let doc = sibling_document(&run(dir.path(), &CheckOptions::default()).unwrap());
    assert!(rules_of(&doc).contains(&"MDL020".to_owned()));

    write(dir.path(), "grimble.toml", "[grimble]\nmodels = []\n");
    let doc = sibling_document(&run(dir.path(), &CheckOptions::default()).unwrap());
    let f = doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["rule"] == "MDL021")
        .expect("MDL021");
    assert_eq!(f["severity"], "unresolved");
    assert_eq!(f["required"]["rule"], "MDL021");
}

// frob:ticket 01M4FGYEWFAA9K4AHNCTV4NG4F
// frob:tests crates/grimble-check/src/model_view.rs::ModelView
#[test]
fn a_template_parses_and_its_excuses_are_listed_with_their_source() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/model.grmb\"]\n",
    );
    write(
        dir.path(),
        "design/model.grmb",
        "grimble = \"2\";\nmodule m;\n\
         template gen_proto {\n  exempt net.listen\n    for kind(function) & lang(rust)\n    because=\"stubs never bind\";\n}\n",
    );
    let doc = sibling_document(&run(dir.path(), &CheckOptions::default()).unwrap());
    assert!(
        !rules_of(&doc).iter().any(|r| r.starts_with("MDL")),
        "{:?}",
        rules_of(&doc)
    );
    let rows = doc["template_excuses"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["template"], "gen_proto");
    assert_eq!(rows[0]["atom"], "net.listen");
    assert_eq!(rows[0]["because"], "stubs never bind");
    assert_eq!(rows[0]["source"], "model:gen_proto");
    assert!(rows[0]["selector"].as_str().unwrap().contains("lang(rust)"));
}

// frob:ticket 01M4FGYEWFAA9K4AHNCTV4NG4F
// frob:tests crates/grimble-check/src/product.rs::Grimble
#[test]
fn a_template_excuse_without_because_is_mdl008() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "grimble.toml",
        "[grimble]\nmodels = [\"design/model.grmb\"]\n",
    );
    write(
        dir.path(),
        "design/model.grmb",
        "grimble = \"2\";\nmodule m;\ntemplate t {\n  exempt net.listen for lang(rust);\n}\n",
    );
    let doc = sibling_document(&run(dir.path(), &CheckOptions::default()).unwrap());
    assert!(rules_of(&doc).contains(&"MDL008".to_owned()));
    assert!(!rules_of(&doc).contains(&"MDL000".to_owned()));
}
