//! Edit distances for did-you-mean suggestions, so no crate hand-rolls its own.
//!
//! Both count Unicode scalar values (`char`s), never bytes, so a suggestion for a non-ASCII word
//! ranks the same in every verb.

/// Levenshtein distance between `a` and `b`: insert, delete and substitute each cost one.
// frob:ticket 01M9R5EM9XMGQV2W12H3GFCG9Q
#[must_use]
pub fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diag = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (diag + usize::from(ca != *cb))
                .min(above + 1)
                .min(row[j] + 1);
            diag = above;
        }
    }
    row[b.len()]
}

/// Optimal-string-alignment (Damerau) distance: Levenshtein plus an adjacent swap costing one.
// frob:ticket 01M9R5EM9XMGQV2W12H3GFCG9Q
#[must_use]
pub fn edit_distance_swap(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9R5EM9XMGQV2W12H3GFCG9Q
    // frob:tests crates/gob-text/src/distance.rs::levenshtein_counts_chars_not_bytes
    #[test]
    fn levenshtein_counts_chars_not_bytes() {
        assert_eq!(edit_distance("", "abc"), 3);
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(edit_distance("froo", "fróó"), 2);
        assert_eq!(edit_distance("é", "e"), 1);
    }

    // frob:ticket 01M9R5EM9XMGQV2W12H3GFCG9Q
    // frob:tests crates/gob-text/src/distance.rs::swap_distance_counts_an_adjacent_swap_once
    #[test]
    fn swap_distance_counts_an_adjacent_swap_once() {
        assert_eq!(edit_distance("ab", "ba"), 2);
        assert_eq!(edit_distance_swap("ab", "ba"), 1);
        assert_eq!(edit_distance_swap("kitten", "sitting"), 3);
    }
}
