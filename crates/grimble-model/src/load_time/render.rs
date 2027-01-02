//! The text view of a load-time error (comptime.md 6.3).

// frob:ticket 01MBAGMJFXEEH3M4B271Y49SF0

use super::{Label, Line, LoadTimeError};

/// Characters before a label's text: two of indent and the label padded to 8 columns.
const INDENT: usize = 10;
/// The most frames the chain shows without `--verbose` (R4).
const MAX_FRAMES: usize = 3;
/// The most `blocks` lines shown before the rest fold into a count (R6).
const MAX_BLOCKS: usize = 5;

/// The full text: headline, the labelled lines, then `see`. No trailing newline.
pub(super) fn text(e: &LoadTimeError, verbose: bool) -> String {
    let mut out = vec![format!(
        "{} error {}:{}:{}: {}",
        e.code, e.file, e.line, e.column, e.statement
    )];
    for line in visible(e, verbose) {
        push_line(&mut out, &line);
    }
    out.push(format!("  {:<8}frob explain {}", "see", e.code));
    out.join("\n")
}

/// The lines to print, with the chain and the blocked items folded.
fn visible(e: &LoadTimeError, verbose: bool) -> Vec<Line> {
    let ordered = e.ordered();
    let mut out: Vec<Line> = ordered
        .iter()
        .filter(|l| l.label < Label::In)
        .map(|l| (*l).clone())
        .collect();
    out.extend(chain(e, verbose));
    out.extend(
        ordered
            .iter()
            .filter(|l| l.label > Label::Via && l.label < Label::Blocks)
            .map(|l| (*l).clone()),
    );
    out.extend(blocked(e));
    out
}

/// The chain lines: `in` then `via`, repeats counted, at most [`MAX_FRAMES`] unless `verbose`.
fn chain(e: &LoadTimeError, verbose: bool) -> Vec<Line> {
    let frames: Vec<&Line> = e
        .ordered()
        .into_iter()
        .filter(|l| matches!(l.label, Label::In | Label::Via))
        .collect();
    let folded = fold_repeats(&frames);
    if verbose || folded.len() <= MAX_FRAMES {
        return folded;
    }
    let hidden = folded.len() - 2;
    let mut out = vec![folded[0].clone()];
    out.push(plain(
        Label::Via,
        format!("({hidden} frames between; --verbose shows all)"),
    ));
    out.push(folded[folded.len() - 1].clone());
    out
}

/// Consecutive frames with the same text become one with `(x N)`.
fn fold_repeats(frames: &[&Line]) -> Vec<Line> {
    let mut out: Vec<(Line, usize)> = Vec::new();
    for f in frames {
        match out.last_mut() {
            Some((prev, n)) if prev.text == f.text => *n += 1,
            _ => out.push(((*f).clone(), 1)),
        }
    }
    out.into_iter()
        .map(|(mut l, n)| {
            if n > 1 {
                l.text = format!("{} (x {n})", l.text);
            }
            l
        })
        .collect()
}

/// The `blocks` lines: each item once, sorted, folded after [`MAX_BLOCKS`] (R6).
fn blocked(e: &LoadTimeError) -> Vec<Line> {
    let mut items: Vec<&str> = e
        .lines
        .iter()
        .filter(|l| l.label == Label::Blocks)
        .map(|l| l.text.as_str())
        .collect();
    items.sort_unstable();
    items.dedup();
    let total = items.len();
    let mut out: Vec<Line> = items
        .into_iter()
        .take(MAX_BLOCKS)
        .map(|t| plain(Label::Blocks, t.to_owned()))
        .collect();
    if total > MAX_BLOCKS {
        out.push(plain(
            Label::Blocks,
            format!(
                "... and {} more ({total} in all; --json lists all)",
                total - MAX_BLOCKS
            ),
        ));
    }
    out
}

/// A line with no caret.
fn plain(label: Label, text: String) -> Line {
    Line {
        label,
        text,
        caret: None,
    }
}

/// Print one line: the label padded to 8, continuation lines under the text, then the caret line.
fn push_line(out: &mut Vec<String>, line: &Line) {
    let pad = " ".repeat(INDENT);
    for (i, part) in line.text.split('\n').enumerate() {
        if i == 0 {
            out.push(format!("  {:<8}{part}", line.label.word()));
        } else {
            out.push(format!("{pad}{part}"));
        }
    }
    if let Some(c) = line.caret {
        out.push(format!(
            "{pad}{}{}",
            " ".repeat(c.start),
            "^".repeat(c.len.max(1))
        ));
    }
}
