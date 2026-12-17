//! `LineIndex`: byte offset to line/column and back.

use crate::size::{TextSize, TextTooLarge};

/// A 1-based line and 1-based UTF-8 byte column.
///
/// ```
/// use gob_text::LineCol;
/// let lc = LineCol { line: 2, col: 3 };
/// assert_eq!(lc.to_string(), "2:3");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LineCol {
    /// 1-based line number.
    pub line: u32,
    /// 1-based column, counted in UTF-8 bytes from the line start.
    pub col: u32,
}

impl std::fmt::Display for LineCol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

/// Start offsets of every line of a text (lines end at `\n`; `\r\n` works).
///
/// ```
/// use gob_text::{LineIndex, LineCol, TextSize};
/// let idx = LineIndex::new("ab\ncd").unwrap();
/// assert_eq!(idx.line_col(TextSize::new(4)), Some(LineCol { line: 2, col: 2 }));
/// assert_eq!(idx.offset(LineCol { line: 2, col: 2 }), Some(TextSize::new(4)));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineIndex {
    line_starts: Vec<TextSize>,
    len: TextSize,
}

impl Default for LineIndex {
    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    /// The index of the empty text: one line, so every offset reads as line 1. What a caller
    /// falls back to (`LineIndex::new(text).unwrap_or_default()`) for a text past `u32::MAX`
    /// bytes, which no parsed model addresses.
    fn default() -> Self {
        Self {
            line_starts: vec![TextSize::new(0)],
            len: TextSize::new(0),
        }
    }
}

