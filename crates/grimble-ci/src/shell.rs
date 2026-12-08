//! The commands of a `run:` script, read from a tree-sitter-bash parse tree.
//!
//! Quoting, comments, line continuations, pipelines, lists, subshells, `$( )` substitutions (inside
//! double quotes too), functions and heredoc bodies are the grammar's business, not this module's:
//! it walks the tree, turns every `command` node into its resolved words and records the plain
//! `NAME=value` assignments it passes so `$NAME` resolves when the value is a literal.

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE

use std::collections::BTreeMap;

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

/// Literal environment values (`env:` of the workflow, job and step) by variable name.
pub(crate) type Env = BTreeMap<String, String>;

/// What reading one script found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Script {
    /// Every simple command as its words (program first), in source order, nested ones after the
    /// command that holds them.
    pub commands: Vec<Vec<String>>,
    /// True when a heredoc opened and the script ended before its delimiter.
    pub open_heredoc: bool,
    /// False when the grammar could not produce a tree (too large or too deeply nested), so
    /// `commands` is empty and the script was not read.
    pub parsed: bool,
}

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
/// Parse `script` and list its commands; `env` supplies literal values for `$NAME`.
pub(crate) fn parse_script(script: &str, env: &Env) -> Script {
    let (masked, exprs) = mask_expressions(script);
    let mut out = parse_masked(&masked, env);
    for words in &mut out.commands {
        for w in words.iter_mut() {
            *w = unmask(w, &exprs);
        }
    }
    out
}

/// Prefix of the placeholder word standing in for one `${{ .. }}` expression while parsing.
const MASK: &str = "GHAEXPRMASK";

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
/// `script` with each `${{ expr }}` replaced by one plain word, and the expressions replaced.
fn mask_expressions(script: &str) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut exprs = Vec::new();
    let mut rest = script;
    while let Some(at) = rest.find("${{") {
        let Some(len) = rest[at..].find("}}") else {
            break;
        };
        let end = at + len + 2;
        out.push_str(&rest[..at]);
        out.push_str(MASK);
        out.push_str(&exprs.len().to_string());
        out.push('X');
        exprs.push(rest[at..end].to_owned());
        rest = &rest[end..];
    }
    out.push_str(rest);
    (out, exprs)
}

/// `word` with every placeholder replaced by its expression text.
fn unmask(word: &str, exprs: &[String]) -> String {
    let mut out = word.to_owned();
    for (i, e) in exprs.iter().enumerate().rev() {
        out = out.replace(&format!("{MASK}{i}X"), e);
    }
    out
}

// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
/// [`parse_script`] over text whose expressions are already masked.
fn parse_masked(script: &str, env: &Env) -> Script {
    let tree = match parse(Language::Shell, script, &ParseLimits::default()) {
        ParseResult::Parsed(t) => t,
        ParseResult::Unresolved(u) => {
            tracing::warn!(reason = ?u.reason, "run script not parsed");
            return Script::default();
        }
    };
    let mut walk = Walk {
        src: script,
        env: env.clone(),
        out: Script {
            parsed: true,
            ..Script::default()
        },
    };
    walk.visit(tree.root());
    walk.out
}

/// State of one tree walk.
struct Walk<'a> {
    /// The script text.
    src: &'a str,
    /// Values known so far (the caller's `env` plus assignments seen).
    env: Env,
    /// What was found.
    out: Script,
}

