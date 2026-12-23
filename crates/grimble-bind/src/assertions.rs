//! What a test unit asserts and what kind of evidence it is (evidence-strength.md 4, slice 3).
//!
//! Everything here reads the test's own source text, line by line, in the four languages the TESTQ001
//! detector covers (Python, Rust, TypeScript/JavaScript, C#). It is a static, syntactic judgement:
//! where the text cannot decide (an assertion helper whose body is out of sight) the answer is
//! [`Asserts::Unknown`], never a pass.
//!
//! - [`Body`] is the unit's lines with file line numbers, plus loop and mutation queries.
//! - [`Kind`] is detected, never written: `test`, `property`, `static` (a proof harness); `differential`
//!   needs a checked runner `oracle` (slice 7) and is never detected here.
//! - [`Asserts`] and the assertion sites: distinct statements, or the shared helper that holds them.
//! - [`second_result_asserted`] is the strengthened two-call rule of step-properties.md 3.1.

// frob:ticket 01M9X0DNS8YE3DKM6SFW2G4ECA

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;

static FOR_RS: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*for\s+(\w+)\s+in\s+(\d+)\s*\.\.(=?)\s*(\d+)\s*\{"));
static FOR_C: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^\s*for\s*\(\s*(?:let|var|const|int)\s+(\w+)\s*=\s*(\d+)\s*;\s*\w+\s*(<=?)\s*(\d+)\s*;")
});

/// The kind of an evidence item, detected from the unit (evidence-strength.md 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// An example-based test unit.
    Test,
    /// A generative test (`proptest!`, `quickcheck`, `hypothesis`, `fast-check`) or a fuzz target.
    Property,
    /// A proof harness (`#[kani::proof]` and similar).
    Static,
    /// A case runner with a checked `oracle`; needs runners (slice 7), so never detected from a unit.
    Differential,
}

impl Kind {
    /// The spelling on the plan graph.
    pub fn word(self) -> &'static str {
        match self {
            Self::Test => "test",
            Self::Property => "property",
            Self::Static => "static",
            Self::Differential => "differential",
        }
    }
}

/// Whether a unit holds an assertion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asserts {
    /// At least one assertion statement, in the body or in a same-file helper that asserts.
    Yes,
    /// None, and no call that could hide one.
    No,
    /// None found, but a call to an assertion-like helper whose body is out of sight.
    Unknown,
}

impl Asserts {
    /// The spelling on the plan graph.
    pub fn word(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::No => "no",
            Self::Unknown => "unknown",
        }
    }
}

/// The source language of a unit, from its path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    /// `.py`
    Py,
    /// `.rs`
    Rust,
    /// `.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs`
    Js,
    /// `.cs`
    CSharp,
}

impl Lang {
    /// The language of `path`; `None` for any other extension.
    pub fn of(path: &str) -> Option<Self> {
        let file = path.rsplit(['/', '\\']).next()?;
        match file.rsplit_once('.')?.1 {
            "py" => Some(Self::Py),
            "rs" => Some(Self::Rust),
            "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => Some(Self::Js),
            "cs" => Some(Self::CSharp),
            _ => None,
        }
    }

    fn comment(self) -> &'static str {
        if self == Self::Py { "#" } else { "//" }
    }
}

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap_or_else(|e| panic!("assertions regex {p}: {e}"))
}

static ASSERT_PY: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^\s*assert\b|\bself\.assert\w*\s*\(|\bpytest\.raises\s*\(|\bassertRaises\w*\s*\(|\bpytest\.fail\s*\(",
    )
});
static ASSERT_RS: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(?:debug_|prop_)?assert\w*!|\bkani::assert\s*\("));
static ASSERT_JS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\bexpect\s*\(|\bassert(?:\.\w+)?\s*\(|\bt\.(?:is|not|deepEqual|true|false|truthy|falsy|throws|assert)\w*\s*\(|\.should\b|\bexpectTypeOf\b",
    )
});
static ASSERT_CS: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bAssert\.\w+|\.Should\(\)|\bAssert\w*\s*\("));
static HELPERISH: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:assert|check|verify|expect|ensure|validate|should|require)\w*$"));
static CALL: LazyLock<Regex> = LazyLock::new(|| re(r"([A-Za-z_][\w.]*)\s*\("));
static IDENT: LazyLock<Regex> = LazyLock::new(|| re(r"[A-Za-z_]\w*"));
static MATCHER: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:to[A-Z]\w*|be[A-Z]\w*|not|resolves|rejects|eq|ne|equal|equals|same|contain\w*|greater\w*|less\w*|len|unwrap|expect|clone|into|approx|round|abs|isinstance|sorted|sum|str|int|list|set|dict|tuple|float|bool|type|id|repr|Some|Ok|Err|None|vec|json|format|String|from|new|Should\w*|Be\w*|Equal\w*|Assert\w*|assert\w*|is_\w+|as_\w+|to_\w+|await|async|fn|if|while|for|match|return|lambda|function|it|test|describe)$",
    )
});

const KEYWORDS: &[&str] = &[
    "let", "mut", "const", "var", "val", "auto", "int", "string", "await", "async", "self", "this",
    "true", "false", "None", "null", "not", "and", "or", "in", "is",
];

/// One line of a unit's body, with its one-based file line.
#[derive(Clone, Debug)]
pub struct Line {
    /// One-based line in the file.
    pub no: u32,
    /// The text, without the newline.
    pub text: String,
}

/// An assertion statement: where it starts and ends and its text.
#[derive(Clone, Debug)]
pub struct Stmt {
    /// First line.
    pub start: u32,
    /// Last line.
    pub end: u32,
    /// The statement text, lines joined by a space.
    pub text: String,
    /// The same-file helper (symref) that asserts, when this is a call to one; `None` for a direct assertion.
    pub helper: Option<String>,
    /// True for a call to an assertion-like helper whose body is out of sight.
    pub opaque: bool,
}

/// A skip or `xfail` marker on a test: the source of a derived `sorry` (evidence-foundations.md 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkipMark {
    /// `skipped`, `xfail` or `skipped(conditional)`.
    pub source: &'static str,
    /// The marker's reason text; the marker's name when it gives none.
    pub reason: String,
}

