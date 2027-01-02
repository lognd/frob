//! The `crunk:waive` comment: `crunk:waive RULE reason="why"`.
//!
//! The directive itself is registered with the shared directive scanner in `crunk-ingest`
//! (namespace `crunk`, verb `waive`); per D120 it adds no verb: it is an `accept` exception on one
//! rule at one place, so a waiver with a reason becomes an [`Exception`] of kind
//! [`ExceptionKind::Accept`] bound to the region it covers, and the pipeline's
//! [`apply_exceptions`](gob_rules::apply_exceptions) suppresses and counts it like every other
//! exception. A waiver without a reason suppresses nothing and is WAIVE001's finding.
//!
//! # Reading a comment
//!
//! [`scan`] asks the language's grammar where the comments are (`gob_languages::comment_spans`,
//! plus the `<style>` and `<script>` bodies of an HTML file) and reads `crunk:waive` only inside
//! one, so a string literal, attribute value or markup text that holds the waiver text is not a
//! waiver. Inside a comment it reads the opener (`/*`, `//`, `#`, `<!--`) followed by
//! `crunk:waive` and the argument grammar of the directive DSL (a bare word, `key=value`,
//! `key="quoted"` with `\"` and `\\` escapes). A malformed comment is the directive scanner's
//! PARSE001, not ours: [`scan`] skips it. A file no grammar covers has no comments, so no waivers.
//!
//! # What a waiver covers
//!
//! The declaration its comment trails on the same line, else the next declaration after it (the
//! same attachment as the Python crunk's `_attach_waivers`): from the first code on that line up
//! to the first `;` (or the end of the line holding `}`).

// frob:ticket 01M43ATASM383KB9130JY79XVV

use std::ops::Range;

use gob_languages::{Language, ParseLimits, ParseResult, parse, parse_comment_spans};
use gob_rules::{BoundException, Exception, ExceptionKind, RuleId};

use crate::family::is_waivable;

/// The verb text every waiver comment starts with.
const MARKER: &str = "crunk:waive";

/// Comment openers a waiver may follow (CSS and JS blocks, line comments, shell/TOML, HTML).
const OPENERS: [&str; 4] = ["/*", "//", "#", "<!--"];

/// Comment closers that end a waiver's arguments on its line.
const CLOSERS: [&str; 2] = ["*/", "-->"];

/// One `crunk:waive` comment as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaiverComment {
    /// The waived rule id as written (not validated).
    pub rule: String,
    /// The `reason`, when given and not blank.
    pub reason: Option<String>,
    /// Byte offset of `crunk:waive` in the text.
    pub offset: usize,
    /// 1-based line of the comment.
    pub line: u32,
    /// The byte region the waiver covers; `None` when no declaration follows (an orphan).
    pub covers: Option<Range<usize>>,
}

// frob:ticket 01M9A2G2928CA07KDHS8X87690
/// The byte spans of the comments of `text`: the grammar's comments, and for HTML the comments of
/// its `<style>` (CSS) and `<script>` (JavaScript) bodies, which the HTML grammar keeps as raw text.
fn comments(language: Language, text: &str) -> Vec<Range<usize>> {
    let mut spans = parse_comment_spans(language, text);
    if language == Language::Html {
        spans.extend(embedded_comments(text));
    }
    spans
}

