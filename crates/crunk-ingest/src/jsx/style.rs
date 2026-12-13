//! `style={{...}}` inline-style objects to [`Declaration`]s (the Python `jsx._style`).
//!
//! The TS adapter lowers each statically named entry of a `style` object to a `style.declaration`
//! (name in CSS spelling, entry located). Whether the value is a literal, and where exactly it
//! sits, is read from the entry's source text: a string, a template without substitutions or a
//! bare number is a declaration; anything computed is exempt, as `var()` values are in CSS.

// frob:ticket 01M43ARYFVG86PAGGM78JGRZY3
// frob:ticket 01M48NF9E0WTVHPA4XQ3200J6N
// frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S

use crunk_values::{Length, LengthKind};
use gob_ir::style;

use super::cx::Cx;
use crate::facts::value_facts;
use crate::model::{Declaration, LocatedLength};

/// What the value of an entry is, with its byte offset in the source.
#[derive(Debug, PartialEq)]
enum Value<'a> {
    /// A bare number (`44`, `-4`, `0.5`).
    Number(&'a str),
    /// The inner text of a string or a template literal without substitutions.
    Text(&'a str),
}

/// The `(offset in entry, value)` of an object entry `key: value`, `None` for a shorthand entry
/// or a value that is computed.
fn entry_value(entry: &str) -> Option<(usize, Value<'_>)> {
    let (start, value) = entry_source(entry)?;
    if is_number(value) {
        return Some((start, Value::Number(value)));
    }
    if let Some(inner) = quoted_inner(value) {
        return Some((start + 1, Value::Text(inner)));
    }
    None
}

/// The `(offset in entry, text)` of the value of an object entry `key: value`, whatever it is;
/// `None` for a shorthand entry, a spread or a method.
fn entry_source(entry: &str) -> Option<(usize, &str)> {
    let key_end = match entry.chars().next()? {
        q @ ('"' | '\'') => 1 + entry[1..].find(q)? + 1,
        _ => entry
            .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '$' | '-')))
            .unwrap_or(entry.len()),
    };
    let after_key = entry[key_end..].trim_start();
    let colon = entry.len() - after_key.len();
    let value_text = after_key.strip_prefix(':')?;
    let lead = value_text.len() - value_text.trim_start().len();
    let start = colon + 1 + lead;
    Some((start, entry[start..].trim_end()))
}

// frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S
/// The string literals that are branches of a computed `value` (`cond ? '#f00' : '#0f0'`,
/// `a || 'red'`), each as `(offset in value, inner text)`.
///
/// Empty unless the value has a conditional or logical operator. A literal inside call
/// arguments, an index, an object or an array is an argument, not a branch, and is left out.
fn branch_literals(value: &str) -> Vec<(usize, &str)> {
    if !has_branch_operator(value) {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut opaque: Vec<bool> = Vec::new();
    let mut prev = ' ';
    let mut chars = value.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' | '\'' | '`' => {
                let mut end = None;
                while let Some((j, d)) = chars.next() {
                    if d == '\\' {
                        chars.next();
                    } else if d == c {
                        end = Some(j);
                        break;
                    }
                }
                let Some(end) = end else { break };
                if !opaque.contains(&true)
                    && let Some(inner) = quoted_inner(&value[i..=end])
                {
                    found.push((i + 1, inner));
                }
            }
            '(' => opaque.push(prev.is_alphanumeric() || matches!(prev, '_' | '$' | ')' | ']')),
            '[' | '{' => opaque.push(true),
            ')' | ']' | '}' => {
                opaque.pop();
            }
            _ => {}
        }
        if !c.is_whitespace() {
            prev = c;
        }
    }
    found
}

// frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S
/// Whether `value` has a conditional (`?` not followed by `.`) or a logical `||` / `&&`.
fn has_branch_operator(value: &str) -> bool {
    value.contains("||")
        || value.contains("&&")
        || value
            .match_indices('?')
            .any(|(i, _)| !value[i + 1..].starts_with('.'))
}

/// The text between the quotes when `value` is exactly one string or substitution-free template.
fn quoted_inner(value: &str) -> Option<&str> {
    let quote = value
        .chars()
        .next()
        .filter(|c| matches!(c, '"' | '\'' | '`'))?;
    if value.len() < 2 || !value.ends_with(quote) {
        return None;
    }
    let inner = &value[1..value.len() - 1];
    let mut chars = inner.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            c if c == quote => return None,
            '$' if quote == '`' && inner[i + 1..].starts_with('{') => return None,
            _ => {}
        }
    }
    Some(inner)
}

/// True for a decimal number literal with an optional sign (`_` separators allowed).
fn is_number(value: &str) -> bool {
    let body = value.strip_prefix(['+', '-']).unwrap_or(value);
    let digits_ok = body
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'e' | b'E' | b'+' | b'-'));
    digits_ok
        && body
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_digit() || b == b'.')
        && parse_number(value).is_some()
}

