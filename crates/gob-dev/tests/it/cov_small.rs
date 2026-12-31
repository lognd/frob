//! Vocabulary spellings: the kind and status words the cheat sheet prints.

use gob_dev::vocab::{Kind, Status};

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/gob-dev/src/vocab.rs::Kind.name
#[test]
fn each_vocabulary_kind_has_its_cheat_sheet_word() {
    let words: Vec<&str> = [
        Kind::Keyword,
        Kind::Property,
        Kind::Relation,
        Kind::Rule,
        Kind::Reason,
        Kind::GrlAtom,
    ]
    .into_iter()
    .map(Kind::name)
    .collect();
    assert_eq!(
        words,
        [
            "keyword", "property", "relation", "rule", "reason", "grl_atom"
        ]
    );
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/gob-dev/src/vocab.rs::Status.name
#[test]
fn each_vocabulary_status_has_its_cheat_sheet_word() {
    assert_eq!(Status::Adopted.name(), "adopted");
    assert_eq!(Status::Planned.name(), "planned");
    assert_eq!(Status::Removed.name(), "removed");
}
