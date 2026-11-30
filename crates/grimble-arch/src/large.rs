//! LARGE001: units longer than the `large_lines` knob.

// frob:ticket 01M3Z7141TW2H3HXJRK1QBHP7T

use std::collections::BTreeMap;

use gob_rules::{Severity, UnresolvedReason};
use gob_symbols::{SymbolGraph, SymbolKind};

use crate::{LARGE, Verdict};

/// True for the kinds whose length is a design smell: callables and type definitions.
fn is_sized(kind: SymbolKind) -> bool {
    matches!(
        kind,
        SymbolKind::Function
            | SymbolKind::Method
            | SymbolKind::Struct
            | SymbolKind::Enum
            | SymbolKind::Trait
            | SymbolKind::Class
            | SymbolKind::Interface
            | SymbolKind::Record
    )
}

/// The lines of `body`: a trailing newline ends the last line rather than starting another.
fn line_count(body: &[u8]) -> usize {
    let parts = body.split(|&b| b == b'\n').count();
    if body.last() == Some(&b'\n') {
        parts - 1
    } else {
        parts
    }
}

/// Findings for units over `limit` lines, and how many units were measured.
pub(crate) fn check(
    graph: &SymbolGraph,
    limit: usize,
    read: &dyn Fn(&str) -> Option<String>,
) -> (Vec<Verdict>, usize) {
    let mut by_file: BTreeMap<&str, Vec<&gob_symbols::SymbolRecord>> = BTreeMap::new();
    for rec in graph.records().filter(|r| is_sized(r.kind) && !r.test) {
        by_file.entry(rec.symref.path()).or_default().push(rec);
    }
    let mut findings = Vec::new();
    let mut measured = 0;
    for (path, recs) in by_file {
        let Some(text) = read(path) else {
            tracing::warn!(path, "LARGE001 could not read a file; it is Unresolved");
            findings.push(Verdict::unresolved(
                LARGE,
                UnresolvedReason::ParseFailed,
                (path, (0, 0)),
                format!("LARGE001 did not measure the units of {path}: the file could not be read"),
                format!("{path}:unreadable"),
            ));
            continue;
        };
        for rec in recs {
            let (start, end) = (
                usize::try_from(u32::from(rec.span.start())).unwrap_or(usize::MAX),
                usize::try_from(u32::from(rec.span.end())).unwrap_or(usize::MAX),
            );
            let Some(body) = text.as_bytes().get(start..end) else {
                tracing::warn!(path, start, end, "LARGE001 span is outside the file text");
                findings.push(Verdict::unresolved(
                    LARGE,
                    UnresolvedReason::ParseFailed,
                    (path, (0, 0)),
                    format!(
                        "LARGE001 did not measure `{}`: its span lies outside the text of {path}",
                        rec.symref
                    ),
                    format!("{}:span", rec.symref),
                ));
                continue;
            };
            measured += 1;
            let lines = line_count(body);
            if lines > limit {
                tracing::debug!(unit = %rec.symref, lines, limit, "LARGE001 unit over the limit");
                findings.push(Verdict::fire(
                    LARGE,
                    Severity::Error,
                    (path, (start, end)),
                    format!(
                        "`{}` is {lines} lines long, over the limit of {limit}",
                        rec.symref.name().unwrap_or("unit")
                    ),
                    rec.symref.to_string(),
                ));
            }
        }
    }
    (findings, measured)
}

#[cfg(test)]
mod tests {
    use super::line_count;

    #[test]
    fn a_trailing_newline_does_not_add_a_line() {
        // frob:tests crates/grimble-arch/src/large.rs::line_count
        assert_eq!(line_count(b"a\nb"), 2);
        assert_eq!(line_count(b"a\nb\n"), 2);
        assert_eq!(line_count(b"a"), 1);
    }
}
