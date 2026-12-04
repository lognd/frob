//! PROC001: no spawning API outside the configured spawner crates.
//!
//! A repository-local policy (`[check] process_spawners`): only the listed
//! crates may spawn processes. A plain text scan over `crates/*/src/**/*.rs`
//! that matches spawning APIs only (`Command`, `Child`, `Stdio`, ...), never
//! `ExitCode`, `exit`, `abort` or `id`; it moves to a tree-sitter rule when
//! `gob-languages` lands.

use std::path::{Path, PathBuf};

use gob_path::Shown;
use tracing::{debug, warn};
use walkdir::WalkDir;

/// Names under a `process` path that spawn or drive a child process.
const SPAWN_NAMES: [&str; 10] = [
    "Command",
    "CommandExt",
    "Child",
    "ChildStdin",
    "ChildStdout",
    "ChildStderr",
    "Stdio",
    "exec",
    "spawn",
    "*",
];

/// One forbidden reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proc001Hit {
    /// File containing the reference.
    pub path: PathBuf,
    /// 1-based line.
    pub line: usize,
    /// 1-based column of the match.
    pub col: usize,
    /// The offending source line, trimmed.
    pub text: String,
}

/// Scan `root/crates/*/src/**/*.rs` and report spawning references outside `spawners`.
///
/// An empty `spawners` means the repository declares no policy: nothing is scanned.
pub fn scan(root: &Path, spawners: &[String]) -> Vec<Proc001Hit> {
    if spawners.is_empty() {
        debug!("proc001 not applicable: no process_spawners declared");
        return Vec::new();
    }
    let crates = root.join("crates");
    let mut hits = Vec::new();
    for entry in WalkDir::new(&crates)
        .min_depth(1)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if !entry.file_type().is_file() || path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let Ok(rel) = path.strip_prefix(&crates) else {
            continue;
        };
        let mut comps = rel
            .components()
            .map(|c| Shown::with_home(Path::new(c.as_os_str()), None).to_string());
        let (Some(krate), Some(src)) = (comps.next(), comps.next()) else {
            continue;
        };
        if src != "src" || spawners.contains(&krate) {
            continue;
        }
        let Some(text) = read_source(path) else {
            continue;
        };
        hits.extend(scan_text(path, &text));
    }
    debug!(hits = hits.len(), "proc001 scan done");
    hits
}

/// The most bytes of one source file the scan reads.
const MAX_SOURCE_BYTES: u64 = 16 * 1024 * 1024;

/// The text of the source file at `path`; `None` (logged) when it is unreadable, not UTF-8 or past
/// [`MAX_SOURCE_BYTES`].
fn read_source(path: &Path) -> Option<String> {
    match gob_fs::read_regular_capped(path, MAX_SOURCE_BYTES) {
        Ok(text) => text,
        Err(e) => {
            warn!(path = ?path, error = %e, "source file skipped by the process-spawn scan");
            None
        }
    }
}

/// Whether `c` can be part of a path segment.
fn is_path_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b':'
}

/// Whether the text after a `process::` path names a spawning API.
fn names_spawn(rest: &str) -> bool {
    if let Some(group) = rest.strip_prefix('{') {
        let body = group.split('}').next().unwrap_or(group);
        return body.split(',').any(|item| {
            let name = item.split_whitespace().next().unwrap_or("");
            SPAWN_NAMES.contains(&name.split("::").next().unwrap_or(name))
        });
    }
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '*'))
        .unwrap_or(rest.len());
    SPAWN_NAMES.contains(&&rest[..end])
}

/// Scan one file's text, skipping comments; only spawning APIs match.
pub fn scan_text(path: &Path, text: &str) -> Vec<Proc001Hit> {
    let mut lex = Lex::default();
    let code: Vec<String> = text
        .lines()
        .map(|raw| strip_comments(raw, &mut lex))
        .collect();
    let joined = code.join("\n");
    let bytes = joined.as_bytes();
    let line_ends: Vec<usize> = joined.match_indices('\n').map(|(i, _)| i).collect();
    let source: Vec<&str> = text.lines().collect();
    let mut hits = Vec::new();
    let mut last_line = 0;
    for (at, _) in joined.match_indices("process::") {
        if !names_spawn(&joined[at + "process::".len()..]) {
            continue;
        }
        let mut start = at;
        while start > 0 && is_path_char(bytes[start - 1]) {
            start -= 1;
        }
        let line = line_ends.partition_point(|&end| end < start);
        if line == last_line && !hits.is_empty() {
            continue;
        }
        last_line = line;
        let line_start = line.checked_sub(1).map_or(0, |prev| line_ends[prev] + 1);
        hits.push(Proc001Hit {
            path: path.to_path_buf(),
            line: line + 1,
            col: start - line_start + 1,
            text: source.get(line).map_or("", |l| l.trim()).to_owned(),
        });
    }
    hits
}

