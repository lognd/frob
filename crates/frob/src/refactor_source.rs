//! `frob refactor rename --source`: rewrite the source of a Rust function or method and the call sites the symbol index
//! resolves with certainty (docs/design/shared/refactoring.md, slice R5). Everything else that mentions the symbol is a
//! `manual` step, never guessed: ambiguous or unresolved calls, value references, imports, and any line whose text does
//! not match the index edge for edge.

// frob:ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use frob_ack::Inputs;
use gob_cli::{CliError, RefusalClass};
use gob_diagnostics::RemedyCommand;
use gob_symbols::{EdgeBasis, EdgeKind, Status, StatusEdge, SymbolKind, Symref};

use crate::refactor_move::{Step, refusal};

/// The source plan: the file texts after the source edits, and the steps that describe them.
pub(crate) struct Source {
    /// File to its text with the definition and every certain call site renamed.
    pub(crate) texts: BTreeMap<String, String>,
    /// One `rewrite` step per edited line and one `manual` step per site left to a person.
    pub(crate) steps: Vec<Step>,
}

/// True when `c` continues an identifier.
fn ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// A source step.
fn step(class: &str, kind: &str, file: &str, line: Option<u32>, note: String) -> Step {
    Step {
        class: class.to_owned(),
        kind: kind.to_owned(),
        file: file.to_owned(),
        line,
        status: if class == "manual" {
            "manual"
        } else {
            "planned"
        }
        .to_owned(),
        note,
        command: None,
    }
}

// frob:ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D
/// The refusal for a symbol `--source` cannot rename safely.
fn unsupported(why: String, again: &RemedyCommand) -> CliError {
    refusal(
        "E-RENAME-SOURCE-UNSUPPORTED",
        RefusalClass::UsageError,
        why,
        "rename the symbol in your editor, then run `frob refactor rename ... --apply --source-done` to carry the pins",
        again.clone(),
    )
}

// frob:ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D
/// Byte offsets (in `text`) of every `fn <bare>` name in the signature of the item at `start..end`; comment and attribute lines are skipped.
fn definitions(text: &str, start: usize, end: usize, bare: &str) -> Vec<usize> {
    let Some(item) = text.get(start..end) else {
        return Vec::new();
    };
    let mut head = None;
    let mut at = 0;
    for line in item.split_inclusive('\n') {
        let t = line.trim_start();
        if !(t.starts_with("//")
            || t.starts_with("#[")
            || t.starts_with("#!")
            || t.starts_with('*')
            || t.starts_with("/*")
            || t.trim().is_empty())
        {
            head = Some(at);
            break;
        }
        at += line.len();
    }
    let Some(from) = head else {
        return Vec::new();
    };
    let tail = &item[from..];
    let stop = tail.find(['{', ';']).unwrap_or(tail.len());
    let sig = &tail[..stop];
    let mut found = Vec::new();
    let mut search = 0;
    while let Some(i) = sig[search..].find("fn") {
        let pos = search + i;
        search = pos + 2;
        let before_ok = sig[..pos]
            .chars()
            .next_back()
            .is_none_or(|c| !ident_char(c));
        let rest = &sig[pos + 2..];
        let after_ws = rest.trim_start();
        if !before_ok || after_ws.len() == rest.len() {
            continue;
        }
        if after_ws.starts_with(bare)
            && after_ws[bare.len()..]
                .chars()
                .next()
                .is_none_or(|c| !ident_char(c))
        {
            found.push(start + from + pos + 2 + (rest.len() - after_ws.len()));
        }
    }
    found
}

/// Whether the repository path `path` names a Rust source file.
fn has_rs_extension(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
}

/// One-based line of byte `offset` in `text`.
fn line_at(text: &str, offset: usize) -> u32 {
    let n = text[..offset].matches('\n').count();
    u32::try_from(n + 1).unwrap_or(u32::MAX)
}

/// The byte offsets, within `line`, of calls spelled `bare(`; `None` when the line holds a comment, a string or the
/// definition (then no occurrence can be trusted to be code).
fn call_offsets(line: &str, bare: &str) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = line[from..].find(bare) {
        let pos = from + i;
        from = pos + bare.len();
        let before = &line[..pos];
        let left_ok = before.chars().next_back().is_none_or(|c| !ident_char(c));
        let after = &line[pos + bare.len()..];
        let right = after.trim_start();
        let right_ok = after.chars().next().is_none_or(|c| !ident_char(c));
        if !left_ok || !right_ok {
            continue;
        }
        let noisy = before.contains("//")
            || before.contains("/*")
            || before.matches('"').count() % 2 == 1
            || before.trim_end().ends_with("fn");
        if noisy {
            return None;
        }
        if right.starts_with('(') {
            out.push(pos);
        }
    }
    Some(out)
}

