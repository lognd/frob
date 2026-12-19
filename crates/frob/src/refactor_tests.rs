//! Row 2 of `frob refactor impact`: `frob:tests` bindings that name the target, read with the shared directive scanner.

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP

use std::path::Path;

use frob_ack::Inputs;
use gob_directives::{ScanConfig, Scanner};
use gob_languages::Language;
use gob_symbols::{ResolveError, extract_file};
use gob_text::FileInterner;
use gob_walk::FileEntry;

use crate::refactor_pins::{MANUAL, Pin, REWRITE, line_at};
use crate::refactor_target::Target;

/// The marker a file must hold to be scanned at all.
const MARKER: &str = "frob:tests";

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// The first positional argument and byte offset of every `frob:tests` directive of one file.
fn tests_args(entry: &FileEntry, text: &str, scanner: &Scanner) -> Vec<(String, usize)> {
    let symbols = extract_file(entry, text);
    let file = FileInterner::new().intern(&entry.path);
    let result = match Language::detect(&entry.path) {
        Some(lang) => scanner.scan_in(file, lang, text, &symbols),
        None => scanner.scan_unparsed_in(file, text, &symbols),
    };
    result
        .directives
        .iter()
        .filter(|d| d.namespace == "frob" && d.verb == "tests")
        .filter_map(|d| {
            let first = d.args.positional.first()?;
            Some((
                first.value.clone(),
                usize::try_from(u32::from(d.span.range.start())).ok()?,
            ))
        })
        .collect()
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Row 2: `frob:tests` directives naming the target; one whose target no longer resolves is `manual`.
pub fn tests_pins(root: &Path, files: &[FileEntry], inputs: &Inputs, target: &Target) -> Vec<Pin> {
    let scanner = Scanner::new(&ScanConfig::default());
    let mut out = Vec::new();
    for entry in files {
        let Ok(text) = std::fs::read_to_string(root.join(&entry.path)) else {
            continue;
        };
        if !text.contains(MARKER) || !text.contains(target.path.as_str()) {
            continue;
        }
        for (arg, offset) in tests_args(entry, &text, &scanner) {
            if !target.hits_key(&arg) {
                continue;
            }
            let line = line_at(&text, offset);
            let pin = if matches!(inputs.graph.resolve(&arg), Err(ResolveError::NotFound(_))) {
                Pin::new(
                    2,
                    "frob:tests",
                    &entry.path,
                    &arg,
                    MANUAL,
                    "the binding names a symbol that does not resolve today; fix the spelling before moving anything",
                )
            } else {
                Pin::new(
                    2,
                    "frob:tests",
                    &entry.path,
                    &arg,
                    REWRITE,
                    "edit the `frob:tests` target to the new address; until then the moved symbol is uncovered (COV001)",
                )
            };
            out.push(pin.at(line));
        }
    }
    out
}
