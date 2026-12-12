//! Shared reading of the ingested styles for the rules that judge declarations.

// frob:ticket 01M43ATB4X0B56W8T0G8MQFYVM

use std::path::Path;

use crunk_ingest::{Bucket, ProjectStyles, Stylesheet};
use crunk_spec::DesignSpec;

/// `path` relative to the project root with forward slashes, the form a located finding carries.
///
/// A path outside the root (it should not occur: the walk is rooted there) is returned as given.
pub fn site_path(spec: &DesignSpec, path: &Path) -> String {
    let rel = path.strip_prefix(&spec.root).unwrap_or(path);
    gob_path::forward_slashes(rel)
}

/// True for the generated tokens sheet, where the palette literals themselves live.
pub fn is_tokens_sheet(sheet: &Stylesheet) -> bool {
    sheet.bucket == Some(Bucket::Tokens)
}

/// How many sheets a declaration rule examines: every ingested sheet except the generated tokens
/// sheet. Zero means the rule judged nothing, which the pipeline reports as Unresolved.
pub fn examined_sheets(styles: &ProjectStyles) -> usize {
    styles.sheets.iter().filter(|s| !is_tokens_sheet(s)).count()
}

// frob:ticket 01M43ATBPPR5QCY0CSPPTNEDQ0
/// The byte offset where the 1-based `line` starts in `source`, so a line-located fact (a class
/// selector, a custom property) can anchor a finding; a line past the end maps to the end.
pub fn line_offset(source: &str, line: u32) -> usize {
    let skip = line.saturating_sub(1) as usize;
    if skip == 0 {
        return 0;
    }
    source
        .match_indices('\n')
        .nth(skip - 1)
        .map_or(source.len(), |(at, _)| at + 1)
}

/// The start offset of every line of one source, built once so a sheet with many findings anchors
/// each in constant time instead of rescanning the text per finding (as [`line_offset`] would).
#[derive(Debug, Clone)]
pub struct LineStarts {
    starts: Vec<usize>,
    len: usize,
}

impl LineStarts {
    /// Index the lines of `source`.
    pub fn new(source: &str) -> Self {
        let starts = std::iter::once(0)
            .chain(source.match_indices('\n').map(|(at, _)| at + 1))
            .collect();
        Self {
            starts,
            len: source.len(),
        }
    }

    /// The byte offset where the 1-based `line` starts; a line past the end maps to the end.
    /// Agrees with [`line_offset`].
    pub fn offset(&self, line: u32) -> usize {
        let at = line.saturating_sub(1) as usize;
        self.starts.get(at).copied().unwrap_or(self.len)
    }

    // frob:ticket 01M9MHQ25W3TDT3TFVTJ0580BN
    /// The byte range a finding about `utility` covers: the token's own span, read from the
    /// parsed literal at ingest, or the start of its line when it has none.
    pub fn utility_range(&self, utility: &crunk_ingest::LocatedUtility) -> (usize, usize) {
        utility.span.unwrap_or_else(|| {
            let at = self.offset(utility.line);
            (at, at)
        })
    }
}

#[cfg(test)]
mod line_starts_tests {
    use super::*;

    fn located(line: u32, span: Option<(usize, usize)>) -> crunk_ingest::LocatedUtility {
        crunk_ingest::LocatedUtility {
            name: "p-1".to_string(),
            line,
            variants: Vec::new(),
            span,
        }
    }

    // frob:ticket 01M9MHQ25W3TDT3TFVTJ0580BN
    // frob:tests crates/crunk-rules/src/sheets.rs::LineStarts.utility_range
    #[test]
    fn a_token_reports_its_own_span_or_else_the_start_of_its_line() {
        let index = LineStarts::new("ab\ncd");
        assert_eq!(index.utility_range(&located(2, Some((4, 5)))), (4, 5));
        assert_eq!(index.utility_range(&located(2, None)), (3, 3));
    }

    // frob:tests crates/crunk-rules/src/sheets.rs::LineStarts
    #[test]
    fn line_starts_agree_with_line_offset_everywhere() {
        for source in [
            "",
            "a",
            "a
",
            "a
bb

ccc",
            "

",
        ] {
            let index = LineStarts::new(source);
            for line in 0..8 {
                assert_eq!(
                    index.offset(line),
                    line_offset(source, line),
                    "{source:?} line {line}"
                );
            }
        }
        assert_eq!(
            LineStarts::new(
                "x
y"
            )
            .offset(2),
            2
        );
    }
}
