//! The vocabulary registry against the docs and the fixtures (docs/reference/vocabulary.md).
// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2

use std::path::{Path, PathBuf};

use gob_dev::vocab;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
// frob:tests crates/gob-dev/src/vocab.rs::drift
#[test]
fn the_registry_has_no_drift() {
    let root = root();
    let rows = vocab::rows(&root).expect("rows");
    let doc = std::fs::read_to_string(root.join(vocab::LANGUAGE_DOC)).expect("LANGUAGE.md");
    let docs = vocab::doc_rows(&doc, vocab::LANGUAGE_DOC);
    let catalog = gob_plan::catalog::render();
    let findings = vocab::drift(&rows, &docs, &catalog, &vocab::fixture_text(&root));
    assert!(
        findings.is_empty(),
        "vocabulary drift ({}):\n{}",
        findings.len(),
        findings.join("\n")
    );
}

// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
#[test]
fn every_word_has_a_known_concept_group() {
    let rows = vocab::rows(&root()).expect("rows");
    assert!(rows.len() > 150, "registry looks empty: {}", rows.len());
    let bare: Vec<&str> = rows
        .iter()
        .filter(|r| r.concept_group.is_empty())
        .map(|r| r.word.as_str())
        .collect();
    assert!(bare.is_empty(), "rows without a group: {bare:?}");
}