static MARK_XFAIL: LazyLock<Regex> = LazyLock::new(|| re(r"xfail|\bit\.failing|\.fixme\b"));
static MARK_COND: LazyLock<Regex> =
    LazyLock::new(|| re(r"skipif|skipIf|skipUnless|importorskip|cfg_attr\s*\([^)]*ignore"));
static MARK_SKIP: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"#\[ignore\b|pytest\.mark\.skip\b|unittest\.skip\b|\b(?:it|test|describe)\.skip\b|\bxit\s*\(|\bxdescribe\s*\(|\btest\.todo\b|\[Ignore\b|Skip\s*=",
    )
});
static MARK_REASON: LazyLock<Regex> = LazyLock::new(|| re(r#"["']([^"']*)["']"#));
static MARK_NAMED_REASON: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?:reason|Skip)\s*=\s*["']([^"']*)["']"#));

/// The skip or `xfail` marker in `text` (decorator lines or a unit's first line), if any.
///
/// The one detector of source-level markers. An expected failure wins over a skip; a conditional
/// skip is named apart because it is a derived sorry only until a run redeems it
/// (evidence-foundations.md 7).
// frob:ticket 01M9X5TB8M96VC9EYCBTZFNR69
pub fn skip_mark_of(text: &str) -> Option<SkipMark> {
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("//") || (t.starts_with('#') && !t.starts_with("#[")) {
            continue;
        }
        let (source, name) = if MARK_XFAIL.is_match(t) {
            ("xfail", "xfail")
        } else if MARK_COND.is_match(t) {
            ("skipped(conditional)", "skipif")
        } else if MARK_SKIP.is_match(t) {
            ("skipped", "skip")
        } else {
            continue;
        };
        // a named `reason=`/`Skip=` text wins over the first quoted string of the line
        let reason = MARK_NAMED_REASON
            .captures(t)
            .or_else(|| MARK_REASON.captures(t))
            .map(|c| c[1].to_owned())
            .filter(|r| !r.is_empty())
            .unwrap_or_else(|| name.to_owned());
        return Some(SkipMark { source, reason });
    }
    None
}

/// The lines of one test unit, and what the lines say.
#[derive(Clone, Debug)]
pub struct Body {
    /// The language.
    pub lang: Lang,
    /// The unit's lines, in order.
    pub lines: Vec<Line>,
    /// Decorator and attribute lines above the unit, and the macro or call wrapping it (`proptest!`).
    pub head: String,
}

impl Body {
    /// The body of the unit spanning bytes `start..end` of `src`, in a file at `path`.
    pub fn of(path: &str, src: &str, start: usize, end: usize) -> Option<Self> {
        let lang = Lang::of(path)?;
        let (start, end) = (start.min(src.len()), end.min(src.len()));
        if start >= end || !src.is_char_boundary(start) || !src.is_char_boundary(end) {
            return None;
        }
        let first = 1 + src[..start].bytes().filter(|b| *b == b'\n').count();
        let line_start = src[..start].rfind('\n').map_or(0, |i| i + 1);
        let lines: Vec<Line> = src[line_start..end]
            .lines()
            .enumerate()
            .map(|(i, t)| Line {
                no: u32::try_from(first + i).unwrap_or(u32::MAX),
                text: t.to_owned(),
            })
            .collect();
        let mut head: Vec<&str> = Vec::new();
        for l in src[..line_start].lines().rev().take(6) {
            let t = l.trim_start();
            if t.starts_with('@') || t.starts_with("#[") || t.starts_with("#![") {
                head.push(l);
            } else {
                break;
            }
        }
        let mut head: String = head.join("\n");
        if let Some(m) = enclosing_macro(src, start, "proptest!") {
            head.push('\n');
            head.push_str(m);
        }
        Some(Self { lang, lines, head })
    }

    fn code(&self, l: &Line) -> String {
        let t = l.text.trim_start();
        if t.starts_with(self.lang.comment()) {
            String::new()
        } else {
            l.text.clone()
        }
    }

    /// The whole unit text with the decorators above it.
    fn all_text(&self) -> String {
        let mut s = self.head.clone();
        for l in &self.lines {
            s.push('\n');
            s.push_str(&self.code(l));
        }
        s
    }

    /// The skip or `xfail` marker on this unit, if any (evidence-foundations.md 7).
    ///
    /// Reads the decorator and attribute lines above the unit plus, for a JS or C# unit, its first
    /// line (`it.skip(...)`, `[Fact(Skip = "...")]`), through [`skip_mark_of`].
    // frob:ticket 01M9X5TB8M96VC9EYCBTZFNR69
    pub fn skip_mark(&self) -> Option<SkipMark> {
        let mut text = self.head.clone();
        if matches!(self.lang, Lang::Js | Lang::CSharp)
            && let Some(l) = self.lines.first()
        {
            text.push('\n');
            text.push_str(&l.text);
        }
        // a unit whose span starts at its decorator carries the marker in its own leading lines
        for l in self.lines.iter().take_while(|l| {
            let t = l.text.trim_start();
            t.starts_with('@') || t.starts_with("#[")
        }) {
            text.push('\n');
            text.push_str(&l.text);
        }
        skip_mark_of(&text)
    }

    /// The kind of evidence this unit is.
    // frob:ticket 01M9ZZQXEV20H6T10AA9TEHWKR
    pub fn kind(&self) -> Kind {
        static STATIC: LazyLock<Regex> = LazyLock::new(|| {
            re(r"kani::proof|#\[kani\b|prusti_contracts|\bverus!|creusot_contracts")
        });
        static PROPERTY: LazyLock<Regex> = LazyLock::new(|| {
            re(
                r"@given\s*\(|\bhypothesis\b|\bproptest!|proptest::|#\[quickcheck\]|\bquickcheck!|\bfc\.(?:async)?(?:Property|property)\s*\(|\bfc\.assert\s*\(|\bjsc\.|fuzz_target!|\batheris\b|\bprop_assert\w*!",
            )
        });
        let text = self.all_text();
        if STATIC.is_match(&text) {
            Kind::Static
        } else if PROPERTY.is_match(&text) {
            Kind::Property
        } else {
            Kind::Test
        }
    }