impl LineIndex {
    /// Index `text`; fails if it is larger than `u32::MAX` bytes.
    ///
    /// # Errors
    ///
    /// Returns [`TextTooLarge`] when `text.len()` does not fit in `u32`.
    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    pub fn new(text: &str) -> Result<Self, TextTooLarge> {
        Self::from_bytes(text.as_bytes())
    }

    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    /// Index `bytes`, which need not be valid UTF-8 (a file read raw): lines end at `\n`.
    ///
    /// # Errors
    ///
    /// Returns [`TextTooLarge`] when `bytes.len()` does not fit in `u32`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TextTooLarge> {
        let len = TextSize::try_from(bytes.len())?;
        let mut line_starts = vec![TextSize::new(0)];
        for (i, b) in bytes.iter().enumerate() {
            if *b == b'\n' {
                // i + 1 <= len, which fits in u32 (checked above).
                line_starts.push(TextSize::try_from(i + 1)?);
            }
        }
        Ok(Self { line_starts, len })
    }

    /// Number of lines (a trailing newline starts a final empty line).
    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    /// Total text length in bytes.
    pub fn text_len(&self) -> TextSize {
        self.len
    }

    /// Start offset of 1-based `line`, or `None` if out of range.
    pub fn line_start(&self, line: u32) -> Option<TextSize> {
        let i = usize::try_from(line.checked_sub(1)?).ok()?;
        self.line_starts.get(i).copied()
    }

    /// End offset of 1-based `line`, excluding the line terminator.
    pub fn line_end(&self, text: &str, line: u32) -> Option<TextSize> {
        let start = self.line_start(line)?;
        let next = self.line_start(line + 1).unwrap_or(self.len);
        let mut end = next.to_usize();
        let bytes = text.as_bytes();
        if end > start.to_usize() && bytes[end - 1] == b'\n' {
            end -= 1;
            if end > start.to_usize() && bytes[end - 1] == b'\r' {
                end -= 1;
            }
        }
        TextSize::try_from(end).ok()
    }

    /// 1-based line and byte column of `offset`; `None` past the end.
    pub fn line_col(&self, offset: TextSize) -> Option<LineCol> {
        if offset > self.len {
            return None;
        }
        let line_idx = self.line_starts.partition_point(|s| *s <= offset) - 1;
        let start = self.line_starts[line_idx];
        Some(LineCol {
            line: u32::try_from(line_idx).ok()? + 1,
            col: u32::from(offset) - u32::from(start) + 1,
        })
    }

    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    /// The 1-based line holding byte `offset`; an offset past the end counts as the end.
    ///
    /// A binary search over the line starts, so a loop over many offsets of one text builds the
    /// index once. Unlike [`LineIndex::line_col`] it never fails, and it takes the byte offset as
    /// a `usize` (no char-boundary requirement), the shape every hit-site caller holds.
    ///
    /// ```
    /// let idx = gob_text::LineIndex::new("a\nb\nc").unwrap();
    /// assert_eq!(idx.line_at(3), 2);
    /// assert_eq!(idx.line_at(99), 3);
    /// ```
    #[must_use]
    pub fn line_at(&self, offset: usize) -> u32 {
        let at = u32::try_from(offset).map_or(self.len, |o| TextSize::new(o).min(self.len));
        let n = self.line_starts.partition_point(|s| *s <= at);
        u32::try_from(n).unwrap_or(u32::MAX)
    }

    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    /// The 1-based line holding byte `offset`, or `None` when `offset` is past the end of the text
    /// (the strict sibling of [`LineIndex::line_at`], for callers that must tell a miss).
    ///
    /// ```
    /// let idx = gob_text::LineIndex::new("a\nb").unwrap();
    /// assert_eq!(idx.try_line_at(2), Some(2));
    /// assert_eq!(idx.try_line_at(3), Some(2));
    /// assert_eq!(idx.try_line_at(4), None);
    /// ```
    #[must_use]
    pub fn try_line_at(&self, offset: usize) -> Option<u32> {
        let at = TextSize::new(u32::try_from(offset).ok()?);
        self.line_col(at).map(|lc| lc.line)
    }

    /// Inverse of [`LineIndex::line_col`]; `None` if out of range.
    pub fn offset(&self, lc: LineCol) -> Option<TextSize> {
        let start = self.line_start(lc.line)?;
        let off = u32::from(start).checked_add(lc.col.checked_sub(1)?)?;
        // A column may point at most at the end of its line (the newline
        // itself or EOF), never into the next line.
        let limit = self
            .line_start(lc.line + 1)
            .map_or(u32::from(self.len), |n| u32::from(n) - 1);
        (off <= limit).then_some(TextSize::new(off))
    }

    /// 1-based column of `offset` counted in UTF-16 code units (for LSP).
    ///
    /// `text` must be the text this index was built from. Returns `None`
    /// if `offset` is out of range or not on a char boundary.
    pub fn utf16_col(&self, text: &str, offset: TextSize) -> Option<u32> {
        let lc = self.line_col(offset)?;
        let start = self.line_start(lc.line)?.to_usize();
        let line_prefix = text.get(start..offset.to_usize())?;
        let units: usize = line_prefix.chars().map(char::len_utf16).sum();
        Some(u32::try_from(units).ok()? + 1)
    }
}

/// The 1-based line holding byte `offset` of `text`; an offset past the end counts as the end.
///
/// One pass over the text, with no index built: for a single lookup. Many lookups into one text
/// belong to a [`LineIndex`].
///
/// ```
/// assert_eq!(gob_text::line_of("a\nb\nc", 3), 2);
/// assert_eq!(gob_text::line_of("a\nb", 99), 2);
/// ```
#[must_use]
pub fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    // Split on the newline byte: counts lines without requiring `end` on a character boundary.
    text.as_bytes()[..end].split(|b| *b == b'\n').count()
}

/// Line lookups over many hits in many files: each file is indexed once, on its first lookup, and
/// every later lookup is a binary search. The caller supplies the loader, so the same cache serves
/// a capped raw read and a git-normalised read alike; this crate does no I/O.
#[derive(Debug, Default)]
pub struct LineCache {
    /// The index per key; `None` when the loader could not produce one (a lookup then reads 0).
    files: std::collections::HashMap<String, Option<LineIndex>>,
}

