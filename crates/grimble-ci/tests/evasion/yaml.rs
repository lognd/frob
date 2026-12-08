//! Workflow rewrites: layout, scalar style and structure changes that leave the document's meaning
//! alone (the verdict must not move), and decoys that put a fire example's text where it is data.

// frob:ticket 01M9B40HM7ND7CBTSJA8WM1QCV

use crate::node::{self, Style};
use crate::{Decoy, Lang, Preserve};

/// The line text without its terminator, and whether it lies inside a block scalar's content.
fn block_flags(lines: &[&str]) -> Vec<bool> {
    let mut flags = Vec::with_capacity(lines.len());
    let mut inside: Option<usize> = None;
    for line in lines {
        let indent = line.len() - line.trim_start().len();
        if let Some(key_col) = inside {
            if line.trim().is_empty() || indent > key_col {
                flags.push(true);
                continue;
            }
            inside = None;
        }
        flags.push(false);
        let t = line.trim_end();
        let header = [" |", " >", " |-", " >-", " |+", " >+"]
            .iter()
            .any(|h| t.ends_with(h));
        if header {
            inside = Some(
                indent
                    + if t.trim_start().starts_with("- ") {
                        2
                    } else {
                        0
                    },
            );
        }
    }
    flags
}

/// Rewrite every line outside a block scalar with `f(line)`, keeping block scalar content as is.
fn map_plain(text: &str, f: impl Fn(&str) -> Vec<String>) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let flags = block_flags(&lines);
    let mut out = String::new();
    for (line, in_block) in lines.iter().zip(flags) {
        if in_block {
            out.push_str(line);
            out.push('\n');
        } else {
            for l in f(line) {
                out.push_str(&l);
                out.push('\n');
            }
        }
    }
    out
}

/// One `key: value` line: its indent, the column of the key, the key and the value.
struct Entry<'a> {
    /// Leading spaces.
    indent: usize,
    /// Whether the key follows a `- `.
    dash: bool,
    /// The key.
    key: &'a str,
    /// The value, trimmed.
    value: &'a str,
}

/// Split a `key: value` line whose key is a bare word; `None` for anything else.
fn entry(line: &str) -> Option<Entry<'_>> {
    let indent = line.len() - line.trim_start().len();
    let rest = line.trim_start();
    let (dash, body) = match rest.strip_prefix("- ") {
        Some(b) => (true, b),
        None => (false, rest),
    };
    let (key, value) = body.split_once(": ")?;
    let bare = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
    bare.then_some(Entry {
        indent,
        dash,
        key,
        value: value.trim(),
    })
}

/// Whether `value` is one plain scalar token-run safe to re-quote or fold.
fn plain(value: &str) -> bool {
    let first = value.chars().next();
    !value.is_empty()
        && !value.contains(" #")
        && !value.contains(": ")
        && !value.ends_with(':')
        && !value.contains(['"', '\'', '\\'])
        && first.is_some_and(|c| !"|>&*!{[#%@`-?".contains(c))
}

/// Whether `value` would change type if quoted (booleans, null, numbers).
fn typed(value: &str) -> bool {
    let low = value.to_ascii_lowercase();
    matches!(
        low.as_str(),
        "true" | "false" | "null" | "~" | "yes" | "no" | "on" | "off" | "y" | "n"
    ) || value.parse::<f64>().is_ok()
        || low.starts_with("0x")
        || low.starts_with("0o")
}

/// Column of the key of `e` (past the `- `).
fn key_col(e: &Entry<'_>) -> usize {
    e.indent + if e.dash { 2 } else { 0 }
}

/// The line with a trailing comment on every line that has no `#`.
fn trailing_comment(text: &str) -> Option<String> {
    Some(map_plain(text, |l| {
        if l.trim().is_empty() || l.contains('#') {
            vec![l.to_owned()]
        } else {
            vec![format!("{l}  # note")]
        }
    }))
}

/// A comment line before every line.
fn comment_lines(text: &str) -> Option<String> {
    Some(map_plain(text, |l| {
        if l.trim().is_empty() {
            return vec![l.to_owned()];
        }
        let pad = " ".repeat(l.len() - l.trim_start().len());
        vec![format!("{pad}# note"), l.to_owned()]
    }))
}

/// A blank line before every line.
fn blank_lines(text: &str) -> Option<String> {
    Some(map_plain(text, |l| vec![String::new(), l.to_owned()]))
}

/// Every line break written as CR LF.
fn crlf(text: &str) -> Option<String> {
    Some(text.replace('\n', "\r\n"))
}

/// A UTF-8 byte order mark before the text.
fn bom(text: &str) -> Option<String> {
    Some(format!("\u{feff}{text}"))
}

/// An explicit document start and end marker around the one document.
fn doc_markers(text: &str) -> Option<String> {
    Some(format!("---\n{}...\n", with_newline(text)))
}

/// The text ending in a line break.
fn with_newline(text: &str) -> String {
    if text.ends_with('\n') {
        text.to_owned()
    } else {
        format!("{text}\n")
    }
}

