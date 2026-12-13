//! Quote-stripping helpers. The variants differ on purpose (matching pair, loose pair, every
//! quote at the edge, blind first/last character) because callers lex different literals.

/// `s` without one surrounding pair of identical quotes drawn from `quotes`, else `s` unchanged.
/// A lone quote character is not a pair.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
#[must_use]
pub fn unquote_matching<'a>(s: &'a str, quotes: &[char]) -> &'a str {
    for &q in quotes {
        if let Some(inner) = s.strip_prefix(q).and_then(|r| r.strip_suffix(q)) {
            return inner;
        }
    }
    s
}

/// `s` without a leading and a trailing quote when both are drawn from `quotes` (they need not be
/// the same character: `"a'` loses both), else `s` unchanged.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
#[must_use]
pub fn unquote_loose<'a>(s: &'a str, quotes: &[char]) -> &'a str {
    s.strip_prefix(quotes)
        .and_then(|t| t.strip_suffix(quotes))
        .unwrap_or(s)
}

/// `s` with every leading and trailing character drawn from `quotes` removed.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
#[must_use]
pub fn trim_quote_chars<'a>(s: &'a str, quotes: &[char]) -> &'a str {
    s.trim_matches(quotes)
}

/// `raw` without its first and last character, whatever they are; empty when `raw` is shorter
/// than two bytes or the cut would split a character.
// frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
#[must_use]
pub fn strip_outer(raw: &str) -> &str {
    raw.get(1..raw.len().saturating_sub(1)).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    const Q: [char; 3] = ['"', '\'', '`'];

    // frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
    // frob:tests crates/gob-text/src/quote.rs::unquote_matching
    #[test]
    fn a_matching_pair_is_stripped_once_and_nothing_else() {
        assert_eq!(unquote_matching("\"a\"", &Q), "a");
        assert_eq!(unquote_matching("`a`", &Q), "a");
        assert_eq!(unquote_matching("\"\"", &Q), "");
        assert_eq!(unquote_matching("\"\"a\"\"", &Q), "\"a\"");
        assert_eq!(unquote_matching("\"a'", &Q), "\"a'");
        assert_eq!(unquote_matching("\"", &Q), "\"");
        assert_eq!(unquote_matching("", &Q), "");
        assert_eq!(unquote_matching(" \"a\" ", &Q), " \"a\" ");
        assert_eq!(unquote_matching("`a`", &['"', '\'']), "`a`");
    }

    // frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
    // frob:tests crates/gob-text/src/quote.rs::unquote_loose
    #[test]
    fn a_loose_pair_needs_a_quote_at_both_ends_but_not_the_same_one() {
        assert_eq!(unquote_loose("\"a'", &['"', '\'']), "a");
        assert_eq!(unquote_loose("'a'", &['"', '\'']), "a");
        assert_eq!(unquote_loose("\"a", &['"', '\'']), "\"a");
        assert_eq!(unquote_loose("a'", &['"', '\'']), "a'");
        assert_eq!(unquote_loose("\"", &['"', '\'']), "\"");
        assert_eq!(unquote_loose("", &['"', '\'']), "");
    }

    // frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
    // frob:tests crates/gob-text/src/quote.rs::trim_quote_chars
    #[test]
    fn every_edge_quote_is_trimmed() {
        assert_eq!(trim_quote_chars("\"\"a\"", &['"']), "a");
        assert_eq!(trim_quote_chars("`'a\"", &Q), "a");
        assert_eq!(trim_quote_chars("\"\"", &['"']), "");
        assert_eq!(trim_quote_chars("a\"b", &['"']), "a\"b");
    }

    // frob:ticket 01M9Q0TYNE734EWXSC0TKS0WXC
    // frob:tests crates/gob-text/src/quote.rs::strip_outer
    #[test]
    fn the_outer_characters_are_cut_blindly() {
        assert_eq!(strip_outer("'abc'"), "abc");
        assert_eq!(strip_outer("xabcy"), "abc");
        assert_eq!(strip_outer("ab"), "");
        assert_eq!(strip_outer("a"), "");
        assert_eq!(strip_outer(""), "");
        // a multibyte edge cannot be cut: the old code returned empty
        assert_eq!(strip_outer("éa"), "");
    }
}
