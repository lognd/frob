//! DUP001 and DUP002: blocks of code copied three or more times (DUP001 exact, DUP002 renamed or same shape), found by token hashing (clone rungs R1-R3).
//!
//! Each supported source file becomes a language-agnostic token stream ([`crate::dup_lex`]). Every
//! window of `min_tokens` tokens is hashed three ways, one per rung:
//!
//! - **R1** the exact tokens;
//! - **R2** the tokens with identifiers alpha-renamed by first occurrence in the window, so a copy
//!   that only renamed variables still matches;
//! - **R3** the token shape: identifiers, numbers and strings abstracted to their kind.
//!
//! Windows that share a hash form a class; a class with at least `min_occurrences` disjoint
//! sites is a clone, and consecutive windows over the same sites merge into one block. A block
//! already reported by a stricter rung is not reported again by a looser one.

// frob:ticket 01M4D958QKMX7VHFJMRMAWDT22
// frob:ticket 01M5HMKRFRZYFQC6HVNPHC3Z2P
// frob:ticket 01M4P0SXCZQTRS8W10VXJ1W4P0
// frob:ticket 01M4P0SX8PWMV49CTPDX2SAP57

use std::collections::HashMap;
use std::path::Path;

use gob_rules::{Severity, UnresolvedReason};
use gob_symbols::SymbolGraph;

use crate::dup_index::{DupIndex, IndexError, RUNGS, Windows};
use crate::dup_lex::{Kind, Tok, tokens};
use crate::{DUP, DUP_INDEX, DUP_RENAMED, Verdict};

/// Tokens over the whole walk beyond which the pass reports itself unresolved (never silently skipped), so a huge repo cannot stall a check.
const MAX_TOTAL_TOKENS: usize = 8_000_000;
/// Token comparisons hashing every window may cost (windows times window size) before the pass reports itself unresolved: a window size close to the file size is quadratic.
const MAX_WINDOW_WORK: usize = 1_000_000_000;
/// Sites listed in a message before it says "and N more".
const LISTED_SITES: usize = 12;
/// Adapter language tags whose files are lexed.
const LANGUAGES: &[&str] = &["rust", "python", "typescript", "csharp"];

/// One position: (file index, token index of the window start).
type Site = (usize, usize);

/// How strictly two windows must agree to match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rung {
    /// R1: the same tokens.
    Exact,
    /// R2: the same tokens up to a consistent renaming of identifiers.
    Renamed,
    /// R3: the same token shape (identifiers and literals abstracted).
    Shape,
}

impl Rung {
    /// Every rung, strictest first; the position is the rung's slot in [`Windows`].
    const ALL: [Rung; RUNGS] = [Rung::Exact, Rung::Renamed, Rung::Shape];

    /// The short label used in anchors.
    fn label(self) -> &'static str {
        match self {
            Rung::Exact => "R1",
            Rung::Renamed => "R2",
            Rung::Shape => "R3",
        }
    }

    /// The rule that reports a block matched at this rung: `DUP001` for exact copies, `DUP002` otherwise.
    fn rule(self) -> &'static str {
        match self {
            Rung::Exact => DUP,
            Rung::Renamed | Rung::Shape => DUP_RENAMED,
        }
    }

    /// How the copies differ, for the message.
    fn describe(self) -> &'static str {
        match self {
            Rung::Exact => "identical",
            Rung::Renamed => "identical up to renamed identifiers",
            Rung::Shape => "identical in shape, differing in names and literals",
        }
    }
}

/// A reported block: `sites` all hold `len` tokens that match at `rung`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Clone {
    /// The strictest rung at which the sites match.
    pub rung: Rung,
    /// Tokens in the block.
    pub len: usize,
    /// Where each copy starts (file index, token index), in file then position order.
    pub sites: Vec<Site>,
    /// Hash of the first window, the block's stable identity.
    pub key: u128,
}

