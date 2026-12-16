//! The one owner of version-literal parsing (library-reuse-audit.md 7.1).
//!
//! Reads `SemVer` 2.0 (pre-release and build metadata), a leading `v`, product tags
//! (`frob-v0.533.7`), partial versions (`0.533`), PEP 440 spellings (`0.533.7rc1`,
//! `0.533.7.dev1`) and build suffixes (`0.533.7+lognd`). PEP 440 `.postN` is not read.
//! Version ranges ([`Req`]) are Cargo-style requirements evaluated by the `semver` crate, kept
//! private to this crate.
// frob:ticket 01M9XHXFYTRX0F035RFQ1PMBRT

use std::cmp::Ordering;
use std::fmt;
use std::ops::Range;

/// One pre-release identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreId {
    /// Numeric, compared as a number.
    Num(u64),
    /// Alphanumeric, compared as ASCII text.
    Alpha(String),
}

/// Why text is not a version literal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionError(pub &'static str);

impl fmt::Display for VersionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a version: {}", self.0)
    }
}

impl std::error::Error for VersionError {}

/// A parsed version literal that keeps its raw text and where it sat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    /// The literal exactly as written (tag and `v` prefix included).
    pub raw: String,
    /// Byte range of the literal in the text it was read from.
    pub span: Range<usize>,
    /// Product named by a tag form (`frob` in `frob-v0.533.7`).
    pub product: Option<String>,
    /// Major number.
    pub major: u64,
    /// Minor number.
    pub minor: u64,
    /// Patch number; `None` for a partial `MAJOR.MINOR`.
    pub patch: Option<u64>,
    /// Pre-release identifiers (PEP 440 `rc1` reads as `rc`, `1`).
    pub pre: Vec<PreId>,
    /// Build metadata after `+`, without the `+`.
    pub build: Option<String>,
}

/// A version found in prose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The literal; its `span` is absolute in the scanned text.
    pub version: Version,
    /// The word just before the literal (`frob` in `frob 0.533.7`), if any.
    pub preceding_word: Option<String>,
}

impl Version {
    /// `MAJOR.MINOR.PATCH` with a missing patch as 0.
    #[must_use]
    pub fn core(&self) -> [u64; 3] {
        [self.major, self.minor, self.patch.unwrap_or(0)]
    }

    /// `SemVer` 2.0 precedence; build metadata is ignored.
    #[must_use]
    pub fn cmp_precedence(&self, other: &Self) -> Ordering {
        self.core().cmp(&other.core()).then_with(|| {
            match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => cmp_pre(&self.pre, &other.pre),
            }
        })
    }
}

fn cmp_pre(a: &[PreId], b: &[PreId]) -> Ordering {
    for (x, y) in a.iter().zip(b) {
        let o = match (x, y) {
            (PreId::Num(p), PreId::Num(q)) => p.cmp(q),
            (PreId::Num(_), PreId::Alpha(_)) => Ordering::Less,
            (PreId::Alpha(_), PreId::Num(_)) => Ordering::Greater,
            (PreId::Alpha(p), PreId::Alpha(q)) => p.cmp(q),
        };
        if o != Ordering::Equal {
            return o;
        }
    }
    a.len().cmp(&b.len())
}

/// Parse `text` as exactly one version literal (no surrounding text).
///
/// # Errors
///
/// [`VersionError`] naming the first rule broken.
// frob:ticket 01M9XHXFYTRX0F035RFQ1PMBRT
pub fn parse(text: &str) -> Result<Version, VersionError> {
    let (v, len) = lex(text, 0, true)?;
    if len != text.len() {
        return Err(VersionError("trailing text after the version"));
    }
    Ok(v)
}

/// Parse `text` as exactly one strict `SemVer` 2.0.0 version: `MAJOR.MINOR.PATCH` with optional
/// `-pre` and `+build`, with no `v` prefix, tag, partial or PEP 440 spelling.
///
/// # Errors
///
/// [`VersionError`] naming the first rule broken (one reason per rule, for user-facing messages).
// frob:ticket 01M9XHXFYTRX0F035RFQ1PMBRT
pub fn parse_semver(text: &str) -> Result<Version, VersionError> {
    let (rest, build) = match text.split_once('+') {
        Some((r, b)) => (r, Some(b)),
        None => (text, None),
    };
    let (core, pre) = match rest.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (rest, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3 {
        return Err(VersionError("expected MAJOR.MINOR.PATCH"));
    }
    let mut nums = [0u64; 3];
    for (slot, p) in nums.iter_mut().zip(&parts) {
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
            return Err(VersionError("MAJOR, MINOR and PATCH must be plain numbers"));
        }
        if p.len() > 1 && p.starts_with('0') {
            return Err(VersionError("numbers must not have leading zeros"));
        }
        *slot = p.parse().map_err(|_| VersionError("number too large"))?;
    }
    let ident_ok =
        |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let mut ids = Vec::new();
    if let Some(pre) = pre {
        for id in pre.split('.') {
            if !ident_ok(id) {
                return Err(VersionError(
                    "pre-release identifiers must be non-empty ASCII letters, digits or `-`",
                ));
            }
            if id.bytes().all(|b| b.is_ascii_digit()) {
                if id.len() > 1 && id.starts_with('0') {
                    return Err(VersionError(
                        "numeric pre-release identifiers must not have leading zeros",
                    ));
                }
                let n = id.parse().map_err(|_| VersionError("number too large"))?;
                ids.push(PreId::Num(n));
            } else {
                ids.push(PreId::Alpha(id.to_owned()));
            }
        }
    }
    if let Some(build) = build
        && !build.split('.').all(ident_ok)
    {
        return Err(VersionError(
            "build identifiers must be non-empty ASCII letters, digits or `-`",
        ));
    }
    Ok(Version {
        raw: text.to_owned(),
        span: 0..text.len(),
        product: None,
        major: nums[0],
        minor: nums[1],
        patch: Some(nums[2]),
        pre: ids,
        build: build.map(str::to_owned),
    })
}

