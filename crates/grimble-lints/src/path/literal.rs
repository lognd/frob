//! `PATH001`: string literals that are absolute host paths.

// frob:ticket 01M41RV691XZQ5W2EW821PHK3V

use gob_ir::{Location, Operator, Universal};
use gob_languages::Language;
use gob_symbols::model_of_source_checked;
use tree_sitter::Node;

use crate::effect::model_path;

// frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
/// The adapter path whose extension selects the universal-model fold for `language`.
fn path_model_path(language: Language) -> &'static str {
    match language {
        Language::Rust => "model.rs",
        Language::Python => "model.py",
        Language::CSharp => "model.cs",
        other => model_path(other),
    }
}

/// True when the model node `op` over source slice `slice` is a string literal of `language`.
///
/// A Python docstring folds to a `str` lit and is never a candidate; a TypeScript string is a
/// `str` lit whose slice opens with a quote, a template is the `template` op lit.
fn is_model_literal(language: Language, op: &Operator, slice: &str) -> bool {
    match (language, op) {
        (Language::Rust, Operator::Adapter(a)) => {
            matches!(a.name.as_str(), "string_literal" | "raw_string_literal")
        }
        (Language::Python, Operator::Adapter(a)) => a.name == "string",
        (Language::Python, Operator::Universal(Universal::Lit { kind, .. })) => kind == "string",
        (l, Operator::Universal(Universal::Lit { kind, .. })) if crate::lang::script_family(l) => {
            (kind == "str" && slice.starts_with(['"', '\'']))
                || (kind == "op" && slice.starts_with('`'))
        }
        (Language::CSharp, Operator::Universal(Universal::Lit { kind, .. })) => matches!(
            kind.as_str(),
            "string_literal"
                | "verbatim_string_literal"
                | "raw_string_literal"
                | "interpolated_string_expression"
        ),
        _ => false,
    }
}

/// Byte ranges of every string literal of `text` that decodes to an absolute host path.
///
/// # Errors
///
/// The model-fold message when the universal model cannot be built.
pub(super) fn host_path_literals(
    language: Language,
    text: &str,
    allowed: &[String],
) -> Result<Vec<(usize, usize)>, String> {
    let model =
        model_of_source_checked(path_model_path(language), text).map_err(|e| e.to_string())?;
    let term = model.term();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for id in term.ids() {
        let node = term.node(id);
        let Location::Text { range, .. } = node.location() else {
            continue;
        };
        let (lo, hi) = (
            u32::from(range.start()) as usize,
            u32::from(range.end()) as usize,
        );
        let Some(slice) = text.get(lo..hi) else {
            continue;
        };
        if is_model_literal(language, node.op(), slice)
            && decode(slice).is_some_and(|v| is_absolute_host_path(&v, allowed))
        {
            out.push((lo, hi));
        }
    }
    out.sort_unstable();
    out.dedup();
    tracing::debug!(
        language = language.name(),
        hits = out.len(),
        "path literals from model"
    );
    Ok(out)
}

/// The string-literal node kinds of a language.
fn literal_kinds(language: Language) -> &'static [&'static str] {
    match language {
        Language::Rust => &["string_literal", "raw_string_literal"],
        Language::Python => &["string"],
        l if crate::lang::script_family(l) => &["string", "template_string"],
        Language::CSharp => &[
            "string_literal",
            "verbatim_string_literal",
            "raw_string_literal",
            "interpolated_string_expression",
        ],
        _ => &[],
    }
}

/// True when `node` is a string literal of `language` that is not a docstring.
pub(super) fn is_string_literal(language: Language, node: Node<'_>) -> bool {
    literal_kinds(language).contains(&node.kind())
        && !(language == Language::Python
            && node
                .parent()
                .is_some_and(|p| p.kind() == "expression_statement"))
}