    /// The assertion statements written in the body itself.
    pub fn direct_assertions(&self) -> Vec<Stmt> {
        let rx = match self.lang {
            Lang::Py => &*ASSERT_PY,
            Lang::Rust => &*ASSERT_RS,
            Lang::Js => &*ASSERT_JS,
            Lang::CSharp => &*ASSERT_CS,
        };
        let mut out = Vec::new();
        // a Rust test that must panic asserts by failing
        if self.lang == Lang::Rust && self.head.contains("should_panic") {
            let at = self.lines.first().map_or(0, |l| l.no);
            out.push(Stmt {
                start: at,
                end: at,
                text: "#[should_panic]".to_owned(),
                helper: None,
                opaque: false,
            });
        }
        let mut i = 0;
        while i < self.lines.len() {
            let mut code = self.code(&self.lines[i]);
            // the unit's own signature (`fn assert_x()`, `def test_assert`) is not a statement, but a
            // one-line unit (`fn t() { assert_eq!(a, b); }`) holds its body after the signature
            if i == 0 && (code.contains("def ") || code.contains("fn ")) {
                code = self.after_signature(&code);
                if code.trim().is_empty() {
                    i += 1;
                    continue;
                }
            }
            if rx.is_match(&code) {
                let (mut text, mut end) = (code.trim().to_owned(), i);
                while balance(&text) > 0 && end + 1 < self.lines.len() && end - i < 12 {
                    end += 1;
                    text.push(' ');
                    text.push_str(self.code(&self.lines[end]).trim());
                }
                out.push(Stmt {
                    start: self.lines[i].no,
                    end: self.lines[end].no,
                    text,
                    helper: None,
                    opaque: false,
                });
                i = end + 1;
            } else {
                i += 1;
            }
        }
        out
    }

    /// The text of a unit's first line after its signature: the part after the opening `{` (or the `:` that
    /// ends a Python `def`); empty when the signature is all the line holds.
    // frob:ticket 01MA4ZBEFHG1ZM6MNFZQBTQ4QY
    fn after_signature(&self, code: &str) -> String {
        let rest = if self.lang == Lang::Py {
            static DEF_END: LazyLock<Regex> = LazyLock::new(|| re(r"\)\s*(?:->[^:]*)?:(.*)$"));
            DEF_END.captures(code).map(|c| c[1].to_owned())
        } else {
            code.split_once('{').map(|(_, r)| r.to_owned())
        };
        rest.unwrap_or_default()
    }

    /// The statement starting on `line`, joined across its continuation lines.
    pub fn statement_at(&self, line: u32) -> Option<(u32, String)> {
        let i = self.lines.iter().position(|l| l.no == line)?;
        let (mut text, mut end) = (self.code(&self.lines[i]).trim().to_owned(), i);
        while balance(&text) > 0 && end + 1 < self.lines.len() && end - i < 12 {
            end += 1;
            text.push(' ');
            text.push_str(self.code(&self.lines[end]).trim());
        }
        Some((self.lines[end].no, text))
    }

    /// True when a line between `from` and `to` (exclusive) reassigns or mutates the plain name `name`.
    pub fn modified_between(&self, name: &str, from: u32, to: u32) -> bool {
        let rx = re(&format!(
            r"\b{}\s*(?:=[^=>]|[-+*/%|&^]=|\.\w+\s*=[^=]|\[[^\]]*\]\s*=[^=]|\.(?:push|push_back|append|pop|extend|update|clear|insert|remove|add|sort|reverse|set|delete)\s*\()",
            regex::escape(name)
        ));
        self.lines
            .iter()
            .filter(|l| l.no > from && l.no < to)
            .any(|l| rx.is_match(&self.code(l)))
    }

    /// How many times the loop around `line` runs, and its variable, when that is a literal bound of 2 or more.
    pub fn loop_of(&self, line: u32) -> Option<(u32, String)> {
        let idx = self.lines.iter().position(|l| l.no == line)?;
        if self.lang == Lang::Py {
            static FOR: LazyLock<Regex> = LazyLock::new(|| {
                re(r"^\s*for\s+(\w+)\s+in\s+range\(\s*(?:(\d+)\s*,\s*)?(\d+)\s*\)\s*:")
            });
            let indent = |t: &str| t.len() - t.trim_start().len();
            let mut limit = indent(&self.lines[idx].text);
            for j in (1..idx).rev() {
                let t = &self.lines[j].text;
                if t.trim().is_empty() || indent(t) >= limit {
                    continue;
                }
                limit = indent(t);
                if let Some(c) = FOR.captures(t) {
                    let lo: u32 = c.get(2).map_or(0, |m| m.as_str().parse().unwrap_or(0));
                    let hi: u32 = c[3].parse().unwrap_or(0);
                    if hi.saturating_sub(lo) >= 2 {
                        return Some((hi - lo, c[1].to_owned()));
                    }
                }
            }
            return None;
        }
        let mut need = 0usize;
        for j in (1..idx).rev() {
            let t = self.code(&self.lines[j]);
            let (opens, closes) = (count(&t, '{'), count(&t, '}'));
            need += closes;
            if opens == 0 {
                continue;
            }
            if need >= opens {
                need -= opens;
                continue;
            }
            need = 0;
            let found = FOR_RS
                .captures(&t)
                .and_then(|c| {
                    let (lo, hi): (u32, u32) = (c[2].parse().ok()?, c[4].parse().ok()?);
                    Some((
                        hi.saturating_sub(lo) + u32::from(&c[3] == "="),
                        c[1].to_owned(),
                    ))
                })
                .or_else(|| {
                    let c = FOR_C.captures(&t)?;
                    let (lo, hi): (u32, u32) = (c[2].parse().ok()?, c[4].parse().ok()?);
                    Some((
                        hi.saturating_sub(lo) + u32::from(&c[3] == "<="),
                        c[1].to_owned(),
                    ))
                });
            if let Some((n, v)) = found
                && n >= 2
            {
                return Some((n, v));
            }
        }
        None
    }