fn parse_number(value: &str) -> Option<f64> {
    value
        .replace('_', "")
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
}

// frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S
/// Every literal entry of every inline style object of the file, in source order.
pub(super) fn declarations(cx: &Cx<'_>, root_font_size: f64) -> Vec<Declaration> {
    let mut found: Vec<(usize, Declaration)> = Vec::new();
    let mut skipped = 0usize;
    for d in style::declarations(cx.model) {
        let Some((start, end)) = cx.range(d.node) else {
            continue;
        };
        let entry = &cx.src[start..end];
        let Some((offset, value)) = entry_value(entry) else {
            let branches = entry_source(entry)
                .map(|(lead, text)| (lead, branch_literals(text)))
                .unwrap_or_default();
            if branches.1.is_empty() {
                skipped += 1;
                tracing::debug!(property = %d.property, "jsx style: computed value skipped");
            }
            for (inner, text) in branches.1 {
                let at = start + branches.0 + inner;
                found.push((
                    at,
                    text_declaration(cx, &d.property, text, at, root_font_size),
                ));
            }
            continue;
        };
        let at = start + offset;
        let declaration = match value {
            Value::Number(text) => number(&d.property, text, at, cx),
            Value::Text("") => continue,
            Value::Text(text) => text_declaration(cx, &d.property, text, at, root_font_size),
        };
        found.push((at, declaration));
    }
    found.sort_by_key(|(at, _)| *at);
    // One hoisted object read through several elements is one declaration, not one per use.
    found.dedup_by_key(|(at, _)| *at);
    tracing::debug!(
        declarations = found.len(),
        skipped,
        "jsx style: inline styles read"
    );
    found.into_iter().map(|(_, d)| d).collect()
}

// frob:ticket 01M9MHQ4KB4CE2HK2EC2GGMF3S
/// The declaration of `property` whose value is the literal `text` at byte `at`.
// frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
fn text_declaration(
    cx: &Cx<'_>,
    property: &str,
    text: &str,
    at: usize,
    root_font_size: f64,
) -> Declaration {
    let facts = value_facts(text, at, root_font_size);
    Declaration {
        prop: property.to_owned(),
        value: text.to_owned(),
        line: cx.lines.line_at(at),
        span: (at, at + text.len()),
        waivers: Vec::new(),
        colors: facts.colors,
        lengths: facts.lengths,
        var_refs: facts.var_refs,
        unreadable_colors: facts.unreadable_colors,
    }
}

/// A numeric style value: `px` unless the property is unitless.
// frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
fn number(property: &str, text: &str, at: usize, cx: &Cx<'_>) -> Declaration {
    let span = (at, at + text.len());
    let lengths = match parse_number(text) {
        // frob:ticket 01M4DPJQ0TAE8FM53FEJZPBV6H
        Some(px) if !gob_symbols::is_unitless(property) => vec![LocatedLength {
            length: Length {
                raw: gob_symbols::numeric_raw(property, text),
                px: Some(px),
                kind: if px == 0.0 {
                    LengthKind::Zero
                } else {
                    LengthKind::Px
                },
            },
            span,
        }],
        _ => Vec::new(),
    };
    Declaration {
        prop: property.to_owned(),
        value: text.to_owned(),
        line: cx.lines.line_at(at),
        span,
        waivers: Vec::new(),
        colors: Vec::new(),
        lengths,
        var_refs: Vec::new(),
        unreadable_colors: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-ingest/src/jsx/style.rs::branch_literals
    #[test]
    fn branch_literals_skip_call_arguments_and_indexes() {
        let got = branch_literals("on ? 'a' : (x || \"b\")");
        assert_eq!(got, [(6, "a"), (18, "b")]);
        assert!(branch_literals("on ? f('a') : t['b']").is_empty());
        assert!(branch_literals("'plain'").is_empty());
        assert!(branch_literals("a?.b").is_empty());
    }

    // frob:tests crates/crunk-ingest/src/jsx/style.rs::entry_value
    #[test]
    fn entry_values_are_literals_or_nothing() {
        assert_eq!(entry_value("width: 44"), Some((7, Value::Number("44"))));
        assert_eq!(
            entry_value("margin: '4px 13px'"),
            Some((9, Value::Text("4px 13px")))
        );
        assert_eq!(
            entry_value("'z-index': -1"),
            Some((11, Value::Number("-1")))
        );
        assert_eq!(entry_value("a: `x y`"), Some((4, Value::Text("x y"))));
        assert_eq!(entry_value("label: `${p}-x`"), None);
        assert_eq!(entry_value("color: pick()"), None);
        assert_eq!(entry_value("color: \"red\" as const"), None);
        assert_eq!(entry_value("color"), None);
        assert_eq!(entry_value("gap: 'a' + b"), None);
    }
}