/// A string literal the comment stripper is inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Quote {
    /// `"..."`, where a backslash escapes the next char.
    Plain,
    /// `r#"..."#` with this many hashes: no escapes, closed by a quote and the same hashes.
    Raw(usize),
}

/// Where the comment stripper is between lines: inside a `/* */` comment or a string literal.
#[derive(Debug, Default)]
struct Lex {
    in_block: bool,
    string: Option<Quote>,
}

/// Whether `before`, the byte ahead of a token, would make that token the tail of an identifier.
fn continues_ident(before: Option<u8>) -> bool {
    before.is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_')
}

/// The raw string opener at `b[0]` (`r"`, `r#"`, `r##"` ...) as its byte length and hash count.
fn raw_opener(b: &[u8]) -> Option<(usize, usize)> {
    if b.first() != Some(&b'r') {
        return None;
    }
    let hashes = b[1..].iter().take_while(|&&c| c == b'#').count();
    (b.get(1 + hashes) == Some(&b'"')).then_some((hashes + 2, hashes))
}

/// Length in bytes of the char literal (`'x'`, `'\n'`, `'"'`) starting at `b[0]`, 0 when `b` starts
/// a lifetime or anything else.
fn char_literal_len(b: &[u8]) -> usize {
    match b {
        [b'\'', b'\\', rest @ ..] => rest
            .iter()
            .skip(1)
            .position(|&c| c == b'\'')
            .map_or(0, |end| end + 4),
        [b'\'', first, rest @ ..] if *first != b'\'' => {
            let width = utf8_width(*first);
            if rest.get(width - 1) == Some(&b'\'') {
                width + 2
            } else {
                0
            }
        }
        _ => 0,
    }
}

/// Bytes of the UTF-8 sequence that starts with `lead`.
fn utf8_width(lead: u8) -> usize {
    match lead {
        0xF0..=0xFF => 4,
        0xE0..=0xEF => 3,
        0xC0..=0xDF => 2,
        _ => 1,
    }
}