// frob:ticket 01M9A2G2928CA07KDHS8X87690
/// The comment spans of the CSS and JavaScript bodies embedded in the HTML `text`, in file offsets.
fn embedded_comments(text: &str) -> Vec<Range<usize>> {
    let ParseResult::Parsed(tree) = parse(Language::Html, text, &ParseLimits::default()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut stack = vec![tree.root()];
    while let Some(node) = stack.pop() {
        let embedded = match (node.kind(), node.parent().map(|p| p.kind())) {
            ("raw_text", Some("style_element")) => Some(Language::Css),
            ("raw_text", Some("script_element")) => Some(Language::JavaScript),
            _ => None,
        };
        if let Some(inner) = embedded {
            let range = node.byte_range();
            if let Some(body) = text.get(range.clone()) {
                out.extend(
                    parse_comment_spans(inner, body)
                        .into_iter()
                        .map(|c| range.start + c.start..range.start + c.end),
                );
            }
        }
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
    }
    out
}

// frob:ticket 01M9A2G2928CA07KDHS8X87690
/// Every well-formed `crunk:waive` comment of `text` (a `language` file), in source order.
///
/// `None` (no grammar covers the file) finds nothing: without a parse there is no comment to read.
pub fn scan(language: Option<Language>, text: &str) -> Vec<WaiverComment> {
    let Some(language) = language else {
        return Vec::new();
    };
    let spans = comments(language, text);
    let mut out = Vec::new();
    for (offset, _) in text.match_indices(MARKER) {
        if !spans.iter().any(|c| c.contains(&offset)) {
            tracing::debug!(offset, "crunk:waive outside any comment ignored");
            continue;
        }
        let line_start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
        let before = text[line_start..offset].trim_end();
        if !OPENERS.iter().any(|o| before.ends_with(o)) {
            continue;
        }
        let after = &text[offset + MARKER.len()..];
        if !after.starts_with(|c: char| c.is_whitespace()) {
            continue;
        }
        let line_end = after
            .find('\n')
            .map_or(text.len(), |i| offset + MARKER.len() + i);
        let tail = &text[offset + MARKER.len()..line_end];
        let tail = CLOSERS
            .iter()
            .filter_map(|c| tail.find(c))
            .min()
            .map_or(tail, |i| &tail[..i]);
        let Some((rule, reason)) = parse_args(tail) else {
            tracing::debug!(offset, "malformed crunk:waive skipped (PARSE001's finding)");
            continue;
        };
        let line = u32::try_from(text[..offset].matches('\n').count() + 1).unwrap_or(u32::MAX);
        let covers = covered_region(text, line_start, offset, line_end);
        tracing::trace!(%rule, has_reason = reason.is_some(), line, "waiver comment read");
        out.push(WaiverComment {
            rule,
            reason,
            offset,
            line,
            covers,
        });
    }
    out
}

/// The rule (first bare word) and non-blank `reason` of a waiver's argument tail; `None` when the
/// rule is missing or a quote never closes.
fn parse_args(tail: &str) -> Option<(String, Option<String>)> {
    let mut rule = None;
    let mut reason = None;
    let mut rest = tail.trim_start();
    while !rest.is_empty() {
        let word_end = rest
            .find(|c: char| c.is_whitespace() || c == '=')
            .unwrap_or(rest.len());
        let word = &rest[..word_end];
        rest = &rest[word_end..];
        if let Some(value_text) = rest.strip_prefix('=') {
            let (value, remaining) = if let Some(quoted) = value_text.strip_prefix('"') {
                unquote(quoted)?
            } else {
                let end = value_text
                    .find(char::is_whitespace)
                    .unwrap_or(value_text.len());
                (value_text[..end].to_owned(), &value_text[end..])
            };
            if word == "reason" && reason.is_none() {
                reason = Some(value);
            }
            rest = remaining;
        } else if rule.is_none() && !word.is_empty() {
            rule = Some(word.to_owned());
        }
        rest = rest.trim_start();
    }
    let reason = reason.filter(|r| !r.trim().is_empty());
    rule.map(|r| (r, reason))
}

/// The unescaped text up to the closing quote, and what follows it.
fn unquote(after_open: &str) -> Option<(String, &str)> {
    let mut value = String::new();
    let mut chars = after_open.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((value, &after_open[i + 1..])),
            '\\' => match chars.next() {
                Some((_, e @ ('"' | '\\'))) => value.push(e),
                Some((_, other)) => {
                    value.push('\\');
                    value.push(other);
                }
                None => return None,
            },
            other => value.push(other),
        }
    }
    None
}

// frob:ticket 01M9PTHN6M57STGKYZ7E8MVYKV
/// The region a waiver at `offset` covers: its own line when code precedes the comment there,
/// else from the next line carrying code to the first `;` (or the end of that line). `None` when
/// nothing follows.
fn covered_region(
    text: &str,
    line_start: usize,
    offset: usize,
    line_end: usize,
) -> Option<Range<usize>> {
    if code_before_opener(&text[line_start..offset]) {
        // The line break is included: a markup span takes the break that follows its element, so
        // a finding on the element on this line must lie inside the waiver.
        let end = text[line_end..]
            .strip_prefix('\n')
            .map_or(line_end, |_| line_end + 1);
        return Some(line_start..end);
    }
    let mut pos = line_end + 1;
    while pos < text.len() {
        let end = text[pos..].find('\n').map_or(text.len(), |i| pos + i);
        let trimmed = text[pos..end].trim();
        if !trimmed.is_empty() && !is_comment_only(trimmed) {
            let first = pos + (text[pos..end].len() - text[pos..end].trim_start().len());
            return Some(pos..unit_end(text, first, end));
        }
        pos = end + 1;
    }
    None
}

