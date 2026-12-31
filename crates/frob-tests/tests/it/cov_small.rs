//! The line that says where a run summary went.

use frob_evidence::summary::{Counts, Header, Source};
use frob_tests::summary_verb::written_note;

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/frob-tests/src/summary_verb.rs::written_note
#[test]
fn the_written_note_names_the_digest_counts_source_and_commit() {
    let header = Header {
        commit: "c0ffee0123456789abcdef".to_owned(),
        tree: "t".to_owned(),
        suite: "nextest".to_owned(),
        platform: "x86_64-windows".to_owned(),
        toolchain: "unknown".to_owned(),
        source: Source::Local,
        digest: "d1g3st0123456789abcdef".to_owned(),
        uri: "dir:x".to_owned(),
        counts: Counts {
            pass: 3,
            fail: 1,
            skip: 1,
            flaky: 0,
        },
        partial: false,
        recorded_at: "2026-01-01T00:00:00Z".to_owned(),
    };
    let note = written_note(&header);
    assert!(
        note.contains("run summary d1g3st012345 (5 tests, source "),
        "{note}"
    );
    assert!(note.contains("at c0ffee012345;"), "{note}");
    assert!(
        note.ends_with("frob test show --commit c0ffee012345`"),
        "{note}"
    );
}