    /// The names a statement assigns, and its right-hand side; `None` when it is not an assignment.
    pub fn assignment(text: &str) -> Option<(Vec<String>, String)> {
        let b = text.as_bytes();
        let mut depth = 0i32;
        for (i, &c) in b.iter().enumerate() {
            match c {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b'=' if depth == 0 => {
                    let prev = i.checked_sub(1).map(|p| b[p]);
                    let next = b.get(i + 1).copied();
                    if matches!(
                        prev,
                        Some(
                            b'!' | b'<'
                                | b'>'
                                | b'='
                                | b'+'
                                | b'-'
                                | b'*'
                                | b'/'
                                | b'%'
                                | b'&'
                                | b'|'
                                | b'^'
                        )
                    ) || matches!(next, Some(b'=' | b'>'))
                    {
                        if next == Some(b'=') {
                            return None;
                        }
                        continue;
                    }
                    let lhs = text[..i].trim();
                    let lhs = lhs.split(':').next().unwrap_or(lhs).trim();
                    if lhs.is_empty() || lhs.contains('.') || lhs.starts_with("assert") {
                        return None;
                    }
                    let names: Vec<String> = IDENT
                        .find_iter(lhs)
                        .map(|m| m.as_str().to_owned())
                        .filter(|n| !KEYWORDS.contains(&n.as_str()))
                        .collect();
                    return (!names.is_empty()).then(|| (names, text[i + 1..].trim().to_owned()));
                }
                _ => {}
            }
        }
        None
    }
}

/// Open parentheses minus close parentheses of `text`, ignoring quoted text.
fn balance(text: &str) -> i32 {
    let (mut d, mut q) = (0i32, None::<char>);
    for c in text.chars() {
        if let Some(open) = q {
            if c == open {
                q = None;
            }
            continue;
        }
        match c {
            '"' | '\'' | '`' => q = Some(c),
            '(' | '[' | '{' => d += 1,
            ')' | ']' | '}' => d -= 1,
            _ => {}
        }
    }
    d
}

fn count(text: &str, ch: char) -> usize {
    text.chars().filter(|c| *c == ch).count()
}

/// The text of the macro block `name` (`proptest!`) that wraps byte `at`, if any.
fn enclosing_macro<'s>(src: &'s str, at: usize, name: &str) -> Option<&'s str> {
    let mut from = 0;
    while let Some(i) = src[from..].find(name) {
        let m = from + i;
        if m >= at {
            return None;
        }
        let open = m + src[m..].find(['{', '(']).unwrap_or(0);
        if open > m {
            let mut depth = 0i32;
            for (k, c) in src[open..].char_indices() {
                match c {
                    '{' | '(' => depth += 1,
                    '}' | ')' => {
                        depth -= 1;
                        if depth == 0 {
                            if open + k >= at {
                                return Some(&src[m..m + name.len()]);
                            }
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
        from = m + name.len();
    }
    None
}

/// The generated input names and whether every strategy is constant, for a property unit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Generated {
    /// Names the strategy generates (test parameters, `name in strategy`, property closure parameters).
    pub names: Vec<String>,
    /// True when strategies were found and every one is a constant (`just(x)`, `sampled_from` of one element).
    pub constant: bool,
}

impl Body {
    /// What a property unit generates; empty for other kinds.
    pub fn generated(&self) -> Generated {
        static PARAMS: LazyLock<Regex> = LazyLock::new(|| re(r"(?:def|fn)\s+\w+\s*\(([^)]*)\)"));
        static IN: LazyLock<Regex> = LazyLock::new(|| re(r"(\w+)\s+in\s+([^,\n{]+)"));
        static CONST: LazyLock<Regex> = LazyLock::new(|| {
            re(
                r"^(?:[\w:]+\.)?(?:just|Just|constant|constantFrom)\s*\(.*\)$|sampled_from\s*\(\s*\[\s*[^,\]]+\s*\]\s*\)$|^Just\b",
            )
        });
        let text = self.all_text();
        let mut names: Vec<String> = Vec::new();
        let mut strategies: Vec<String> = Vec::new();
        if let Some(c) = PARAMS.captures(&text) {
            for p in c[1].split(',') {
                let n = p.split([':', '=']).next().unwrap_or("").trim();
                if !n.is_empty() && n != "self" && !n.starts_with('&') {
                    names.push(n.to_owned());
                }
            }
        }
        if let Some(i) = text.find("@given(") {
            let args = group_after(&text, i + "@given".len());
            for a in split_top(&args) {
                strategies.push(a.split_once('=').map_or(a.clone(), |(_, v)| v.to_owned()));
            }
        }
        if self.lang == Lang::Rust {
            for c in IN.captures_iter(&text) {
                if !KEYWORDS.contains(&&c[1]) && &c[1] != "for" {
                    names.push(c[1].to_owned());
                    strategies.push(c[2].trim().trim_end_matches([')', '|']).trim().to_owned());
                }
            }
        }
        for key in ["fc.property(", "fc.asyncProperty(", "jsc.forall("] {
            if let Some(i) = text.find(key) {
                let args = split_top(&group_after(&text, i + key.len() - 1));
                if let Some((f, arbs)) = args.split_last() {
                    strategies.extend(arbs.iter().cloned());
                    if let Some(p) = f.find('(') {
                        let inner = group_after(f, p);
                        names.extend(
                            inner
                                .split(',')
                                .map(|n| n.split([':', '=']).next().unwrap_or("").trim().to_owned())
                                .filter(|n| !n.is_empty()),
                        );
                    }
                }
            }
        }
        names.sort();
        names.dedup();
        let constant =
            !strategies.is_empty() && strategies.iter().all(|s| CONST.is_match(s.trim()));
        Generated { names, constant }
    }
}

impl Body {
    /// True when the generated name `name` is an argument of a call in the body (evidence-strength.md 4, rule 4).
    ///
    /// The unit's own parameter list, the property harness (`fc.property`, `given`, `forall`) and assertion
    /// callees are not such calls: a generated value only asserted on, or only declared, reaches nothing.
    // frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
    pub fn feeds_a_call(&self, name: &str) -> bool {
        static SIG: LazyLock<Regex> = LazyLock::new(|| re(r"(?:def|fn)\s+\w+\s*\("));
        let mut text: String = self
            .lines
            .iter()
            .map(|l| self.code(l))
            .collect::<Vec<_>>()
            .join("\n");
        if let Some(m) = SIG.find(&text) {
            let params = group_after(&text, m.end() - 1);
            let at = m.end();
            text.replace_range(at..at + params.len(), &" ".repeat(params.len()));
        }
        CALL.captures_iter(&text).any(|c| {
            let (whole, callee) = (c.get(0).map_or(0, |m| m.start()), &c[1]);
            !harness_or_assertion(callee) && mentions(&group_after(&text, whole), name)
        })
    }
}

/// True for a property-harness or assertion callee, which never counts as the call a generated value reaches.
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
fn harness_or_assertion(callee: &str) -> bool {
    let last = callee.rsplit('.').next().unwrap_or(callee);
    matches!(
        last,
        "property" | "asyncProperty" | "forall" | "given" | "def" | "fn"
    ) || helper_like(last)
}

/// The text inside the balanced parentheses that open at or after byte `from`.
fn group_after(text: &str, from: usize) -> String {
    let Some(open) = text[from.min(text.len())..].find('(').map(|i| i + from) else {
        return String::new();
    };
    let mut depth = 0i32;
    for (k, c) in text[open..].char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return text[open + 1..open + k].to_owned();
                }
            }
            _ => {}
        }
    }
    String::new()
}