// frob:ticket 01M96D32GDPJXKRH3Y1D1PJXCB
/// Where the unit starting at `first` ends: a markup element (`<img ...>`, `<div>...</div>`) or a
/// block at-rule (`@font-face { ... }`) is covered whole, so a finding anchored at the element or
/// the rule is inside the waiver; anything else ends at its first `;`, else at the line end.
fn unit_end(text: &str, first: usize, line_end: usize) -> usize {
    let rest = &text[first..];
    let whole = if rest.starts_with('<') && !rest.starts_with("<!") {
        element_end(rest)
    } else if rest.starts_with('@') {
        block_end(rest)
    } else {
        None
    };
    // A whole element or block also takes the whitespace after it: the markup and CSS spans
    // include the line break that follows.
    whole.map_or_else(
        || rest.find(';').map_or(line_end, |i| first + i + 1),
        |len| {
            let after = &rest[len..];
            first + len + (after.len() - after.trim_start().len())
        },
    )
}

/// Elements that have no closing tag.
const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// The byte length of the element opening `rest` (its tag through the matching close tag), `None`
/// when the markup is too irregular to pair.
fn element_end(rest: &str) -> Option<usize> {
    let name: String = rest[1..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect::<String>()
        .to_ascii_lowercase();
    if name.is_empty() {
        return None;
    }
    let open_end = tag_end(rest)?;
    if rest[..open_end].ends_with("/>") || VOID.contains(&name.as_str()) {
        return Some(open_end);
    }
    let lower = rest.to_ascii_lowercase();
    let (open, close) = (format!("<{name}"), format!("</{name}"));
    let mut depth = 1usize;
    let mut at = open_end;
    loop {
        let next_close = at + lower[at..].find(&close)?;
        let next_open = lower[at..]
            .find(&open)
            .map(|i| at + i)
            .filter(|&o| o < next_close && boundary(&lower, o + open.len()));
        if let Some(o) = next_open {
            depth += 1;
            at = o + tag_end(&rest[o..])?;
        } else {
            depth -= 1;
            at = next_close + tag_end(&rest[next_close..])?;
            if depth == 0 {
                return Some(at);
            }
        }
    }
}

/// True when the byte at `at` ends a tag name (so `<a` is not the start of `<abbr`).
fn boundary(text: &str, at: usize) -> bool {
    text.as_bytes()
        .get(at)
        .is_none_or(|b| !(b.is_ascii_alphanumeric() || *b == b'-'))
}

/// The length through the `>` that closes the tag at the start of `rest`, quotes respected.
fn tag_end(rest: &str) -> Option<usize> {
    let mut quote = None;
    for (i, c) in rest.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(i + 1),
            _ => {}
        }
    }
    None
}

/// The byte length of the at-rule opening `rest` through its closing `}`; `None` for a block-less
/// at-rule (`@import ...;`), which ends at its `;` like any statement.
fn block_end(rest: &str) -> Option<usize> {
    let open = rest.find('{')?;
    if rest[..open].contains(';') {
        return None;
    }
    let mut depth = 0usize;
    for (i, c) in rest[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(open + i + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// True when anything but whitespace precedes the comment opener on its line.
fn code_before_opener(before: &str) -> bool {
    let cut = OPENERS
        .iter()
        .filter_map(|o| before.rfind(o))
        .max()
        .unwrap_or(0);
    !before[..cut].trim().is_empty()
}

fn is_comment_only(trimmed: &str) -> bool {
    OPENERS.iter().any(|o| trimmed.starts_with(o)) || trimmed.starts_with('*')
}

/// The exceptions a file's waivers grant: one `accept` per waiver that has a reason, names a
/// waivable rule and covers a declaration. Waivers without a reason grant nothing (WAIVE001).
pub fn exceptions(path: &str, text: &str) -> Vec<BoundException> {
    scan(Language::detect(path), text)
        .into_iter()
        .filter_map(|w| {
            let reason = w.reason?;
            let range = w.covers?;
            let rule: RuleId = w.rule.parse().ok()?;
            if !is_waivable(rule.as_str()) {
                tracing::debug!(%rule, path, line = w.line, "waiver names a non-waivable rule; ignored");
                return None;
            }
            Some(BoundException {
                exception: Exception {
                    kind: ExceptionKind::Accept,
                    rule,
                    reason,
                    ticket: None,
                    until: None,
                },
                path: path.to_owned(),
                range: Some(range),
                member: None,
            })
        })
        .collect()
}
