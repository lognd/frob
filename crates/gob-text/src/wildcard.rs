//! A case-insensitive `*`-only wildcard over a whole string.

/// True when `text` matches `pattern` ignoring case, where `*` stands for any run of characters
/// (`/` included) and every other character, `?` and `[` among them, is literal.
///
/// Runs in `O(pattern * text)`: a table of the text positions reachable after each pattern
/// character, so a pattern of many stars cannot backtrack. Use `gob_walk::wildcard_match` for
/// `?` and `[..]` classes or the slash-aware path grammar.
///
/// ```
/// assert!(gob_text::wildcard_match_ci("Dependabot[bot]", "dependabot[BOT]"));
/// assert!(gob_text::wildcard_match_ci("ci / *", "CI / build"));
/// assert!(!gob_text::wildcard_match_ci("a*b", "ac"));
/// ```
// frob:ticket 01M97P02CD0NJPZ753SK5S56JA
#[must_use]
pub fn wildcard_match_ci(pattern: &str, text: &str) -> bool {
    let text: Vec<char> = text.to_lowercase().chars().collect();
    let mut at = vec![false; text.len() + 1];
    at[0] = true;
    for c in pattern.to_lowercase().chars() {
        let mut next = vec![false; text.len() + 1];
        if c == '*' {
            let mut open = false;
            for (slot, reach) in next.iter_mut().zip(&at) {
                open |= *reach;
                *slot = open;
            }
        } else {
            for (k, h) in text.iter().enumerate() {
                next[k + 1] = at[k] && *h == c;
            }
        }
        at = next;
    }
    at[text.len()]
}

#[cfg(test)]
mod tests {
    use super::wildcard_match_ci;

    // frob:ticket 01M97P02CD0NJPZ753SK5S56JA
    // frob:tests crates/gob-text/src/wildcard.rs::wildcard_match_ci
    #[test]
    fn stars_span_anything_and_case_is_ignored() {
        assert!(wildcard_match_ci("*", ""));
        assert!(wildcard_match_ci("build*", "Build / linux"));
        assert!(wildcard_match_ci("*[bot]", "renovate[bot]"));
        assert!(wildcard_match_ci("a*c*e", "abcde"));
        assert!(!wildcard_match_ci("a?c", "abc"));
        assert!(!wildcard_match_ci("abc", "abcd"));
        assert!(wildcard_match_ci("abc", "ABC"));
    }

    // frob:ticket 01M97P02CD0NJPZ753SK5S56JA
    // frob:tests crates/gob-text/src/wildcard.rs::wildcard_match_ci
    #[test]
    fn many_stars_do_not_backtrack() {
        let pattern = format!("{}b", "a*".repeat(40));
        assert!(!wildcard_match_ci(&pattern, &"a".repeat(300)));
    }
}
