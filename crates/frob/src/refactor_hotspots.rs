//! `frob refactor list --hotspots`: the files that change most and are biggest, an ordering aid for refactoring
//! (docs/design/shared/smell-litmus-research.md section 3.8). A report, never a finding.
//!
//! Ranking is pure over a transaction window and a size table; only [`window`] and [`sizes`] read the repository.

// frob:ticket 01MB9EGC623J4C0Z7DHGMWD1BZ

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gob_git::{HistoryOpts, HistoryWindow, Transaction};
use schemars::JsonSchema;
use serde::Serialize;

/// Files listed.
pub const TOP_FILES: usize = 20;
/// The share of touched files whose held score is reported, as a whole percent.
pub const CONCENTRATION_PERCENT: usize = 5;
/// The window size standing for `--window all`.
const ALL_WINDOW: usize = 10_000_000;

/// One ranked file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Hotspot {
    /// Repo-relative path at the newest commit.
    pub path: String,
    /// Transactions in the window that touched the file.
    pub transactions: usize,
    /// Non-blank lines of the file now.
    pub lines: usize,
    /// `transactions * lines`.
    pub score: u64,
}

/// The ranking and how concentrated it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct HotspotReport {
    /// Touched files that still exist and are text.
    pub files: usize,
    /// Transactions in the window.
    pub window: usize,
    /// The sum of every file's score.
    pub total: u64,
    /// How many files make up the top 5 percent (at least one).
    pub top_files: usize,
    /// The share of `total` held by those files, as a whole percent.
    pub top_share_percent: u32,
    /// The highest-scoring files, best first (at most 20).
    pub top: Vec<Hotspot>,
}

/// Rank the files of `txs` by transactions times size; files with no entry in `lines` (deleted, binary) are skipped.
///
/// Ties break on path. The concentration line is the score share of the top 5 percent of scored files, rounded down,
/// with at least one file counted.
pub fn rank(txs: &[Transaction], lines: &BTreeMap<String, usize>) -> HotspotReport {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for path in txs.iter().flat_map(|t| &t.units) {
        *counts.entry(path).or_insert(0) += 1;
    }
    let mut all: Vec<Hotspot> = counts
        .into_iter()
        .filter_map(|(path, transactions)| {
            let n = *lines.get(path)?;
            Some(Hotspot {
                path: path.to_owned(),
                transactions,
                lines: n,
                score: transactions as u64 * n as u64,
            })
        })
        .collect();
    all.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.path.cmp(&b.path)));
    let total: u64 = all.iter().map(|h| h.score).sum();
    let top_files = (all.len() * CONCENTRATION_PERCENT / 100)
        .max(1)
        .min(all.len());
    let held: u64 = all.iter().take(top_files).map(|h| h.score).sum();
    let top_share_percent = if total == 0 {
        0
    } else {
        u32::try_from(u128::from(held) * 100 / u128::from(total)).unwrap_or(100)
    };
    HotspotReport {
        files: all.len(),
        window: txs.len(),
        total,
        top_files,
        top_share_percent,
        top: all.into_iter().take(TOP_FILES).collect(),
    }
}

/// The non-blank line count of `text`.
fn count_lines(text: &str) -> usize {
    text.lines().filter(|l| !l.trim().is_empty()).count()
}

// frob:ticket 01MB9EGC623J4C0Z7DHGMWD1BZ
/// The file-level transaction window of `root` (the same window, filters and ticket grouping as `--cochange`), or
/// why git could not be read.
///
/// # Errors
///
/// The message when `root` is not a git repository, git fails, or a shallow clone holds too little history.
pub fn window(root: &Path, window: Option<usize>) -> Result<Vec<Transaction>, String> {
    let repo = gob_git::Repo::discover(root).map_err(|e| e.to_string())?;
    let opts = HistoryOpts {
        window: window.unwrap_or(ALL_WINDOW),
        max_units: usize::MAX,
        ..HistoryOpts::default()
    };
    let file = |p: &str| Some(p.to_owned());
    match repo
        .history_window(root, None, &opts, &file)
        .map_err(|e| e.to_string())?
    {
        HistoryWindow::Resolved { transactions, .. } => Ok(transactions),
        HistoryWindow::Unresolved { reason } => Err(format!(
            "{reason}: this is a shallow clone with fewer transactions than the window; fetch full history (`git fetch --unshallow`, or `fetch-depth: 0` in CI) or pass a smaller --window"
        )),
    }
}