/// `text` split at the commas outside brackets and quotes, trimmed.
fn split_top(text: &str) -> Vec<String> {
    let (mut depth, mut q) = (0i32, None::<char>);
    let (mut out, mut cur) = (Vec::new(), String::new());
    for c in text.chars() {
        if let Some(open) = q {
            cur.push(c);
            if c == open {
                q = None;
            }
            continue;
        }
        match c {
            '"' | '\'' | '`' => {
                q = Some(c);
                cur.push(c);
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => {
                out.push(cur.trim().to_owned());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_owned());
    }
    out
}

/// True when `text` mentions `name` as a whole word.
pub fn mentions(text: &str, name: &str) -> bool {
    IDENT.find_iter(text).any(|m| m.as_str() == name)
}

/// Whether `stmt` (an assertion starting at or after the second call) reads something derived from it.
///
/// Derived: the statement calls the target, or names a variable bound from the second call's result
/// (directly or through later assignments), or reads state after it (a variable bound from a call that
/// is not the target, or such a call inline).
fn derived_from_second(
    stmt: &Stmt,
    want: &str,
    first_names: &BTreeSet<String>,
    derived: &BTreeSet<String>,
    reads: &BTreeSet<String>,
) -> bool {
    if stmt.helper.is_some() || stmt.opaque {
        return derived.iter().chain(reads).any(|n| mentions(&stmt.text, n))
            || calls(&stmt.text, want);
    }
    if calls(&stmt.text, want)
        || derived.iter().chain(reads).any(|n| mentions(&stmt.text, n))
        || stmt.text.contains("should_panic")
        || stmt.text.contains("raises")
    {
        return true;
    }
    CALL.captures_iter(&stmt.text).any(|c| {
        let full = &c[1];
        let last = full.rsplit('.').next().unwrap_or(full);
        if MATCHER.is_match(last) || HELPERISH.is_match(last) || last == want {
            return false;
        }
        // a call that mentions only first-call names reads nothing new
        let at = c.get(0).map_or(0, |m| m.start());
        let args = group_after(&stmt.text, at);
        let names: Vec<&str> = IDENT.find_iter(&args).map(|m| m.as_str()).collect();
        let only_first = !names.is_empty() && names.iter().any(|n| first_names.contains(*n));
        !only_first
    })
}

/// True when `text` calls a function named `want`.
fn calls(text: &str, want: &str) -> bool {
    re(&format!(r"\b{}\s*\(", regex::escape(want))).is_match(text)
}

/// The verdict of the second-result assertion check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SecondResult {
    /// An assertion reads the second call's result, or state read after it.
    Yes,
    /// Decided no, with the reason word of step-properties.md 3.5.
    No(&'static str),
    /// An assertion helper out of sight could be it.
    Unknown,
}

/// Is some assertion of `stmts` derived from the call to `want` on lines `second` (start, end), or from a later state read?
///
/// `stmts` are the direct assertions plus the calls to assertion helpers. The first call (every call
/// bound before `second`) never counts, nor does an assertion that ends before `second` starts.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
pub fn second_result_asserted(
    body: &Body,
    stmts: &[Stmt],
    want: &str,
    second: (u32, u32),
) -> SecondResult {
    if stmts.is_empty() {
        return SecondResult::No("no-assertion");
    }
    let names = bound_names(body, want, second);
    let after: Vec<&Stmt> = stmts.iter().filter(|s| s.end >= second.0).collect();
    if after.is_empty() {
        return SecondResult::No("assertion-before-second-call");
    }
    judge_after(&after, want, &names)
}

/// The names `body` binds around the two calls to `want`.
struct BoundNames {
    /// Bound from the first call (every call before `second`), directly or through another first name.
    first: BTreeSet<String>,
    /// Bound from the second call, or from a name already derived from it.
    derived: BTreeSet<String>,
    /// Bound after the second call from a read of other state.
    reads: BTreeSet<String>,
}

/// Sort every binding of `body` into first, derived and state-read names for the call to `want`
/// on lines `second`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn bound_names(body: &Body, want: &str, second: (u32, u32)) -> BoundNames {
    let mut first_names: BTreeSet<String> = BTreeSet::new();
    let mut derived: BTreeSet<String> = BTreeSet::new();
    let mut reads: BTreeSet<String> = BTreeSet::new();
    for l in &body.lines {
        let Some((_, text)) = body.statement_at(l.no) else {
            continue;
        };
        let Some((names, rhs)) = Body::assignment(&text) else {
            continue;
        };
        let target_call = calls(&rhs, want);
        let mentions_derived = derived.iter().any(|n| mentions(&rhs, n));
        if l.no < second.0 {
            if target_call || first_names.iter().any(|n| mentions(&rhs, n)) {
                first_names.extend(names);
            }
        } else if (target_call && l.no <= second.1) || mentions_derived {
            derived.extend(names);
        } else if l.no > second.1 && state_read(&rhs, want, &first_names) {
            reads.extend(names);
        }
    }
    BoundNames {
        first: first_names,
        derived,
        reads,
    }
}

/// The verdict over the assertions `after` that end at or past the second call.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn judge_after(after: &[&Stmt], want: &str, names: &BoundNames) -> SecondResult {
    if after
        .iter()
        .any(|s| derived_from_second(s, want, &names.first, &names.derived, &names.reads))
    {
        return SecondResult::Yes;
    }
    if after.iter().any(|s| s.opaque) {
        return SecondResult::Unknown;
    }
    if after
        .iter()
        .any(|s| names.first.iter().any(|n| mentions(&s.text, n)))
    {
        SecondResult::No("assertion-before-second-call")
    } else {
        SecondResult::No("assertion-not-from-second-result")
    }
}