/// The value of a string literal's source text: quotes and prefix removed, escapes decoded
/// (`\\` becomes `\`, `\n` a newline so a line break is never mistaken for a separator; raw
/// and verbatim literals are taken as written).
pub(super) fn decode(source: &str) -> Option<String> {
    let open = source.find(['"', '\'', '`'])?;
    let quote = source[open..].chars().next()?;
    let (prefix, rest) = source.split_at(open);
    let raw = prefix.contains(['r', 'R', '@']);
    let triple: String = std::iter::repeat_n(quote, 3).collect();
    let (skip, close) = if rest.starts_with(&triple) && rest.len() >= 6 {
        (3, rest.rfind(&triple).filter(|i| *i >= 3)?)
    } else {
        (1, rest.rfind(quote).filter(|i| *i >= 1)?)
    };
    let body = &rest[skip..close];
    if raw {
        return Some(body.to_owned());
    }
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some(e @ ('\\' | '"' | '\'' | '/')) => out.push(e),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('0') => out.push('\0'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    Some(out)
}

/// Directories whose absolute form is a host path.
const HOST_PREFIXES: &[&str] = &["/home/", "/Users/", "/root/", "/tmp/"];

/// Regex or glob syntax that never appears in a plain host path.
const REGEX_MARKERS: &[char] = &['(', ')', '[', ']', '{', '}', '|', '^', '$', '+', '?'];

/// `value` with format placeholders (`{}`, `{name}`, `${name}`, `{0:>5}`) and `{{`/`}}`
/// escapes removed, so their braces are not mistaken for regex syntax. A brace group
/// holding a comma, like the quantifier `{2,3}`, is not a placeholder.
// frob:ticket 01M9R5KMCEGQGMEPGRFH3XWGST
fn strip_placeholders(value: &str) -> String {
    let value = value.replace("{{", "").replace("}}", "");
    let mut out = String::with_capacity(value.len());
    let mut rest = value.as_str();
    while let Some(open) = rest.find('{') {
        let (head, tail) = rest.split_at(open);
        out.push_str(head.strip_suffix('$').unwrap_or(head));
        let body = &tail[1..];
        let placeholder = body.find('}').filter(|&end| {
            let name = body[..end].split([':', '!']).next().unwrap_or("");
            name.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '[' | ']'))
        });
        if let Some(end) = placeholder {
            rest = &body[end + 1..];
        } else {
            out.push('{');
            rest = body;
        }
    }
    out.push_str(rest);
    out
}

/// True when `value` is text that merely starts like a path: multi-line text (YAML, a
/// backslash-newline continuation), a regex pattern, or a `key: value` string.
// frob:ticket 01M9R5KMCEGQGMEPGRFH3XWGST
fn is_path_as_data(value: &str) -> bool {
    value.contains(['\n', '\r'])
        || strip_placeholders(value).contains(REGEX_MARKERS)
        || value.contains(".*")
        || value.contains(": ")
}

/// True when the decoded literal `value` is an absolute host path not exempted by `allowed`.
pub(super) fn is_absolute_host_path(value: &str, allowed: &[String]) -> bool {
    if value == "/" || value.contains("://") || value.starts_with("#!") {
        return false;
    }
    if allowed.iter().any(|a| a == value) {
        return false;
    }
    if is_path_as_data(value) {
        tracing::debug!("path literal is data, not a host path");
        return false;
    }
    if HOST_PREFIXES.iter().any(|p| {
        (value.starts_with(p) && value.len() > p.len()) || value == p.trim_end_matches('/')
    }) {
        return true;
    }
    let mut chars = value.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some(d), Some(':'), Some('\\' | '/')) if d.is_ascii_alphabetic() => true,
        (Some('\\'), Some('\\'), Some(c)) => c != '\\',
        (Some('~'), Some(n), _) if n != '/' => {
            let name: &str = value[1..].split('/').next().unwrap_or("");
            value[1..].contains('/')
                && name
                    .chars()
                    .all(|c| c.is_alphanumeric() || "_-.".contains(c))
        }
        _ => false,
    }
}
