//! The allowlist spelling of each walk gap kind.

use gob_cli::GapKind;

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/gob-cli/src/walk.rs::GapKind.word
#[test]
fn each_gap_kind_has_its_allowlist_word_and_reads_back() {
    for (kind, word) in [
        (GapKind::DeadEnd, "dead-end"),
        (GapKind::Loop, "loop"),
        (GapKind::Usage, "usage"),
    ] {
        assert_eq!(kind.word(), word);
        assert_eq!(GapKind::from_word(word), Some(kind));
    }
    assert_eq!(GapKind::from_word("nonsense"), None);
}
