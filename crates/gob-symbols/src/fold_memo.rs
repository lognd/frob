//! A small in-process memo of folded files, so one text is parsed and lowered once per run.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use gob_languages::UnresolvedReason;

use crate::adapter::{FoldError, Folded, ParseStatus};

// frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
/// Total source bytes the memo keeps before it drops its oldest entries.
const MEMO_BYTES: usize = 24 * 1024 * 1024;

// frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
/// What a fold depends on: the path, the caller's digest, the text's own digest and the language.
pub(crate) type MemoKey = (String, String, String, String);

type Cell = Arc<OnceLock<Option<Arc<Folded>>>>;

// frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
/// Folds already done, oldest first, bounded by the bytes of source they came from.
///
/// Every grimble lint and pass folds the same file text on its own, so a 12,000-function file
/// was parsed and lowered once per consumer. Concurrent callers of one key share one fold.
pub(crate) struct FoldMemo {
    slots: Mutex<Vec<(MemoKey, usize, Cell)>>,
    budget: usize,
    runs: AtomicUsize,
}

impl FoldMemo {
    // frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
    /// An empty memo that keeps at most `budget` bytes of source.
    pub(crate) const fn new(budget: usize) -> Self {
        Self {
            slots: Mutex::new(Vec::new()),
            budget,
            runs: AtomicUsize::new(0),
        }
    }

    // frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
    /// How many times `fold` actually ran (a memo hit does not count).
    #[cfg(test)]
    pub(crate) fn runs(&self) -> usize {
        self.runs.load(Ordering::Relaxed)
    }

    // frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
    /// The fold for `key`: a copy of the memoised one, else `fold`'s result (kept when it is `Ok`).
    pub(crate) fn get_or_fold(
        &self,
        key: MemoKey,
        bytes: usize,
        fold: impl Fn() -> Result<Folded, FoldError>,
    ) -> Result<Folded, FoldError> {
        let cell = self.cell_for(key, bytes);
        let kept = cell.get_or_init(|| {
            self.runs.fetch_add(1, Ordering::Relaxed);
            fold().ok().filter(machine_independent).map(Arc::new)
        });
        match kept {
            Some(folded) => Ok(Folded::clone(folded)),
            // A fold that failed is an adapter bug: run it again for the error to report.
            None => fold(),
        }
    }

    // frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
    /// The cell for `key`, added (and the oldest entries evicted to fit `budget`) when new.
    fn cell_for(&self, key: MemoKey, bytes: usize) -> Cell {
        let mut slots = self
            .slots
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, _, cell)) = slots.iter().find(|(k, _, _)| *k == key) {
            return Arc::clone(cell);
        }
        let cell = Cell::default();
        slots.push((key, bytes, Arc::clone(&cell)));
        while slots.len() > 1 && slots.iter().map(|(_, b, _)| *b).sum::<usize>() > self.budget {
            slots.remove(0);
        }
        cell
    }
}

// frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
/// False for a fold whose parse timed out: that depends on machine load, so it is never kept.
fn machine_independent(f: &Folded) -> bool {
    !matches!(
        &f.file.parse_status,
        ParseStatus::Failed { reason } if *reason == UnresolvedReason::TimedOut.to_string()
    )
}

// frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
/// The process-wide memo [`crate::fold_file`] reads through.
pub(crate) fn shared() -> &'static FoldMemo {
    static SHARED: FoldMemo = FoldMemo::new(MEMO_BYTES);
    &SHARED
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> MemoKey {
        ("a.rs".into(), "d".into(), text.into(), "rust".into())
    }

    fn folded() -> Result<Folded, FoldError> {
        let input = crate::adapter::FileInput {
            path: "a.txt",
            digest: "d",
            size: 1,
        };
        crate::fold::opaque_file(&input, "txt")
    }

    // frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
    // frob:tests crates/gob-symbols/src/fold_memo.rs::get_or_fold
    #[test]
    fn one_text_is_folded_once_however_many_ask() {
        let memo = FoldMemo::new(1024);
        for _ in 0..5 {
            memo.get_or_fold(key("t"), 10, folded).expect("fold");
        }
        assert_eq!(memo.runs(), 1);
        memo.get_or_fold(key("other"), 10, folded).expect("fold");
        assert_eq!(memo.runs(), 2);
    }

    // frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
    // frob:tests crates/gob-symbols/src/fold_memo.rs::cell_for
    #[test]
    fn the_oldest_entry_is_dropped_past_the_byte_budget() {
        let memo = FoldMemo::new(15);
        memo.get_or_fold(key("a"), 10, folded).expect("fold");
        memo.get_or_fold(key("b"), 10, folded).expect("fold");
        assert_eq!(memo.runs(), 2);
        memo.get_or_fold(key("b"), 10, folded).expect("fold");
        assert_eq!(memo.runs(), 2, "the newest stays");
        memo.get_or_fold(key("a"), 10, folded).expect("fold");
        assert_eq!(memo.runs(), 3, "the oldest was evicted and folds again");
    }
}
