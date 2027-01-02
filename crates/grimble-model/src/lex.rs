//! The hand-written lexer (grmb-spec 2): tokens, comments and lexical diagnostics.

// frob:ticket 01M3Z713VGKF4Z0JJ3263XJMC3

use crate::span::{Diagnostic, Span};

/// Punctuation tokens (grmb-spec 2.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Punct {
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `;`
    Semi,
    /// `,`
    Comma,
    /// `:`
    Colon,
    /// `::`
    ColonColon,
    /// `.`
    Dot,
    /// `=`
    Eq,
    /// `->`
    Arrow,
    /// `<=`
    Le,
    /// `>=`
    Ge,
    /// `&`
    Amp,
    /// `|`
    Pipe,
    /// `!`
    Bang,
    /// `~`
    Tilde,
    /// `!=`
    Ne,
    /// `=>` (planning match, grmb-spec 2)
    FatArrow,
    /// `-!>` (planning try link, grmb-spec 2)
    TryArrow,
    /// `*` (the impl wildcard target, grmb-spec 2)
    Star,
    // frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
    /// `<` (the `where` comparison, claim-compaction.md 4.1)
    Lt,
    /// `>` (refused in a `where` claim with a swap-the-operands fix line)
    Gt,
    // frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY
    /// `+` (arithmetic in a `where` condition)
    Plus,
    /// `-` (arithmetic in a `where` condition)
    Minus,
    /// `/` (arithmetic in a `where` condition)
    Slash,
}

/// THE separator between a slot name and its value in an argument list (`host="x"`). Every
/// place that parses, prints or documents a named argument goes through this one definition, so
/// the spelling is changed here and nowhere else (LANGUAGE.md 7.1).
pub const SLOT_SEP_PUNCT: Punct = Punct::Eq;

/// The text of [`SLOT_SEP_PUNCT`].
pub const SLOT_SEP: &str = SLOT_SEP_PUNCT.text();

/// A named slot as the language prints it: `NAME` + separator + `VALUE` (value already quoted).
#[must_use]
pub fn slot_text(name: &str, value: &str) -> String {
    format!("{name}{SLOT_SEP}{value}")
}

impl Punct {
    /// The spelling of the token.
    pub const fn text(self) -> &'static str {
        match self {
            Self::LBrace => "{",
            Self::RBrace => "}",
            Self::LParen => "(",
            Self::RParen => ")",
            Self::LBracket => "[",
            Self::RBracket => "]",
            Self::Semi => ";",
            Self::Comma => ",",
            Self::Colon => ":",
            Self::ColonColon => "::",
            Self::Dot => ".",
            Self::Eq => "=",
            Self::Arrow => "->",
            Self::Le => "<=",
            Self::Ge => ">=",
            Self::Amp => "&",
            Self::Pipe => "|",
            Self::Bang => "!",
            Self::Tilde => "~",
            Self::Ne => "!=",
            Self::FatArrow => "=>",
            Self::TryArrow => "-!>",
            Self::Star => "*",
            Self::Lt => "<",
            Self::Gt => ">",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Slash => "/",
        }
    }
}

/// A token kind.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Tok {
    /// An identifier or keyword.
    Ident(String),
    /// A raw identifier `r#name` (grmb-spec 2.2, D155): the word `name`, never a keyword.
    RawIdent(String),
    /// A number, as written.
    Number(String),
    /// A number with its (unchecked) unit lexeme.
    Quantity {
        /// The number, as written.
        number: String,
        /// The unit lexeme, as written.
        unit: String,
    },
    /// A date lexeme `YYYY-MM-DD` (calendar validity is checked later).
    Date(String),
    /// A string with escapes resolved.
    Str(String),
    /// Punctuation.
    P(Punct),
    /// End of input.
    Eof,
    /// A lexical error already reported; skipped by the parser.
    Bad,
}

impl Tok {
    // frob:ticket 01M6BYK3QNNF0WHQW2Y0Q2TMVM
    /// True for a plain or raw identifier (any word-like token).
    pub fn is_word(&self) -> bool {
        matches!(self, Self::Ident(_) | Self::RawIdent(_))
    }

