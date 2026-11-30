//! Python `fnmatch` semantics for `[org] entry`, `[org] ignore` and `[jsx] globs`.
//!
//! `*` crosses `/` (unlike a gitignore glob), and a `**/` segment also matches zero
//! directories, so the conventional `src/**/*.tsx` matches a flat `src/A.tsx`. Existing
//! `crunk.toml` files were written against these semantics, so they are kept.

// frob:ticket 01M43ARY91XZ35DN9SCHRHS033

/// Whether `name` matches the `fnmatch` pattern `pattern` (case-sensitive).
pub fn fnmatch(name: &str, pattern: &str) -> bool {
    let n: Vec<char> = name.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    run(&compile(&p, false), &n)
}

/// One compiled pattern element.
enum Tok {
    /// `*`: any run of characters, `/` included.
    Star,
    /// `?`: one character.
    Any,
    /// `[...]`: negation flag and `(lo, hi)` members.
    Class(bool, Vec<(char, char)>),
    /// A literal character.
    Lit(char),
    /// `**/` under [`glob_match`]: kept as `**/` or elided.
    OptDirs,
}

fn compile(p: &[char], dirs: bool) -> Vec<Tok> {
    let mut toks = Vec::new();
    let mut i = 0;
    while i < p.len() {
        if dirs && p[i..].starts_with(&['*', '*', '/']) {
            toks.push(Tok::OptDirs);
            i += 3;
            continue;
        }
        match p[i] {
            '*' => toks.push(Tok::Star),
            '?' => toks.push(Tok::Any),
            '[' => {
                if let Some((negated, members, used)) = class(&p[i..]) {
                    toks.push(Tok::Class(negated, members));
                    i += used;
                    continue;
                }
                toks.push(Tok::Lit('['));
            }
            c => toks.push(Tok::Lit(c)),
        }
        i += 1;
    }
    toks
}

/// Match `toks` against `n` by advancing the set of reachable name positions one element at a
/// time: O(name x pattern) however many stars there are, with no backtracking.
fn run(toks: &[Tok], n: &[char]) -> bool {
    let mut cur = vec![false; n.len() + 1];
    cur[0] = true;
    for tok in toks {
        cur = step(tok, &cur, n);
    }
    cur[n.len()]
}

fn step(tok: &Tok, cur: &[bool], n: &[char]) -> Vec<bool> {
    let mut next = vec![false; cur.len()];
    match tok {
        Tok::Star => {
            if let Some(first) = cur.iter().position(|&r| r) {
                next[first..].fill(true);
            }
        }
        Tok::OptDirs => {
            let two = step(&Tok::Star, &step(&Tok::Star, cur, n), n);
            let kept = step(&Tok::Lit('/'), &two, n);
            for (slot, (&c, &k)) in next.iter_mut().zip(cur.iter().zip(&kept)) {
                *slot = c || k;
            }
        }
        _ => {
            for (k, &c) in n.iter().enumerate() {
                if cur[k] && one_char(tok, c) {
                    next[k + 1] = true;
                }
            }
        }
    }
    next
}

/// Whether the single-character element `tok` accepts `c`.
fn one_char(tok: &Tok, c: char) -> bool {
    match tok {
        Tok::Any => true,
        Tok::Class(negated, members) => {
            members.iter().any(|&(lo, hi)| lo <= c && c <= hi) != *negated
        }
        Tok::Lit(l) => *l == c,
        Tok::Star | Tok::OptDirs => false,
    }
}

/// Parse a `[...]` class at the start of `p`: negation, `(lo, hi)` members and chars consumed.
#[allow(
    clippy::type_complexity,
    reason = "a private parse helper with one caller"
)]
fn class(p: &[char]) -> Option<(bool, Vec<(char, char)>, usize)> {
    let mut j = 1;
    let negated = p.get(j) == Some(&'!');
    if negated {
        j += 1;
    }
    let body_start = j;
    if p.get(j) == Some(&']') {
        j += 1;
    }
    while p.get(j).is_some_and(|&c| c != ']') {
        j += 1;
    }
    p.get(j)?;
    let body = &p[body_start..j];
    let mut members = Vec::new();
    let mut i = 0;
    while i < body.len() {
        if body.get(i + 1) == Some(&'-') && i + 2 < body.len() {
            members.push((body[i], body[i + 2]));
            i += 3;
        } else {
            members.push((body[i], body[i]));
            i += 1;
        }
    }
    Some((negated, members, j + 1))
}

/// `fnmatch` where each `**/` may also match zero directories.
pub fn glob_match(relative_posix: &str, pattern: &str) -> bool {
    let n: Vec<char> = relative_posix.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    run(&compile(&p, true), &n)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-ingest/src/glob.rs::fnmatch
    #[test]
    fn fnmatch_matches_python() {
        assert!(fnmatch("a/b/c.css", "*.css"));
        assert!(fnmatch("abc", "a?c"));
        assert!(fnmatch("b", "[a-c]"));
        assert!(!fnmatch("d", "[a-c]"));
        assert!(fnmatch("d", "[!a-c]"));
        assert!(fnmatch("[", "["));
        assert!(!fnmatch("A.css", "a.css"));
    }

    // frob:tests crates/crunk-ingest/src/glob.rs::glob_match
    #[test]
    fn double_star_slash_matches_zero_directories() {
        assert!(glob_match("src/A.tsx", "src/**/*.tsx"));
        assert!(glob_match("src/x/y/A.tsx", "src/**/*.tsx"));
        assert!(!glob_match("lib/A.tsx", "src/**/*.tsx"));
    }

    // frob:tests crates/crunk-ingest/src/glob.rs::glob_match
    // frob:ticket 01M8NH60YG93WCY474ZY9QFCGQ
    #[test]
    fn a_hostile_pattern_matches_in_linear_time() {
        let name = "a".repeat(5000);
        assert!(!fnmatch(&name, &format!("{}b", "*a".repeat(40))));
        let dirs = format!("{}x", "**/".repeat(40));
        assert!(!glob_match(&"d/".repeat(2000), &dirs));
        assert!(glob_match("x", &dirs));
        assert!(glob_match("a/b/x", &dirs));
    }
}