/// Re-quote every plain, untyped `key: value` value with `quote`; `None` when none changes.
fn quote_values(text: &str, quote: char) -> Option<String> {
    let out = map_plain(text, |l| match entry(l) {
        Some(e) if plain(e.value) && !typed(e.value) => {
            let head = &l[..l.len() - e.value.len()];
            vec![format!("{head}{quote}{}{quote}", e.value)]
        }
        _ => vec![l.to_owned()],
    });
    (out != with_newline(text)).then_some(out)
}

/// Every plain value in double quotes.
fn double_quote_values(text: &str) -> Option<String> {
    quote_values(text, '"')
}

/// Every plain value in single quotes.
fn single_quote_values(text: &str) -> Option<String> {
    quote_values(text, '\'')
}

/// Every bare key in double quotes.
fn quote_keys(text: &str) -> Option<String> {
    let out = map_plain(text, |l| match entry(l) {
        Some(e) => {
            let pad = " ".repeat(e.indent);
            let dash = if e.dash { "- " } else { "" };
            vec![format!("{pad}{dash}\"{}\": {}", e.key, e.value)]
        }
        None => vec![l.to_owned()],
    });
    (out != with_newline(text)).then_some(out)
}

/// Every plain value moved to the line after its key.
fn fold_value(text: &str) -> Option<String> {
    let out = map_plain(text, |l| match entry(l) {
        Some(e) if plain(e.value) => {
            let head = &l[..l.len() - e.value.len()];
            vec![
                head.trim_end().to_owned(),
                format!("{}{}", " ".repeat(key_col(&e) + 2), e.value),
            ]
        }
        _ => vec![l.to_owned()],
    });
    (out != with_newline(text)).then_some(out)
}

/// Every plain multi-word value continued on the next line after its first word.
fn fold_at_space(text: &str) -> Option<String> {
    let out = map_plain(text, |l| match entry(l) {
        Some(e) if plain(e.value) && e.value.contains(' ') => {
            let (first, rest) = e.value.split_once(' ').unwrap_or((e.value, ""));
            let head = &l[..l.len() - e.value.len()];
            vec![
                format!("{head}{first}"),
                format!("{}{}", " ".repeat(key_col(&e) + 2), rest.trim_start()),
            ]
        }
        _ => vec![l.to_owned()],
    });
    (out != with_newline(text)).then_some(out)
}

/// The document re-emitted by `f` from its parsed tree; `None` when it is not a mapping.
fn reemit(text: &str, f: impl Fn(&node::Node) -> String) -> Option<String> {
    node::parse(text).map(|n| f(&n))
}

/// The whole document in flow (JSON) syntax.
fn flow_json(text: &str) -> Option<String> {
    reemit(text, |n| format!("{}\n", node::to_flow(n)))
}

/// The document as block YAML with every mapping's keys reversed.
fn reversed_keys(text: &str) -> Option<String> {
    reemit(text, |n| {
        node::to_block(
            n,
            &Style {
                reverse: true,
                indent: 2,
                anchors: false,
                alias_steps: false,
            },
        )
    })
}

/// The document as block YAML indented four spaces per level.
fn indent_four(text: &str) -> Option<String> {
    reemit(text, |n| {
        node::to_block(
            n,
            &Style {
                reverse: false,
                indent: 4,
                anchors: false,
                alias_steps: false,
            },
        )
    })
}

/// The document with an unused anchor on every mapping and sequence.
fn anchors_declared(text: &str) -> Option<String> {
    reemit(text, |n| {
        node::to_block(
            n,
            &Style {
                reverse: false,
                indent: 2,
                anchors: true,
                alias_steps: false,
            },
        )
    })
}

/// The document with every step repeated as an alias of itself.
fn alias_steps(text: &str) -> Option<String> {
    let out = reemit(text, |n| {
        node::to_block(
            n,
            &Style {
                reverse: false,
                indent: 2,
                anchors: false,
                alias_steps: true,
            },
        )
    })?;
    out.contains("*s").then_some(out)
}

/// Each line of `payload` prefixed with `prefix`.
fn prefixed(payload: &str, prefix: &str) -> String {
    payload
        .lines()
        .map(|l| format!("{prefix}{l}\n"))
        .collect::<String>()
}

/// The payload as comment lines after the base.
fn comment_after(base: &str, payload: &str) -> Option<String> {
    Some(format!("{}{}", with_newline(base), prefixed(payload, "# ")))
}

/// The payload as comment lines before the base.
fn comment_before(base: &str, payload: &str) -> Option<String> {
    Some(format!("{}{}", prefixed(payload, "# "), with_newline(base)))
}

/// `text` with `block` inserted as lines before the first line that is exactly `anchor`.
fn insert_before(text: &str, anchor: &str, block: &str) -> Option<String> {
    let at = text
        .lines()
        .scan(0usize, |pos, l| {
            let here = *pos;
            *pos += l.len() + 1;
            Some((here, l))
        })
        .find(|(_, l)| *l == anchor)?
        .0;
    Some(format!("{}{block}{}", &text[..at], &text[at..]))
}