    /// A short description for messages.
    pub fn describe(&self) -> String {
        match self {
            Self::Ident(s) => format!("`{s}`"),
            Self::RawIdent(s) => format!("`r#{s}`"),
            Self::Number(s) => format!("number `{s}`"),
            Self::Quantity { number, unit } => format!("quantity `{number} {unit}`"),
            Self::Date(s) => format!("date `{s}`"),
            Self::Str(_) => "a string".to_owned(),
            Self::P(p) => format!("`{}`", p.text()),
            Self::Eof => "end of file".to_owned(),
            Self::Bad => "an invalid token".to_owned(),
        }
    }
}

/// A token with its span.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Token {
    /// The kind.
    pub tok: Tok,
    /// Where it is.
    pub span: Span,
}

/// The three comment forms (grmb-spec 2.3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommentKind {
    /// `// text`
    Line,
    /// `/// text`
    Doc,
    /// `/* text */`
    Block,
}

/// A comment, kept verbatim for trivia.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Comment {
    /// Which form.
    pub kind: CommentKind,
    /// The full lexeme including delimiters, without a trailing newline.
    pub text: String,
    /// Where it is.
    pub span: Span,
}

impl Comment {
    /// The prose of a doc comment: after `///`, one leading space removed.
    pub fn doc_text(&self) -> &str {
        let t = self.text.strip_prefix("///").unwrap_or(&self.text);
        t.strip_prefix(' ').unwrap_or(t)
    }
}

/// The output of [`lex`].
#[derive(Clone, Debug, Default)]
pub struct Lexed {
    /// Tokens, ending with [`Tok::Eof`].
    pub tokens: Vec<Token>,
    /// Comments in source order (never in the token stream).
    pub comments: Vec<Comment>,
    /// Lexical diagnostics (all MDL000).
    pub diags: Vec<Diagnostic>,
}

struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    out: Lexed,
}

