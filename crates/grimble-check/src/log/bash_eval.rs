//! The shell forms that run a script held in a string: `eval` and `bash -c` (and its kin).
//!
//! [`target`] says which script such a command runs: its literal text when every word that makes
//! it up is static, or a dynamic marker when the text is built at run time. The Bash scanner
//! parses the literal and scans it with the same rules as the file it sits in.

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD

use tree_sitter::Node;

use super::engine::kids;

/// The shells whose `-c` argument is a script.
const SHELLS: &[&str] = &["bash", "sh", "dash", "zsh", "ksh", "ash"];

/// Words that run the command after them, and whose own words are skipped to reach it.
const PREFIXES: &[&str] = &["command", "builtin", "exec", "nohup"];

/// How many prefix words are peeled before giving up (`command command command ...`).
const MAX_PREFIXES: usize = 8;

/// The script a command runs from a string, if it is one of the forms that do.
#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    /// Not an `eval` or `-c` command.
    None,
    /// The script text, fully static; `same_shell` is true for `eval`, which runs it in the
    /// calling shell (functions carry in), false for a `-c` child process.
    Literal {
        /// The script text.
        script: String,
        /// Whether the script runs in the calling shell.
        same_shell: bool,
    },
    /// A script the text of which is built at run time; the string says which form.
    Dynamic(&'static str),
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
/// The text of `raw` when it is one quote layer of static text, with the escapes the quote allows.
fn unquote_static(raw: &str) -> Option<String> {
    if let Some(inner) = raw.strip_prefix('\'').and_then(|r| r.strip_suffix('\'')) {
        return Some(inner.to_owned());
    }
    let inner = raw.strip_prefix('"').and_then(|r| r.strip_suffix('"'))?;
    let mut out = String::with_capacity(inner.len());
    let mut it = inner.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some(e @ ('"' | '\\' | '$' | '`')) => out.push(e),
            Some('\n') => {}
            Some(e) => {
                out.push('\\');
                out.push(e);
            }
            None => out.push('\\'),
        }
    }
    Some(out)
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
/// The static text of one word node, or `None` when it holds an expansion, a glob or an escape
/// the scanner does not resolve.
fn literal(src: &str, n: Node<'_>) -> Option<String> {
    let text = &src[n.byte_range()];
    match n.kind() {
        "word" => {
            (!text.contains(['$', '`', '\\', '*', '?', '[', '{', '~'])).then(|| text.to_owned())
        }
        "raw_string" => unquote_static(text),
        "string" => kids(n)
            .iter()
            .all(|c| c.kind() == "string_content")
            .then(|| unquote_static(text))
            .flatten(),
        "concatenation" => kids(n).into_iter().map(|c| literal(src, c)).collect(),
        _ => None,
    }
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
/// The shell's `-c` script operand among its words: `Some(index)` of the word after a flag
/// cluster holding `c`, `None` when a script file, `--` or the end is reached first.
fn dash_c_operand(src: &str, words: &[Node<'_>]) -> Option<usize> {
    let mut i = 0;
    while let Some(w) = words.get(i) {
        let flag = literal(src, *w)?;
        if flag == "--" || flag.len() < 2 || !flag.starts_with(['-', '+']) {
            return None;
        }
        if flag.starts_with('-') && !flag.starts_with("--") && flag[1..].contains('c') {
            return Some(i + 1);
        }
        // `-o NAME` and `-O NAME` take the next word as their operand
        i += if matches!(flag.as_str(), "-o" | "+o" | "-O" | "+O") {
            2
        } else {
            1
        };
    }
    None
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
/// Peel the prefix words (`command`, `exec`, ...) off a command: the word that really runs and
/// the words after it, or `None` when it is not a static word.
fn peel<'t>(src: &str, name: &str, words: &[Node<'t>]) -> Option<(String, Vec<Node<'t>>)> {
    let mut head = name.to_owned();
    let mut rest = words.to_vec();
    for _ in 0..MAX_PREFIXES {
        if !PREFIXES.contains(&head.as_str()) {
            break;
        }
        let at = rest
            .iter()
            .position(|w| literal(src, *w).is_none_or(|t| !t.starts_with('-')))?;
        head = literal(src, rest[at])?;
        rest.drain(..=at);
    }
    Some((head, rest))
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
/// Which script the command `name words..` runs from a string. `words` are its argument nodes.
#[must_use]
pub fn target(src: &str, name: &str, words: &[Node<'_>]) -> Target {
    let Some((head, rest)) = peel(src, name, words) else {
        return Target::None;
    };
    let base = head.rsplit('/').next().unwrap_or(&head);
    if base == "eval" {
        if rest.is_empty() {
            return Target::None;
        }
        let parts: Option<Vec<String>> = rest.iter().map(|w| literal(src, *w)).collect();
        return match parts {
            Some(p) => Target::Literal {
                script: p.join(" "),
                same_shell: true,
            },
            None => Target::Dynamic("eval of a script built at run time"),
        };
    }
    if !SHELLS.contains(&base) {
        return Target::None;
    }
    let Some(at) = dash_c_operand(src, &rest) else {
        return Target::None;
    };
    match rest.get(at).map(|w| literal(src, *w)) {
        Some(Some(script)) => Target::Literal {
            script,
            same_shell: false,
        },
        Some(None) => Target::Dynamic("a shell -c script built at run time"),
        None => Target::None,
    }
}
