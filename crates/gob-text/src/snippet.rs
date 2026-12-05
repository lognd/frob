//! Snippet renderer: a source line with a caret line under a span.

use std::fmt;

use crate::line_index::LineCol;
use crate::size::TextRange;
use crate::source::SourceText;

/// The most chars of a source line shown whole; a longer line is cut to a window around the span.
const MAX_LINE_CHARS: usize = 200;
/// The chars kept around the span start when a line is cut.
const WINDOW_CHARS: usize = 120;
/// Marks where a windowed line was cut.
const ELLIPSIS: &str = "...";

/// The first line of a span plus a caret line aligned beneath it.
///
/// `Display` prints the line, a newline, then the caret line (no trailing
/// newline). Tabs in the prefix are kept in the caret line so it aligns.
///
/// ```
/// use gob_text::{SourceText, TextRange, render_snippet};
/// let src = SourceText::new("a = bad\n").unwrap();
/// let s = render_snippet(&src, TextRange::new(4u32.into(), 7u32.into())).unwrap();
/// assert_eq!(s.line_number, 1);
/// assert_eq!(s.to_string(), "a = bad\n    ^^^");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snippet {
    /// 1-based line number of the span start.
    pub line_number: u32,
    /// Text of that line without its terminator.
    pub line: String,
    /// Spaces/tabs then carets aligned under the span.
    pub caret_line: String,
}

impl fmt::Display for Snippet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\n{}", self.line, self.caret_line)
    }
}

/// Render the line holding the start of `range` with carets under it.
///
/// Multi-line spans are clipped to the first line; empty spans get one
/// caret. A line over 200 chars is cut to a 120-char window around the span (marked with `...`) so a minified
/// file cannot print a megabyte line or caret line. Returns `None` if `range` is out of bounds or splits a char.
///
/// ```
/// use gob_text::{SourceText, TextRange, render_snippet};
/// let src = SourceText::new("x\n").unwrap();
/// assert!(render_snippet(&src, TextRange::new(5u32.into(), 6u32.into())).is_none());
/// ```
// frob:ticket 01M91ZHJZP2X93JMV3GMTJZVH4
pub fn render_snippet(source: &SourceText, range: TextRange) -> Option<Snippet> {
    let LineCol { line, col } = source.line_col(range.start())?;
    let text = source.as_str();
    let idx = source.line_index();
    let line_start = idx.line_start(line)?;
    let line_end = idx.line_end(text, line)?;
    let line_text = text.get(line_start.to_usize()..line_end.to_usize())?;

    let prefix_len = (col - 1) as usize;
    let prefix = line_text.get(..prefix_len)?;
    let clipped_end = range.end().min(line_end).max(range.start());
    let covered = text.get(range.start().to_usize()..clipped_end.to_usize())?;

    let covered_chars = covered.chars().count().max(1);
    let prefix_chars = prefix.chars().count();
    let (line_out, caret_line) =
        if line_text.chars().take(MAX_LINE_CHARS + 1).count() <= MAX_LINE_CHARS {
            (line_text.to_owned(), caret_under(prefix, 0, covered_chars))
        } else {
            window(line_text, prefix_chars, covered_chars)
        };

    Some(Snippet {
        line_number: line,
        line: line_out,
        caret_line,
    })
}

/// Spaces (tabs kept) for the first `skip`-th onward chars of `prefix`, then `carets` carets.
fn caret_under(prefix: &str, skip: usize, carets: usize) -> String {
    let mut out: String = prefix
        .chars()
        .skip(skip)
        .map(|c| if c == '\t' { '\t' } else { ' ' })
        .collect();
    out.extend(std::iter::repeat_n('^', carets));
    out
}

/// A [`WINDOW_CHARS`]-char window of `line_text` around the span start (`col` chars in), with `...` markers
/// where text was cut, and the caret line aligned under it; the carets stop at the window's end.
fn window(line_text: &str, col: usize, covered: usize) -> (String, String) {
    let start = col.saturating_sub(WINDOW_CHARS / 2);
    let body: String = line_text.chars().skip(start).take(WINDOW_CHARS).collect();
    let body_chars = body.chars().count();
    let cut_after = line_text.chars().nth(start + body_chars).is_some();
    let lead = if start > 0 { ELLIPSIS } else { "" };
    let tail = if cut_after { ELLIPSIS } else { "" };
    let carets = covered.min(body_chars.saturating_sub(col - start)).max(1);
    let prefix: String = line_text.chars().take(col).collect();
    let mut caret_line = " ".repeat(lead.len());
    caret_line.push_str(&caret_under(&prefix, start, carets));
    (format!("{lead}{body}{tail}"), caret_line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(a: u32, b: u32) -> TextRange {
        TextRange::new(a.into(), b.into())
    }

    #[test]
    fn multiline_clipped_and_empty_span() {
        let src = SourceText::new("ab\ncd\n").unwrap();
        assert_eq!(render_snippet(&src, r(1, 5)).unwrap().to_string(), "ab\n ^");
        assert_eq!(render_snippet(&src, r(4, 4)).unwrap().to_string(), "cd\n ^");
    }

    #[test]
    fn tabs_and_wide_chars_align_by_char() {
        let src = SourceText::new("\t\u{e9}x\n").unwrap();
        let s = render_snippet(&src, r(3, 4)).unwrap();
        assert_eq!(s.caret_line, "\t ^");
    }

    #[test]
    fn crlf_line_is_trimmed() {
        let src = SourceText::new("ab\r\ncd").unwrap();
        assert_eq!(render_snippet(&src, r(0, 2)).unwrap().line, "ab");
    }

    #[test]
    fn invalid_boundary_is_none() {
        let src = SourceText::new("\u{e9}").unwrap();
        assert!(render_snippet(&src, r(1, 2)).is_none());
    }

    #[test]
    fn a_long_line_is_windowed_around_the_column() {
        let text = format!("{}BAD{}\n", "a".repeat(5_000_000), "b".repeat(100));
        let src = SourceText::new(text.as_str()).unwrap();
        let s = render_snippet(&src, r(5_000_000, 5_000_003)).unwrap();
        assert!(s.line.len() < 200, "{}", s.line.len());
        assert!(s.line.starts_with("...") && s.line.ends_with("..."));
        assert!(s.line.contains("BAD"));
        assert!(s.caret_line.len() < 200);
        let at = s.caret_line.find('^').unwrap();
        assert_eq!(&s.line[at..at + 3], "BAD");
    }

    #[test]
    fn a_long_span_stops_its_carets_at_the_window() {
        let text = format!("{}\n", "x".repeat(10_000));
        let src = SourceText::new(text.as_str()).unwrap();
        let s = render_snippet(&src, r(0, 9_000)).unwrap();
        assert!(s.line.ends_with("..."));
        assert!(s.caret_line.len() <= 120);
    }

    #[test]
    fn a_short_line_is_untouched() {
        let src = SourceText::new(format!("{}\n", "y".repeat(200))).unwrap();
        assert_eq!(
            render_snippet(&src, r(10, 12)).unwrap().line,
            "y".repeat(200)
        );
    }
}