// frob:ticket 01MB9EGC623J4C0Z7DHGMWD1BZ
/// The non-blank line count of every file named in `txs` that exists under `root` and is UTF-8 text.
pub fn sizes(root: &Path, txs: &[Transaction]) -> BTreeMap<String, usize> {
    let paths: BTreeSet<&String> = txs.iter().flat_map(|t| &t.units).collect();
    paths
        .into_iter()
        .filter_map(|p| {
            let text = std::fs::read_to_string(root.join(p)).ok()?;
            Some((p.clone(), count_lines(&text)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_git::TxKey;

    fn txs(rows: &[&[&str]]) -> Vec<Transaction> {
        rows.iter()
            .enumerate()
            .map(|(i, r)| Transaction {
                key: TxKey::Commit(format!("c{i}")),
                units: r.iter().map(|u| (*u).to_owned()).collect(),
                fix: false,
                conventional: false,
            })
            .collect()
    }

    fn table(rows: &[(&str, usize)]) -> BTreeMap<String, usize> {
        rows.iter().map(|(p, n)| ((*p).to_owned(), *n)).collect()
    }

    // frob:tests crates/frob/src/refactor_hotspots.rs::rank
    #[test]
    fn files_rank_by_transactions_times_lines_with_ties_on_path() {
        let t = txs(&[&["a", "b"], &["a", "c"], &["a"], &["d"]]);
        let sizes = table(&[("a", 10), ("b", 100), ("c", 30), ("d", 30)]);
        let r = rank(&t, &sizes);
        let order: Vec<_> = r.top.iter().map(|h| h.path.as_str()).collect();
        assert_eq!(order, ["b", "a", "c", "d"], "{r:?}");
        assert_eq!(
            (r.top[1].transactions, r.top[1].lines, r.top[1].score),
            (3, 10, 30)
        );
        assert_eq!((r.files, r.window, r.total), (4, 4, 190));
    }

    // frob:tests crates/frob/src/refactor_hotspots.rs::rank
    #[test]
    fn the_concentration_line_is_the_top_five_percent_share() {
        let mut rows: Vec<(String, usize)> = (0..40).map(|i| (format!("f{i:02}"), 1)).collect();
        rows.push(("big".to_owned(), 60));
        let list: Vec<(&str, usize)> = rows.iter().map(|(p, n)| (p.as_str(), *n)).collect();
        let t = txs(&[&list.iter().map(|(p, _)| *p).collect::<Vec<_>>()]);
        let r = rank(&t, &table(&list));
        assert_eq!(
            (r.files, r.top_files),
            (41, 2),
            "5 percent of 41 rounds down to 2"
        );
        assert_eq!((r.total, r.top_share_percent), (100, 61), "{r:?}");
    }

    // frob:tests crates/frob/src/refactor_hotspots.rs::rank
    #[test]
    fn files_without_a_size_are_skipped() {
        let t = txs(&[&["gone", "kept"]]);
        let r = rank(&t, &table(&[("kept", 5)]));
        assert_eq!((r.files, r.top_files, r.top_share_percent), (1, 1, 100));
    }

    // frob:tests crates/frob/src/refactor_hotspots.rs::rank
    #[test]
    fn an_empty_window_is_zero() {
        let none = rank(&[], &BTreeMap::new());
        assert_eq!(
            (none.files, none.top_files, none.top_share_percent),
            (0, 0, 0)
        );
        assert!(none.top.is_empty());
    }

    // frob:tests crates/frob/src/refactor_hotspots.rs::rank
    #[test]
    fn only_the_twenty_best_are_listed() {
        let names: Vec<String> = (0..30).map(|i| format!("f{i:02}")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let sizes: BTreeMap<String, usize> = names
            .iter()
            .enumerate()
            .map(|(i, n)| (n.clone(), i + 1))
            .collect();
        let r = rank(&txs(&[&refs]), &sizes);
        assert_eq!((r.files, r.top.len()), (30, TOP_FILES));
        assert_eq!(r.top[0].path, "f29");
    }

    // frob:tests crates/frob/src/refactor_hotspots.rs::sizes
    #[test]
    fn sizes_count_non_blank_lines_and_skip_missing_and_binary_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("a.rs"), "x\n\n  \ny\n").expect("write");
        std::fs::write(dir.path().join("bin"), [0xff_u8, 0xfe, 0x00]).expect("write");
        let t = txs(&[&["a.rs", "bin", "missing"]]);
        assert_eq!(sizes(dir.path(), &t), table(&[("a.rs", 2)]));
    }
}