/// True for an edge that may be a call of the symbol (`bare`) whatever it resolved to.
fn mentions(e: &StatusEdge, bare: &str) -> bool {
    e.kind == EdgeKind::Calls
        && (e.to.as_ref().and_then(Symref::name) == Some(bare) || e.name.as_deref() == Some(bare))
}

// frob:ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D
/// Plan the source edits for renaming `old` (a `path::name` or `path::Type.name` symref of a Rust function) to `new_name`.
#[allow(clippy::too_many_lines)] // one linear locate, judge and edit flow per call site
pub(crate) fn plan(
    root: &Path,
    inputs: &Inputs,
    old: &str,
    new_name: &str,
    again: &RemedyCommand,
) -> Result<Source, CliError> {
    let sym = Symref::parse(old)
        .map_err(|e| unsupported(format!("`{old}` is not a symref: {e}"), again))?;
    let Some(rec) = inputs.graph.get(&sym) else {
        return Err(unsupported(format!("`{old}` does not resolve"), again));
    };
    let file = sym.path().to_owned();
    if !has_rs_extension(&file) || !matches!(rec.kind, SymbolKind::Function | SymbolKind::Method) {
        return Err(unsupported(
            format!("--source renames Rust functions and methods only; `{old}` is not one"),
            again,
        ));
    }
    let in_trait = rec
        .parent
        .as_ref()
        .and_then(|p| inputs.graph.get(p))
        .is_some_and(|p| p.kind == SymbolKind::Trait);
    if rec.implements.is_some() || in_trait {
        return Err(unsupported(
            format!(
                "`{old}` belongs to a trait or a trait impl; renaming it means renaming every impl and caller, which frob will not guess"
            ),
            again,
        ));
    }
    let bare = sym.name().unwrap_or_default().to_owned();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let read = |f: &str| std::fs::read_to_string(root.join(f)).ok();
    let src = read(&file).ok_or_else(|| unsupported(format!("cannot read `{file}`"), again))?;
    let (s, e) = (
        u32::from(rec.span.start()) as usize,
        u32::from(rec.span.end()) as usize,
    );
    let defs = definitions(&src, s, e, &bare);
    let [def] = defs[..] else {
        return Err(unsupported(
            format!(
                "found {} `fn {bare}` signatures where exactly one was expected in `{file}`; frob will not guess",
                defs.len()
            ),
            again,
        ));
    };
    let def_line = line_at(&src, def);
    let mut steps = vec![step(
        "rewrite",
        "source",
        &file,
        Some(def_line),
        format!("rename the definition `fn {bare}` to `fn {new_name}`"),
    )];
    let mut defined = src.clone();
    defined.replace_range(def..def + bare.len(), new_name);
    texts.insert(file.clone(), defined);

    // Group every edge that may name the symbol by call site.
    let mut sites: BTreeMap<(String, u32), Vec<&StatusEdge>> = BTreeMap::new();
    let mut others: Vec<&StatusEdge> = Vec::new();
    for edge in inputs.graph.edges_with_status() {
        if mentions(edge, &bare)
            && let Some(line) = edge.line
        {
            sites
                .entry((edge.from.path().to_owned(), line))
                .or_default()
                .push(edge);
            continue;
        }
        if edge.kind != EdgeKind::Calls && edge.to.as_ref() == Some(&sym) {
            others.push(edge);
        }
    }
    for ((f, line), edges) in &sites {
        if !edges.iter().any(|e| e.to.as_ref() == Some(&sym))
            && edges.iter().all(|e| e.to.is_some())
        {
            continue; // calls of other symbols that happen to share the name
        }
        let certain = edges.iter().all(|e| {
            e.to.as_ref() == Some(&sym)
                && e.status == Status::Must
                && e.basis == EdgeBasis::Symbolic
        });
        let before = texts
            .get(f)
            .cloned()
            .or_else(|| read(f))
            .filter(|_| has_rs_extension(f));
        let located = before.as_deref().and_then(|t| {
            let start: usize = t
                .split_inclusive('\n')
                .take((*line as usize).saturating_sub(1))
                .map(str::len)
                .sum();
            let text = t[start..].split_inclusive('\n').next()?;
            Some((start, call_offsets(text, &bare)?))
        });
        let Some((before, (line_start, hits))) = before.zip(located) else {
            manual(
                &mut steps,
                f,
                *line,
                edges,
                &sym,
                "the line is not plain Rust code the index text matches",
            );
            continue;
        };
        let same_line_as_definition = *f == file && *line == def_line;
        if !certain || hits.len() != edges.len() || same_line_as_definition {
            let why = if certain {
                "the line's calls do not match the index edge for edge"
            } else {
                "the call is ambiguous or unresolved (a may edge, a name-only edge or another candidate)"
            };
            manual(&mut steps, f, *line, edges, &sym, why);
            continue;
        }
        // Rewrite every `bare(` of the line, back to front so offsets hold.
        let mut out = before;
        for &h in hits.iter().rev() {
            out.replace_range(line_start + h..line_start + h + bare.len(), new_name);
        }
        texts.insert(f.clone(), out);
        steps.push(step(
            "rewrite",
            "source",
            f,
            Some(*line),
            format!(
                "rename {} resolved call{} of `{bare}` to `{new_name}`",
                hits.len(),
                if hits.len() == 1 { "" } else { "s" }
            ),
        ));
    }
    for e in others {
        let mut s = step(
            "manual",
            "reference",
            e.from.path(),
            e.line,
            format!(
                "`{}` refers to `{old}` as a value, not a call; rename it by hand",
                e.from
            ),
        );
        s.command = Some("cargo check".to_owned());
        steps.push(s);
    }
    let mut seen = BTreeSet::new();
    for imp in inputs.graph.imports() {
        let last = imp.target.rsplit("::").next().unwrap_or("");
        if last == bare && seen.insert((imp.from_file.clone(), imp.target.clone())) {
            let mut s = step(
                "manual",
                "import",
                &imp.from_file,
                None,
                format!(
                    "`use {}` may name `{old}`; imports are not rewritten, fix it if it does",
                    imp.target
                ),
            );
            s.command = Some("cargo check".to_owned());
            steps.push(s);
        }
    }
    Ok(Source { texts, steps })
}

