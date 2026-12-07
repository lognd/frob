//! Minimal slash-aware glob: `*` within a segment, `**` across segments.
//!
//! This is deliberately not `gob_walk::Glob`: a grant scope is security input, so `?`, `[..]`,
//! `{..}`, a trailing `/` and `::` stay literal characters here and an absolute scope (`/srv/**`)
//! still matches, where the selector grammar would reinterpret or reject them. Both matchers are
//! linear (a reachability table), so a pack-supplied pattern cannot backtrack.

/// Match `path` against `pattern`.
// frob:ticket 01M97P01XW62SRF83EJQ6Y9DT4
pub(super) fn matches(pattern: &str, path: &str) -> bool {
    let p: Vec<&str> = pattern.split('/').collect();
    let s: Vec<&str> = path.split('/').collect();
    segs(&p, &s)
}

/// Match path segments in `O(pattern * segments)` segment tests: `at[k]` says the first `k`
/// segments are consumed by the pattern elements so far, so stacked `**` cannot backtrack.
// frob:ticket 01M97P01XW62SRF83EJQ6Y9DT4
fn segs(p: &[&str], s: &[&str]) -> bool {
    let mut at = vec![false; s.len() + 1];
    at[0] = true;
    for seg in p {
        let mut next = vec![false; s.len() + 1];
        if *seg == "**" {
            let mut open = false;
            for (slot, reach) in next.iter_mut().zip(&at) {
                open |= *reach;
                *slot = open;
            }
        } else {
            for (k, head) in s.iter().enumerate() {
                next[k + 1] = at[k] && seg_match(seg, head);
            }
        }
        at = next;
    }
    at[s.len()]
}

/// Match one segment in `O(pattern * text)`: `*` spans any run of characters.
// frob:ticket 01M97P01XW62SRF83EJQ6Y9DT4
fn seg_match(p: &str, s: &str) -> bool {
    let text: Vec<char> = s.chars().collect();
    let mut at = vec![false; text.len() + 1];
    at[0] = true;
    for c in p.chars() {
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
    use super::matches;

    // frob:ticket 01M97P01XW62SRF83EJQ6Y9DT4
    // frob:tests crates/gob-trust/src/effects/glob.rs::matches
    #[test]
    fn star_and_double_star_keep_their_meaning() {
        assert!(matches("crates/**", "crates/a/b.rs"));
        assert!(matches("crates/**", "crates"));
        assert!(matches("a/**/b", "a/b"));
        assert!(matches("a/**/b", "a/x/y/b"));
        assert!(matches("src/*.rs", "src/lib.rs"));
        assert!(!matches("src/*.rs", "src/a/lib.rs"));
        assert!(!matches("src/*.rs", "src/lib.rsx"));
        assert!(matches("**", ".env"));
        assert!(matches("a?b", "a?b"));
        assert!(!matches("a?b", "axb"));
    }

    // frob:ticket 01M97P01XW62SRF83EJQ6Y9DT4
    // frob:tests crates/gob-trust/src/effects/glob.rs::matches
    #[test]
    fn a_pathological_pattern_answers_at_once() {
        let stars = format!("{}b", "a*".repeat(40));
        assert!(!matches(&stars, &"a".repeat(200)));
        let deep = format!("{}x", "**/".repeat(40));
        let path = "d/".repeat(200);
        assert!(!matches(&deep, &format!("{path}y")));
        assert!(matches(&deep, &format!("{path}x")));
    }
}