const PEP_WORDS: [&str; 8] = ["preview", "alpha", "beta", "pre", "rc", "a", "b", "c"];

fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-'
}

fn word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn number(s: &str, at: usize) -> Result<(u64, usize), VersionError> {
    let b = s.as_bytes();
    let mut end = at;
    while b.get(end).is_some_and(u8::is_ascii_digit) {
        end += 1;
    }
    if end == at {
        return Err(VersionError("expected a number"));
    }
    if end - at > 1 && b[at] == b'0' {
        return Err(VersionError("numbers must not have leading zeros"));
    }
    s[at..end]
        .parse()
        .map(|n| (n, end))
        .map_err(|_| VersionError("number too large"))
}

/// Digits at `at` (possibly none) as an optional number, plus the end offset.
fn opt_digits(s: &str, at: usize) -> Result<(Option<u64>, usize), VersionError> {
    let b = s.as_bytes();
    let mut k = at;
    while b.get(k).is_some_and(u8::is_ascii_digit) {
        k += 1;
    }
    if k == at {
        return Ok((None, k));
    }
    let n = s[at..k]
        .parse()
        .map_err(|_| VersionError("number too large"))?;
    Ok((Some(n), k))
}

/// Dot-separated identifiers starting at `at`; returns them and the end offset.
fn dotted(s: &str, at: usize) -> (Vec<&str>, usize) {
    let b = s.as_bytes();
    let mut e = at;
    let mut ids = Vec::new();
    loop {
        let mut k = e;
        while b.get(k).copied().is_some_and(is_ident) {
            k += 1;
        }
        ids.push(&s[e..k]);
        e = k;
        if b.get(e) == Some(&b'.') && b.get(e + 1).copied().is_some_and(is_ident) {
            e += 1;
        } else {
            return (ids, e);
        }
    }
}

/// Read one literal starting at byte `start`; returns it and its byte length.
/// `allow_partial` lets a bare `MAJOR.MINOR` through.
fn lex(text: &str, start: usize, allow_partial: bool) -> Result<(Version, usize), VersionError> {
    let bytes = text.as_bytes();
    let mut pos = start;
    let mut product = None;
    if let Some(offset) = text[pos..].find(|c: char| c.is_ascii_digit()) {
        let head = &text[pos..pos + offset];
        if let Some(name) = head.strip_suffix("-v").or_else(|| head.strip_suffix("-V"))
            && name.starts_with(|c: char| c.is_ascii_alphabetic())
            && name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        {
            product = Some(name.to_owned());
            pos += offset;
        } else if matches!(head, "v" | "V") {
            pos += offset;
        }
    }
    let (major, dot) = number(text, pos)?;
    if bytes.get(dot) != Some(&b'.') {
        return Err(VersionError("expected MAJOR.MINOR[.PATCH]"));
    }
    let (minor, mut end) = number(text, dot + 1)?;
    let mut patch = None;
    if bytes.get(end) == Some(&b'.') && bytes.get(end + 1).is_some_and(u8::is_ascii_digit) {
        let (value, stop) = number(text, end + 1)?;
        patch = Some(value);
        end = stop;
    }
    if patch.is_none() && !allow_partial {
        return Err(VersionError("partial version"));
    }
    let mut pre = Vec::new();
    let rest = &text[end..];
    if rest.starts_with('-') && bytes.get(end + 1).copied().is_some_and(is_ident) {
        let (ids, stop) = dotted(text, end + 1);
        for id in ids {
            if id.bytes().all(|c| c.is_ascii_digit()) {
                let (num, _) = number(id, 0)
                    .map_err(|_| VersionError("pre-release numbers must not have leading zeros"))?;
                pre.push(PreId::Num(num));
            } else {
                pre.push(PreId::Alpha(id.to_owned()));
            }
        }
        end = stop;
    } else if let Some(word) = PEP_WORDS.iter().find(|word| rest.starts_with(**word)) {
        let (num, stop) = opt_digits(text, end + word.len())?;
        pre.push(PreId::Alpha((*word).to_owned()));
        pre.extend(num.map(PreId::Num));
        end = stop;
    } else if let Some(after) = rest.strip_prefix(".dev")
        && after.bytes().next().is_none_or(|c| c.is_ascii_digit())
    {
        let (num, stop) = opt_digits(text, end + 4)?;
        pre.push(PreId::Alpha("dev".to_owned()));
        pre.extend(num.map(PreId::Num));
        end = stop;
    }
    let mut build = None;
    if bytes.get(end) == Some(&b'+') && bytes.get(end + 1).copied().is_some_and(is_ident) {
        let (_, stop) = dotted(text, end + 1);
        build = Some(text[end + 1..stop].to_owned());
        end = stop;
    }
    Ok((
        Version {
            raw: text[start..end].to_owned(),
            span: start..end,
            product,
            major,
            minor,
            patch,
            pre,
            build,
        },
        end - start,
    ))
}