/// One `manual` step per edge of an uncertain site.
fn manual(
    steps: &mut Vec<Step>,
    file: &str,
    line: u32,
    edges: &[&StatusEdge],
    sym: &Symref,
    why: &str,
) {
    let mut named = BTreeSet::new();
    for e in edges {
        let to =
            e.to.as_ref()
                .map_or_else(|| "an unresolved callee".to_owned(), ToString::to_string);
        if !named.insert((to.clone(), format!("{:?}", e.status))) {
            continue;
        }
        let mut s = step(
            "manual",
            "call",
            file,
            Some(line),
            format!(
                "{} -> {to} ({:?}): {why}; rename `{sym}` here by hand",
                e.from, e.status
            ),
        );
        s.command = Some("cargo check".to_owned());
        steps.push(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/refactor_source.rs::call_offsets
    #[test]
    fn calls_are_found_only_in_plain_code() {
        assert_eq!(
            call_offsets("let a = run(1) + run (2);", "run"),
            Some(vec![8, 17])
        );
        assert_eq!(
            call_offsets("let a = rerun(1) + run_x(2);", "run"),
            Some(vec![])
        );
        assert_eq!(call_offsets("x.run(1); // run(2)", "run"), None);
        assert_eq!(call_offsets("println!(\"run(1)\"); run(2)", "run"), None);
        assert_eq!(call_offsets("fn run(a: u8) {}", "run"), None);
    }

    // frob:tests crates/frob/src/refactor_source.rs::definitions
    #[test]
    fn the_definition_is_one_signature_name_and_comments_do_not_count() {
        let t = "/// fn run is great\n#[inline]\npub fn run(a: u8) {\n    fn run() {}\n}\n";
        assert_eq!(
            definitions(t, 0, t.len(), "run"),
            vec![t.find("pub fn run").unwrap() + 7]
        );
        assert!(definitions("fn other() {}", 0, 13, "run").is_empty());
    }
}