/// Lexes `src`, which must already be known to be valid UTF-8 without BOM, NUL or bare CR.
pub fn lex(src: &str) -> Lexed {
    let mut lx = Lexer {
        src,
        bytes: src.as_bytes(),
        pos: 0,
        out: Lexed::default(),
    };
    lx.hidden_text();
    lx.run();
    lx.one_authority_per_line();
    tracing::trace!(
        tokens = lx.out.tokens.len(),
        comments = lx.out.comments.len(),
        diags = lx.out.diags.len(),
        "lexed"
    );
    lx.out
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_cont(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Keywords that open one authority clause (a grant, a provider, a ceiling, an accept).
const AUTHORITY_WORDS: [&str; 4] = ["may", "offers", "ceiling", "accept"];

/// True for characters that change how text reads without being visible: bidirectional controls,
/// zero-width characters, the byte-order mark (audit 16 F7, "Trojan Source"), the soft hyphen,
/// blank fillers and Mongolian selectors, the line and paragraph separators (a reader's editor
/// breaks the line where the lexer does not) and the unicode tag block (invisible text).
fn is_hidden_char(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{E0000}'..='\u{E007F}'
    ) || c.is_control() && !matches!(c, '\n' | '\r' | '\t')
}

impl Lexer<'_> {
    /// MDL000 for every invisible or direction-changing character, wherever it sits (comments
    /// and strings included): what a reviewer reads must be what the checker reads.
    fn hidden_text(&mut self) {
        for (at, c) in self.src.char_indices() {
            if is_hidden_char(c) && !(at == 0 && c == '\u{FEFF}') {
                self.out.diags.push(Diagnostic::new(
                    "MDL000",
                    Span::new(at, at + c.len_utf8()),
                    format!(
                        "invisible or direction-changing character U+{:04X} is not allowed",
                        u32::from(c)
                    ),
                ));
            }
        }
    }

    // frob:ticket 01M97F8ZSMR9HB2CQFPZF1JF2P
    /// MDL000 when an authority keyword (`may`, `offers`, `never uses`, `ceiling`, `accept`) is not
    /// the first token on its line, so one line is one authority clause and a grant cannot hide
    /// behind another statement.
    fn one_authority_per_line(&mut self) {
        let mut prev_end = 0usize;
        let mut first = true;
        let mut found = Vec::new();
        for (i, t) in self.out.tokens.iter().enumerate() {
            if let Tok::Ident(w) = &t.tok {
                let gap = self.src.get(prev_end..t.span.start).unwrap_or("");
                let line_start = first || gap.contains('\n');
                let never_uses = w == "never"
                    && matches!(self.out.tokens.get(i + 1), Some(n) if matches!(&n.tok, Tok::Ident(u) if u == "uses"));
                if (AUTHORITY_WORDS.contains(&w.as_str()) || never_uses) && !line_start {
                    found.push((t.span, w.clone()));
                }
            }
            first = false;
            prev_end = t.span.end;
        }
        for (span, word) in found {
            self.out.diags.push(Diagnostic::new(
                "MDL000",
                span,
                format!(
                    "`{word}` is a reserved word: it starts an authority clause and so starts its own line (one `may`, `offers`, `never uses`, `ceiling` or `accept` per line); to use it as a name here write `r#{word}`"
                ),
            ));
        }
    }

    fn peek(&self, off: usize) -> Option<u8> {
        self.bytes.get(self.pos + off).copied()
    }

    fn push(&mut self, tok: Tok, start: usize) {
        self.out.tokens.push(Token {
            tok,
            span: Span::new(start, self.pos),
        });
    }

    fn error(&mut self, span: Span, msg: impl Into<String>) {
        self.out.diags.push(Diagnostic::new("MDL000", span, msg));
        self.out.tokens.push(Token {
            tok: Tok::Bad,
            span,
        });
    }

    fn run(&mut self) {
        while let Some(b) = self.peek(0) {
            match b {
                b' ' | b'\t' | b'\n' | b'\r' => self.pos += 1,
                b'/' if self.peek(1) == Some(b'/') => self.line_comment(),
                b'/' if self.peek(1) == Some(b'*') => self.block_comment(),
                b'"' => self.string(),
                b'[' if self.declare_unit() => {}
                b'[' | b'%' | b'a'..=b'z' | b'A'..=b'Z' if self.alias_unit() => {}
                b if b.is_ascii_digit() => self.number(),
                b'r' if self.peek(1) == Some(b'#') && self.peek(2).is_some_and(is_ident_start) => {
                    self.raw_ident();
                }
                b if is_ident_start(b) => self.ident(),
                _ => self.punct(),
            }
        }
        let end = self.src.len();
        self.out.tokens.push(Token {
            tok: Tok::Eof,
            span: Span::new(end, end),
        });
    }

    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    /// The bracketed unit of a declared type (`declare attr delay: [s];`, `list<[s]>`): lexed as a
    /// quantity token with an empty number, as the alias unit is. False when this `[` is not in the
    /// type of a `declare` statement, so a `[` anywhere else stays punctuation.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn declare_unit(&mut self) -> bool {
        let t = &self.out.tokens;
        if !matches!(
            t.last().map(|x| &x.tok),
            Some(Tok::P(Punct::Colon | Punct::Lt | Punct::Arrow))
        ) {
            return false;
        }
        let from = t
            .iter()
            .rposition(|x| matches!(x.tok, Tok::P(Punct::Semi | Punct::LBrace | Punct::RBrace)))
            .map_or(0, |i| i + 1);
        if !matches!(t.get(from).map(|x| &x.tok), Some(Tok::Ident(w)) if matches!(w.as_str(), "declare" | "optional" | "fn"))
            && !self.interface_member(from)
        {
            return false;
        }
        let start = self.pos;
        let Some((end, unit)) = self.bracket_unit(start) else {
            return false;
        };
        self.pos = end;
        self.push(
            Tok::Quantity {
                number: String::new(),
                unit,
            },
            start,
        );
        true
    }

    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    /// True when the statement starting at token `from` is `attr KEY: TYPE` inside an `interface` body: the
    /// nearest open `{` before it follows `interface NAME [: SUPERS]`.
    fn interface_member(&self, from: usize) -> bool {
        let t = &self.out.tokens;
        if !matches!(t.get(from).map(|x| &x.tok), Some(Tok::Ident(w)) if w == "attr") {
            return false;
        }
        let Some(open) = t[..from]
            .iter()
            .rposition(|x| matches!(x.tok, Tok::P(Punct::LBrace)))
        else {
            return false;
        };
        let head = t[..open]
            .iter()
            .rposition(|x| matches!(x.tok, Tok::P(Punct::Semi | Punct::LBrace | Punct::RBrace)))
            .map_or(0, |i| i + 1);
        matches!(t.get(head).map(|x| &x.tok), Some(Tok::Ident(w)) if w == "interface")
    }

    // frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
    /// The unit after `unit NAME =` at an item start (`unit rps = req/s;`): lexed as a quantity
    /// token with an empty number, since no number is written. False when this is not that spot.
    fn alias_unit(&mut self) -> bool {
        let t = &self.out.tokens;
        let n = t.len();
        let head = n >= 3
            && matches!(&t[n - 3].tok, Tok::Ident(w) if w == "unit")
            && matches!(t[n - 2].tok, Tok::Ident(_))
            && t[n - 1].tok == Tok::P(Punct::Eq);
        let at_item = || n == 3 || matches!(t[n - 4].tok, Tok::P(Punct::Semi | Punct::RBrace));
        if !(head && at_item()) {
            return false;
        }
        let start = self.pos;
        let (end, unit) = match self.bracket_unit(start) {
            Some(b) => b,
            None => match self.bare_unit_end(start) {
                Some(end) => (end, self.src[start..end].to_owned()),
                None => return false,
            },
        };
        self.pos = end;
        self.push(
            Tok::Quantity {
                number: String::new(),
                unit,
            },
            start,
        );
        true
    }

    fn line_comment(&mut self) {
        let start = self.pos;
        while let Some(b) = self.peek(0) {
            if b == b'\n' {
                break;
            }
            self.pos += 1;
        }
        let text = self.src[start..self.pos].trim_end_matches('\r').to_owned();
        let kind = if text.starts_with("///") && !text.starts_with("////") {
            CommentKind::Doc
        } else {
            CommentKind::Line
        };
        self.out.comments.push(Comment {
            kind,
            text,
            span: Span::new(start, self.pos),
        });
    }

    fn block_comment(&mut self) {
        let start = self.pos;
        let mut depth = 0usize;
        let mut closed = false;
        while self.pos < self.bytes.len() {
            if self.bytes[self.pos] == b'/' && self.peek(1) == Some(b'*') {
                if depth > 0 {
                    // nesting makes "where does the comment end" depend on the reader
                    self.out.diags.push(Diagnostic::new(
                        "MDL000",
                        Span::new(self.pos, self.pos + 2),
                        "block comments do not nest; close the first `*/` before opening another `/*`",
                    ));
                }
                depth += 1;
                self.pos += 2;
            } else if self.bytes[self.pos] == b'*' && self.peek(1) == Some(b'/') {
                depth -= 1;
                self.pos += 2;
                if depth == 0 {
                    closed = true;
                    break;
                }
            } else {
                self.pos += 1;
            }
        }
        let span = Span::new(start, self.pos);
        if !closed {
            self.out.diags.push(Diagnostic::new(
                "MDL000",
                span,
                "unterminated block comment",
            ));
        }
        self.out.comments.push(Comment {
            kind: CommentKind::Block,
            text: self.src[start..self.pos].replace("\r\n", "\n"),
            span,
        });
    }

    fn ident(&mut self) {
        let start = self.pos;
        while self.peek(0).is_some_and(is_ident_cont) {
            self.pos += 1;
        }
        // frob:ticket 01M4FGZ5X08674W78BEXQG043R
        // A hyphen joining identifier parts is a v1 spelling (`net-mutate`): swallow the whole run
        // and report ONE finding naming the snake_case spelling instead of a cascade of stray `-`.
        let mut hyphenated = false;
        while self.peek(0) == Some(b'-') && self.peek(1).is_some_and(is_ident_start) {
            hyphenated = true;
            self.pos += 1;
            while matches!(self.peek(0), Some(b) if is_ident_cont(b)) {
                self.pos += 1;
            }
        }
        let text = self.src[start..self.pos].to_owned();
        if hyphenated {
            let snake = text.replace('-', "_");
            tracing::debug!(%text, %snake, "hyphenated identifier (v1 spelling)");
            self.error(
                Span::new(start, self.pos),
                format!("`{text}` is a v1 spelling; identifiers are snake_case, write `{snake}`"),
            );
            return;
        }
        self.push(Tok::Ident(text), start);
    }

    // frob:ticket 01M6BYK3QNNF0WHQW2Y0Q2TMVM
    /// Lexes `r#name` into a `RawIdent` holding `name` (the escape is additive, grmb-spec 2.2).
    fn raw_ident(&mut self) {
        let start = self.pos;
        self.pos += 2;
        let from = self.pos;
        while self.peek(0).is_some_and(is_ident_cont) {
            self.pos += 1;
        }
        let text = self.src[from..self.pos].to_owned();
        tracing::trace!(%text, "raw identifier");
        self.push(Tok::RawIdent(text), start);
    }

    fn digits(&mut self) -> usize {
        let from = self.pos;
        while self.peek(0).is_some_and(|b| b.is_ascii_digit()) {
            self.pos += 1;
        }
        self.pos - from
    }

    // frob:ticket 01MA302JQ19H270KM894ZBTHW0
    fn number(&mut self) {
        let start = self.pos;
        let first = self.digits();
        if first == 4
            && self.peek(0) == Some(b'-')
            && self.peek(1).is_some_and(|b| b.is_ascii_digit())
        {
            let save = self.pos;
            self.pos += 1;
            let m = self.digits();
            if m == 2 && self.peek(0) == Some(b'-') {
                self.pos += 1;
                let d = self.digits();
                if d == 2 {
                    let text = self.src[start..self.pos].to_owned();
                    self.push(Tok::Date(text), start);
                    return;
                }
            }
            self.pos = save;
        }
        if self.peek(0) == Some(b'.') && self.peek(1).is_some_and(|b| b.is_ascii_digit()) {
            self.pos += 1;
            self.digits();
        }
        let number = self.src[start..self.pos].to_owned();
        let mut look = self.pos;
        while matches!(self.bytes.get(look), Some(b' ' | b'\t')) {
            look += 1;
        }
        let unit_start = look;
        if let Some((end, text)) = self.bracket_unit(look) {
            self.pos = end;
            self.detached(start, unit_start, end, &number, &text);
            self.push(Tok::Quantity { number, unit: text }, start);
            return;
        }
        let Some(end) = self.bare_unit_end(look) else {
            self.push(Tok::Number(number), start);
            return;
        };
        look = end;
        let unit = self.src[unit_start..look].to_owned();
        if matches!(unit.as_str(), "else" | "within" | "and" | "or") {
            // `retry s max 2 else ...` / `max 3 within 30 s` (grmb-spec 12.5), `attr n of A < 3 and ...`: never units.
            self.push(Tok::Number(number), start);
            return;
        }
        self.pos = look;
        self.detached(start, unit_start, look, &number, &unit);
        self.push(Tok::Quantity { number, unit }, start);
    }

    // frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
    /// UNIT013 when blanks separate the number (ending at the unit's start) from its unit: the
    /// quantity still lexes, so the rest of the file is judged, and the fix is the glued form.
    fn detached(&mut self, start: usize, unit_start: usize, end: usize, number: &str, unit: &str) {
        if unit_start == start + number.len() {
            return;
        }
        let written = &self.src[start..end];
        let fix = crate::unit_expr::glue(number, unit);
        let msg = format!(
            "`{written}` has a space between the number and its unit\n  here: `{written}`\n  wants: the unit glued to its number (`30s`), or a compound in brackets right after it (`100[req/s]`)\n  got: `{written}`, where `{unit}` would read as a separate name\n  fix: write `{fix}`, or run `grimble fmt`, which glues every spaced quantity\n  see: `frob explain UNIT013`"
        );
        self.out
            .diags
            .push(Diagnostic::new("UNIT013", Span::new(start, end), msg));
    }

    // frob:ticket 01MA302JQ19H270KM894ZBTHW0
    /// A bracketed compound unit `[req/s]` at `at`: its end and its canonical text (blanks
    /// dropped, `[` and `]` kept). `None` when it is not a unit expression.
    fn bracket_unit(&self, at: usize) -> Option<(usize, String)> {
        if self.bytes.get(at) != Some(&b'[') {
            return None;
        }
        let close = at + self.bytes[at..].iter().position(|&b| b == b']')?;
        let inner: String = self.src[at + 1..close]
            .chars()
            .filter(|c| !matches!(c, ' ' | '\t'))
            .collect();
        let starts = inner
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '%' | '('));
        let clean = inner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "%/*^()-".contains(c));
        (starts && clean).then(|| (close + 1, format!("[{inner}]")))
    }

    // frob:ticket 01MA302JQ19H270KM894ZBTHW0
    /// The end of a bare unit at `at`: a symbol (or `%`) then any `/sym`, `*sym` and `^n` runs
    /// written without blanks. `None` when no unit starts here.
    fn bare_unit_end(&self, at: usize) -> Option<usize> {
        let alpha = |i: usize| self.bytes.get(i).is_some_and(u8::is_ascii_alphabetic);
        let mut look = at;
        if self.bytes.get(look) == Some(&b'%') {
            look += 1;
        } else if alpha(look) {
            while alpha(look) {
                look += 1;
            }
        } else {
            return None;
        }
        loop {
            let op = self.bytes.get(look).copied();
            if matches!(op, Some(b'/' | b'*')) && alpha(look + 1) {
                look += 1;
                while alpha(look) {
                    look += 1;
                }
            } else if op == Some(b'^') && self.bytes.get(look + 1).is_some_and(u8::is_ascii_digit) {
                look += 1;
                while self.bytes.get(look).is_some_and(u8::is_ascii_digit) {
                    look += 1;
                }
            } else {
                return Some(look);
            }
        }
    }

    fn string(&mut self) {
        let start = self.pos;
        self.pos += 1;
        let mut value = String::new();
        while let Some(rest) = self.src.get(self.pos..) {
            let Some(c) = rest.chars().next() else {
                let span = Span::new(start, self.pos);
                self.error(span, "unterminated string");
                return;
            };
            self.pos += c.len_utf8();
            match c {
                '"' => {
                    self.push(Tok::Str(value), start);
                    return;
                }
                '\n' | '\r' => {
                    let span = Span::new(start, self.pos - 1);
                    self.pos -= 1;
                    self.error(span, "a string contains no raw newline");
                    return;
                }
                '\\' => {
                    if let Some(ch) = self.escape() {
                        value.push(ch);
                    }
                }
                c => value.push(c),
            }
        }
        let span = Span::new(start, self.pos);
        self.error(span, "unterminated string");
    }

    fn escape(&mut self) -> Option<char> {
        let esc_start = self.pos - 1;
        let c = self.src.get(self.pos..)?.chars().next()?;
        self.pos += c.len_utf8();
        match c {
            '"' => Some('"'),
            '\\' => Some('\\'),
            'n' => Some('\n'),
            't' => Some('\t'),
            'r' => Some('\r'),
            'u' if self.peek(0) == Some(b'{') => {
                let hex_start = self.pos + 1;
                let mut look = hex_start;
                while self.bytes.get(look).is_some_and(u8::is_ascii_hexdigit) {
                    look += 1;
                }
                let ok = look > hex_start && self.bytes.get(look) == Some(&b'}');
                let ch = ok
                    .then(|| u32::from_str_radix(&self.src[hex_start..look], 16).ok())
                    .flatten()
                    .and_then(char::from_u32);
                if ok {
                    self.pos = look + 1;
                }
                // an escape may not spell what a reader could not see or could write directly
                if ch.is_some_and(|c| c.is_ascii() || is_hidden_char(c)) {
                    self.out.diags.push(Diagnostic::new(
                        "MDL000",
                        Span::new(esc_start, self.pos),
                        "a unicode escape for an ASCII or invisible character hides text; write the character itself",
                    ));
                }
                if ch.is_none() {
                    self.out.diags.push(Diagnostic::new(
                        "MDL000",
                        Span::new(esc_start, self.pos),
                        "invalid unicode escape",
                    ));
                }
                ch
            }
            _ => {
                self.out.diags.push(Diagnostic::new(
                    "MDL000",
                    Span::new(esc_start, self.pos),
                    format!("unknown escape `\\{c}`"),
                ));
                None
            }
        }
    }

    fn punct(&mut self) {
        let start = self.pos;
        let b = self.bytes[self.pos];
        let two = (b, self.peek(1));
        let (p, len) = match two {
            (b'-', Some(b'!')) if self.peek(2) == Some(b'>') => (Punct::TryArrow, 3),
            (b'=', Some(b'>')) => (Punct::FatArrow, 2),
            (b':', Some(b':')) => (Punct::ColonColon, 2),
            (b'-', Some(b'>')) => (Punct::Arrow, 2),
            (b'<', Some(b'=')) => (Punct::Le, 2),
            (b'>', Some(b'=')) => (Punct::Ge, 2),
            (b'!', Some(b'=')) => (Punct::Ne, 2),
            (b'{', _) => (Punct::LBrace, 1),
            (b'}', _) => (Punct::RBrace, 1),
            (b'(', _) => (Punct::LParen, 1),
            (b')', _) => (Punct::RParen, 1),
            (b'[', _) => (Punct::LBracket, 1),
            (b']', _) => (Punct::RBracket, 1),
            (b';', _) => (Punct::Semi, 1),
            (b',', _) => (Punct::Comma, 1),
            (b':', _) => (Punct::Colon, 1),
            (b'.', _) => (Punct::Dot, 1),
            (b'=', _) => (Punct::Eq, 1),
            (b'&', _) => (Punct::Amp, 1),
            (b'|', _) => (Punct::Pipe, 1),
            (b'!', _) => (Punct::Bang, 1),
            (b'~', _) => (Punct::Tilde, 1),
            (b'*', _) => (Punct::Star, 1),
            (b'<', _) => (Punct::Lt, 1),
            (b'>', _) => (Punct::Gt, 1),
            (b'+', _) => (Punct::Plus, 1),
            (b'-', _) => (Punct::Minus, 1),
            (b'/', _) => (Punct::Slash, 1),
            _ => {
                let c = self.src[self.pos..].chars().next().unwrap_or('?');
                self.pos += c.len_utf8();
                let msg = if c.is_ascii() {
                    format!("unexpected character `{c}`")
                } else {
                    "identifiers and punctuation are ASCII; non-ASCII text belongs in strings and comments"
                        .to_owned()
                };
                self.error(Span::new(start, self.pos), msg);
                return;
            }
        };
        self.pos += len;
        self.push(Tok::P(p), start);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str) -> Vec<Tok> {
        lex(s).tokens.into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn planning_punctuation_is_maximal_munch() {
        assert_eq!(
            toks("-> -!> => * ! != ="),
            vec![
                Tok::P(Punct::Arrow),
                Tok::P(Punct::TryArrow),
                Tok::P(Punct::FatArrow),
                Tok::P(Punct::Star),
                Tok::P(Punct::Bang),
                Tok::P(Punct::Ne),
                Tok::P(Punct::Eq),
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn quantities_dates_and_strings() {
        assert_eq!(
            toks("30s 5req/s 15%/d 2026-12-01 \"a\\n\\u{e9}\""),
            vec![
                Tok::Quantity {
                    number: "30".into(),
                    unit: "s".into()
                },
                Tok::Quantity {
                    number: "5".into(),
                    unit: "req/s".into()
                },
                Tok::Quantity {
                    number: "15".into(),
                    unit: "%/d".into()
                },
                Tok::Date("2026-12-01".into()),
                Tok::Str("a\n\u{e9}".into()),
                Tok::Eof
            ]
        );
    }

    // frob:ticket 01MA302JQ19H270KM894ZBTHW0
    #[test]
    fn bracket_and_bare_compound_units() {
        let unit = |src: &str| match toks(src).remove(0) {
            Tok::Quantity { unit, .. } => unit,
            t => panic!("{t:?}"),
        };
        assert_eq!(unit("5[req/s]"), "[req/s]");
        assert_eq!(unit("3[ KiB / (req * s) ]"), "[KiB/(req*s)]");
        assert_eq!(unit("3KiB/req/s"), "KiB/req/s");
        assert_eq!(unit("3req*s"), "req*s");
        assert_eq!(unit("3s^2"), "s^2");
    }

    // frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
    #[test]
    fn a_glued_quantity_raises_no_unit013() {
        for src in ["30s", "5[req/s]", "99.9%", "5MiB"] {
            let l = lex(src);
            assert!(l.diags.is_empty(), "{src}: {:?}", l.diags);
        }
    }

    // frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
    #[test]
    fn a_spaced_quantity_is_unit013_with_the_glued_fix() {
        for (src, fix) in [
            ("30 s", "30s"),
            ("5 [req/s]", "5[req/s]"),
            ("5 req/s", "5[req/s]"),
            ("15 %", "15%"),
        ] {
            let l = lex(src);
            assert_eq!(l.diags.len(), 1, "{src}: {:?}", l.diags);
            let d = &l.diags[0];
            assert_eq!(d.rule, "UNIT013");
            assert_eq!(d.span, Span::new(0, src.len()));
            for part in ["here:", "wants:", "got:", "fix:", "see:"] {
                assert!(d.message.contains(part), "{src}: {}", d.message);
            }
            assert!(
                d.message.contains(&format!("write `{fix}`")),
                "{}",
                d.message
            );
            assert!(matches!(l.tokens[0].tok, Tok::Quantity { .. }));
        }
    }

    // frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
    #[test]
    fn a_number_before_else_or_within_is_not_a_unit() {
        for src in ["max 3 else", "max 3 within"] {
            assert!(lex(src).diags.is_empty(), "{src}");
        }
    }

    // frob:ticket 01MA302JQ19H270KM894ZBTHW0
    #[test]
    fn a_bracket_that_is_not_a_unit_stays_a_number() {
        assert_eq!(toks("5 [0, 1]")[0], Tok::Number("5".into()));
        assert_eq!(toks("5 [req/s")[0], Tok::Number("5".into()));
    }

    #[test]
    fn comments_leave_the_token_stream() {
        let l = lex("a /* x y */ b // c\n/// d\n");
        assert_eq!(l.tokens.len(), 3);
        assert_eq!(l.comments.len(), 3);
        assert_eq!(l.comments[2].kind, CommentKind::Doc);
        assert_eq!(l.comments[2].doc_text(), "d");
        assert!(l.diags.is_empty());
    }

    // frob:ticket 01M97F8ZSMR9HB2CQFPZF1JF2P
    // frob:tests crates/grimble-model/src/lex.rs::Lexer.one_authority_per_line
    #[test]
    fn a_reserved_authority_word_used_as_a_name_is_named_with_its_fix() {
        let l = lex("step dev.does : { ok, accept };
");
        assert_eq!(l.diags.len(), 1, "{:?}", l.diags);
        let m = &l.diags[0].message;
        assert!(m.contains("`accept` is a reserved word"), "{m}");
        assert!(m.contains("r#accept"), "{m}");
    }

    // frob:tests crates/grimble-model/src/lex.rs::lex
    // frob:ticket 01M8MZA9XARRYWDV01KSC6Q3A3
    #[test]
    fn hidden_text_and_stacked_clauses_are_lexer_errors() {
        let nested = lex("a /* x /* y */ z */ b");
        assert!(nested.diags.iter().any(|d| d.message.contains("nest")));
        let bidi = lex("// \u{202e} reversed\nnode a;");
        assert!(bidi.diags.iter().any(|d| d.message.contains("U+202E")));
        let zw = lex("may net\u{200b}.connect;");
        assert!(zw.diags.iter().any(|d| d.message.contains("U+200B")));
        let esc = lex("\"\\u{65}vil\"");
        assert!(esc.diags.iter().any(|d| d.message.contains("hides text")));
        let two = lex("may a; may b;\nmay c;\n");
        assert_eq!(two.diags.len(), 1, "{:?}", two.diags);
        assert!(lex("node n {\n  may a;\n  may b;\n}\n").diags.is_empty());
    }

    // frob:tests crates/grimble-model/src/lex.rs::lex
    #[test]
    fn line_separators_and_tag_characters_are_lexer_errors() {
        for (text, code) in [
            ("// a\u{2028}may b;\n", "U+2028"),
            ("// a\u{e0041}b\n", "U+E0041"),
            ("// a\u{ad}b\n", "U+00AD"),
            ("may a\u{3164}b;\n", "U+3164"),
        ] {
            let l = lex(text);
            assert!(l.diags.iter().any(|d| d.message.contains(code)), "{text:?}");
        }
    }

    // frob:tests crates/grimble-model/src/lex.rs::ident
    #[test]
    fn hyphenated_ident_is_one_snake_case_finding() {
        let l = lex("may net-mutate");
        assert_eq!(l.diags.len(), 1);
        assert!(l.diags[0].message.contains("net_mutate"));
    }

    #[test]
    fn raw_newline_in_string_is_reported() {
        let l = lex("\"a\nb\"");
        assert!(l.diags.iter().any(|d| d.rule == "MDL000"));
    }
}