/// Blank out comment text in `line`, tracking `/* */` and string state across lines.
///
/// Comment bytes become spaces so columns stay aligned with the source; a `//` or `/*` inside a
/// string or char literal is not a comment, and the literal's own text is kept.
fn strip_comments(line: &str, lex: &mut Lex) -> String {
    let b = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < b.len() {
        if lex.in_block {
            if b[i..].starts_with(b"*/") {
                lex.in_block = false;
                out.push_str("  ");
                i += 2;
            } else {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        let step = if let Some(quote) = lex.string {
            string_step(&b[i..], quote, lex)
        } else if b[i..].starts_with(b"/*") {
            lex.in_block = true;
            out.push_str("  ");
            i += 2;
            continue;
        } else if b[i..].starts_with(b"//") {
            out.extend(std::iter::repeat_n(' ', b.len() - i));
            break;
        } else {
            code_step(line, i, lex)
        };
        out.push_str(&line[i..i + step]);
        i += step;
    }
    out
}

/// Bytes of code at `line[i..]` to keep as one unit, opening a string when one starts there.
fn code_step(line: &str, i: usize, lex: &mut Lex) -> usize {
    let b = line.as_bytes();
    let before = i.checked_sub(1).map(|p| b[p]);
    if let Some((len, hashes)) = raw_opener(&b[i..]).filter(|_| !continues_ident(before)) {
        lex.string = Some(Quote::Raw(hashes));
        return len;
    }
    if b[i] == b'"' {
        lex.string = Some(Quote::Plain);
        return 1;
    }
    match char_literal_len(&b[i..]) {
        0 => line[i..].chars().next().map_or(1, char::len_utf8),
        n => n,
    }
}

/// Bytes the string literal consumes at `b[0]`: an escape pair, the closer, or one char.
fn string_step(b: &[u8], quote: Quote, lex: &mut Lex) -> usize {
    match (quote, b[0]) {
        (Quote::Plain, b'\\') => (1 + b.get(1).map_or(0, |&c| utf8_width(c))).min(b.len()),
        (Quote::Plain, b'"') => {
            lex.string = None;
            1
        }
        (Quote::Raw(hashes), b'"')
            if b[1..].iter().take_while(|&&c| c == b'#').count() >= hashes =>
        {
            lex.string = None;
            1 + hashes
        }
        (_, lead) => utf8_width(lead).min(b.len()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-exec/src/proc001.rs::scan_text
    #[test]
    fn flags_code_and_skips_comments() {
        let src = "// std::process::Command here\n/// doc std::process::Command\nuse std::process::Command;\n/* a\nstd::process::Command\n*/ let x = process::Command::new(\"a\");\n";
        let hits = scan_text(Path::new("x.rs"), src);
        let lines: Vec<_> = hits.iter().map(|h| h.line).collect();
        assert_eq!(lines, vec![3, 6]);
        assert_eq!(hits[0].col, 5);
    }

    // frob:tests crates/gob-exec/src/proc001.rs::scan_text
    #[test]
    fn exit_code_and_exit_are_not_spawns() {
        let src = "use std::process::ExitCode;\nuse std::process::{ExitCode, Termination};\nfn f() { std::process::exit(1); std::process::abort(); let _ = std::process::id(); }\nuse std::process;\n";
        assert!(scan_text(Path::new("x.rs"), src).is_empty());
    }

    // frob:tests crates/gob-exec/src/proc001.rs::scan_text
    #[test]
    fn grouped_and_multiline_imports_match_spawn_names() {
        let src = "use std::process::{ExitCode, Command};\nuse std::process::{\n    ExitCode,\n    Stdio,\n};\nuse std::os::unix::process::CommandExt;\nuse std::process::*;\n";
        let lines: Vec<_> = scan_text(Path::new("x.rs"), src)
            .iter()
            .map(|h| h.line)
            .collect();
        assert_eq!(lines, vec![1, 2, 6, 7]);
    }

    // frob:tests crates/gob-exec/src/proc001.rs::scan
    #[test]
    fn scan_fires_outside_spawner_crates() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_path_buf();
        for krate in ["gob-exec", "gob-git", "other"] {
            let src = dir.join("crates").join(krate).join("src");
            std::fs::create_dir_all(&src).unwrap();
            std::fs::write(src.join("lib.rs"), "use std::process::Command;\n").unwrap();
        }
        let spawners = ["gob-exec".to_owned(), "gob-git".to_owned()];
        let hits = scan(&dir, &spawners);
        let none = scan(&dir, &[]);
        assert_eq!(hits.len(), 1);
        assert!(hits[0].path.ends_with("other/src/lib.rs"));
        assert_eq!((hits[0].line, hits[0].col), (1, 5));
        assert!(none.is_empty(), "no declared spawners means no policy");
    }

    // frob:tests crates/gob-exec/src/proc001.rs::scan_text
    #[test]
    fn a_comment_marker_inside_a_literal_does_not_hide_a_spawn() {
        let src = "let _ = \"//\"; std::process::Command::new(\"a\");\nlet _ = r#\"/* \"#; std::process::Command::new(\"b\");\nlet c = '\"'; std::process::Command::new(\"c\");\nlet d = \"\u{e9}\"; /* x */ std::process::Command::new(\"d\");\n";
        let lines: Vec<_> = scan_text(Path::new("x.rs"), src)
            .iter()
            .map(|h| h.line)
            .collect();
        assert_eq!(lines, vec![1, 2, 3, 4]);
    }

    // frob:tests crates/gob-exec/src/proc001.rs::scan_text
    #[test]
    fn an_odd_quote_inside_a_raw_string_does_not_leak_past_it() {
        let src = "let s = r#\"a \" b\"#;\n// std::process::Command in a comment\nlet t = \"\\u{e9}\";\n// std::process::Command again\n";
        assert!(scan_text(Path::new("x.rs"), src).is_empty());
    }

    // frob:tests crates/gob-exec/src/proc001.rs::scan_text
    #[test]
    fn every_line_of_a_large_file_reports_its_own_position() {
        let src = "  std::process::Command::new(\"a\");\n".repeat(2000);
        let hits = scan_text(Path::new("x.rs"), &src);
        assert_eq!(hits.len(), 2000);
        assert_eq!((hits[1999].line, hits[1999].col), (2000, 3));
        assert_eq!(hits[1999].text, "std::process::Command::new(\"a\");");
    }
}