/// True when `rhs` calls something that is neither the target, a matcher nor a conversion: a read of other state.
fn state_read(rhs: &str, want: &str, first_names: &BTreeSet<String>) -> bool {
    CALL.captures_iter(rhs).any(|c| {
        let full = &c[1];
        let last = full.rsplit('.').next().unwrap_or(full);
        if MATCHER.is_match(last) || last == want {
            return false;
        }
        let at = c.get(0).map_or(0, |m| m.start());
        let args = group_after(rhs, at);
        let only_first = IDENT
            .find_iter(&args)
            .any(|m| first_names.contains(m.as_str()));
        !only_first
    })
}

/// True when the helper-like name `name` suggests an assertion helper.
pub fn helper_like(name: &str) -> bool {
    HELPERISH.is_match(name)
}

/// What a patch or mock names (reach-rules.md 3, cheat 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatchTarget {
    /// A Python string literal of a dotted name: `patch("a.b.f")`, `monkeypatch.setattr("a.b.f", ...)`.
    Dotted(String),
    /// An attribute of a named object: `patch.object(mod, "f")`, `monkeypatch.setattr(mod, "f", ...)`, a mocked
    /// `spyOn(mod, "f")`. `obj` is the object as written.
    Attr {
        /// The object expression as written.
        obj: String,
        /// The attribute name.
        attr: String,
    },
    /// A TypeScript or JavaScript module mock, `jest.mock("./m")` / `vi.mock("./m")`; `spec` is `None` when the
    /// module is not a string literal.
    Module {
        /// The module specifier as written.
        spec: Option<String>,
        /// True when the unit or file spreads the real module (`requireActual`), so only part is replaced.
        partial: bool,
    },
    /// A mockall expectation `.expect_NAME(` on a mock; which trait it stands for is not read.
    Expect(String),
    /// A patch whose target is computed or not a literal; the text says why.
    Opaque(String),
}

/// One patch or mock site of a test unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patch {
    /// The file line, or `None` for a decorator above the unit.
    pub line: Option<u32>,
    /// What it patches.
    pub target: PatchTarget,
}