/// Skip the rest of a word or dotted-number run starting at `i`.
fn skip_run(b: &[u8], mut i: usize) -> usize {
    while i < b.len()
        && (word_char(b[i]) || (b[i] == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit)))
    {
        i += 1;
    }
    i.max(1)
}

/// The word before `start`, skipping separators.
fn word_before(text: &str, start: usize) -> Option<String> {
    let before = text[..start].trim_end_matches([' ', '\t', ':', '=', '(', '"', '\'']);
    let rev: String = before
        .chars()
        .rev()
        .take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
        .collect();
    let word: String = rev.chars().rev().collect();
    let word = word.trim_matches('-');
    (!word.is_empty()).then(|| word.to_owned())
}

/// Every version literal in `text`, in order.
///
/// Skips IP addresses and other longer dotted runs, dates (`2026-12-15`), and numbers inside
/// identifiers (`abc1.2.3`, `1.2.3abc`). A bare `MAJOR.MINOR` is not a version in prose; it needs
/// a `v` or tag prefix (use [`parse`] for a lone partial).
#[must_use]
// frob:ticket 01M9XHXFYTRX0F035RFQ1PMBRT
pub fn scan(text: &str) -> Vec<Found> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let dashed_digit = i > 1 && b[i - 1] == b'-' && b[i - 2].is_ascii_digit();
        if !b[i].is_ascii_digit() || (i > 0 && b[i - 1] == b'.') || dashed_digit {
            i += 1;
            continue;
        }
        let mut start = i;
        let mut prefixed = false;
        if i > 1 && matches!(b[i - 1], b'v' | b'V') && b[i - 2] == b'-' {
            let mut t = i - 2;
            while t > 0 && (word_char(b[t - 1]) || b[t - 1] == b'-') {
                t -= 1;
            }
            if b.get(t).is_some_and(u8::is_ascii_alphabetic) {
                prefixed = true;
                start = t;
            }
        }
        if !prefixed && i > 0 && matches!(b[i - 1], b'v' | b'V') && !(i > 1 && word_char(b[i - 2]))
        {
            prefixed = true;
            start = i - 1;
        }
        if !prefixed && i > 0 && word_char(b[i - 1]) {
            i = skip_run(b, i);
            continue;
        }
        if let Ok((v, len)) = lex(text, start, prefixed) {
            let end = start + len;
            let next = b.get(end).copied();
            let longer = next == Some(b'.') && b.get(end + 1).is_some_and(u8::is_ascii_digit);
            let glued = next.is_some_and(word_char);
            if !(longer || glued) {
                let word = word_before(text, start);
                out.push(Found {
                    preceding_word: word.filter(|_| v.product.is_none()),
                    version: v,
                });
                i = end;
                continue;
            }
        }
        i = skip_run(b, i);
    }
    out
}

/// Why a requirement or version text could not be evaluated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReqError(pub String);

impl fmt::Display for ReqError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unresolved version range: {}", self.0)
    }
}

impl std::error::Error for ReqError {}

/// A Cargo-style version requirement (`>=1.2.3`, `^1.2`, `<0.5, >=0.3`) as plain data.
///
/// Matching is the `semver` crate's, including its pre-release rule (a pre-release version only
/// matches a comparator that names a pre-release of the same major.minor.patch).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Req(semver::VersionReq);

impl Req {
    /// Parse requirement text.
    ///
    /// # Errors
    /// [`ReqError`] when `text` is not a valid requirement.
    // frob:ticket 01M9YQ8XA6VWDQBMR89HTZBH1G
    pub fn parse(text: &str) -> Result<Self, ReqError> {
        semver::VersionReq::parse(text)
            .map(Self)
            .map_err(|e| ReqError(format!("{text}: {e}")))
    }

    /// Whether the strict `SemVer` version `version` satisfies this requirement.
    ///
    /// # Errors
    /// [`ReqError`] when `version` is not a valid version; never `Ok(false)` for it.
    // frob:ticket 01M9YQ8XA6VWDQBMR89HTZBH1G
    pub fn matches_text(&self, version: &str) -> Result<bool, ReqError> {
        let v = semver::Version::parse(version).map_err(|e| ReqError(format!("{version}: {e}")))?;
        Ok(self.0.matches(&v))
    }
}

impl fmt::Display for Req {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

#[cfg(test)]
mod tests;