/// A 64-bit FNV-1a hash of `s`.
pub(crate) fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Cumulative count of non-keyword identifiers: `out[i]` counts those before token `i`.
fn ident_prefix(toks: &[Tok<'_>]) -> Vec<usize> {
    let mut out = Vec::with_capacity(toks.len() + 1);
    let mut n = 0;
    out.push(0);
    for t in toks {
        n += usize::from(t.kind == Kind::Ident);
        out.push(n);
    }
    out
}

/// The hash of one window at `rung`.
fn window_key(window: &[Tok<'_>], rung: Rung) -> u128 {
    let mut local: HashMap<&str, u64> = HashMap::new();
    let (mut a, mut b) = (0_u64, 0x9e37_79b9_7f4a_7c15_u64);
    for t in window {
        let v = match (rung, t.kind) {
            (Rung::Renamed, Kind::Ident) => {
                let next = local.len() as u64;
                0x1000_0000_0000_0000 + *local.entry(t.text).or_insert(next)
            }
            (Rung::Shape, Kind::Ident) => 0x2000_0000_0000_0001,
            (Rung::Shape, Kind::Number | Kind::Str) => 0x2000_0000_0000_0002,
            _ => fnv(t.text),
        };
        a = (a.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95);
        b = (b ^ v).wrapping_mul(0x0100_0000_01b3).rotate_left(17);
    }
    (u128::from(a) << 64) | u128::from(b)
}

/// The hash of every window of `m` tokens in `toks`, one list per rung (empty when too short).
pub(crate) fn window_keys(toks: &[Tok<'_>], m: usize) -> Windows {
    std::array::from_fn(|r| {
        if m == 0 || toks.len() < m {
            return Vec::new();
        }
        (0..=toks.len() - m)
            .map(|p| window_key(&toks[p..p + m], Rung::ALL[r]))
            .collect()
    })
}

/// The classes of windows at `rung` with enough disjoint sites, in first-site order.
fn classes_of(
    prefixes: &[Vec<usize>],
    keys: &[Windows],
    rung: Rung,
    m: usize,
    occ: usize,
) -> Vec<(u128, Vec<Site>)> {
    let slot = Rung::ALL.iter().position(|r| *r == rung).unwrap_or(0);
    let mut groups: HashMap<u128, Vec<Site>> = HashMap::new();
    for (f, file_keys) in keys.iter().enumerate() {
        for (p, &key) in file_keys[slot].iter().enumerate() {
            if prefixes[f][p + m] - prefixes[f][p] < m / 5 {
                continue;
            }
            let sites = groups.entry(key).or_default();
            // Disjoint sites only: a periodic block must not match itself.
            if sites.last().is_none_or(|&(lf, lp)| lf != f || lp + m <= p) {
                sites.push((f, p));
            }
        }
    }
    let mut classes: Vec<_> = groups.into_iter().filter(|(_, s)| s.len() >= occ).collect();
    classes.sort_by_key(|(_, s)| s[0]);
    classes
}

/// True when every site of `next` is the matching site of `cur` shifted by one token.
fn shifted_by_one(cur: &[Site], next: &[Site]) -> bool {
    cur.len() == next.len()
        && cur
            .iter()
            .zip(next)
            .all(|(c, n)| n.0 == c.0 && n.1 == c.1 + 1)
}

/// True when growing the block to `len` tokens would make two sites of one file overlap.
fn would_overlap(sites: &[Site], len: usize) -> bool {
    sites
        .windows(2)
        .any(|w| w[0].0 == w[1].0 && w[0].1 + len > w[1].1)
}

/// The clone blocks over `files`, windows of `m` tokens, reported from `occ` disjoint copies.
#[cfg(test)]
pub(crate) fn find_clones(files: &[Vec<Tok<'_>>], m: usize, occ: usize) -> Vec<Clone> {
    let keys: Vec<Windows> = files.iter().map(|t| window_keys(t, m)).collect();
    find_clones_keyed(files, &keys, m, occ)
}

/// [`find_clones`] over window hashes already computed (`keys[file]`, from [`window_keys`] or the index).
pub(crate) fn find_clones_keyed(
    files: &[Vec<Tok<'_>>],
    keys: &[Windows],
    m: usize,
    occ: usize,
) -> Vec<Clone> {
    let mut found = Vec::new();
    if m == 0 || occ < 2 {
        return found;
    }
    let prefixes: Vec<Vec<usize>> = files.iter().map(|t| ident_prefix(t)).collect();
    let mut covered: Vec<Vec<bool>> = files.iter().map(|t| vec![false; t.len()]).collect();
    for rung in Rung::ALL {
        let classes = classes_of(&prefixes, keys, rung, m, occ);
        let at: HashMap<Site, usize> = classes
            .iter()
            .enumerate()
            .flat_map(|(i, (_, s))| s.iter().map(move |&site| (site, i)))
            .collect();
        for (ci, (key, sites)) in classes.iter().enumerate() {
            if sites.iter().all(|&(f, p)| covered[f][p]) {
                continue;
            }
            let (mut len, mut cur) = (m, ci);
            while let Some(&next) = at.get(&(sites[0].0, classes[cur].1[0].1 + 1)) {
                if !shifted_by_one(&classes[cur].1, &classes[next].1)
                    || would_overlap(sites, len + 1)
                {
                    break;
                }
                len += 1;
                cur = next;
            }
            for &(f, p) in sites {
                covered[f][p..p + len].iter_mut().for_each(|c| *c = true);
            }
            tracing::debug!(
                rung = rung.label(),
                len,
                copies = sites.len(),
                "DUP001 clone block"
            );
            found.push(Clone {
                rung,
                len,
                sites: sites.clone(),
                key: *key,
            });
        }
    }
    found
}

/// True for the files whose language is lexed and that are not tests.
fn wanted(path: &str, language: &str) -> bool {
    LANGUAGES.contains(&language) && !grimble_bind::eval::is_test_unit(path)
}

/// Findings for blocks of `min_tokens` tokens copied at least `min_occurrences` times, and the files examined.
///
/// A `min_tokens` of 0 or a `min_occurrences` below 2 finds nothing (see [`find_clones`]).
pub(crate) fn check(
    graph: &SymbolGraph,
    read: &dyn Fn(&str) -> Option<String>,
    min_tokens: usize,
    min_occurrences: usize,
    index: Option<&Path>,
) -> (Vec<Verdict>, usize) {
    let mut paths: Vec<(&str, bool)> = Vec::new();
    for (path, info) in graph.files() {
        if wanted(path, &info.language) {
            paths.push((path, info.language == "python"));
        }
    }
    let mut texts: Vec<(&str, bool, String)> = Vec::new();
    let mut unreadable: Vec<Verdict> = Vec::new();
    for (path, hash_style) in paths {
        if let Some(text) = read(path) {
            texts.push((path, hash_style, text));
        } else {
            tracing::warn!(path, "DUP001 could not read a file; it is Unresolved");
            unreadable.push(Verdict::unresolved(
                DUP,
                UnresolvedReason::ParseFailed,
                (path, (0, 0)),
                format!("DUP001 did not examine {path}: the file could not be read"),
                format!("{path}:unreadable"),
            ));
        }
    }
    let (mut findings, examined) = check_texts(
        &texts,
        min_tokens,
        min_occurrences,
        index,
        (MAX_TOTAL_TOKENS, MAX_WINDOW_WORK),
    );
    findings.extend(unreadable);
    (findings, examined)
}

/// [`check`] over files already read; `limits` bounds the whole walk's tokens and its window hashing work.
fn check_texts(
    texts: &[(&str, bool, String)],
    min_tokens: usize,
    min_occurrences: usize,
    index: Option<&Path>,
    (max_tokens, max_work): (usize, usize),
) -> (Vec<Verdict>, usize) {
    let files = match lex_within(texts, max_tokens) {
        Ok(files) => files,
        Err(total) => {
            tracing::warn!(
                total,
                max_tokens,
                "DUP001 not examined: too many tokens in the walk"
            );
            // Nothing was examined, so the subject count is 0 and the verdict says why.
            return (
                vec![over_budget(
                    texts,
                    format!(
                        "DUP001 did not examine the repository: at least {total} tokens exceed the limit of {max_tokens}, so no duplicate-code check ran; raise the limit or narrow the walk"
                    ),
                )],
                0,
            );
        }
    };
    let work = window_work(&files, min_tokens);
    if work > max_work {
        tracing::warn!(work, "DUP001 not examined: windows too costly to hash");
        return (
            vec![over_budget(
                texts,
                format!(
                    "DUP001 did not examine the repository: hashing every window of {min_tokens} tokens would cost {work} steps, over the limit of {max_work}; lower dup_min_tokens or narrow the walk"
                ),
            )],
            0,
        );
    }
    let index = index.filter(|_| min_tokens > 0 && min_occurrences >= 2);
    let keys = match window_keys_for(texts, &files, min_tokens, index) {
        Ok(keys) => keys,
        Err(err) => {
            tracing::error!(%err, "DUP003 clone index unusable; DUP001 not evaluated");
            return (vec![index_failure(&err, texts)], texts.len());
        }
    };
    let tables: Vec<Vec<(usize, usize)>> = files.iter().map(|t| table_regions(t)).collect();
    let findings = find_clones_keyed(&files, &keys, min_tokens, min_occurrences)
        .into_iter()
        .filter(|c| !is_table_clone(c, &tables))
        .map(|c| finding(&c, texts, &files))
        .collect();
    (findings, texts.len())
}

/// Most tokens in the body of a fn still counted as a one-line accessor.
const ACCESSOR_BODY_TOKENS: usize = 12;

// frob:ticket 01M9VZ6JKZ2Q4Y1X0W9ZQQAAW6
/// The token range of the whole `fn` at `toks[i]` when its body is one short
/// expression (no `;`, no nested block): a getter or forwarder, not logic.
fn accessor_region(toks: &[Tok<'_>], i: usize) -> Option<(usize, usize)> {
    let mut depth = 0_usize;
    let mut open = None;
    for (j, p) in toks.iter().enumerate().skip(i + 1) {
        match p.text {
            "(" | "[" => depth += 1,
            ")" | "]" => depth = depth.saturating_sub(1),
            "{" if depth == 0 => {
                open = Some(j);
                break;
            }
            ";" if depth == 0 => return None,
            _ => {}
        }
    }
    let open = open?;
    let close = open
        + 1
        + toks[open + 1..]
            .iter()
            .position(|p| matches!(p.text, "{" | "}" | ";"))?;
    if toks[close].text != "}" || close - open - 1 > ACCESSOR_BODY_TOKENS {
        return None;
    }
    let head = toks[..i]
        .iter()
        .rposition(|p| matches!(p.text, ";" | "{" | "}"))
        .map_or(0, |b| b + 1);
    Some((head, close + 1))
}

// frob:ticket 01M9QGPX6TFNXWZ3F6J4MT5NH6
// frob:ticket 01M9VZ6JKZ2Q4Y1X0W9ZQQAAW6
/// Token ranges (`start..end`, end exclusive) of whole `enum` and braced `struct`
/// declarations, of `impl ... Display for ...` blocks, of `pub mod x;` runs and `rule_set!` bodies, and of one-line accessor fns:
/// tables whose entries share a shape by construction, with no logic to extract.
fn table_regions(toks: &[Tok<'_>]) -> Vec<(usize, usize)> {
    let mut regions = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        let table = match t.text {
            "enum" | "struct" => true,
            // A generated index lists `rule_set! { ... }` entries, one per rule.
            "rule_set" => toks.get(i + 1).is_some_and(|n| n.text == "!"),
            "mod" => {
                // `pub mod name;` declares a file; a run of them is a list.
                if toks.get(i + 2).is_some_and(|n| n.text == ";") {
                    let head = toks[..i]
                        .iter()
                        .rposition(|p| matches!(p.text, ";" | "{" | "}"))
                        .map_or(0, |b| b + 1);
                    regions.push((head, i + 3));
                }
                false
            }
            "fn" => {
                regions.extend(accessor_region(toks, i));
                false
            }
            "Display" => {
                toks.get(i + 1).is_some_and(|n| n.text == "for")
                    && toks[i.saturating_sub(12)..i]
                        .iter()
                        .rev()
                        .take_while(|p| !matches!(p.text, ";" | "{" | "}"))
                        .any(|p| p.text == "impl")
            }
            _ => false,
        };
        if !table {
            continue;
        }
        let Some(open) = toks[i..]
            .iter()
            .position(|p| matches!(p.text, "{" | ";" | "(" | "=" | "."))
            .map(|o| i + o)
            .filter(|&o| toks[o].text == "{")
        else {
            continue;
        };
        let mut depth = 0_usize;
        for (j, p) in toks.iter().enumerate().skip(open) {
            match p.text {
                "{" => depth += 1,
                "}" => {
                    depth -= 1;
                    if depth == 0 {
                        // From the declaration head (attributes, `pub`) through the closing brace.
                        let head = toks[..i]
                            .iter()
                            .rposition(|p| matches!(p.text, ";" | "{" | "}"))
                            .map_or(0, |b| b + 1);
                        regions.push((head, j + 1));
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    // Touching tables form one region, so a block may run from one table into the next.
    regions.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(regions.len());
    for (lo, hi) in regions {
        match merged.last_mut() {
            Some(last) if lo <= last.1 => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    merged
}

// frob:ticket 01M9QGPX6TFNXWZ3F6J4MT5NH6
// frob:ticket 01MA3J6JF62NN1AKRKS30AAE1B
/// True for a non-exact clone whose every copy is mostly table: fewer than half its tokens lie
/// outside the table regions of its file (a table plus the few shared lines that close it is
/// still a table, not logic to extract).
fn is_table_clone(c: &Clone, tables: &[Vec<(usize, usize)>]) -> bool {
    c.rung != Rung::Exact
        && c.sites
            .iter()
            .all(|&(f, p)| 2 * outside_tables(&tables[f], p, c.len) < c.len)
}

/// How many of the tokens `p..p + len` lie outside every region of `regions`.
fn outside_tables(regions: &[(usize, usize)], p: usize, len: usize) -> usize {
    (p..p + len)
        .filter(|&t| !regions.iter().any(|&(lo, hi)| lo <= t && t < hi))
        .count()
}

/// The token stream of every file, or the token count reached when the walk passed `max_tokens`.
///
/// Lexing stops at the first file that crosses the limit, so a huge walk never holds every stream.
fn lex_within<'a>(
    texts: &'a [(&str, bool, String)],
    max_tokens: usize,
) -> Result<Vec<Vec<Tok<'a>>>, usize> {
    let mut total = 0_usize;
    let mut files = Vec::with_capacity(texts.len());
    for (_, hash_style, text) in texts {
        let toks = tokens(text, *hash_style);
        total = total.saturating_add(toks.len());
        if total > max_tokens {
            return Err(total);
        }
        files.push(toks);
    }
    Ok(files)
}

/// The `ExpansionBudget` verdict that says the pass did not run, anchored at the first file.
fn over_budget(texts: &[(&str, bool, String)], message: String) -> Verdict {
    Verdict::unresolved(
        DUP,
        UnresolvedReason::ExpansionBudget,
        (texts.first().map_or("", |t| t.0), (0, 0)),
        message,
        "budget".to_owned(),
    )
}

/// Token steps hashing every window of `m` tokens costs over `files` (windows times `m`, saturating).
fn window_work(files: &[Vec<Tok<'_>>], m: usize) -> usize {
    files
        .iter()
        .filter(|t| m > 0 && t.len() >= m)
        .fold(0, |sum: usize, t| {
            sum.saturating_add((t.len() - m + 1).saturating_mul(m))
        })
}

/// The window count an entry for `len` tokens must hold: one window per start position.
fn window_count(len: usize, m: usize) -> usize {
    if m == 0 || len < m { 0 } else { len - m + 1 }
}

/// The window hashes of every file, through the shared index when `index` names a directory.
fn window_keys_for(
    texts: &[(&str, bool, String)],
    files: &[Vec<Tok<'_>>],
    m: usize,
    index: Option<&Path>,
) -> Result<Vec<Windows>, IndexError> {
    let Some(dir) = index.filter(|_| m > 0) else {
        return Ok(files.iter().map(|t| window_keys(t, m)).collect());
    };
    let store = DupIndex::open(dir)?;
    texts
        .iter()
        .zip(files)
        .map(|((_, hash_style, text), toks)| {
            let keys = store.windows(text, *hash_style, m, || window_keys(toks, m))?;
            // A planted entry can carry a valid checksum yet the wrong shape; reading it would index out of range.
            let want = window_count(toks.len(), m);
            if keys.iter().any(|rung| rung.len() != want) {
                return Err(IndexError::Corrupt(
                    dir.to_owned(),
                    "an entry holds the wrong number of windows for its file".into(),
                ));
            }
            Ok(keys)
        })
        .collect()
}

/// The `DUP003` finding for an unusable index, anchored at the first examined file.
fn index_failure(err: &IndexError, texts: &[(&str, bool, String)]) -> Verdict {
    Verdict::fire(
        DUP_INDEX,
        Severity::Error,
        (texts.first().map_or("", |t| t.0), (0, 0)),
        err.to_string(),
        "index".to_owned(),
    )
}

/// The finding for one clone block, anchored at its first copy and naming every copy.
fn finding(c: &Clone, texts: &[(&str, bool, String)], files: &[Vec<Tok<'_>>]) -> Verdict {
    let place = |&(f, p): &Site| format!("{}:{}", texts[f].0, files[f][p].line);
    let mut listed: Vec<String> = c.sites.iter().take(LISTED_SITES).map(place).collect();
    if c.sites.len() > LISTED_SITES {
        listed.push(format!("and {} more", c.sites.len() - LISTED_SITES));
    }
    let (f, p) = c.sites[0];
    let range = (files[f][p].start, files[f][p + c.len - 1].end);
    Verdict::fire(
        c.rung.rule(),
        Severity::Error,
        (texts[f].0, range),
        format!(
            "{} copies of a {}-token block, {}: {}",
            c.sites.len(),
            c.len,
            c.rung.describe(),
            listed.join(", ")
        ),
        format!("{}:{:032x}", c.rung.label(), c.key),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    /// Lex `srcs` as brace-style files.
    fn lex<'a>(srcs: &[&'a str]) -> Vec<Vec<Tok<'a>>> {
        srcs.iter().map(|s| tokens(s, false)).collect()
    }

    const BLOCK: &str = "a1 = b1 + c1 * d1;\na2 = b2 + c2 * d2;\na3 = b3 + c3 * d3;\n";

    // frob:tests crates/grimble-arch/src/dup.rs::find_clones
    #[test]
    fn exact_copies_merge_into_one_block() {
        let files = lex(&[BLOCK, BLOCK, BLOCK]);
        let found = find_clones(&files, 10, 3);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].rung, Rung::Exact);
        assert_eq!(found[0].len, 24);
        assert_eq!(found[0].sites, [(0, 0), (1, 0), (2, 0)]);
    }

    // frob:tests crates/grimble-arch/src/dup.rs::find_clones
    #[test]
    fn renamed_copies_match_at_r2_and_a_changed_literal_at_r3() {
        let renamed = BLOCK.replace('1', "7").replace('2', "8");
        let files = lex(&[BLOCK, &renamed, BLOCK]);
        let found = find_clones(&files, 10, 3);
        assert!(
            found
                .iter()
                .all(|c| c.rung != Rung::Exact || c.sites.len() == 2)
        );
        assert!(
            found
                .iter()
                .any(|c| c.rung == Rung::Renamed && c.sites.len() == 3),
            "{found:?}"
        );
    }

    // frob:tests crates/grimble-arch/src/dup.rs::find_clones
    #[test]
    fn renamed_copies_match_at_r2_and_a_changed_literal_at_r3_part_2() {
        let shaped = "x = y + 1;\nx = y + 2;\nx = y + 3;\nx = y + 4;\n";
        let other = "p = q + 9;\np = q + 8;\np = q + 7;\np = q + 6;\n";
        let third = "m = n + 5;\nm = n + 5;\nm = n + 5;\nm = n + 5;\n";
        let files = lex(&[shaped, other, third]);
        let found = find_clones(&files, 10, 3);
        assert!(found.iter().any(|c| c.rung == Rung::Shape), "{found:?}");
    }

    // frob:tests crates/grimble-arch/src/dup.rs::find_clones
    #[test]
    fn a_block_is_not_reported_again_at_a_looser_rung() {
        let files = lex(&[BLOCK, BLOCK, BLOCK]);
        let found = find_clones(&files, 10, 3);
        assert!(found.iter().all(|c| c.rung == Rung::Exact), "{found:?}");
    }

    // frob:tests crates/grimble-arch/src/dup.rs::find_clones
    #[test]
    fn a_periodic_block_does_not_match_itself_and_two_copies_are_quiet() {
        let files = lex(&[BLOCK, BLOCK]);
        assert!(find_clones(&files, 10, 3).is_empty());
        let periodic = "a = b + c;\n".repeat(8);
        let files = lex(&[&periodic]);
        let found = find_clones(&files, 20, 3);
        for c in &found {
            for w in c.sites.windows(2) {
                assert!(w[0].1 + c.len <= w[1].1, "{c:?}");
            }
        }
    }

    // frob:tests crates/grimble-arch/src/dup.rs::check
    #[test]
    fn a_walk_over_the_token_budget_is_reported_not_examined() {
        let texts = vec![
            ("a.rs", false, BLOCK.repeat(3)),
            ("b.rs", false, BLOCK.repeat(3)),
        ];
        let (found, examined) = check_texts(&texts, 10, 3, None, (20, usize::MAX));
        assert_eq!(examined, 0);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].severity, Severity::Unresolved);
        assert!(found[0].message.contains("did not examine"));
        // Within the budget the same walk is examined and finds the copies.
        let (found, examined) = check_texts(&texts, 10, 3, None, (1_000_000, usize::MAX));
        assert_eq!(examined, 2);
        assert!(found.iter().all(|v| v.severity != Severity::Unresolved));
    }

    /// An enum of 12 payload variants named `{p}0` ... `{p}11`.
    fn table_enum(name: &str, p: &str) -> String {
        let mut s = format!("pub enum {name} {{\n");
        for i in 0..12 {
            writeln!(s, "    {p}{i}(u8),").expect("write to String");
        }
        s.push_str("}\n");
        s
    }

    // frob:ticket 01M9QGPX6TFNXWZ3F6J4MT5NH6
    // frob:tests crates/grimble-arch/src/dup.rs::table_regions
    // frob:tests crates/grimble-arch/src/dup.rs::is_table_clone
    #[test]
    fn same_shape_enum_bodies_are_tables_not_clones() {
        let src: String = [("A", "x"), ("B", "y"), ("C", "z")]
            .iter()
            .map(|(n, p)| table_enum(n, p))
            .collect();
        let files = lex(&[&src]);
        // The raw detector sees the shape match; the rule drops it.
        assert!(!find_clones(&files, 50, 3).is_empty());
        let texts = vec![("a.rs", false, src.clone())];
        let (found, _) = check_texts(&texts, 50, 3, None, (1_000_000, usize::MAX));
        assert!(found.is_empty(), "{found:?}");
    }

    /// Whether `src` in one file yields any DUP002 finding at the shipped-style floor.
    fn fires(src: String) -> bool {
        let texts = vec![("s.rs", false, src)];
        !check_texts(&texts, 50, 3, None, (1_000_000, usize::MAX))
            .0
            .is_empty()
    }

    // frob:ticket 01M9VZ6JKZ2Q4Y1X0W9ZQQAAW6
    // frob:tests crates/grimble-arch/src/dup.rs::table_regions
    #[test]
    fn field_only_structs_of_the_same_shape_are_not_clones() {
        let mut src = String::new();
        for (n, p) in [("A", "x"), ("B", "y"), ("C", "z")] {
            writeln!(src, "pub struct {n} {{").expect("write to String");
            for i in 0..12 {
                writeln!(src, "    pub {p}{i}: u8,").expect("write to String");
            }
            src.push_str("}\n");
        }
        // The raw detector sees the match; the rule drops it.
        assert!(!find_clones(&lex(&[&src]), 50, 3).is_empty());
        assert!(!fires(src));
    }

    // frob:ticket 01M9VZ6JKZ2Q4Y1X0W9ZQQAAW6
    // frob:tests crates/grimble-arch/src/dup.rs::accessor_region
    #[test]
    fn one_line_accessors_of_the_same_shape_are_not_clones() {
        let mut src = String::new();
        for p in ["x", "y", "z"] {
            for i in 0..12 {
                writeln!(src, "fn {p}{i}(&self) -> u8 {{ self.{p}{i} }}").expect("write to String");
            }
        }
        assert!(!find_clones(&lex(&[&src]), 50, 3).is_empty());
        assert!(!fires(src));
    }

    // frob:ticket 01MA3J6JF62NN1AKRKS30AAE1B
    // frob:tests crates/grimble-arch/src/dup.rs::table_regions
    #[test]
    fn mod_lists_and_rule_set_bodies_are_tables_not_clones() {
        let mut src = String::new();
        for p in ["x", "y", "z"] {
            for i in 0..30 {
                writeln!(src, "/// Rule.\npub mod {p}{i};").expect("write to String");
            }
            src.push_str("gob_rules::rule_set! {\n");
            for i in 0..30 {
                writeln!(src, "    {p}{i} {p}{i}Rule Repo,").expect("write to String");
            }
            src.push_str("}\n");
        }
        assert!(!find_clones(&lex(&[&src]), 50, 3).is_empty());
        assert!(!fires(src));
    }

    // frob:ticket 01MA3J6JF62NN1AKRKS30AAE1B
    // frob:tests crates/grimble-arch/src/dup.rs::is_table_clone
    #[test]
    fn a_table_plus_its_short_shared_tail_is_still_a_table() {
        let mut src = String::new();
        for p in ["x", "y", "z"] {
            src.push_str("gob_rules::rule_set! {\n");
            for i in 0..30 {
                writeln!(src, "    {p}{i} {p}{i}Rule Repo,").expect("write to String");
            }
            src.push_str("}\nrule_crate!(&[], &[]);\n");
        }
        assert!(!find_clones(&lex(&[&src]), 50, 3).is_empty());
        assert!(!fires(src));
    }

    // frob:ticket 01M9VZ6JKZ2Q4Y1X0W9ZQQAAW6
    // frob:tests crates/grimble-arch/src/dup.rs::accessor_region
    #[test]
    fn multi_statement_fns_of_the_same_shape_still_fire() {
        let mut src = String::new();
        for p in ["x", "y", "z"] {
            writeln!(src, "fn {p}f(a: i64) -> i64 {{").expect("write to String");
            for i in 0..6 {
                writeln!(src, "    let {p}{i} = a * {i} + a;").expect("write to String");
            }
            writeln!(src, "    {p}0 + {p}5\n}}").expect("write to String");
        }
        assert!(fires(src));
    }

    // frob:ticket 01M9QGPX6TFNXWZ3F6J4MT5NH6
    // frob:tests crates/grimble-arch/src/dup.rs::is_table_clone
    #[test]
    fn same_shape_bodies_outside_an_enum_still_fire() {
        let mut fns = String::new();
        for i in 0..3 {
            writeln!(fns, "fn f{i}() {{").expect("write to String");
            for j in 0..12 {
                writeln!(fns, "    v{i}{j}(u8);").expect("write to String");
            }
            fns.push_str("}\n");
        }
        let texts = vec![("b.rs", false, fns)];
        let (found, _) = check_texts(&texts, 50, 3, None, (1_000_000, usize::MAX));
        assert!(!found.is_empty());
    }

    // frob:tests crates/grimble-arch/src/dup.rs::table_regions
    #[test]
    fn display_impl_bodies_are_table_regions() {
        let toks = tokens(
            "impl fmt::Display for A { fn fmt(&self) { x } }\nfn g() { y; z }\n",
            false,
        );
        let regions = table_regions(&toks);
        assert_eq!(regions.len(), 1, "{regions:?}");
        assert_eq!(regions[0].0, 0);
        assert_eq!(toks[regions[0].1 - 1].text, "}");
        assert_eq!(toks[regions[0].1].text, "fn");
    }

    // frob:tests crates/grimble-arch/src/dup.rs::find_clones
    #[test]
    fn degenerate_parameters_find_nothing() {
        let files = lex(&[BLOCK, BLOCK, BLOCK]);
        assert!(find_clones(&files, 0, 3).is_empty());
        assert!(find_clones(&files, 10, 1).is_empty());
        assert!(find_clones(&files, 500, 3).is_empty());
        assert!(find_clones(&[], 10, 3).is_empty());
    }

    // frob:tests crates/grimble-arch/src/dup.rs::window_keys_for
    #[test]
    fn an_entry_of_the_wrong_shape_fails_closed_instead_of_indexing_out_of_range() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("ix");
        let texts = vec![("a.rs", false, BLOCK.to_owned())];
        let files: Vec<Vec<Tok<'_>>> = texts.iter().map(|(_, h, t)| tokens(t, *h)).collect();
        // Plant an entry under this file's key that holds one window, with a valid checksum.
        DupIndex::open(&dir)
            .unwrap()
            .windows(BLOCK, false, 10, || [vec![1], vec![2], vec![3]])
            .unwrap();
        let err = window_keys_for(&texts, &files, 10, Some(&dir)).unwrap_err();
        assert!(matches!(err, IndexError::Corrupt(..)), "{err:?}");
        let (found, _) = check_texts(&texts, 10, 3, Some(&dir), (1_000_000, usize::MAX));
        assert_eq!(found[0].rule, DUP_INDEX);
    }

    // frob:tests crates/grimble-arch/src/dup.rs::lex_within
    #[test]
    fn lexing_stops_at_the_file_that_crosses_the_token_limit() {
        let texts = vec![
            ("a.rs", false, BLOCK.to_owned()),
            ("b.rs", false, BLOCK.repeat(50)),
            ("c.rs", false, BLOCK.to_owned()),
        ];
        let one = tokens(BLOCK, false).len();
        assert_eq!(lex_within(&texts, usize::MAX).map(|f| f.len()), Ok(3));
        assert_eq!(lex_within(&texts, one * 52).map(|f| f.len()), Ok(3));
        assert_eq!(lex_within(&texts, one * 50).map(|f| f.len()), Err(one * 51));
    }

    // frob:tests crates/grimble-arch/src/dup.rs::window_key
    #[test]
    fn a_renamed_window_of_many_distinct_names_hashes_alike() {
        let names = |prefix: &str| -> String {
            let words: Vec<String> = (0..3000).map(|i| format!("{prefix}{i} ")).collect();
            words.concat()
        };
        let (left, right) = (names("alpha"), names("omega"));
        let (l, r) = (tokens(&left, false), tokens(&right, false));
        assert_eq!(l.len(), 3000);
        assert_eq!(window_key(&l, Rung::Renamed), window_key(&r, Rung::Renamed));
        assert_ne!(window_key(&l, Rung::Exact), window_key(&r, Rung::Exact));
    }

    // frob:tests crates/grimble-arch/src/dup.rs::window_work
    #[test]
    fn a_window_size_near_the_file_size_is_over_the_work_budget() {
        let texts = vec![(
            "a.rs",
            false,
            "a = b + c;
"
            .repeat(400),
        )];
        let files: Vec<Vec<Tok<'_>>> = texts.iter().map(|(_, h, t)| tokens(t, *h)).collect();
        assert_eq!(files[0].len(), 2400);
        assert_eq!(window_work(&files, 1000), 1401 * 1000);
        assert_eq!(window_work(&files, 3000), 0);
        assert_eq!(window_work(&files, usize::MAX), 0);
        let (found, examined) = check_texts(&texts, 1000, 3, None, (1_000_000, 1_000_000));
        assert_eq!(examined, 0);
        assert_eq!(found[0].severity, Severity::Unresolved);
        assert!(found[0].message.contains("lower dup_min_tokens"));
        let (found, examined) = check_texts(&texts, 1000, 3, None, (1_000_000, 2_000_000));
        assert_eq!(examined, texts.len());
        assert!(found.iter().all(|v| v.severity != Severity::Unresolved));
    }

    /// Every lexed-language source file under `dir` outside test directories and build output.
    // frob:ticket 01M97P01DY9MHFJ3Q15N3V7C0Z
    fn repo_sources(dir: &Path, out: &mut Vec<(bool, String)>) {
        let skip = |name: &std::ffi::OsStr| {
            name == "tests"
                || name == "embedded"
                || name == ".git"
                || name.as_encoded_bytes().starts_with(b"target")
        };
        for entry in std::fs::read_dir(dir).expect("read_dir").flatten() {
            let path = entry.path();
            if path.file_name().is_some_and(skip) {
                continue;
            }
            if path.is_dir() {
                repo_sources(&path, out);
                continue;
            }
            let ext = path.extension();
            let is = |want: &str| ext == Some(std::ffi::OsStr::new(want));
            let source = is("rs") || is("py") || is("ts") || is("cs");
            if let (true, Ok(text)) = (source, std::fs::read_to_string(&path)) {
                out.push((is("py"), text));
            }
        }
    }

    /// The `dup_min_tokens` the repository's own `frob.toml` ships.
    // frob:ticket 01M97P01DY9MHFJ3Q15N3V7C0Z
    fn shipped_min_tokens() -> usize {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let config = std::fs::read_to_string(root.join("frob.toml")).expect("frob.toml");
        let line = config
            .lines()
            .find(|l| l.trim_start().starts_with("dup_min_tokens"))
            .expect("dup_min_tokens is set");
        line.split('=')
            .nth(1)
            .expect("value")
            .trim()
            .parse()
            .expect("a number")
    }

    // frob:ticket 01M97P01DY9MHFJ3Q15N3V7C0Z
    // frob:tests crates/grimble-arch/src/dup.rs::window_work
    #[test]
    fn the_shipped_dup_min_tokens_leaves_dup001_under_its_work_budget() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
        let mut sources = Vec::new();
        repo_sources(&root, &mut sources);
        let files: Vec<Vec<Tok<'_>>> = sources
            .iter()
            .map(|(hash, text)| tokens(text, *hash))
            .collect();
        let total: usize = files.iter().map(Vec::len).sum();
        let m = shipped_min_tokens();
        let work = window_work(&files, m);
        assert!(
            total <= MAX_TOTAL_TOKENS,
            "the repo has {total} tokens, over {MAX_TOTAL_TOKENS}"
        );
        assert!(
            work <= MAX_WINDOW_WORK / 5 * 4,
            "dup_min_tokens = {m} costs {work} steps over the repo, within 20% of the {MAX_WINDOW_WORK} limit; DUP001 would silently not run: lower it"
        );
    }
}
