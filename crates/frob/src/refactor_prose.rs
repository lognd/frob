//! Row 17 of `frob refactor list`, `move` and `rename`: documentation and contract text that still spells the old path or
//! symbol name. Each hit is a `manual` pin (file, line, excerpt); prose is never rewritten unasked
//! (docs/design/shared/refactoring.md section 3).

// frob:ticket 01MAKA8XZA1X8J3EDM8DATBMRE

use std::path::Path;

use gob_walk::FileEntry;

use crate::refactor_pins::{MANUAL, Pin};
use crate::refactor_target::Target;

/// The pin row of prose mentions.
pub const ROW: u8 = 17;
/// The pin kind of prose mentions.
pub const KIND: &str = "prose";
/// At most this many hits are listed; one more pin says the list stopped.
const MAX_HITS: usize = 200;
/// A file larger than this is not read (generated dumps, lock files).
const MAX_BYTES: u64 = 1 << 20;
/// The excerpt of a hit is cut to this many characters.
const EXCERPT: usize = 120;

/// What the scan looks for in one text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// A repo path: no path or word character may touch it.
    Path,
    /// A directory path: a following `/` is part of the mention.
    Dir,
    /// A symbol name or symref: no identifier character may touch it.
    Name,
}

/// The needles of `target` and how each one is bounded. `short_name` adds the symbol's bare name (a rename; a move keeps it).
fn needles(target: &Target, short_name: bool) -> Vec<(String, Shape)> {
    if !target.is_symref {
        let shape = if target.is_dir {
            Shape::Dir
        } else {
            Shape::Path
        };
        return vec![(target.path.clone(), shape)];
    }
    let mut out = vec![(target.text.clone(), Shape::Name)];
    if short_name {
        let name = target
            .text
            .rsplit("::")
            .next()
            .and_then(|q| q.rsplit('.').next())
            .unwrap_or_default();
        if !name.is_empty() {
            out.push((name.to_owned(), Shape::Name));
        }
    }
    out
}

/// Whether `c` continues an identifier.
fn ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether `line` mentions `needle` as a whole token of `shape`.
fn mentions(line: &str, needle: &str, shape: Shape) -> bool {
    line.match_indices(needle).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let rest = &line[at + needle.len()..];
        // `src/a.rs.bak` continues the path; `src/a.rs.` ends a sentence.
        let dotted = rest.starts_with('.') && rest[1..].chars().next().is_some_and(ident);
        let after = if dotted {
            Some('.')
        } else {
            rest.chars().next()
        };
        let before_ok = before.is_none_or(|c| match shape {
            Shape::Name => !ident(c),
            _ => !(ident(c) || c == '-' || c == '/'),
        });
        let after_ok = after.is_none_or(|c| match shape {
            Shape::Name => !ident(c),
            Shape::Path => !(ident(c) || c == '-' || c == '/' || (dotted && c == '.')),
            Shape::Dir => !(ident(c) || c == '-' || (dotted && c == '.')),
        });
        before_ok && after_ok
    })
}

/// The file kinds read: markdown and text pages, `.grmb` contract text and `.rs` doc comments.
fn kind_of(path: &str) -> Option<&'static str> {
    let ext = gob_path::exact_text(Path::new(path).extension()?)?.to_ascii_lowercase();
    match ext.as_str() {
        "md" | "markdown" | "txt" => Some("md"),
        "grmb" => Some("grmb"),
        "rs" => Some("rs"),
        _ => None,
    }
}

/// Whether `line` of a file of `kind` is prose: any line of a page, a comment or string line of `.grmb`, a doc comment of `.rs`.
fn is_prose(kind: &str, line: &str) -> bool {
    let t = line.trim_start();
    match kind {
        "md" => true,
        "rs" => t.starts_with("///") || t.starts_with("//!"),
        _ => t.starts_with("//") || t.contains('"'),
    }
}

/// The excerpt of a hit: the trimmed line, cut at [`EXCERPT`] characters.
fn excerpt(line: &str) -> String {
    let t = line.trim();
    match t.char_indices().nth(EXCERPT) {
        Some((cut, _)) => format!("{}...", &t[..cut]),
        None => t.to_owned(),
    }
}

/// Whether `path` is the target itself or inside it, which a move carries along.
fn inside(path: &str, target: &Target) -> bool {
    !target.is_symref
        && (path == target.path
            || (target.is_dir && path.starts_with(&format!("{}/", target.path))))
}

// frob:ticket 01MAKA8XZA1X8J3EDM8DATBMRE
/// Row 17: every doc or contract line that names the target and is not already another pin, as `manual` pins ordered by file and line.
/// Skips `target/`, `.git` and `.frob`, files over 1 MiB and the target's own files; stops at [`MAX_HITS`] with one more pin saying so.
pub fn prose_pins(
    root: &Path,
    files: &[FileEntry],
    target: &Target,
    taken: &[Pin],
    short_name: bool,
) -> Vec<Pin> {
    let looking = needles(target, short_name);
    let mut out: Vec<Pin> = Vec::new();
    let mut paths: Vec<&FileEntry> = files.iter().collect();
    paths.sort_by(|a, b| a.path.cmp(&b.path));
    for entry in paths {
        let path = entry.path.as_str();
        let skipped = path.starts_with("target/")
            || path.starts_with(".git/")
            || path.starts_with(".frob/")
            || path.contains("/target/")
            || inside(path, target);
        let Some(kind) = kind_of(path).filter(|_| !skipped) else {
            continue;
        };
        let full = root.join(path);
        if std::fs::metadata(&full).is_ok_and(|m| m.len() > MAX_BYTES) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&full) else {
            continue;
        };
        for (i, line) in text.lines().enumerate() {
            let n = u32::try_from(i + 1).unwrap_or(u32::MAX);
            if !is_prose(kind, line)
                || !looking.iter().any(|(s, shape)| mentions(line, s, *shape))
                || taken.iter().any(|p| p.file == path && p.line == Some(n))
            {
                continue;
            }
            if out.len() >= MAX_HITS {
                out.push(Pin::new(ROW, KIND, "(more files)", "more mentions not listed", MANUAL, &format!("the list stopped at {MAX_HITS} mentions; search the docs for the old name (`grep -rn` or your editor) for the rest")));
                return out;
            }
            out.push(
                Pin::new(ROW, KIND, path, &excerpt(line), MANUAL, "prose that spells the old name; frob never rewrites it, so edit it by hand if it should follow")
                    .at(n),
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/refactor_prose.rs::mentions
    #[test]
    fn a_path_is_matched_as_a_whole_token_and_a_name_never_inside_a_longer_one() {
        assert!(mentions("see `src/a.rs`.", "src/a.rs", Shape::Path));
        assert!(!mentions("see src/a.rs.bak", "src/a.rs", Shape::Path));
        assert!(!mentions("see xsrc/a.rs", "src/a.rs", Shape::Path));
        assert!(!mentions("a/src/a.rs", "src/a.rs", Shape::Path));
        assert!(mentions("under src/dir/x.rs", "src/dir", Shape::Dir));
        assert!(!mentions("under src/dirty", "src/dir", Shape::Dir));
        assert!(mentions("call helper() now", "helper", Shape::Name));
        assert!(!mentions("helper_two and xhelper", "helper", Shape::Name));
    }

    // frob:tests crates/frob/src/refactor_prose.rs::excerpt
    #[test]
    fn a_long_excerpt_is_cut_on_a_character_boundary() {
        let long = "é".repeat(300);
        let cut = excerpt(&long);
        assert!(cut.ends_with("..."));
        assert_eq!(cut.chars().count(), EXCERPT + 3);
    }
}
