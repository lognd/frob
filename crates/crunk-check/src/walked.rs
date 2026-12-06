//! Findings of a CRLF stylesheet resolve to line and column against the walked text.
//!
//! The stylesheet ingest reads a sheet's raw bytes (its fixes edit those bytes), but the report
//! resolves a finding's span against the walked text, which the walk normalizes (CRLF to LF under
//! autocrlf or `eol=lf`). Left alone, every carriage return before a finding shifts it one byte:
//! columns drift by the line number and the last finding falls off the end of the file.

// frob:ticket 01M96D2ZHW3VDJ5DQM72QVKV13

use std::collections::HashMap;

use gob_check::Snapshot;
use gob_rules::Finding;
use gob_text::{FileInterner, Span, TextRange, TextSize};

use crate::Crunk;
use crate::packs;

/// The raw offsets of the carriage returns (before a line feed) of one sheet.
type Returns = Vec<usize>;

/// The raw offsets of every CRLF carriage return in `raw`.
fn returns_of(raw: &str) -> Returns {
    raw.as_bytes()
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w == b"\r\n")
        .map(|(i, _)| i)
        .collect()
}

/// For every ingested sheet whose walked text is its raw text with CRLF turned into LF, the raw
/// offsets of those carriage returns, by site path.
fn dropped_returns(snap: &Snapshot<Crunk>) -> HashMap<String, Returns> {
    let mut out = HashMap::new();
    let (Some(spec), Some(styles)) = (snap.inputs.spec.as_ref(), snap.inputs.styles.as_ref())
    else {
        return out;
    };
    for sheet in styles.sheets.iter().filter(|s| s.source.contains('\r')) {
        let path = crunk_rules::sheets::site_path(spec, &sheet.path);
        let Ok(walked) = snap.core.text(&path) else {
            continue;
        };
        if sheet.source.replace("\r\n", "\n") == walked {
            out.insert(path, returns_of(&sheet.source));
        }
    }
    out
}

/// `offset` of the raw text, moved to the walked text that lost the carriage returns before it.
fn shifted(returns: &[usize], offset: TextSize) -> TextSize {
    let at = offset.to_usize();
    let lost = returns.partition_point(|&cr| cr < at);
    TextSize::new(u32::try_from(at - lost).unwrap_or(u32::MAX))
}

/// `finding` with its span moved from raw to walked offsets when its file is a CRLF sheet.
fn remap(finding: &mut Finding, files: &FileInterner, sheets: &HashMap<String, Returns>) {
    let Some(span) = finding.span else { return };
    let Some(returns) = files.path(span.file).and_then(|p| sheets.get(p)) else {
        return;
    };
    let start = shifted(returns, span.range.start());
    let end = shifted(returns, span.range.end()).max(start);
    finding.span = Some(Span::new(span.file, TextRange::new(start, end)));
}

/// Move the crunk-rules findings of CRLF sheets onto walked offsets; pack findings are already
/// judged over the walked text and keep theirs.
pub fn onto_walked<'a>(
    snap: &Snapshot<Crunk>,
    files: &FileInterner,
    findings: impl Iterator<Item = &'a mut Finding>,
) {
    let sheets = dropped_returns(snap);
    if sheets.is_empty() {
        return;
    }
    let pack = packs::rule_ids();
    for f in findings.filter(|f| !pack.contains(&f.rule.as_str())) {
        remap(f, files, &sheets);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-check/src/walked.rs::shifted
    #[test]
    fn offsets_lose_one_byte_per_earlier_carriage_return() {
        let raw = ".a {}\r\n.b {}\r\n.c {}\r\n";
        let returns = returns_of(raw);
        let walked = raw.replace("\r\n", "\n");
        let at = raw.find(".c").expect("c");
        let moved = shifted(&returns, TextSize::new(u32::try_from(at).expect("fits"))).to_usize();
        assert_eq!(&walked[moved..moved + 2], ".c");
        assert_eq!(shifted(&returns, TextSize::new(0)).to_usize(), 0);
    }
}
