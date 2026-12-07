//! COH004 "mixed vocabularies" (`docs/design/grimble/rule-families.md` section 2.2): split the identifiers a unit mentions into words,
//! link the words that occur in one top-level statement, and report the unit when two or more
//! disjoint word clusters remain. A heuristic, so the verdict is Advisory only, never Warn.

// frob:ticket 01M4CXSTHZXVBMWSTRCBH9BHQ5

use crate::union_find::Union;
use std::collections::{BTreeMap, BTreeSet};

use gob_ir::{NodeId, Operator, Term, Universal};
use tracing::debug;

use crate::coh001::statements;
use crate::config::{CohTable, extend_unique};

/// The built-in value of `[coh] vocab_min_cluster_words`.
pub const DEFAULT_MIN_CLUSTER_WORDS: usize = 2;

/// Knobs of COH004.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coh004Options {
    /// A cluster with fewer distinct words than this does not count as a vocabulary.
    pub min_cluster_words: usize,
    /// Words shorter than this are noise (`i`, `x`) and are dropped.
    pub min_word_len: usize,
    /// Generic words that carry no domain meaning and are dropped.
    pub stop_words: Vec<String>,
}

// frob:ticket 01M98RNBDYXWRWKJQKZTM09G72
impl Default for Coh004Options {
    fn default() -> Self {
        Self {
            min_cluster_words: DEFAULT_MIN_CLUSTER_WORDS,
            min_word_len: 3,
            stop_words: [
                "self", "this", "cls", "new", "get", "set", "len", "str", "int", "let", "true",
                "false", "none", "null", "some", "ok", "err", "return", "result", "value", "val",
                "tmp", "temp", "res", "ret", "out",
                // Rust keywords and primitive types: language, not domain vocabulary.
                "mut", "crate", "super", "usize", "isize", "u16", "u32", "u64", "u128", "i16",
                "i32", "i64", "i128", "f32", "f64", "bool", "char",
            ]
            .map(str::to_owned)
            .to_vec(),
        }
    }
}

impl From<&CohTable> for Coh004Options {
    /// The knobs of a loaded `[coh]` table: the cluster floor and extra stop words on the built-ins.
    fn from(table: &CohTable) -> Self {
        let mut stop_words = Self::default().stop_words;
        extend_unique(&mut stop_words, &table.vocab_stop_words);
        debug!(
            floor = table.vocab_min_cluster_words,
            stop_words = stop_words.len(),
            "coh004 options from [coh]"
        );
        Self {
            min_cluster_words: usize::try_from(table.vocab_min_cluster_words).unwrap_or(usize::MAX),
            stop_words,
            ..Self::default()
        }
    }
}

/// COH004's judgement of one unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coh004 {
    /// Two or more disjoint vocabularies; each cluster is its sorted word list (Advisory).
    Advisory {
        /// The disjoint clusters, largest first.
        clusters: Vec<Vec<String>>,
    },
    /// At most one vocabulary.
    Clean,
}

/// Split an identifier into lowercase words on `_`, `-`, and camelCase boundaries.
pub fn split_words(ident: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = ident.trim_end_matches('!').chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_alphanumeric() {
            flush(&mut cur, &mut words);
            continue;
        }
        let boundary = c.is_uppercase()
            && i > 0
            && (chars[i - 1].is_lowercase()
                || chars[i - 1].is_ascii_digit()
                || chars.get(i + 1).is_some_and(|n| n.is_lowercase())
                    && chars[i - 1].is_uppercase());
        if boundary {
            flush(&mut cur, &mut words);
        }
        cur.extend(c.to_lowercase());
    }
    flush(&mut cur, &mut words);
    words
}

fn flush(cur: &mut String, words: &mut Vec<String>) {
    if !cur.is_empty() {
        words.push(std::mem::take(cur));
    }
}

/// True when `unit` is a test: it or an enclosing unit carries `#[test]` (also `tokio::test`) or `#[cfg(test)]`.
///
/// A test arranges fixtures, acts and asserts, so its words split into scaffolding and subject by
/// design (COH003 skips test files for the same reason).
// frob:ticket 01M98RNCKYP5VNZ58W7AJR0ZNB
pub(crate) fn is_test_unit(term: &Term, unit: NodeId) -> bool {
    let mut cur = Some(unit);
    while let Some(n) = cur {
        let tagged = term.node(n).children().iter().any(|&c| {
            let Operator::Universal(Universal::Attr { name }) = term.node(c).op() else {
                return false;
            };
            name == "test"
                || name.ends_with("::test")
                || name == "cfg"
                    && term.node(c).children().iter().any(|&l| {
                        matches!(term.node(l).op(),
                            Operator::Universal(Universal::Lit { lexeme, .. }) if lexeme == "test")
                    })
        });
        if tagged {
            return true;
        }
        cur = term.node(n).parent();
    }
    false
}

// frob:ticket 01M97NZ8THE3YDBS9Y8W6H89RJ
/// The identifiers under `n`; attribute text (lint names, `reason = ".."`) is not the code's vocabulary.
fn idents(term: &Term, n: NodeId, out: &mut Vec<String>) {
    match term.node(n).op() {
        Operator::Universal(Universal::Attr { .. }) => return,
        Operator::Universal(Universal::Ref { name }) => out.push(name.clone()),
        Operator::Universal(Universal::Lit { kind, lexeme }) if kind == "identifier" => {
            out.push(lexeme.clone());
        }
        _ => {}
    }
    for &c in term.node(n).children() {
        idents(term, c, out);
    }
}

/// Judge `unit` of `term`: cluster the words of its statements and report disjoint vocabularies.
pub fn coh004(term: &Term, unit: NodeId, opts: &Coh004Options) -> Coh004 {
    let per_stmt: Vec<BTreeSet<String>> = statements(term, unit)
        .into_iter()
        .map(|s| {
            let mut raw = Vec::new();
            idents(term, s, &mut raw);
            raw.iter()
                .flat_map(|r| split_words(r))
                .filter(|w| w.chars().count() >= opts.min_word_len)
                .filter(|w| !opts.stop_words.contains(w))
                .collect()
        })
        .collect();
    let vocab: Vec<&String> = per_stmt
        .iter()
        .flatten()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let index: BTreeMap<&String, usize> = vocab.iter().enumerate().map(|(i, &w)| (w, i)).collect();
    let mut uf = Union::new(vocab.len());
    for words in &per_stmt {
        let mut it = words.iter().map(|w| index[w]);
        if let Some(first) = it.next() {
            for other in it {
                let (a, b) = (uf.find(first), uf.find(other));
                uf.0[a.max(b)] = a.min(b);
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (i, w) in vocab.iter().enumerate() {
        groups.entry(uf.find(i)).or_default().push((*w).clone());
    }
    let mut clusters: Vec<Vec<String>> = groups
        .into_values()
        .filter(|g| g.len() >= opts.min_cluster_words)
        .collect();
    clusters.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    debug!(unit = ?unit, words = vocab.len(), clusters = clusters.len(), "coh004 clusters");
    if clusters.len() >= 2 {
        Coh004::Advisory { clusters }
    } else {
        Coh004::Clean
    }
}