impl LineCache {
    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    /// An empty cache.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    /// The 1-based line holding byte `offset` of the file keyed `key`; 0 when `load` (called once
    /// per key, on the first lookup) returns `None`, so an unreadable file fails closed.
    ///
    /// ```
    /// let mut cache = gob_text::LineCache::new();
    /// let load = || gob_text::LineIndex::new("a\nb\n").ok();
    /// assert_eq!(cache.line_in("f", 2, load), 2);
    /// assert_eq!(cache.line_in("g", 2, || None), 0);
    /// ```
    pub fn line_in(
        &mut self,
        key: &str,
        offset: usize,
        load: impl FnOnce() -> Option<LineIndex>,
    ) -> u32 {
        if !self.files.contains_key(key) {
            self.files.insert(key.to_owned(), load());
        }
        self.files
            .get(key)
            .and_then(Option::as_ref)
            .map_or(0, |index| index.line_at(offset))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // frob:tests crates/gob-text/src/line_index.rs::line_of
    #[test]
    fn line_of_counts_newlines_and_clamps_the_offset() {
        assert_eq!(line_of("", 0), 1);
        assert_eq!(line_of("a\nb\nc", 0), 1);
        assert_eq!(line_of("a\nb\nc", 2), 2);
        assert_eq!(line_of("a\nb\nc", 4), 3);
        assert_eq!(line_of("a\nb", usize::MAX), 2);
        // An offset inside a multibyte character does not panic.
        assert_eq!(line_of("\u{e9}\nx", 1), 1);
    }

    // frob:ticket 01M9QAE6MXGGE00MZFTS4KPWVP
    // frob:tests crates/gob-text/src/line_index.rs::line_at
    #[test]
    fn line_at_matches_line_of_for_every_offset_and_clamps() {
        for text in ["", "a", "a\nb\nc", "a\r\nb\n", "\n\n", "\u{e9}\nx\n"] {
            let idx = LineIndex::new(text).unwrap();
            for off in 0..=text.len() + 3 {
                assert_eq!(
                    idx.line_at(off),
                    u32::try_from(line_of(text, off)).unwrap(),
                    "{text:?} @ {off}"
                );
            }
            assert_eq!(idx.line_at(usize::MAX), idx.line_at(text.len()));
        }
    }

    // frob:ticket 01M9QAE6MXGGE00MZFTS4KPWVP
    // frob:tests crates/gob-text/src/line_index.rs::line_at
    #[test]
    fn line_at_puts_a_newline_byte_on_the_line_it_ends() {
        let idx = LineIndex::new("a\nb").unwrap();
        assert_eq!((idx.line_at(1), idx.line_at(2)), (1, 2));
    }

    // frob:ticket 01M9QAE6MXGGE00MZFTS4KPWVP
    // frob:tests crates/gob-text/src/line_index.rs::line_at
    #[test]
    fn line_at_matches_the_vector_the_crunk_rules_newline_table_pinned() {
        // The vector the crunk-rules newline-table copy pinned before it moved here.
        let idx = LineIndex::new("a\nbc\n\nd").unwrap();
        let lines: Vec<u32> = [0, 1, 2, 4, 5, 6]
            .iter()
            .map(|at| idx.line_at(*at))
            .collect();
        assert_eq!(lines, vec![1, 1, 2, 2, 3, 4]);
    }

    // frob:ticket 01M9QAE6MXGGE00MZFTS4KPWVP
    // frob:tests crates/gob-text/src/line_index.rs::try_line_at
    #[test]
    fn try_line_at_agrees_in_range_and_refuses_past_the_end() {
        let idx = LineIndex::new("a\nb").unwrap();
        assert_eq!((idx.try_line_at(0), idx.try_line_at(3)), (Some(1), Some(2)));
        assert_eq!(idx.try_line_at(4), None);
        assert_eq!(idx.try_line_at(usize::MAX), None);
    }

    // frob:ticket 01M9QAE6MXGGE00MZFTS4KPWVP
    // frob:tests crates/gob-text/src/line_index.rs::from_bytes
    #[test]
    fn raw_bytes_keep_their_own_offsets() {
        let raw = LineIndex::from_bytes(b"\xff\n\xfe\nz").unwrap();
        assert_eq!((raw.line_at(0), raw.line_at(2), raw.line_at(5)), (1, 2, 3));
    }

    // frob:ticket 01M9QAE6MXGGE00MZFTS4KPWVP
    // frob:tests crates/gob-text/src/line_index.rs::default
    #[test]
    fn the_empty_fallback_reads_every_offset_as_line_one() {
        assert_eq!(LineIndex::default().line_at(40), 1);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-text/src/line_index.rs::LineCache.line_in
    #[test]
    fn a_cache_loads_each_key_once() {
        let mut cache = LineCache::new();
        let mut loads = 0;
        let text = "a\nbb\n\nccc\n";
        for offset in 0..=text.len() + 2 {
            // A second load would read a one-line text, so each line below proves one load.
            let got = cache.line_in("f", offset, || {
                loads += 1;
                LineIndex::new(if loads == 1 { text } else { "" }).ok()
            });
            assert_eq!(
                got,
                u32::try_from(line_of(text, offset)).unwrap(),
                "{offset}"
            );
        }
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-text/src/line_index.rs::LineCache.line_in
    #[test]
    fn a_key_that_failed_to_load_fails_closed_to_zero_and_is_not_retried() {
        let mut cache = LineCache::new();
        assert_eq!(cache.line_in("gone", 2, || None), 0);
        assert_eq!(cache.line_in("gone", 2, || LineIndex::new("x\ny").ok()), 0);
    }

    #[test]
    fn crlf_and_trailing_newline() {
        let text = "a\r\nb\n";
        let idx = LineIndex::new(text).unwrap();
        assert_eq!(idx.line_count(), 3);
        assert_eq!(idx.line_end(text, 1), Some(TextSize::new(1)));
        assert_eq!(idx.line_end(text, 2), Some(TextSize::new(4)));
        assert_eq!(idx.line_end(text, 3), Some(TextSize::new(5)));
        assert_eq!(idx.line_start(0), None);
    }

    #[test]
    fn out_of_range() {
        let idx = LineIndex::new("ab").unwrap();
        assert_eq!(idx.line_col(TextSize::new(3)), None);
        assert_eq!(idx.offset(LineCol { line: 1, col: 4 }), None);
        assert_eq!(idx.offset(LineCol { line: 1, col: 0 }), None);
    }

    #[test]
    fn utf16_columns() {
        let text = "a\u{1F600}b";
        let idx = LineIndex::new(text).unwrap();
        // 'b' is at byte 5, after 1 + 2 UTF-16 units.
        assert_eq!(idx.utf16_col(text, TextSize::new(5)), Some(4));
        // Offset inside the emoji is not a char boundary.
        assert_eq!(idx.utf16_col(text, TextSize::new(2)), None);
    }

    proptest! {
        #[test]
        fn offset_roundtrip(text in "\\PC*\n?\\PC*\r?\n?\\PC*", pick in any::<prop::sample::Index>()) {
            let idx = LineIndex::new(&text).unwrap();
            let offset = TextSize::try_from(pick.index(text.len() + 1)).unwrap();
            let lc = idx.line_col(offset).unwrap();
            prop_assert!(lc.line >= 1 && lc.col >= 1);
            prop_assert_eq!(idx.offset(lc), Some(offset));
        }

        #[test]
        fn line_starts_are_consistent(text in "[a-z\u{e9}\u{1F600}\n]*") {
            let idx = LineIndex::new(&text).unwrap();
            prop_assert_eq!(idx.line_count(), text.matches('\n').count() + 1);
            for line in 1..=u32::try_from(idx.line_count()).unwrap() {
                let s = idx.line_start(line).unwrap();
                prop_assert_eq!(idx.line_col(s), Some(LineCol { line, col: 1 }));
            }
        }
    }
}
