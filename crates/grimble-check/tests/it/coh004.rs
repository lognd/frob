//! COH004 verdicts over disjoint-vocabulary and single-vocabulary fixtures.

// frob:ticket 01M4CXSTHZXVBMWSTRCBH9BHQ5

use gob_ir::{NodeId, Operator, Universal};
use gob_symbols::fold_file;
use gob_walk::{Digest, FileEntry, LanguageHint};
use grimble_check::coh004::{Coh004, Coh004Options, coh004, split_words};

fn verdict(path: &str, text: &str) -> Coh004 {
    let entry = FileEntry {
        path: path.to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path(path),
    };
    let folded = fold_file(&entry, text).expect("fold");
    let unit: NodeId = folded
        .term
        .ids()
        .find(|&i| {
            matches!(folded.term.node(i).op(), Operator::Universal(Universal::Unit { kind, .. }) if kind == "function")
                && folded.term.node(i).name() == Some("f")
        })
        .expect("function f");
    coh004(&folded.term, unit, &Coh004Options::default())
}

fn assert_fire(v: Coh004) {
    let Coh004::Advisory { clusters } = v else {
        panic!("expected Advisory, got {v:?}")
    };
    assert_eq!(clusters.len(), 2, "{clusters:?}");
    assert_ne!(
        cluster_of(&clusters, "invoice"),
        cluster_of(&clusters, "packet")
    );
    assert!(
        cluster_of(&clusters, "invoice").is_some() && cluster_of(&clusters, "packet").is_some()
    );
}

/// The index of the cluster holding `word`, if any.
fn cluster_of(clusters: &[Vec<String>], word: &str) -> Option<usize> {
    clusters.iter().position(|c| c.iter().any(|x| x == word))
}

// frob:tests crates/grimble-check/src/coh004.rs::coh004
#[test]
fn coh004_python_fire() {
    assert_fire(verdict(
        "fire.py",
        include_str!("../fixtures/coh004/fire.py"),
    ));
}

// frob:tests crates/grimble-check/src/coh004.rs::coh004
#[test]
fn coh004_python_clean() {
    assert_eq!(
        verdict("clean.py", include_str!("../fixtures/coh004/clean.py")),
        Coh004::Clean
    );
}

// frob:tests crates/grimble-check/src/coh004.rs::coh004
#[test]
fn coh004_rust_fire() {
    assert_fire(verdict(
        "fire.rs",
        include_str!("../fixtures/coh004/fire.rs"),
    ));
}

// frob:tests crates/grimble-check/src/coh004.rs::coh004
#[test]
fn coh004_rust_clean() {
    assert_eq!(
        verdict("clean.rs", include_str!("../fixtures/coh004/clean.rs")),
        Coh004::Clean
    );
}

// frob:ticket 01M97NZ8THE3YDBS9Y8W6H89RJ
// frob:tests crates/grimble-check/src/coh004.rs::coh004
#[test]
fn coh004_attribute_text_is_not_vocabulary() {
    assert_eq!(
        verdict("attr.rs", include_str!("../fixtures/coh004/attr.rs")),
        Coh004::Clean
    );
}

// frob:tests crates/grimble-check/src/coh004.rs::split_words
#[test]
fn split_words_handles_snake_and_camel() {
    assert_eq!(
        split_words("read_packet_buffer"),
        ["read", "packet", "buffer"]
    );
    assert_eq!(split_words("invoiceTotal"), ["invoice", "total"]);
    assert_eq!(split_words("HTTPServer"), ["http", "server"]);
}

// frob:tests crates/grimble-check/src/coh004.rs::Coh004Options
#[test]
fn options_from_coh_table_apply_floor_and_stop_words() {
    use grimble_check::config::CohTable;
    let table = CohTable {
        vocab_min_cluster_words: 4,
        vocab_stop_words: vec!["zorp".to_owned()],
        ..CohTable::default()
    };
    let opts = Coh004Options::from(&table);
    assert_eq!(opts.min_cluster_words, 4);
    assert!(opts.stop_words.iter().any(|w| w == "zorp"));
    assert!(opts.stop_words.len() > 1);
}

// frob:ticket 01M98RNBDYXWRWKJQKZTM09G72
// frob:tests crates/grimble-check/src/coh004.rs::Coh004Options.default
#[test]
fn primitive_type_and_keyword_words_are_not_vocabulary() {
    let text = "fn f(order: Order, sock: Sock) {\n    let mut n: usize = order.line_total;\n    order.seal_total(n);\n    let p = sock.read_packet();\n    sock.send_packet(p);\n}\n";
    let Coh004::Advisory { clusters } = verdict("pad.rs", text) else {
        panic!("two vocabularies")
    };
    assert!(
        clusters
            .iter()
            .flatten()
            .all(|w| w != "usize" && w != "mut"),
        "{clusters:?}"
    );
}