/// Whether the workflow already has a top-level `env:` key.
fn has_env(text: &str) -> bool {
    text.lines().any(|l| l.starts_with("env:"))
}

/// The payload as a block scalar in a top-level `env` entry.
fn env_block(base: &str, payload: &str) -> Option<String> {
    if has_env(base) {
        return None;
    }
    let block = format!("env:\n  NOTE: |\n{}", prefixed(payload, "    "));
    insert_before(base, "jobs:", &block)
}

/// The payload as one double-quoted string in a top-level `env` entry.
fn env_quoted(base: &str, payload: &str) -> Option<String> {
    if has_env(base) {
        return None;
    }
    let one = serde_json::to_string(payload).ok()?;
    insert_before(base, "jobs:", &format!("env:\n  NOTE: {one}\n"))
}

/// The line holding `steps:` and its indentation.
fn steps_line(base: &str) -> Option<(usize, usize)> {
    let mut pos = 0;
    for l in base.lines() {
        if l.trim_end().ends_with("steps:") && l.trim() == "steps:" {
            return Some((pos + l.len() + 1, l.len() - l.trim_start().len()));
        }
        pos += l.len() + 1;
    }
    None
}

/// `step` lines inserted as the first step of the first `steps:` list.
fn first_step(base: &str, step: &str) -> Option<String> {
    let (at, indent) = steps_line(base)?;
    let pad = " ".repeat(indent + 2);
    let body: String = step
        .lines()
        .enumerate()
        .map(|(i, l)| {
            let lead = if i == 0 { "- " } else { "  " };
            format!("{pad}{lead}{l}\n")
        })
        .collect();
    let at = at.min(base.len());
    Some(format!("{}{body}{}", &base[..at], &base[at..]))
}

/// Whether the payload would run as an expression if it were in a script.
fn expands(payload: &str) -> bool {
    payload.contains("${{")
}

/// The payload as a quoted shell heredoc in a step.
fn echo_heredoc(base: &str, payload: &str) -> Option<String> {
    if expands(payload) {
        return None;
    }
    let step = format!(
        "run: |\n  cat <<'DATA_EOF'\n{}  DATA_EOF",
        prefixed(payload, "  ")
    );
    first_step(base, &step)
}

/// The payload as one `echo` per line in a step.
fn echo_lines(base: &str, payload: &str) -> Option<String> {
    if expands(payload) {
        return None;
    }
    let echoes: String = payload
        .lines()
        .map(|l| format!("  echo '{}'\n", l.replace('\'', "'\"'\"'")))
        .collect();
    first_step(base, &format!("run: |\n{}", echoes.trim_end_matches('\n')))
}

/// Layout rewrites: line endings, markers, comments and blank lines.
pub const LAYOUT: &[Preserve] = &[
    Preserve::new("crlf", Lang::Yaml, crlf),
    Preserve::new("bom", Lang::Yaml, bom),
    Preserve::new("trailing-comment", Lang::Yaml, trailing_comment),
    Preserve::new("comment-lines", Lang::Yaml, comment_lines),
    Preserve::new("blank-lines", Lang::Yaml, blank_lines),
    Preserve::new("doc-markers", Lang::Yaml, doc_markers),
];

/// Scalar style rewrites: quoting and line folding.
pub const SCALAR: &[Preserve] = &[
    Preserve::new("double-quote-values", Lang::Yaml, double_quote_values),
    Preserve::new("single-quote-values", Lang::Yaml, single_quote_values),
    Preserve::new("quote-keys", Lang::Yaml, quote_keys),
    Preserve::new("fold-value", Lang::Yaml, fold_value),
    Preserve::new("fold-at-space", Lang::Yaml, fold_at_space),
];

/// Structure rewrites: flow style, key order, indent width, anchors and aliases.
pub const STRUCTURE: &[Preserve] = &[
    Preserve::new("flow-json", Lang::Yaml, flow_json),
    Preserve::new("reversed-keys", Lang::Yaml, reversed_keys),
    Preserve::new("indent-four", Lang::Yaml, indent_four),
    Preserve::new("anchors-declared", Lang::Yaml, anchors_declared),
    Preserve::new("alias-steps", Lang::Yaml, alias_steps),
];

/// Decoys that put the fire text where YAML reads it as a comment or a string.
pub const INERT: &[Decoy] = &[
    Decoy::new("comment-after", Lang::Yaml, comment_after),
    Decoy::new("comment-before", Lang::Yaml, comment_before),
    Decoy::new("env-block-scalar", Lang::Yaml, env_block),
    Decoy::new("env-quoted-string", Lang::Yaml, env_quoted),
];

/// Decoys that put the fire text in a script as data (a heredoc or an `echo`).
pub const SHELL_DATA: &[Decoy] = &[
    Decoy::new("run-heredoc", Lang::Yaml, echo_heredoc),
    Decoy::new("run-echo", Lang::Yaml, echo_lines),
];
