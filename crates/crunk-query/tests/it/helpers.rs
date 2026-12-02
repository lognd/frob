//! Free helpers of `crunk-query`: kind words and close-match ranking.

// frob:ticket 01M43ATCZXK3B3952GGEBT1ASJ

use crunk_query::{close_matches, kind_word};
use crunk_tokens::TokenKind;

// frob:tests crates/crunk-query/src/lib.rs::kind_word
#[test]
fn kind_word_is_kebab_case() {
    assert_eq!(kind_word(TokenKind::Color), "color");
    assert_eq!(kind_word(TokenKind::FontSize), "font-size");
}

// frob:tests crates/crunk-query/src/lib.rs::close_matches
#[test]
fn close_matches_prefers_substrings_and_drops_far_names() {
    let names = ["color-ink", "color-accent", "space-4", "zzzzzzzzzz"];
    let got = close_matches("color-ink", names.iter().copied());
    assert_eq!(got.first().map(String::as_str), Some("color-ink"));
    assert!(!got.iter().any(|n| n == "zzzzzzzzzz"));
}

// frob:tests crates/crunk-query/src/lib.rs::close_matches
#[test]
fn a_huge_query_finds_no_close_match_without_a_quadratic_table() {
    let wanted = "x".repeat(2_000_000);
    let got = close_matches(&wanted, ["color-ink", "space-4"].into_iter());
    assert!(got.is_empty(), "{got:?}");
}

// frob:tests crates/crunk-query/src/lib.rs::close_matches
#[test]
fn a_one_letter_typo_is_still_a_close_match() {
    let got = close_matches("color-inc", ["color-ink", "space-4"].into_iter());
    assert_eq!(got, ["color-ink"]);
}
