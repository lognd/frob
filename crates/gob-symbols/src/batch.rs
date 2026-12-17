//! The batch adapter (fidelity F1): a cmd.exe `.bat` / `.cmd` script read by
//! [`crate::batch_lex`] (no tree-sitter grammar) to a U term of label units.
//!
//! # Mapping (rho)
//!
//! - The file is a `unit(file, impl)`. Each `:label` line starts one `unit(function)` named after
//!   the label, as written, running to the next label or the end of the file: `call :label` jumps
//!   into it the way a function is called. Its body is one `lit` of its source text and it is
//!   `public`: a script has no visibility. A `::` comment is not a label.
//! - Commands are not units and not call sites: the capability scanner ([`crate::batch_uses`])
//!   reads them from the text.
//! - A statement the reader cannot follow (an unclosed block, an `if` with no command) becomes a
//!   `hole(parse-error)` node, so the file reads as a partial parse.
//!
//! Label names are matched ignoring case by cmd.exe; the unit keeps the spelling it was written
//! with (the first of two same-named labels is the one `goto` and `call` reach).

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF

use std::sync::Arc;

use gob_ir::{NodeId, NodeSpec, Operator, TermError};
use gob_languages::ParseLimits;

use crate::adapter::{
    Adapter, CapabilityDecl, ConcreteTree, Fidelity, FileInput, FoldError, Folded, Lang,
};
use crate::batch_lex::{self as lex, Cmd};
use crate::fold::{Cx, failed_file, finish_tree};
use crate::pipeline::EXTRACTOR_VERSION;
use crate::view::{self, ATTR_VISIBILITY};

type R<T> = Result<T, TermError>;

/// The adapter tag (`batch`).
const TAG: &str = "batch";

/// The batch adapter.
#[derive(Debug, Clone, Copy, Default)]
pub struct BatchAdapter;

impl Adapter for BatchAdapter {
    fn language(&self) -> &'static str {
        TAG
    }

    fn identity(&self) -> String {
        format!("gob-symbols/batch/v{EXTRACTOR_VERSION}")
    }

    fn fidelity(&self) -> Fidelity {
        gob_caps::lang_fidelity(Lang::Batch)
    }

    fn capabilities(&self) -> CapabilityDecl {
        CapabilityDecl::for_lang(Lang::Batch)
    }

    fn parse(&self, text: &str, _limits: &ParseLimits) -> ConcreteTree {
        ConcreteTree::Source(Arc::from(text))
    }

    fn fold(&self, tree: &ConcreteTree, input: &FileInput<'_>) -> Result<Folded, FoldError> {
        match tree {
            ConcreteTree::Source(text) => fold_text(text, input),
            _ => failed_file(
                input,
                TAG,
                gob_languages::UnresolvedReason::GrammarUnavailable,
            ),
        }
    }
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// True when `path` is a batch script (`.bat` or `.cmd`, any case).
#[must_use]
pub fn is_batch_path(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("bat") || e.eq_ignore_ascii_case("cmd"))
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// Folds a batch script into one unit per label and one hole per statement it cannot read.
fn fold_text(text: &str, input: &FileInput<'_>) -> Result<Folded, FoldError> {
    let read = lex::read(text);
    let mut cx = Cx::new(input.path, TAG, text);
    let mut kids = Vec::new();
    for (i, label) in read.labels.iter().enumerate() {
        let end = read.labels.get(i + 1).map_or(text.len(), |n| n.start);
        kids.push(label_unit(&mut cx, text, &label.name, label.start, end)?);
    }
    for start in broken_starts(&read.cmds) {
        let loc = cx.loc(start, start);
        kids.push(cx.add(
            NodeSpec::new(Operator::hole(view::HOLE_PARSE_ERROR), loc),
            &[],
        )?);
    }
    let (folded, _) = finish_tree(cx, &kids, input, TAG)?;
    tracing::debug!(
        path = input.path,
        labels = read.labels.len(),
        symbols = folded.file.symbols.len(),
        "batch file folded"
    );
    Ok(folded)
}

/// One label unit over `start..end` whose body is its source text.
fn label_unit(cx: &mut Cx<'_>, text: &str, name: &str, start: usize, end: usize) -> R<NodeId> {
    let body_text = text[start..end].trim_end();
    let end = start + body_text.len();
    let loc = cx.loc(start, end);
    let body = cx.add(
        NodeSpec::new(Operator::lit("text", body_text), loc.clone()),
        &[],
    )?;
    let spec = NodeSpec::new(Operator::unit("function", "impl"), loc)
        .named(name)
        .attr(ATTR_VISIBILITY, "public");
    cx.add(spec, &[body])
}

/// The offsets of every statement in `cmds`, nested ones included, that does not read.
fn broken_starts(cmds: &[Cmd]) -> Vec<usize> {
    let mut out = Vec::new();
    for c in cmds {
        match c {
            Cmd::Broken { start, .. } => out.push(*start),
            Cmd::Simple(_) => {}
            Cmd::If {
                then, otherwise, ..
            } => {
                out.extend(broken_starts(then));
                out.extend(broken_starts(otherwise));
            }
            Cmd::For { body, .. } => out.extend(broken_starts(body)),
            Cmd::Block(b) => out.extend(broken_starts(b)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-symbols/src/batch.rs::is_batch_path
    #[test]
    fn claims_bat_and_cmd_files() {
        assert!(is_batch_path("build.bat"));
        assert!(is_batch_path("tools/Setup.CMD"));
        assert!(!is_batch_path("a.ps1"));
        assert!(!is_batch_path("cmd"));
    }
}
