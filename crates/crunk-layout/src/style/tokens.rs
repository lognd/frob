//! Design-token lookup and `var(--x, fallback)` substitution.

// frob:ticket 01M5XCWXYNXW0RW8VRDQPY31M6

use std::collections::BTreeMap;

/// How deep token-in-token substitution may nest before it counts as a cycle.
const MAX_DEPTH: usize = 32;

/// The most bytes one substituted value may reach. Aliases that each repeat the level below
/// double the text per level, so depth alone does not bound the output.
const MAX_RESOLVED_BYTES: usize = 1 << 20;

/// The resolved design tokens: custom-property name (with `--`) to its value text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TokenMap(BTreeMap<String, String>);

impl TokenMap {
    /// An empty token map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add or replace one token; `name` is the custom property with its leading `--`.
    pub fn insert(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.0.insert(name.into(), value.into());
    }

    /// The raw value of a token, when defined.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    // frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
    /// `text` with every `var(--name[, fallback])` replaced by the token's value, or `None` when
    /// one cannot be (an undefined token with no fallback, a cycle, a malformed call).
    #[must_use]
    pub fn substitute(&self, text: &str) -> Option<String> {
        resolve_vars(self, text).ok()
    }

    /// Build a map from `(name, value)` pairs.
    pub fn from_pairs<N: Into<String>, V: Into<String>>(
        pairs: impl IntoIterator<Item = (N, V)>,
    ) -> Self {
        Self(
            pairs
                .into_iter()
                .map(|(n, v)| (n.into(), v.into()))
                .collect(),
        )
    }
}

/// Why a `var()` could not be substituted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum VarError {
    /// The token is not defined and has no fallback.
    Undefined(String),
    /// Substitution revisits a token.
    Cycle(String),
    /// Substitution nests past [`MAX_DEPTH`] levels without repeating a token.
    TooDeep(String),
    /// The substituted text passes [`MAX_RESOLVED_BYTES`].
    TooLong(String),
    /// The `var(` call is not well formed.
    Malformed(String),
}

/// Replace every `var(--name[, fallback])` in `text` with the token's value (recursively).
pub(crate) fn resolve_vars(tokens: &TokenMap, text: &str) -> Result<String, VarError> {
    resolve(tokens, text, &mut Vec::new(), &mut BTreeMap::new())
}

// frob:ticket 01M8MRHCYFGMK0RF3AEJT6RCJR
/// The substitution walk. `memo` holds each token's fully resolved value, so a token that many
/// others alias is expanded once and alias chains cost linear, not exponential, work.
fn resolve(
    tokens: &TokenMap,
    text: &str,
    stack: &mut Vec<String>,
    memo: &mut BTreeMap<String, String>,
) -> Result<String, VarError> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find("var(") {
        let boundary = rest[..pos]
            .chars()
            .last()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        if !boundary {
            out.push_str(&rest[..pos + 4]);
            rest = &rest[pos + 4..];
            continue;
        }
        out.push_str(&rest[..pos]);
        let args_start = pos + 4;
        let close = matching_paren(&rest[args_start..])
            .ok_or_else(|| VarError::Malformed(format!("unclosed var( in `{text}`")))?;
        let inner = &rest[args_start..args_start + close];
        let (name, fallback) = split_first_comma(inner);
        let name = name.trim();
        if !name.starts_with("--") || name.len() < 3 {
            return Err(VarError::Malformed(format!(
                "`{name}` is not a custom property name"
            )));
        }
        if stack.iter().any(|s| s == name) {
            return Err(VarError::Cycle(name.to_owned()));
        }
        if stack.len() >= MAX_DEPTH {
            return Err(VarError::TooDeep(name.to_owned()));
        }
        let replacement = if let Some(done) = memo.get(name) {
            done.clone()
        } else if let Some(value) = tokens.get(name) {
            stack.push(name.to_owned());
            let r = resolve(tokens, value, stack, memo);
            stack.pop();
            let r = r?;
            memo.insert(name.to_owned(), r.clone());
            r
        } else if let Some(fb) = fallback {
            resolve(tokens, fb.trim(), stack, memo)?
        } else {
            return Err(VarError::Undefined(name.to_owned()));
        };
        out.push_str(&replacement);
        if out.len() > MAX_RESOLVED_BYTES {
            return Err(VarError::TooLong(name.to_owned()));
        }
        rest = &rest[args_start + close + 1..];
    }
    out.push_str(rest);
    if out.len() > MAX_RESOLVED_BYTES {
        return Err(VarError::TooLong(text.chars().take(40).collect()));
    }
    Ok(out)
}

/// Byte index of the `)` closing an already-opened paren in `s`.
fn matching_paren(s: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(i),
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// Split at the first comma outside nested parens.
fn split_first_comma(s: &str) -> (&str, Option<&str>) {
    let mut depth = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => return (&s[..i], Some(&s[i + 1..])),
            _ => {}
        }
    }
    (s, None)
}