static PY_PATCH: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?:\bpatch\.object|\bpatch\.multiple|\bpatch|\bmonkeypatch\.(?:setattr|delattr))\s*\(")
});
static JS_MOCK: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(?:jest|vi)\.(?:mock|doMock)\s*\(|\b(?:jest|vi)\.spyOn\s*\("));
static JS_MOCKED: LazyLock<Regex> = LazyLock::new(|| {
    re(r"\.mock(?:Implementation|ReturnValue|ResolvedValue|RejectedValue)(?:Once)?\s*\(")
});
static RS_EXPECT: LazyLock<Regex> = LazyLock::new(|| re(r"\.expect_(\w+)\s*\("));

/// The top-level arguments of the call whose `(` ends just before `at` in `text`, up to the closing paren or the
/// end of the line.
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn call_args(text: &str, at: usize) -> Vec<String> {
    let (mut args, mut cur, mut depth) = (Vec::new(), String::new(), 0_i32);
    let mut quote: Option<char> = None;
    for c in text[at..].chars() {
        if let Some(q) = quote {
            cur.push(c);
            if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' | '`' => {
                quote = Some(c);
                cur.push(c);
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' | '}' if depth == 0 => break,
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => args.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        args.push(cur);
    }
    args.iter().map(|a| a.trim().to_owned()).collect()
}

/// The text of a plain (unprefixed, uninterpolated) string literal `a`, or `None`.
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn plain_literal(a: &str) -> Option<&str> {
    let q = a.chars().next().filter(|c| matches!(c, '"' | '\'' | '`'))?;
    let inner = a.strip_prefix(q)?.strip_suffix(q)?;
    (!inner.contains(q) && !inner.contains("${") && !inner.contains('\\')).then_some(inner)
}

/// A dotted name `a.b.c` of identifiers.
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn is_dotted(s: &str) -> bool {
    !s.is_empty()
        && s.split('.').all(|p| {
            p.chars()
                .next()
                .is_some_and(|c| c.is_alphabetic() || c == '_')
                && p.chars().all(|c| c.is_alphanumeric() || c == '_')
        })
}

/// The object-and-attribute form `(obj, "attr")`, or an opaque patch naming `what`.
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn attr_form(args: &[String], what: &str) -> PatchTarget {
    match (args.first(), args.get(1).and_then(|a| plain_literal(a))) {
        (Some(o), Some(attr)) if is_dotted(o) && is_dotted(attr) && !attr.contains('.') => {
            PatchTarget::Attr {
                obj: o.clone(),
                attr: attr.to_owned(),
            }
        }
        _ => PatchTarget::Opaque(format!("the target of `{what}` is computed")),
    }
}

impl Body {
    /// The patch and mock sites of this unit, decorators first (reach-rules.md 3, cheat 4).
    ///
    /// Python: `patch("a.b.f")`, `patch.object(mod, "f")`, `mocker.patch`, `monkeypatch.setattr` and
    /// `patch.multiple`, in a decorator, a statement or a `with` header (a `with` block taints the whole unit, the
    /// walk being per test). TypeScript and JavaScript: `jest.mock`/`vi.mock` and a `spyOn` that the unit also gives
    /// a `mockImplementation`/`mockReturnValue`; a bare `spyOn` passes through and is not a mock. Rust: a mockall
    /// `.expect_NAME(` call. A target that is not a literal is [`PatchTarget::Opaque`], never skipped.
    // frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
    pub fn patches(&self) -> Vec<Patch> {
        let mut out: Vec<Patch> = Vec::new();
        let mut sites: Vec<(Option<u32>, String)> =
            self.head.lines().map(|t| (None, t.to_owned())).collect();
        sites.extend(self.lines.iter().map(|l| (Some(l.no), self.code(l))));
        let mocked = self.lang == Lang::Js && JS_MOCKED.is_match(&self.all_text());
        let partial =
            self.all_text().contains("requireActual") || self.all_text().contains("importActual");
        for (line, text) in sites {
            let found: Vec<PatchTarget> = match self.lang {
                Lang::Py => py_patches(&text),
                Lang::Js => js_patches(&text, mocked, partial),
                Lang::Rust => RS_EXPECT
                    .captures_iter(&text)
                    .map(|c| PatchTarget::Expect(c[1].to_owned()))
                    .collect(),
                Lang::CSharp => Vec::new(),
            };
            out.extend(found.into_iter().map(|target| Patch { line, target }));
        }
        out
    }
}

/// The Python patch sites on one line.
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn py_patches(text: &str) -> Vec<PatchTarget> {
    PY_PATCH
        .find_iter(text)
        .map(|m| {
            let args = call_args(text, m.end());
            let what = m.as_str().trim_end_matches('(').trim();
            if what.ends_with("multiple") {
                return PatchTarget::Opaque(
                    "the targets of `patch.multiple` are not read".to_owned(),
                );
            }
            if what.ends_with("object") {
                return attr_form(&args, what);
            }
            let first = args.first().map(String::as_str).unwrap_or_default();
            match plain_literal(first) {
                Some(d) if is_dotted(d) => PatchTarget::Dotted(d.to_owned()),
                Some(_) => PatchTarget::Opaque(format!("`{what}` names no dotted target")),
                None if what.starts_with("monkeypatch") => attr_form(&args, what),
                None => PatchTarget::Opaque(format!("the target of `{what}` is computed")),
            }
        })
        .collect()
}

/// The TypeScript and JavaScript mock sites on one line; a `spyOn` counts only when `mocked`.
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn js_patches(text: &str, mocked: bool, partial: bool) -> Vec<PatchTarget> {
    JS_MOCK
        .find_iter(text)
        .filter_map(|m| {
            let args = call_args(text, m.end());
            if m.as_str().contains("spyOn") {
                return mocked.then(|| attr_form(&args, "spyOn"));
            }
            let spec = args
                .first()
                .and_then(|a| plain_literal(a))
                .map(str::to_owned);
            Some(PatchTarget::Module { spec, partial })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(lang_path: &str, text: &str) -> Body {
        Body::of(lang_path, text, 0, text.len()).expect("body")
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::skip_mark_of
    #[test]
    fn skip_markers_are_read_with_their_reason_across_languages() {
        let m = |t: &str| skip_mark_of(t).map(|m| (m.source, m.reason));
        let x = |s: &'static str, r: &str| Some((s, r.to_owned()));
        assert_eq!(
            m("@pytest.mark.xfail(reason=\"flaky on CI\")"),
            x("xfail", "flaky on CI")
        );
        assert_eq!(
            m("@pytest.mark.skip(\"needs fixture\")"),
            x("skipped", "needs fixture")
        );
        assert_eq!(m("@pytest.mark.skip"), x("skipped", "skip"));
        assert_eq!(m("#[ignore = \"slow\"]"), x("skipped", "slow"));
        assert_eq!(m("#[ignore]"), x("skipped", "skip"));
        assert_eq!(
            m("@pytest.mark.skipif(sys.platform == 'win32', reason=\"posix\")"),
            x("skipped(conditional)", "posix")
        );
        assert_eq!(m("it.skip('later', () => {"), x("skipped", "later"));
        assert_eq!(m("# pytest.mark.skip in a comment"), None);
        assert_eq!(m("@given(st.text())"), None);
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.skip_mark
    #[test]
    fn a_unit_reports_the_marker_above_it() {
        let marked = "@pytest.mark.xfail(reason=\"r\")\ndef test_a():\n    assert 1\n";
        let at = marked.find("def ").unwrap();
        let b = Body::of("t.py", marked, at, marked.len()).expect("body");
        assert_eq!(b.skip_mark().map(|m| m.source), Some("xfail"));
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.skip_mark
    #[test]
    fn a_unit_with_no_marker_reports_none() {
        let plain = "def test_a():\n    assert 1\n";
        let b = Body::of("t.py", plain, 0, plain.len()).expect("body");
        assert_eq!(b.skip_mark(), None);
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.kind
    #[test]
    fn a_hypothesis_given_is_a_property() {
        let py = "@given(st.text())\ndef test_p(x):\n    assert f(x)\n";
        assert_eq!(body("t.py", py).kind(), Kind::Property);
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.kind
    #[test]
    fn a_fast_check_property_is_a_property() {
        let fc = "it('p', () => { fc.assert(fc.property(fc.string(), (s) => { expect(f(s)).toBe(1); })); });\n";
        assert_eq!(body("t.test.ts", fc).kind(), Kind::Property);
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.kind
    #[test]
    fn a_kani_proof_is_static() {
        let kani = "#[kani::proof]\nfn check() { assert!(f(1) == 1); }\n";
        assert_eq!(body("t.rs", kani).kind(), Kind::Static);
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.kind
    #[test]
    fn a_proptest_block_is_a_property() {
        let pt = "proptest! {\n    fn p(x in 0..9) { prop_assert!(f(x)); }\n}\n";
        let start = pt.find("fn p").expect("fn");
        let b = Body::of("t.rs", pt, start, pt.len() - 2).expect("body");
        assert_eq!(b.kind(), Kind::Property);
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.kind
    #[test]
    fn a_plain_assertion_is_a_test() {
        assert_eq!(
            body("t.py", "def test_a():\n    assert 1\n").kind(),
            Kind::Test
        );
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.direct_assertions
    #[test]
    fn assertions_are_found_per_language_across_lines() {
        let rs = "fn t() {\n    let a = 1;\n    assert_eq!(\n        a,\n        1\n    );\n}\n";
        let s = body("t.rs", rs).direct_assertions();
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].start, s[0].end), (3, 6));
        assert!(
            body("t.py", "def test_a():\n    x = 1\n    print(x)\n")
                .direct_assertions()
                .is_empty()
        );
        assert_eq!(
            body("t.cs", "void A() {\n Assert.Equal(1, x);\n}\n")
                .direct_assertions()
                .len(),
            1
        );
        assert_eq!(
            body("t.ts", "it('a', () => {\n expect(x).toBe(1);\n});\n")
                .direct_assertions()
                .len(),
            1
        );
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.loop_of
    #[test]
    fn a_python_loop_with_a_literal_bound_of_two_is_found() {
        let py = "def test_a():\n    for _ in range(2):\n        r = charge(o)\n    assert r\n";
        let b = body("t.py", py);
        assert_eq!(b.loop_of(3), Some((2, "_".to_owned())));
        assert_eq!(b.loop_of(4), None);
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.loop_of
    #[test]
    fn a_loop_of_one_is_not_a_repeat() {
        let one = "def test_a():\n    for _ in range(1):\n        r = charge(o)\n";
        assert_eq!(body("t.py", one).loop_of(3), None);
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.loop_of
    #[test]
    fn a_rust_range_loop_is_found() {
        let rs = "fn t() {\n    for i in 0..3 {\n        charge(o);\n    }\n}\n";
        assert_eq!(body("t.rs", rs).loop_of(3), Some((3, "i".to_owned())));
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.loop_of
    #[test]
    fn a_typescript_counted_loop_is_found() {
        let js = "it('a', () => {\n  for (let i = 0; i < 2; i++) {\n    charge(o);\n  }\n});\n";
        assert_eq!(body("t.ts", js).loop_of(3), Some((2, "i".to_owned())));
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::second_result_asserted
    #[test]
    fn second_result_assertion_rules() {
        let check = |text: &str, second: (u32, u32)| {
            let b = body("t.py", text);
            let stmts = b.direct_assertions();
            second_result_asserted(&b, &stmts, "charge", second)
        };
        let ok = "def test_a():\n    r1 = charge(o)\n    r2 = charge(o)\n    assert r2 == r1\n";
        assert_eq!(check(ok, (3, 3)), SecondResult::Yes);
        let none = "def test_a():\n    charge(o)\n    charge(o)\n";
        assert_eq!(check(none, (3, 3)), SecondResult::No("no-assertion"));
        let before = "def test_a():\n    r1 = charge(o)\n    assert r1 == 1\n    r2 = charge(o)\n";
        assert_eq!(
            check(before, (4, 4)),
            SecondResult::No("assertion-before-second-call")
        );
        let first_only = "def test_a():\n    r1 = charge(o)\n    charge(o)\n    assert r1 == 1\n";
        assert_eq!(
            check(first_only, (3, 3)),
            SecondResult::No("assertion-before-second-call")
        );
        let state = "def test_a():\n    charge(o)\n    charge(o)\n    assert db.count() == 1\n";
        assert_eq!(check(state, (3, 3)), SecondResult::Yes);
        let unrelated = "def test_a():\n    charge(o)\n    charge(o)\n    assert 1 == 1\n";
        assert_eq!(
            check(unrelated, (3, 3)),
            SecondResult::No("assertion-not-from-second-result")
        );
        let inline = "def test_a():\n    charge(o)\n    assert charge(o) == 1\n";
        assert_eq!(check(inline, (3, 3)), SecondResult::Yes);
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.generated
    #[test]
    fn constant_strategies_and_generated_names() {
        let c = "@given(st.just(1))\ndef test_p(x):\n    assert f(x)\n";
        let g = body("t.py", c).generated();
        assert!(g.constant, "{g:?}");
        assert_eq!(g.names, vec!["x".to_owned()]);
        let s = "@given(st.sampled_from([\"a\"]))\ndef test_p(x):\n    assert f(x)\n";
        assert!(body("t.py", s).generated().constant);
        let real = "@given(st.text(), st.just(1))\ndef test_p(x, y):\n    assert f(x)\n";
        assert!(!body("t.py", real).generated().constant);
    }

    // frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
    // frob:tests crates/grimble-bind/src/assertions.rs::Body.feeds_a_call
    #[test]
    fn a_generated_name_feeds_a_call_only_as_a_call_argument() {
        let py = "@given(st.integers())\ndef test_p(n):\n    assert f(n) == n\n";
        assert!(body("t.py", py).feeds_a_call("n"));
        let declared = "@given(st.integers())\ndef test_p(n):\n    assert f() == 1\n";
        assert!(
            !body("t.py", declared).feeds_a_call("n"),
            "a parameter is not a call"
        );
        let asserted = "def test_p(n):\n    assert_eq(n, n)\n";
        assert!(
            !body("t.py", asserted).feeds_a_call("n"),
            "an assertion is not a call"
        );
        let rs = "fn p(x in 0..9) { prop_assert!(f(x)); }\n";
        assert!(body("t.rs", rs).feeds_a_call("x"));
        let rs_unused = "fn p(x in 0..9) { prop_assert!(f(1)); }\n";
        assert!(!body("t.rs", rs_unused).feeds_a_call("x"));
        let ts = "fc.assert(fc.property(fc.integer(), (n) => { expect(f(n)).toBe(n); }));\n";
        assert!(body("t.ts", ts).feeds_a_call("n"));
        let ts_unused = "fc.assert(fc.property(fc.integer(), (n) => { expect(f(1)).toBe(1); }));\n";
        assert!(
            !body("t.ts", ts_unused).feeds_a_call("n"),
            "the harness is not a call"
        );
    }

    // frob:tests crates/grimble-bind/src/assertions.rs::Body.assignment
    #[test]
    fn assignments_bind_names_but_comparisons_do_not() {
        assert_eq!(
            Body::assignment("let mut r2 = charge(o);"),
            Some((vec!["r2".to_owned()], "charge(o);".to_owned()))
        );
        assert_eq!(Body::assignment("assert r == 1"), None);
        assert_eq!(Body::assignment("o.x = 1"), None);
        assert_eq!(Body::assignment("if a >= b:"), None);
        assert!(Body::assignment("a, b = f()").is_some());
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/assertions.rs::Kind.word
    #[test]
    fn each_evidence_kind_has_its_plan_graph_word() {
        assert_eq!(Kind::word(Kind::Test), "test");
        assert_eq!(Kind::word(Kind::Property), "property");
        assert_eq!(Kind::word(Kind::Static), "static");
        assert_eq!(Kind::word(Kind::Differential), "differential");
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/assertions.rs::Asserts.word
    #[test]
    fn each_asserts_verdict_has_its_plan_graph_word() {
        assert_eq!(Asserts::word(Asserts::Yes), "yes");
        assert_eq!(Asserts::word(Asserts::No), "no");
        assert_eq!(Asserts::word(Asserts::Unknown), "unknown");
    }
}