impl Walk<'_> {
    // frob:ticket 01M99NCHG962KS16EGCW3CQWXE
    /// Visit `node` and its descendants in source order.
    fn visit(&mut self, node: Node<'_>) {
        match node.kind() {
            "command" => self.command(node),
            "variable_assignment" if node.parent().is_none_or(|p| p.kind() != "command") => {
                self.assignment(node);
            }
            "heredoc_start" if node.parent().is_none_or(|p| !closes_heredoc(p)) => {
                self.out.open_heredoc = true;
            }
            _ => {}
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child);
        }
    }

    // frob:ticket 01M99NCHG962KS16EGCW3CQWXE
    /// Record the words of one `command` node (prefix assignments and redirections are not words).
    fn command(&mut self, node: Node<'_>) {
        let mut words = Vec::new();
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            match child.kind() {
                "variable_assignment"
                | "file_redirect"
                | "heredoc_redirect"
                | "herestring_redirect"
                | "comment" => {}
                "command_name" => {
                    if let Some(inner) = child.named_child(0) {
                        words.push(self.value(inner));
                    }
                }
                _ => words.push(self.value(child)),
            }
        }
        if !words.is_empty() {
            self.out.commands.push(words);
        }
    }

    // frob:ticket 01M99NCHG962KS16EGCW3CQWXE
    /// Remember `NAME=value` when the value is a plain word.
    fn assignment(&mut self, node: Node<'_>) {
        let (Some(name), Some(value)) = (
            node.child_by_field_name("name"),
            node.child_by_field_name("value"),
        ) else {
            return;
        };
        let name = self.text(name).to_owned();
        let value = self.value(value);
        self.env.insert(name, value);
    }

    /// The source text of `node`.
    fn text(&self, node: Node<'_>) -> &str {
        self.src.get(node.byte_range()).unwrap_or_default()
    }

    // frob:ticket 01M99NCHG962KS16EGCW3CQWXE
    /// The word `node` spells after quote removal, escape handling and known-variable expansion.
    fn value(&self, node: Node<'_>) -> String {
        match node.kind() {
            "raw_string" => strip_edges(self.text(node), 1),
            "ansi_c_string" => strip_edges(self.text(node).trim_start_matches('$'), 1),
            "string" | "translated_string" | "concatenation" => {
                let mut cursor = node.walk();
                node.children(&mut cursor)
                    .filter(tree_sitter::Node::is_named)
                    .map(|c| self.value(c))
                    .collect()
            }
            "string_content" => unescape(self.text(node), true),
            "word" | "number" => unescape(self.text(node), false),
            "simple_expansion" | "expansion" => self.expand(node),
            _ => self.text(node).to_owned(),
        }
    }

    /// The value of `$NAME` or `${NAME}` when it is known, else its source text.
    fn expand(&self, node: Node<'_>) -> String {
        let text = self.text(node);
        let name = text
            .trim_start_matches('$')
            .trim_start_matches('{')
            .trim_end_matches('}');
        let plain = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        match self.env.get(name) {
            Some(v) if plain => v.clone(),
            _ => text.to_owned(),
        }
    }
}

/// True when `node` is a `heredoc_redirect` that reaches its end delimiter.
fn closes_heredoc(node: Node<'_>) -> bool {
    let mut cursor = node.walk();
    node.kind() == "heredoc_redirect"
        && node
            .children(&mut cursor)
            .any(|c| c.kind() == "heredoc_end" && !c.is_missing())
}

/// `text` without `n` characters at each end.
fn strip_edges(text: &str, n: usize) -> String {
    let count = text.chars().count();
    text.chars()
        .skip(n)
        .take(count.saturating_sub(2 * n))
        .collect()
}

/// The shell backslash.
const BACKSLASH: char = 0x5c_u8 as char;

/// Remove backslash escapes from an unquoted word (`quoted` false) or a double-quoted segment.
/// A backslash before a letter or digit in a word that already reads as a path (`.\frob`,
/// `C:\tools\frob`) is a Windows separator, not an escape.
fn unescape(text: &str, quoted: bool) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != BACKSLASH {
            out.push(c);
            continue;
        }
        match chars.peek().copied() {
            Some('\n') => {
                chars.next();
            }
            Some('\r') => {
                chars.next();
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
            }
            Some(n) if quoted => {
                if matches!(n, '"' | '$' | '`' | BACKSLASH) {
                    out.push(n);
                    chars.next();
                } else {
                    out.push(c);
                }
            }
            Some(n) if n.is_alphanumeric() && is_path_prefix(&out) => out.push('/'),
            Some(n) => {
                out.push(n);
                chars.next();
            }
            None => out.push(c),
        }
    }
    out
}

/// True when `word` so far reads as the start of a path (`.`, `..`, `C:` or one holding a `/`).
fn is_path_prefix(word: &str) -> bool {
    let mut chars = word.chars();
    let drive = matches!(
        (chars.next(), chars.next(), chars.next()),
        (Some(d), Some(':'), None) if d.is_ascii_alphabetic()
    );
    drive || word == "." || word == ".." || word.contains('/')
}
