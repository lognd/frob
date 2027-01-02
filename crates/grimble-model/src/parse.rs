//! The recursive-descent parser with `hole` recovery (grmb-spec 2-4 and 9.2).
//!
//! Hand-written rather than tree-sitter: a syntax error must produce a `hole` node
//! that resynchronizes at the next `;` or at the `}` closing the current block, with
//! exact byte spans, and the whole file must keep parsing around it. The grammar is
//! small and LL(1), so a hand-written parser gives that recovery without the cost of
//! a generated grammar, a C toolchain dependency and an ABI to pin.

// frob:ticket 01M8ZHE7TABREK8G87Q3R90XTE
// frob:ticket 01M3Z713VGKF4Z0JJ3263XJMC3

use std::collections::BTreeMap;

use gob_walk::Selector;
use gob_walk::selector::SyntaxError;

use crate::ast::{
    Atom, Attachments, Callback, ClaimWhat, Clause, ClauseKind, CmpOp, Direction, Entity,
    EntityKind, Evidence, ExcKind, Exception, ExprKind, FileStatus, FlowLabel, FlowVerb, Forbid,
    ForbidArg, ForbidExcept, GrantSlot, Header, Ident, Include, Item, KeyVal, Link, LinkKind, May,
    ModuleDecl, ModuleKind, ParsedFile, Provides, QuantKey, Quantity, RefPath, Sel, Spanned,
    TemplateExcuse, TopException, Value, VersionHeader, Versioning,
};
use crate::keywords::is_keyword;
use crate::lex::{Comment, CommentKind, Punct, Tok, Token, lex};
use crate::span::{Diagnostic, Span};

mod unbuilt;
pub use unbuilt::PLAN_FACT_SLICE;

// test_ok grmb_version_and_module
// grimble = "2";
// module demo;

// test_ok grmb_node_with_clauses
// grimble = "2";
// module demo;
//
// /// A component.
// node app : trusted {
//   kind component;
//   clearance Internal;
//   owns "crates/app/**";
// }

// test_ok grmb_may_grants
// grimble = "2";
// module demo;
//
// node app : trusted {
//   kind component;
//   may fs.read at "crates/app/**";
//   may exec at "crates/app/tests/**";
// }

// test_ok grmb_two_nodes
// grimble = "2";
// module demo;
//
// node a : trusted {
//   kind component;
// }
//
// node b : trusted {
//   kind component;
//   owns "b/**";
// }

// test_ok grmb_comments_are_kept
// grimble = "2";
// // a plain comment
// module demo;
// /// doc for the node
// node a : trusted {
//   kind component; // trailing
// }

// test_err grmb_missing_semicolon_after_module
// grimble = "2";
// module demo
// node a : trusted {
//   kind component;
// }

// test_err grmb_unclosed_node_block
// grimble = "2";
// module demo;
// node a : trusted {
//   kind component;

// test_err grmb_unterminated_string
// grimble = "2";
// module demo;
// node a : trusted {
//   owns "crates/a/**;
// }

// test_err grmb_unsupported_major
// grimble = "9";
// module demo;

// test_err grmb_unknown_top_level_item
// grimble = "2";
// module demo;
// banana a;

// test_err grmb_clause_without_value
// grimble = "2";
// module demo;
// node a : trusted {
//   kind;
// }

/// The deepest system, step-group and arm nesting the parser accepts (a bound on recursion, not a language rule).
pub const MAX_NESTING: usize = 32;

/// The deepest selector nesting (open parentheses plus a run of `!`) the parser hands to the selector
/// grammar; a deeper selector is a syntax error rather than a recursion the stack cannot hold.
pub const MAX_SELECTOR_NESTING: usize = 64;

/// The only language major this crate reads (grmb-spec 3.4).
pub const SUPPORTED_MAJOR: &str = "2";

mod declare;
mod expr;
mod fail_rule;
mod func;
mod interface;
mod plan;

struct ParseErr {
    span: Span,
    message: String,
}

type PResult<T> = Result<T, ParseErr>;

/// A parsed grant argument list: the canonical patterns and the named slots they came from.
struct GrantArgs {
    args: Vec<Spanned<String>>,
    slots: Vec<GrantSlot>,
}

struct Target {
    id: usize,
    start: usize,
    head_end: usize,
    end: usize,
    close: Option<usize>,
}

fn fail<T>(span: Span, message: impl Into<String>) -> PResult<T> {
    Err(ParseErr {
        span,
        message: message.into(),
    })
}

struct Parser<'a> {
    src: &'a str,
    toks: Vec<Token>,
    pos: usize,
    diags: Vec<Diagnostic>,
    next_id: usize,
    targets: Vec<Target>,
    holes: usize,
    depth: usize,
    retry_default: Option<RefPath>,
    /// Reserved words already reported as a name in this file (MDL000).
    reserved_seen: Vec<String>,
    /// True while a selector is sliced that a depth-0 `at` ends (`forbid ... except via SEL at SEL`).
    stop_at_at: bool,
    stop_at_comma: bool,
    /// True while the body of a `link` is read: `key` is its key clause, not the node one.
    in_link: bool,
    /// Clauses a list form (`never uses A, B;`) expands into after the first.
    extra: Vec<ClauseKind>,
    /// Items lowered from one written item (a step group, a step body's impls), pushed after it.
    extra_items: Vec<Item>,
    /// The parameter names of the `fn` whose body is being read: a bare one is a variable, not a node path.
    fn_params: Vec<String>,
}

/// Checks the encoding rules of grmb-spec 2.1; `Err` is the opaque reason.
fn check_encoding(bytes: &[u8]) -> Result<&str, (&'static str, &'static str)> {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(("not-utf8", "a byte-order mark is not allowed"));
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Err(("not-utf8", "the file is not valid UTF-8"));
    };
    if bytes.contains(&0) {
        return Err(("not-utf8", "the file contains a NUL byte"));
    }
    if has_bare_cr(bytes) {
        return Err(("binary", "a bare CR is not a line terminator"));
    }
    Ok(text)
}

/// True when some CR is not followed by LF.
fn has_bare_cr(bytes: &[u8]) -> bool {
    let mut it = bytes.iter().peekable();
    while let Some(&b) = it.next() {
        if b == b'\r' && it.peek().is_none_or(|&&n| n != b'\n') {
            return true;
        }
    }
    false
}

/// Parses one .grmb file from raw bytes; total (never fails).
pub fn parse_file(path: &str, bytes: &[u8]) -> ParsedFile {
    let mut file = ParsedFile {
        path: path.to_owned(),
        text: String::new(),
        raw: Vec::new(),
        size: bytes.len(),
        status: FileStatus::Parsed,
        version: None,
        module: None,
        items: Vec::new(),
        comments: Vec::new(),
        attachments: Attachments::default(),
        diags: Vec::new(),
        holes: 0,
        lex_holes: Vec::new(),
    };
    let text = match check_encoding(bytes) {
        Ok(t) => t,
        Err((reason, msg)) => {
            tracing::warn!(path, reason, "grmb file is opaque");
            file.status = FileStatus::Opaque(reason);
            file.raw = bytes.to_vec();
            file.diags
                .push(Diagnostic::new("MDL000", Span::new(0, bytes.len()), msg));
            return file;
        }
    };
    text.clone_into(&mut file.text);
    let lexed = lex(text);
    file.lex_holes = lexed
        .tokens
        .iter()
        .filter(|t| t.tok == Tok::Bad)
        .map(|t| t.span)
        .collect();
    file.diags.extend(lexed.diags);
    file.comments = lexed.comments;
    let toks: Vec<Token> = lexed
        .tokens
        .into_iter()
        .filter(|t| t.tok != Tok::Bad)
        .collect();
    let mut p = Parser {
        src: text,
        toks,
        pos: 0,
        diags: Vec::new(),
        next_id: 0,
        targets: Vec::new(),
        holes: file.lex_holes.len(),
        depth: 0,
        retry_default: None,
        reserved_seen: Vec::new(),
        stop_at_at: false,
        stop_at_comma: false,
        in_link: false,
        extra: Vec::new(),
        extra_items: Vec::new(),
        fn_params: Vec::new(),
    };
    p.file(&mut file);
    file.diags.append(&mut p.diags);
    file.holes = p.holes;
    if file.status == FileStatus::Parsed {
        file.attachments = attach(&p.targets, &p.toks, &file.comments, text);
    }
    tracing::debug!(
        path,
        items = file.items.len(),
        holes = file.holes,
        diags = file.diags.len(),
        "grmb file parsed"
    );
    file
}

impl Parser<'_> {
    fn id(&mut self) -> usize {
        self.next_id += 1;
        self.next_id
    }

    fn peek(&self) -> &Token {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }

    fn peek_n(&self, n: usize) -> &Token {
        &self.toks[(self.pos + n).min(self.toks.len() - 1)]
    }

    fn bump(&mut self) -> Token {
        let t = self.peek().clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn prev_end(&self) -> usize {
        self.toks[self.pos.saturating_sub(1)].span.end
    }

    fn at_eof(&self) -> bool {
        self.peek().tok == Tok::Eof
    }

    fn at_p(&self, p: Punct) -> bool {
        self.peek().tok == Tok::P(p)
    }

    fn at_kw(&self, kw: &str) -> bool {
        matches!(&self.peek().tok, Tok::Ident(s) if s == kw)
    }

    fn eat_p(&mut self, p: Punct) -> bool {
        let hit = self.at_p(p);
        if hit {
            self.bump();
        }
        hit
    }

    fn eat_kw(&mut self, kw: &str) -> bool {
        let hit = self.at_kw(kw);
        if hit {
            self.bump();
        }
        hit
    }

    fn unexpected<T>(&self, expected: &str) -> PResult<T> {
        let t = self.peek();
        fail(
            t.span,
            format!("unexpected {}, expected {expected}", t.tok.describe()),
        )
    }

    // frob:ticket 01M963DHJ1HRNWM1K1YCKW15RP
    fn expect_p(&mut self, p: Punct) -> PResult<Token> {
        if self.at_p(p) {
            Ok(self.bump())
        } else if p == Punct::Semi && self.pos > 0 && self.next_on_new_line() {
            // a missing `;` is the previous statement's fault: anchor on its last token, not the next line
            let prev = self.toks[self.pos - 1].span;
            let t = self.peek();
            fail(
                prev,
                format!("expected `;` after this, found {}", t.tok.describe()),
            )
        } else {
            self.unexpected(&format!("`{}`", p.text()))
        }
    }

    /// True when the next token starts on a later line than the one before it.
    fn next_on_new_line(&self) -> bool {
        let (prev, next) = (self.toks[self.pos - 1].span, self.peek().span);
        next.start >= prev.end && self.src[prev.end..next.start].contains('\n')
    }

    fn expect_kw(&mut self, kw: &str) -> PResult<Token> {
        if self.at_kw(kw) {
            Ok(self.bump())
        } else {
            self.unexpected(&format!("`{kw}`"))
        }
    }

    /// Any identifier, keyword or not.
    fn any_ident(&mut self, what: &str) -> PResult<Ident> {
        match &self.peek().tok {
            Tok::Ident(s) | Tok::RawIdent(s) => {
                let id = Ident {
                    text: s.clone(),
                    raw: matches!(self.peek().tok, Tok::RawIdent(_)),
                    span: self.peek().span,
                };
                self.bump();
                Ok(id)
            }
            _ => self.unexpected(what),
        }
    }

    /// A name: an identifier that is not a keyword (a keyword is reported and kept).
    fn name(&mut self, what: &str) -> PResult<Ident> {
        let raw = matches!(self.peek().tok, Tok::RawIdent(_));
        let id = self.any_ident(what)?;
        // One root cause, one finding: a reserved word used as a name is reported where it is first
        // written (usually the declaration), not again at every reference to that name.
        if !raw && is_keyword(&id.text) && !self.reserved_seen.contains(&id.text) {
            self.reserved_seen.push(id.text.clone());
            self.diags.push(Diagnostic::new(
                "MDL000",
                id.span,
                format!(
                    "`{}` is a reserved word and cannot be used as {what}",
                    id.text
                ),
            ));
        }
        Ok(id)
    }

    /// One string literal. Adjacent literals do not join here (audit 16 F7): `"gi" "t"` hides
    /// what the argument is from a reviewer, so the join is MDL000 (the value is still the join,
    /// so one finding is the whole cascade).
    fn string(&mut self, what: &str) -> PResult<Spanned<String>> {
        let before = self.pos;
        let joined = self.string_joined(what)?;
        if self.pos - before > 1 {
            self.diags.push(Diagnostic::new(
                "MDL000",
                joined.span,
                "adjacent string literals are not joined here; write one literal",
            ));
        }
        Ok(joined)
    }

    /// A string literal that may continue over adjacent literals (prose: statements, `because=`).
    fn string_joined(&mut self, what: &str) -> PResult<Spanned<String>> {
        let start = self.peek().span;
        let Tok::Str(first) = self.peek().tok.clone() else {
            return self.unexpected(what);
        };
        self.bump();
        let mut value = first;
        let mut span = start;
        while let Tok::Str(more) = self.peek().tok.clone() {
            value.push_str(&more);
            span = span.to(self.peek().span);
            self.bump();
        }
        Ok(Spanned { value, span })
    }

    fn ref_path(&mut self, what: &str) -> PResult<RefPath> {
        let start = self.peek().span;
        let rooted = self.eat_p(Punct::ColonColon);
        let first = self.name(what)?;
        let mut segments = vec![first.text];
        let mut span = start.to(first.span);
        while self.at_p(Punct::Dot) && self.peek_n(1).tok.is_word() {
            self.bump();
            let seg = self.name(what)?;
            span = span.to(seg.span);
            segments.push(seg.text);
        }
        Ok(RefPath {
            rooted,
            segments,
            span,
        })
    }

    fn atom(&mut self) -> PResult<Atom> {
        let first = self.any_ident("a capability atom")?;
        let mut span = first.span;
        let (pack, head) = if self.at_p(Punct::ColonColon) {
            self.bump();
            let h = self.any_ident("an atom name after `::`")?;
            span = span.to(h.span);
            (Some(first.text), h.text)
        } else {
            (None, first.text)
        };
        let mut name = head;
        while self.at_p(Punct::Dot) && self.peek_n(1).tok.is_word() {
            self.bump();
            let seg = self.any_ident("an atom segment")?;
            span = span.to(seg.span);
            name.push('.');
            name.push_str(&seg.text);
        }
        Ok(Atom { pack, name, span })
    }

    fn quantity(&mut self) -> PResult<Quantity> {
        let t = self.peek().clone();
        match t.tok {
            Tok::Quantity { number, unit } => {
                self.bump();
                Ok(Quantity {
                    number,
                    unit,
                    span: t.span,
                })
            }
            Tok::Number(number) => {
                self.bump();
                Ok(Quantity {
                    number,
                    unit: String::new(),
                    span: t.span,
                })
            }
            _ => self.unexpected("a quantity such as `30s`"),
        }
    }

    fn value(&mut self) -> PResult<Spanned<Value>> {
        let t = self.peek().clone();
        let v = match t.tok {
            Tok::Str(_) => {
                let s = self.string_joined("a string")?;
                return Ok(Spanned {
                    value: Value::Str(s.value),
                    span: s.span,
                });
            }
            Tok::Number(n) => Value::Number(n),
            Tok::Quantity { number, unit } => Value::Quantity(Quantity {
                number,
                unit,
                span: t.span,
            }),
            Tok::Date(d) => Value::Date(d),
            Tok::Ident(i) | Tok::RawIdent(i) => Value::Ident(i),
            Tok::P(Punct::LBracket) => {
                self.bump();
                let mut items = Vec::new();
                let mut span = t.span;
                while !self.at_p(Punct::RBracket) {
                    if self.at_p(Punct::LBracket) {
                        return fail(self.peek().span, "lists do not nest");
                    }
                    let item = self.value()?;
                    items.push(item.value);
                    if !self.eat_p(Punct::Comma) {
                        break;
                    }
                }
                let close = self.expect_p(Punct::RBracket)?;
                span = span.to(close.span);
                return Ok(Spanned {
                    value: Value::List(items),
                    span,
                });
            }
            _ => return self.unexpected("a value"),
        };
        self.bump();
        Ok(Spanned {
            value: v,
            span: t.span,
        })
    }

    fn key_vals(&mut self) -> PResult<Vec<KeyVal>> {
        let mut out = Vec::new();
        while self.peek().tok.is_word() && !self.at_kw("on") {
            let key = self.any_ident("an attribute key")?;
            if !self.at_p(Punct::Eq) {
                if key.text == "because" {
                    return fail(
                        key.span.to(self.peek().span),
                        "a bare `because \"...\"` is not accepted; write `because=\"...\"`",
                    );
                }
                return self.unexpected("`=`");
            }
            self.bump();
            let value = self.value()?;
            out.push(KeyVal { key, value });
        }
        Ok(out)
    }

    /// Slices a selector from the token stream (up to the `;` at depth 0) and parses it.
    fn selector(&mut self) -> PResult<Sel> {
        self.selector_to(false)
    }

    /// Like [`Self::selector`]; with `stop_at_because` a depth-0 `because` ends the slice (template excuses).
    fn selector_to(&mut self, stop_at_because: bool) -> PResult<Sel> {
        self.selector_stop(stop_at_because, false)
    }

    /// A selector that also stops at a depth-0 `for` (planning `verified_by SEL for step.variant`).
    fn selector_for(&mut self) -> PResult<Sel> {
        self.selector_stop(false, true)
    }

    fn selector_stop(&mut self, stop_at_because: bool, stop_at_for: bool) -> PResult<Sel> {
        let first = self.peek().clone();
        if matches!(first.tok, Tok::P(Punct::Semi | Punct::RBrace) | Tok::Eof) {
            return fail(first.span, "expected a selector");
        }
        let mut depth = 0usize;
        let mut bangs = 0usize;
        let mut deepest = 0usize;
        let mut last = first.span;
        let mut prev_str = false;
        let mut last_rparen = false;
        let mut hidden: Vec<Span> = Vec::new();
        loop {
            let t = self.peek();
            match &t.tok {
                Tok::Eof | Tok::P(Punct::RBrace | Punct::LBrace) => break,
                Tok::P(Punct::Semi) if depth == 0 => break,
                Tok::Ident(w) if depth == 0 && stop_at_for && w == "for" => break,
                Tok::Ident(w) if depth == 0 && self.stop_at_at && w == "at" => break,
                Tok::P(Punct::Comma) if depth == 0 && self.stop_at_comma => break,
                // a word opening a new line right after a closed string or group is the next
                // statement: the `;` is missing, which `expect_p` then reports where it belongs
                Tok::Ident(_)
                    if depth == 0
                        && (prev_str || last_rparen)
                        && self.src[last.end..t.span.start].contains('\n') =>
                {
                    break;
                }
                Tok::Ident(w)
                    if depth == 0
                        && stop_at_because
                        && (w == "because"
                            || (matches!(
                                w.as_str(),
                                "ticket" | "until" | "profile" | "owner"
                            ) && self.peek_n(1).tok == Tok::P(Punct::Eq))) =>
                {
                    break;
                }
                Tok::P(Punct::LParen) => depth += 1,
                Tok::P(Punct::RParen) => depth = depth.saturating_sub(1),
                Tok::Str(_) => {
                    // audit 16 F7: a selector names code by its spelling, never by an escape or
                    // a join that a reviewer would have to evaluate
                    let (span, escaped) = (t.span, t.span.slice(self.src).contains('\\'));
                    let joined = prev_str;
                    if escaped || joined {
                        hidden.push(span);
                    }
                }
                _ => {}
            }
            bangs = if t.tok == Tok::P(Punct::Bang) {
                bangs + 1
            } else {
                0
            };
            deepest = deepest.max(depth + bangs);
            prev_str = matches!(t.tok, Tok::Str(_));
            last_rparen = t.tok == Tok::P(Punct::RParen);
            last = t.span;
            self.bump();
        }
        for span in hidden {
            self.diags.push(Diagnostic::new(
                "MDL000",
                span,
                "a selector string is written literally: no escapes and no adjacent literals",
            ));
        }
        let span = first.span.to(last);
        let text = span.slice(self.src).to_owned();
        let parsed = if deepest > MAX_SELECTOR_NESTING {
            Err(vec![SyntaxError {
                span: gob_walk::selector::Span {
                    start: span.start,
                    end: span.end,
                },
                message: format!("selectors nest at most {MAX_SELECTOR_NESTING} deep"),
            }])
        } else {
            Selector::parse_at(&text, span.start)
        };
        if let Err(errs) = &parsed {
            for e in errs {
                self.diags.push(Diagnostic::new(
                    "MDL009",
                    Span::new(e.span.start, e.span.end),
                    format!("selector: {}", e.message),
                ));
            }
        }
        Ok(Sel { text, span, parsed })
    }

    fn register(
        &mut self,
        id: usize,
        start: usize,
        head_end: usize,
        end: usize,
        close: Option<usize>,
    ) {
        self.targets.push(Target {
            id,
            start,
            head_end,
            end,
            close,
        });
    }

    // ----- file level -----

    fn file(&mut self, file: &mut ParsedFile) {
        if !self.header(file) {
            return;
        }
        self.module_decl(file);
        while !self.at_eof() {
            let item = self.item();
            file.items.push(item);
            file.items.append(&mut self.extra_items);
        }
    }

    /// Reads `grimble = "N";`; false when the file is refused whole.
    fn header(&mut self, file: &mut ParsedFile) -> bool {
        let start = self.peek().span;
        let ok = self.at_kw("grimble")
            && self.peek_n(1).tok == Tok::P(Punct::Eq)
            && matches!(self.peek_n(2).tok, Tok::Str(_))
            && self.peek_n(3).tok == Tok::P(Punct::Semi);
        if !ok {
            file.status = FileStatus::Refused("missing-version");
            file.diags.push(Diagnostic::new(
                "MDL007",
                start,
                "the file must start with the version header `grimble = \"2\";`",
            ));
            return false;
        }
        self.bump();
        self.bump();
        let Tok::Str(value) = self.bump().tok else {
            unreachable!("checked above");
        };
        let semi = self.bump();
        file.version = Some(VersionHeader {
            value: value.clone(),
            span: start.to(semi.span),
        });
        if value != SUPPORTED_MAJOR {
            file.status = FileStatus::Refused("unsupported-version");
            file.diags.push(Diagnostic::new(
                "MDL007",
                start.to(semi.span),
                format!("language major `{value}` is not read by this binary (it reads `{SUPPORTED_MAJOR}`)"),
            ));
            return false;
        }
        true
    }

    fn module_decl(&mut self, file: &mut ParsedFile) {
        let start = self.peek().span;
        let kind = if self.at_kw("module") {
            ModuleKind::Module
        } else if self.at_kw("part") {
            ModuleKind::PartOf
        } else {
            file.diags.push(Diagnostic::new(
                "MDL000",
                start,
                "expected `module NAME;` or `part of NAME;` after the version header",
            ));
            return;
        };
        let r = (|| -> PResult<ModuleDecl> {
            self.bump();
            if kind == ModuleKind::PartOf {
                self.expect_kw("of")?;
            }
            let name = self.name("a module name")?;
            let semi = self.expect_p(Punct::Semi)?;
            let id = self.id();
            let span = start.to(semi.span);
            self.register(id, span.start, span.end, span.end, None);
            Ok(ModuleDecl {
                id,
                kind,
                name,
                span,
            })
        })();
        match r {
            Ok(m) => file.module = Some(m),
            Err(e) => {
                self.hole_diag(&e);
                self.resync(false);
            }
        }
    }

    fn hole_diag(&mut self, e: &ParseErr) {
        self.holes += 1;
        self.diags
            .push(Diagnostic::new("MDL000", e.span, e.message.clone()));
    }

    /// Skips to the end of a broken statement: past a `;`, past a balanced `}` or before
    /// the `}` that closes the enclosing block (`in_block`).
    fn resync(&mut self, in_block: bool) {
        let mut depth = 0usize;
        loop {
            match &self.peek().tok {
                Tok::Eof => return,
                Tok::P(Punct::Semi) if depth == 0 => {
                    self.bump();
                    return;
                }
                Tok::P(Punct::LBrace) => {
                    depth += 1;
                    self.bump();
                }
                Tok::P(Punct::RBrace) => {
                    if depth == 0 {
                        if !in_block {
                            self.bump();
                        }
                        return;
                    }
                    depth -= 1;
                    self.bump();
                    if depth == 0 {
                        return;
                    }
                }
                _ => {
                    self.bump();
                }
            }
        }
    }

    // frob:ticket 01MAN76VDAR02EM75NCR67PVHD
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn item(&mut self) -> Item {
        let start_pos = self.pos;
        let start = self.peek().span;
        let Tok::Ident(word) = self.peek().tok.clone() else {
            return self.item_hole(start_pos, start, false, None);
        };
        let r = match word.as_str() {
            "include" | "use" => self.include().map(Item::Include),
            "extend" => self.extend().map(|e| Item::Entity(Box::new(e))),
            w if crate::plan::PLAN_HEADS.contains(&w) => {
                self.plan_item(w).map(|p| Item::Plan(Box::new(p)))
            }
            "never" => self
                .top_never()
                .map(|n| Item::Plan(Box::new(crate::plan::PlanItem::NeverUses(n)))),
            "accept" | "exempt" => self.top_exception().map(Item::Exception),
            w @ ("defer" | "hotfix" | "vmodel" | "namespace") => fail(
                start,
                crate::keywords::renamed_message(w).unwrap_or_default(),
            ),
            "ceiling" => self.ceiling().map(Item::Ceiling),
            "unit" => self.unit_alias().map(Item::Unit),
            "declare" => self.declare_attr().map(Item::Declare),
            "interface" => self.interface_decl().map(Item::Interface),
            "fn" => self.fn_decl().map(Item::Fn),
            "fail" => self.fail_decl().map(Item::Fail),
            w if fail_rule::NEAR_MISSES.contains(&w) => Self::assert_near_miss(w, start),
            "baseline" => fail(
                start,
                "`baseline` is never written in a .grmb file; pools live in the ratchet lock",
            ),
            "artifact" | "decision" => self
                .entity(EntityKind::Vmodel)
                .map(|e| Item::Entity(Box::new(e))),
            w => match EntityKind::from_keyword(w) {
                Some(k) => self.entity(k).map(|e| Item::Entity(Box::new(e))),
                None if self.at_misplaced_survives() => self.misplaced_survives(),
                None => fail(start, format!("unexpected `{w}`, expected an item")),
            },
        };
        match r {
            Ok(item) => item,
            Err(e) => self.item_hole(start_pos, start, false, Some(e)),
        }
    }

    fn item_hole(
        &mut self,
        start_pos: usize,
        start: Span,
        in_block: bool,
        e: Option<ParseErr>,
    ) -> Item {
        let e = e.unwrap_or_else(|| ParseErr {
            span: start,
            message: format!(
                "unexpected {}, expected an item",
                self.peek().tok.describe()
            ),
        });
        self.hole_diag(&e);
        if self.pos == start_pos {
            // Guarantee progress on a token that no item can start with.
            if self.at_p(Punct::RBrace) || self.at_p(Punct::Semi) {
                self.bump();
            }
        }
        self.resync(in_block);
        let end = self.prev_end().max(start.end);
        let id = self.id();
        let span = Span::new(start.start, end);
        self.register(id, span.start, span.end, span.end, None);
        Item::Hole {
            id,
            message: e.message,
            span,
        }
    }

    fn include(&mut self) -> PResult<Include> {
        let start = self.bump().span;
        let spelled_include = self.src[start.start..start.end] == *"include";
        if spelled_include {
            tracing::debug!("bridged `include` spelling of `use`; reporting MDL012");
            self.diags.push(Diagnostic::new(
                "MDL012",
                start,
                "`include` is a deprecated spelling; write `use` (grmb-spec 11.1)",
            ));
        }
        let path = self.string("an include path string")?;
        let mount = if self.eat_kw("as") {
            Some(self.ref_path("a mount prefix")?)
        } else {
            None
        };
        let outside = self.eat_kw("outside");
        let semi = self.expect_p(Punct::Semi)?;
        let id = self.id();
        let span = start.to(semi.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(Include {
            id,
            path,
            mount,
            outside,
            spelled_include,
            span,
        })
    }

    /// Parses `ceiling LEVEL { never uses ATOM, ATOM; }` (grmb-spec 2.8, language-v2.md 3).
    // frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
    fn ceiling(&mut self) -> PResult<crate::ast::Ceiling> {
        let start = self.bump().span;
        let level = self.any_ident("a trust level")?;
        if self.at_kw("forbids") {
            return fail(
                self.peek().span,
                "`ceiling LEVEL forbids ...` was replaced; write `ceiling LEVEL { never uses ATOM, ATOM; }` (language-v2.md 3.7)",
            );
        }
        self.expect_p(Punct::LBrace)?;
        let mut forbids = Vec::new();
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            if !(self.at_kw("never") && matches!(&self.peek_n(1).tok, Tok::Ident(n) if n == "uses"))
            {
                return self.unexpected("`never uses ATOM;`");
            }
            self.bump();
            self.bump();
            forbids.push(self.atom()?);
            while self.eat_p(Punct::Comma) {
                forbids.push(self.atom()?);
            }
            self.expect_p(Punct::Semi)?;
        }
        let close = self.expect_p(Punct::RBrace)?;
        let id = self.id();
        let span = start.to(close.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(crate::ast::Ceiling {
            id,
            level,
            forbids,
            span,
        })
    }

    /// Parses `unit NAME = [NUMBER] UNIT;` (units rank 7). The lexer reads the right side as a
    /// quantity token whose number is empty when none is written.
    // frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
    fn unit_alias(&mut self) -> PResult<crate::ast::UnitAlias> {
        let start = self.bump().span;
        let name = self.any_ident("an alias name")?;
        if !name.text.bytes().all(|b| b.is_ascii_alphabetic()) {
            return fail(
                name.span,
                format!(
                    "`{}` cannot name a unit: a unit symbol is ASCII letters only, so `3{}` could not be read",
                    name.text, name.text
                ),
            );
        }
        self.expect_p(Punct::Eq)?;
        let (number, unit) = match self.bump() {
            Token {
                tok: Tok::Quantity { number, unit },
                ..
            } => ((!number.is_empty()).then_some(number), unit),
            t => {
                return fail(
                    t.span,
                    format!(
                        "unexpected {}, expected a unit such as `req/s` or a scaled unit such as `14d`",
                        t.tok.describe()
                    ),
                );
            }
        };
        let semi = self.expect_p(Punct::Semi)?;
        let id = self.id();
        let span = start.to(semi.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(crate::ast::UnitAlias {
            id,
            name,
            number,
            unit,
            span,
        })
    }

    fn top_exception(&mut self) -> PResult<TopException> {
        let start = self.peek().span;
        let exception = self.exception()?;
        let semi = self.expect_p(Punct::Semi)?;
        let id = self.id();
        let span = start.to(semi.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(TopException {
            id,
            exception,
            span,
        })
    }

    // frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
    fn exception(&mut self) -> PResult<Exception> {
        let kw = self.bump();
        let Tok::Ident(word) = &kw.tok else {
            unreachable!("caller checked the keyword");
        };
        let kind = match word.as_str() {
            "accept" => ExcKind::Accept,
            _ => ExcKind::Exempt,
        };
        let rule = self.any_ident("a rule id")?;
        if !is_rule_token(&rule.text) {
            self.diags.push(Diagnostic::new(
                "MDL000",
                rule.span,
                format!(
                    "`{}` is not a rule id; rule ids are written in their id form such as `SYS004`, never as slug aliases",
                    rule.text
                ),
            ));
        }
        let on = if self.eat_kw("on") {
            Some(self.ref_path("an item name")?)
        } else {
            None
        };
        let member = if on.is_some() && self.at_p(Punct::LBracket) {
            Some(self.member_ref()?)
        } else {
            None
        };
        let mut attrs = self.exception_scope()?;
        let keys = self.key_vals()?;
        if let Some(k) = keys
            .iter()
            .find(|k| matches!(k.key.text.as_str(), "atom" | "at"))
        {
            return fail(
                k.key.span,
                format!(
                    "the `{}=` key was removed; write `accept RULE on ITEM for ATOM at \"SELECTOR\" ...` (language-v2.md 3.7)",
                    k.key.text
                ),
            );
        }
        attrs.extend(keys);
        Ok(Exception {
            kind,
            rule,
            on,
            member,
            attrs,
        })
    }

    /// `[X, Y]` or `[X]` after an `accept ... on C`: the nodes of one member of a `where` claim or of a family.
    // frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
    // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
    fn member_ref(&mut self) -> PResult<Vec<RefPath>> {
        self.expect_p(Punct::LBracket)?;
        let mut ends = vec![self.ref_path("a node name")?];
        if self.eat_p(Punct::Comma) {
            ends.push(self.ref_path("a node name")?);
        }
        self.expect_p(Punct::RBracket)?;
        Ok(ends)
    }

    /// `[for ATOM | for PART] [at "SEL"]` of an exception, folded into the `atom`, `part` and `at`
    /// attributes the checkers read (language-v2.md 3.6).
    // frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
    fn exception_scope(&mut self) -> PResult<Vec<KeyVal>> {
        let mut attrs = Vec::new();
        if self.eat_kw("for") {
            let t = self.peek().clone();
            let (key, value) = match &t.tok {
                Tok::Ident(w) if matches!(w.as_str(), "sends" | "returns" | "outage") => {
                    self.bump();
                    ("part", Value::Ident(w.clone()))
                }
                Tok::Str(_) => ("atom", Value::Str(self.string("an atom")?.value)),
                Tok::P(Punct::Star) => {
                    self.bump();
                    ("atom", Value::Str("*".to_owned()))
                }
                _ => ("atom", Value::Str(self.atom()?.written())),
            };
            attrs.push(KeyVal {
                key: Ident {
                    text: key.to_owned(),
                    raw: false,
                    span: t.span,
                },
                value: Spanned {
                    value,
                    span: t.span.to(self.toks[self.pos.saturating_sub(1)].span),
                },
            });
        }
        if self.at_kw("at") {
            let at = self.bump().span;
            let site = self.string("a quoted selector after `at`")?;
            attrs.push(KeyVal {
                key: Ident {
                    text: "at".to_owned(),
                    raw: false,
                    span: at,
                },
                value: Spanned {
                    value: Value::Str(site.value),
                    span: site.span,
                },
            });
        }
        Ok(attrs)
    }

    // ----- entities -----

    // frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
    // frob:ticket 01MA0FR9DTDBQ4PN7T8NW3GA4X
    // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
    fn entity(&mut self, kind: EntityKind) -> PResult<Entity> {
        let head = self.bump();
        let start = head.span;
        let is_artifact = matches!(&head.tok, Tok::Ident(w) if w == "artifact");
        let name = self.name("an item name")?;
        let header = if kind == EntityKind::Vmodel {
            if is_artifact {
                self.expect_p(Punct::Colon)?;
                Header::Artifact {
                    level: self.any_ident("a level")?,
                }
            } else {
                Header::Decision
            }
        } else {
            self.header_of(kind)?
        };
        let mut clauses = Vec::new();
        let (head_end, close_at, end);
        // frob:ticket 01M6CFZKEKAJM0YF9FB5820W3Y
        if (matches!(kind, EntityKind::Boundary | EntityKind::Node) || is_artifact)
            && self.at_p(Punct::Semi)
        {
            let semi = self.bump();
            head_end = semi.span.end;
            close_at = None;
            end = semi.span.end;
        } else {
            let open = self.expect_p(Punct::LBrace)?;
            head_end = open.span.end;
            self.in_link = kind == EntityKind::Link;
            self.clauses(&mut clauses);
            self.in_link = false;
            let close = self.expect_p(Punct::RBrace)?;
            close_at = Some(close.span.start);
            end = close.span.end;
        }
        let id = self.id();
        let span = Span::new(start.start, end);
        self.register(id, span.start, head_end, end, close_at);
        Ok(Entity {
            id,
            kind,
            extension: false,
            target: RefPath {
                rooted: false,
                segments: vec![name.text.clone()],
                span: name.span,
            },
            name,
            header,
            clauses,
            span,
        })
    }

    // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
    // frob:ticket 01MB96J9FHX1171H98636V9TEN
    fn header_of(&mut self, kind: EntityKind) -> PResult<Header> {
        match kind {
            EntityKind::Link => {
                self.expect_p(Punct::Colon)?;
                let mechanism = self.any_ident("a link mechanism")?;
                if !crate::ast::LINK_MECHANISMS.contains(&mechanism.text.as_str()) {
                    return fail(
                        mechanism.span,
                        format!(
                            "`{}` is not a link mechanism; one of {} (links.md 3.1)",
                            mechanism.text,
                            crate::ast::LINK_MECHANISMS.join(", ")
                        ),
                    );
                }
                Ok(Header::Link { mechanism })
            }
            EntityKind::Node => {
                if self.eat_p(Punct::Colon) {
                    let trust = self.any_ident("a trust level")?;
                    Ok(Header::Node { trust: Some(trust) })
                } else {
                    Ok(Header::Node { trust: None })
                }
            }
            EntityKind::Flow => {
                self.expect_p(Punct::Colon)?;
                let from = self.ref_path("a node name")?;
                let verb = self.flow_verb()?;
                let to = self.ref_path("a node name")?;
                Ok(Header::Flow { verb, from, to })
            }
            EntityKind::Boundary => {
                let direction = if self.eat_kw("endorse") {
                    Direction::Endorse
                } else if self.eat_kw("declassify") {
                    Direction::Declassify
                } else {
                    return self.unexpected("`endorse` or `declassify`");
                };
                let flow = self.ref_path("a flow name")?;
                let part = if self.eat_kw("for") {
                    let p = self.any_ident("`sends` or `returns`")?;
                    if !matches!(p.text.as_str(), "sends" | "returns") {
                        return fail(p.span, "a boundary part is `sends` or `returns`");
                    }
                    Some(p)
                } else {
                    None
                };
                self.expect_p(Punct::Colon)?;
                let from = self.any_ident("a lattice element")?;
                self.expect_p(Punct::Arrow)?;
                let to = self.any_ident("a lattice element")?;
                if self.at_kw("when") {
                    return fail(
                        self.peek().span,
                        crate::keywords::renamed_message("when").unwrap_or_default(),
                    );
                }
                let mut via = Vec::new();
                if self.eat_kw("via") {
                    loop {
                        self.stop_at_comma = true;
                        let sel = self.selector_to(false);
                        self.stop_at_comma = false;
                        via.push(sel?);
                        if !self.eat_p(Punct::Comma) {
                            break;
                        }
                    }
                }
                Ok(Header::Boundary {
                    direction,
                    flow,
                    part,
                    from,
                    to,
                    via,
                })
            }
            _ => Ok(Header::None),
        }
    }

    // frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
    fn extend(&mut self) -> PResult<Entity> {
        let start = self.bump().span;
        let kw = self.any_ident("an item kind keyword")?;
        let Some(kind) = EntityKind::from_keyword(&kw.text) else {
            let why = match kw.text.as_str() {
                "artifact" | "decision" => {
                    format!("an `{}` is not extended; edit its own item", kw.text)
                }
                w => crate::keywords::renamed_message(w)
                    .unwrap_or_else(|| format!("`{w}` is not an item kind")),
            };
            return fail(kw.span, why);
        };
        let target = self.ref_path("an item name")?;
        let open = self.expect_p(Punct::LBrace)?;
        let mut clauses = Vec::new();
        self.clauses(&mut clauses);
        let close = self.expect_p(Punct::RBrace)?;
        let id = self.id();
        let span = start.to(close.span);
        self.register(
            id,
            span.start,
            open.span.end,
            span.end,
            Some(close.span.start),
        );
        let last = target.segments.last().cloned().unwrap_or_default();
        Ok(Entity {
            id,
            kind,
            extension: true,
            name: Ident {
                text: last,
                raw: false,
                span: target.span,
            },
            target,
            header: Header::None,
            clauses,
            span,
        })
    }

    fn clauses(&mut self, out: &mut Vec<Clause>) {
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            let start_pos = self.pos;
            let start = self.peek().span;
            match self.clause() {
                Ok(c) => {
                    let (span, extra) = (c.span, std::mem::take(&mut self.extra));
                    out.push(c);
                    for kind in extra {
                        let id = self.id();
                        self.register(id, span.start, span.end, span.end, None);
                        out.push(Clause { id, kind, span });
                    }
                }
                Err(e) => {
                    self.hole_diag(&e);
                    if self.pos == start_pos && self.at_p(Punct::Semi) {
                        self.bump();
                    }
                    self.resync(true);
                    let span = Span::new(start.start, self.prev_end().max(start.end));
                    let id = self.id();
                    self.register(id, span.start, span.end, span.end, None);
                    out.push(Clause {
                        id,
                        kind: ClauseKind::Hole(e.message),
                        span,
                    });
                }
            }
            if self.pos == start_pos && !self.at_p(Punct::RBrace) && !self.at_eof() {
                self.bump();
            }
        }
    }

    /// The verb of a flow head; an arrow or a near-miss verb is an MDL000 with its fix line
    /// (language-v2.md 3.7).
    // frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
    fn flow_verb(&mut self) -> PResult<FlowVerb> {
        let t = self.peek().clone();
        if t.tok == Tok::P(Punct::Arrow) {
            return fail(t.span, crate::keywords::flow_arrow_message());
        }
        if let Tok::Ident(w) = &t.tok {
            if let Some(verb) = FlowVerb::from_keyword(w) {
                self.bump();
                let next = self.peek().clone();
                if matches!(&next.tok, Tok::Ident(n) if n == "from" || n == "to") {
                    return fail(
                        next.span,
                        crate::keywords::flow_verb_message(w).unwrap_or_default(),
                    );
                }
                return Ok(verb);
            }
            let two = match &self.peek_n(1).tok {
                Tok::Ident(n) if n == "from" || n == "to" => format!("{w} {n}"),
                _ => w.clone(),
            };
            if let Some(msg) = crate::keywords::flow_verb_message(&two)
                .or_else(|| crate::keywords::flow_verb_message(w))
            {
                return fail(t.span, msg);
            }
        }
        self.unexpected("`calls`, `reads` or `writes`")
    }

    /// `sends LABEL [contract NAME]` / `returns LABEL [contract NAME]` after the keyword.
    // frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
    fn flow_label(&mut self) -> PResult<FlowLabel> {
        let label = self.any_ident("a label")?;
        let contract = if self.eat_kw("contract") {
            Some(self.ref_path("a contract name")?)
        } else {
            None
        };
        Ok(FlowLabel { label, contract })
    }

    fn clause(&mut self) -> PResult<Clause> {
        let start = self.peek().span;
        let Tok::Ident(word) = self.peek().tok.clone() else {
            return self.unexpected("a clause keyword");
        };
        let kind = self.clause_kind(&word, start)?;
        let semi = self.expect_p(Punct::Semi)?;
        let id = self.id();
        let span = start.to(semi.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(Clause { id, kind, span })
    }

    #[allow(
        clippy::too_many_lines,
        reason = "a flat dispatch with one arm per clause keyword (grmb-spec 4)"
    )]
    // frob:ticket 01M9XFK6WXJPFRWZAFFQFSQZ9J
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    // frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
    // frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
    // frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
    // frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn clause_kind(&mut self, word: &str, start: Span) -> PResult<ClauseKind> {
        if let Some(kind) = LinkKind::ALL.into_iter().find(|k| k.keyword() == word) {
            self.bump();
            let target = self.ref_path("a vmodel name")?;
            let because = self.because_opt()?;
            return Ok(ClauseKind::Link(Link {
                kind,
                target,
                because,
            }));
        }
        let from = self.pos;
        if let Some(kind) = self.relation_clause(word)? {
            return Ok(kind);
        }
        if matches!(&self.peek_n(1).tok, Tok::Ident(n) if n == "flows") {
            let a = self.ref_path("a node name")?;
            self.expect_kw("flows")?;
            self.expect_kw("to")?;
            let b = self.ref_path("a node name")?;
            return Ok(ClauseKind::What(ClaimWhat::Reach(a, b)));
        }
        if let Some(kind) = self.plan_fact(word, from)? {
            return Ok(kind);
        }
        self.bump();
        Ok(match word {
            "alias" => ClauseKind::Alias(self.name("an alias")?),
            "renamed_from" => ClauseKind::RenamedFrom(self.name("a former name")?),
            "attr" => {
                let key = self.name("an attribute key")?;
                let value = if self.eat_p(Punct::Eq) {
                    Some(self.value()?)
                } else {
                    None
                };
                ClauseKind::Attr { key, value }
            }
            "accept" => {
                self.pos -= 1;
                ClauseKind::Exception(self.exception()?)
            }
            // The rule form of `exempt` (a rule id follows); the atom form is the template exemption.
            "exempt" if matches!(&self.peek().tok, Tok::Ident(n) if is_rule_token(n)) => {
                self.pos -= 1;
                ClauseKind::Exception(self.exception()?)
            }
            "kind" => ClauseKind::Kind(self.any_ident("a kind")?),
            "implements" => ClauseKind::Implements(self.any_ident("an interface name")?),
            "clearance" => ClauseKind::Clearance(self.any_ident("a label")?),
            "owns" => ClauseKind::Owns(self.selector()?),
            "surface" => ClauseKind::Surface(self.selector()?),
            "config" => ClauseKind::Config(self.selector()?),
            "unit" => ClauseKind::Unit(self.selector()?),
            "from" if self.in_link => ClauseKind::LinkFrom(self.selector()?),
            "to" if self.in_link => ClauseKind::LinkTo(self.selector()?),
            "key" if self.in_link => ClauseKind::LinkKey(self.string("a key string")?),
            "stands_for" => ClauseKind::StandsFor(self.stands_for()?),
            "may" => self.may(from)?,
            "callback" => self.callback()?,
            "use" => ClauseKind::Use(self.name("a policy name")?),
            "offers" => self.offers(from)?,
            "ships" => {
                self.expect_kw("with")?;
                ClauseKind::ShipsWith(self.ref_list("a node name")?)
            }
            "key" => ClauseKind::NodeKey(self.string("a key string")?),
            "needs" => self.node_unbuilt(word, from)?,
            "only" => self.only_clause()?,
            "exempt" => {
                let atom = self.atom()?;
                if self.at_kw("for") {
                    return fail(
                        self.peek().span,
                        "`exempt ATOM at SELECTOR` was respelled; write `exempt ATOM at SELECTOR because=\"WHY\"` (language-v2.md 3.7)",
                    );
                }
                let selector = if self.eat_kw("at") {
                    Some(self.selector_to(true)?)
                } else {
                    None
                };
                let attrs = self.key_vals()?;
                ClauseKind::Excuse(TemplateExcuse {
                    atom,
                    selector,
                    attrs,
                })
            }
            "sends" => ClauseKind::Sends(self.flow_label()?),
            "returns" => ClauseKind::Returns(self.flow_label()?),
            "rate" => ClauseKind::Quantity(QuantKey::Rate, self.quantity()?),
            "age" => ClauseKind::Quantity(QuantKey::Age, self.quantity()?),
            "size" => ClauseKind::Quantity(QuantKey::Size, self.quantity()?),
            "shape" => ClauseKind::Shape(self.selector()?),
            "versioning" => ClauseKind::Versioning(Versioning {
                attrs: self.versioning_keys()?,
            }),
            "never" if self.never_relation_ahead() => {
                let a = self.ref_path("a node name")?;
                let a_iface = self.bound_iface()?;
                // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
                if let Some(i) = a_iface.clone()
                    && self.at_kw("uses")
                {
                    return Ok(ClauseKind::What(self.family_uses(&a, i)?));
                }
                let depends = self.at_kw("depends");
                if depends {
                    self.bump();
                    self.expect_kw("on")?;
                } else {
                    self.expect_kw("flows")?;
                    self.expect_kw("to")?;
                }
                let b = self.ref_path("a node name")?;
                let b_iface = self.bound_iface()?;
                // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
                if depends
                    && b_iface.is_none()
                    && Self::is_fixed_end(&b, a_iface.is_some())
                    && let Some(i) = a_iface.clone()
                {
                    return Ok(ClauseKind::What(self.family_tail(
                        &a,
                        i,
                        crate::ast::FamilyEnd::Depends(b),
                    )?));
                }
                if self.at_kw("where") {
                    return Ok(ClauseKind::What(self.where_claim(
                        depends,
                        (&a, &b),
                        (a_iface, b_iface),
                    )?));
                }
                if let Some(i) = a_iface.or(b_iface) {
                    return fail(
                        i.span,
                        "`: INTERFACE` binds a claim variable, so it is written only in a `where` claim, `never A: I depends on B: J where attr K of A < attr K of B`; see `grimble explain where`",
                    );
                }
                if depends && self.at_kw("except") {
                    return fail(
                        self.peek().span,
                        "`never A depends on B except via C` was respelled; write `A depends on B only via C;` (language-v2.md 3.7)",
                    );
                }
                ClauseKind::What(if depends {
                    ClaimWhat::Depends(a, b)
                } else {
                    ClaimWhat::Noflow(a, b)
                })
            }
            "never" if self.at_kw("uses") => {
                self.bump();
                self.never_uses()?
            }
            "never" => {
                let subject = self.ref_path("a node name")?;
                // frob:ticket 01MBASZ4RBR62CH1JV30BG3Z5F
                if !self.at_kw("uses") {
                    let t = self.peek();
                    return fail(
                        t.span,
                        format!(
                            "here: after `never {}`; wants: `flows to B`, `depends on B` or `uses CAPABILITY`; got: {}; fix: write `never {} flows to B;`, `never {} depends on B;` or `never {} uses CAPABILITY;`",
                            subject.written(),
                            t.tok.describe(),
                            subject.written(),
                            subject.written(),
                            subject.written(),
                        ),
                    );
                }
                self.bump();
                let atom = self.atom()?;
                let GrantArgs { args, slots } = self.grant_args()?;
                // frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
                let except_via = if self.at_kw("except") {
                    Some(self.never_except()?)
                } else {
                    None
                };
                ClauseKind::What(ClaimWhat::Never {
                    subject,
                    atom,
                    args,
                    slots,
                    except_via,
                })
            }
            "bound" => {
                let metric = self.any_ident("a metric")?;
                if let Some(msg) = crate::keywords::bound_metric_message(&metric.text) {
                    return fail(metric.span, msg);
                }
                let target = self.ref_path("a node or flow name")?;
                self.expect_p(Punct::Le)?;
                let limit = self.quantity()?;
                ClauseKind::What(ClaimWhat::Bound {
                    metric,
                    target,
                    limit,
                })
            }
            // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
            "assumed"
                if matches!(self.peek().tok, Tok::Str(_))
                    || (self.peek().tok.is_word() && matches!(self.peek_n(1).tok, Tok::Str(_))) =>
            {
                // `assumed NAME "STATEMENT" ...;` names the assumption (system level, language-v3-exploration.md 3)
                let name = if self.peek().tok.is_word() {
                    Some(self.name("an assumption name")?)
                } else {
                    None
                };
                let statement = self.string_joined("a statement string")?;
                let on = if self.eat_kw("on") {
                    Some(self.ref_path("a node name")?)
                } else {
                    None
                };
                let attrs = self.key_vals()?;
                ClauseKind::What(ClaimWhat::Assumed {
                    name,
                    statement,
                    on,
                    attrs,
                })
            }
            "assumed" => ClauseKind::Assumed(self.key_vals()?),
            "evidence" => {
                tracing::debug!(span = %start, "bridged `evidence` clause; reporting MDL012");
                self.diags.push(Diagnostic::new(
                    "MDL012",
                    start,
                    "`evidence tests`/`evidence ref` is a deprecated spelling; write `verified_by` (grmb-spec 8.3, 11.1)",
                ));
                if self.eat_kw("tests") {
                    ClauseKind::Evidence(Evidence::Tests(self.selector()?))
                } else if self.eat_kw("ref") {
                    ClauseKind::Evidence(Evidence::Ref(self.string("a symref string")?))
                } else {
                    return self.unexpected("`tests` or `ref`");
                }
            }
            "verified_by" => {
                if self.at_kw("manual") {
                    return fail(start, crate::keywords::removed_manual_message());
                }
                let sel = self.selector_for()?;
                if self.at_kw("for") {
                    return self.verified_part(from, sel);
                }
                ClauseKind::Evidence(Evidence::VerifiedBy(sel))
            }
            "ref" => ClauseKind::Ref(self.string("a symref string")?),
            "version" => ClauseKind::Version(self.string("a version string")?),
            "digest" => ClauseKind::Digest(self.string("a digest string")?),
            // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
            "critical" => ClauseKind::Critical,
            "baseline" => {
                return fail(
                    start,
                    "`baseline` is never written in a .grmb file; pools live in the ratchet lock",
                );
            }
            other => {
                return fail(
                    start,
                    crate::keywords::where_near_miss(other)
                        .or_else(|| crate::keywords::renamed_message(other))
                        .unwrap_or_else(|| format!("unexpected `{other}`, expected a clause")),
                );
            }
        })
    }

    // frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
    /// `where attr K of V1 CMP attr K of V2` after `never A depends on B` / `never A flows to B`
    /// (claim-compaction.md 4.1). The variables and the shared key are checked where the model is
    /// (MDL009); the near misses of 4.7 are refused here with their fix line.
    fn where_claim(
        &mut self,
        depends: bool,
        (a, b): (&RefPath, &RefPath),
        (subject_iface, object_iface): (Option<Ident>, Option<Ident>),
    ) -> PResult<ClaimWhat> {
        self.bump();
        let var = |p: &RefPath| Ident {
            text: p.segments.join("."),
            raw: false,
            span: p.span,
        };
        let expr = self.where_expr()?;
        if let Tok::Ident(w) = self.peek().tok.clone()
            && let Some(msg) = crate::keywords::where_exception_message(&w)
        {
            return fail(self.peek().span, msg);
        }
        let (subject, object) = (var(a), var(b));
        // One comparison of one key between two variables keeps the fields of the original form (claim-compaction.md 4.1).
        if let ExprKind::Cmp(cmp, l, r) = &expr.kind
            && let (ExprKind::Attr(lk, lv), ExprKind::Attr(rk, rv)) = (&l.kind, &r.kind)
            && lk.text == rk.text
        {
            return Ok(ClaimWhat::Where {
                depends,
                subject,
                object,
                key: lk.clone(),
                cmp: *cmp,
                lhs: lv.clone(),
                rhs: rv.clone(),
                subject_iface,
                object_iface,
                expr: None,
            });
        }
        Ok(ClaimWhat::Where {
            depends,
            key: Ident {
                text: String::new(),
                raw: false,
                span: expr.span,
            },
            cmp: CmpOp::Eq,
            lhs: subject.clone(),
            rhs: object.clone(),
            subject,
            object,
            subject_iface,
            object_iface,
            expr: Some(Box::new(expr)),
        })
    }

    // frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
    /// Whether the clause after `never` is a `never A [: I] depends on | flows to B [: J]` claim.
    fn never_relation_ahead(&self) -> bool {
        let rel = |n: usize| matches!(&self.peek_n(n).tok, Tok::Ident(w) if w == "flows" || w == "depends");
        // frob:ticket 01MBASZ4RBR62CH1JV30BG3Z5F
        // the subject may be a dotted path (`never A.B flows to C`); skip it before looking at the verb
        let mut n = 2;
        while matches!(self.peek_n(n - 1).tok, Tok::P(Punct::Dot))
            && matches!(self.peek_n(n).tok, Tok::Ident(_))
        {
            n += 2;
        }
        let uses = |n: usize| matches!(&self.peek_n(n).tok, Tok::Ident(w) if w == "uses");
        rel(n - 1)
            || (matches!(self.peek_n(n - 1).tok, Tok::P(Punct::Colon))
                && (rel(n + 1) || uses(n + 1)))
    }

    // frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
    /// The `: INTERFACE` after a claim variable, when written.
    fn bound_iface(&mut self) -> PResult<Option<Ident>> {
        if !self.eat_p(Punct::Colon) {
            return Ok(None);
        }
        Ok(Some(self.name("an interface name")?))
    }

    // frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
    /// The comparison of a `where` claim: `<`, `<=`, `=` or `!=`; `>` and `>=` name the swapped form.
    fn where_cmp(&mut self) -> PResult<CmpOp> {
        let t = self.peek().clone();
        let op = match t.tok {
            Tok::P(Punct::Lt) => CmpOp::Lt,
            Tok::P(Punct::Le) => CmpOp::Le,
            Tok::P(Punct::Eq) => CmpOp::Eq,
            Tok::P(Punct::Ne) => CmpOp::Ne,
            Tok::P(Punct::Gt | Punct::Ge) => {
                let (from, to) = if t.tok == Tok::P(Punct::Gt) {
                    (">", "<")
                } else {
                    (">=", "<=")
                };
                return fail(
                    t.span,
                    format!(
                        "`{from}` is not a `where` comparison; swap the operands and write `{to}`, for example `attr layer of B {to} attr layer of A`; see `grimble explain where`"
                    ),
                );
            }
            _ => return self.unexpected("`<`, `<=`, `=` or `!=`"),
        };
        self.bump();
        Ok(op)
    }

    fn because_opt(&mut self) -> PResult<Option<Spanned<String>>> {
        if !self.at_kw("because") {
            return Ok(None);
        }
        let kv = self.key_vals()?;
        match kv.into_iter().next() {
            Some(KeyVal {
                value:
                    Spanned {
                        value: Value::Str(s),
                        span,
                    },
                ..
            }) => Ok(Some(Spanned { value: s, span })),
            _ => self.unexpected("`because=\"...\"`"),
        }
    }

    /// The optional parenthesised arguments of a grant or provider: positional strings
    /// (`"api.example.com"`) or named slots (`NAME` + separator + value)
    /// (never mixed). The named form lowers to the canonical patterns the checkers read.
    // frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
    fn grant_args(&mut self) -> PResult<GrantArgs> {
        let mut args = Vec::new();
        let mut slots: Vec<GrantSlot> = Vec::new();
        if self.eat_p(Punct::LParen) {
            while !self.at_p(Punct::RParen) {
                if self.peek().tok.is_word() {
                    let name = self.any_ident("a slot name")?;
                    self.expect_p(crate::lex::SLOT_SEP_PUNCT)?;
                    let t = self.peek().clone();
                    let value = match &t.tok {
                        Tok::Str(_) => crate::args::SlotArg::Str(self.string("a string")?.value),
                        Tok::Number(n) => {
                            self.bump();
                            match n.parse::<u16>() {
                                Ok(p) if p >= 1 => crate::args::SlotArg::Port(p),
                                _ => {
                                    return fail(t.span, "a port is a number in 1..65535");
                                }
                            }
                        }
                        _ => return self.unexpected("a quoted value or a port number"),
                    };
                    slots.push(GrantSlot {
                        name,
                        value,
                        value_span: t.span,
                    });
                } else {
                    if !slots.is_empty() {
                        return fail(
                            self.peek().span,
                            "a grant is all positional strings or all named `NAME=value` slots, not both",
                        );
                    }
                    args.push(self.string("a string argument or a `NAME=value` slot")?);
                }
                if !args.is_empty() && !slots.is_empty() {
                    return fail(
                        slots[0].name.span,
                        "a grant is all positional strings or all named `NAME=value` slots, not both",
                    );
                }
                if !self.eat_p(Punct::Comma) {
                    break;
                }
            }
            self.expect_p(Punct::RParen)?;
        }
        if !slots.is_empty() {
            let named: Vec<(String, crate::args::SlotArg)> = slots
                .iter()
                .map(|s| (s.name.text.clone(), s.value.clone()))
                .collect();
            let first = slots[0].name.span;
            let lowered = match crate::args::lower_slots(&named) {
                Ok(l) => l,
                Err(why) => return fail(first, why),
            };
            args = lowered
                .into_iter()
                .map(|value| Spanned { value, span: first })
                .collect();
        }
        Ok(GrantArgs { args, slots })
    }

    /// `(ARG, ...)` of an `except ATOM`: each ARG is `"str"` or `NAME="str"`.
    // frob:ticket 01M9Y3MYD9R3H1GYDWVBH5Q5FE
    fn forbid_args(&mut self) -> PResult<Vec<ForbidArg>> {
        let mut args = Vec::new();
        if self.eat_p(Punct::LParen) {
            while !self.at_p(Punct::RParen) {
                let name = if self.peek().tok.is_word() {
                    let n = self.any_ident("an argument name")?;
                    self.expect_p(crate::lex::SLOT_SEP_PUNCT)?;
                    Some(n)
                } else {
                    None
                };
                let value = self.string("a string argument")?;
                args.push(ForbidArg { name, value });
                if !self.eat_p(Punct::Comma) {
                    break;
                }
            }
            self.expect_p(Punct::RParen)?;
        }
        Ok(args)
    }

    /// `offers ATOM[(ARGS)] via SEL [because=..]` (capabilities.md 5.3); `offers DIM = V` is the
    /// distributed-stacks offer, parsed and refused as not built.
    // frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    fn offers(&mut self, from: usize) -> PResult<ClauseKind> {
        let eq = |n: usize| self.peek_n(n).tok == Tok::P(Punct::Eq);
        let named_dim = self.peek_n(1).tok == Tok::P(Punct::LParen)
            && self.peek_n(3).tok == Tok::P(Punct::RParen)
            && eq(4);
        let retention = matches!(&self.peek().tok, Tok::Ident(w) if w == "retention");
        let backup = named_dim && matches!(&self.peek_n(2).tok, Tok::Ident(w) if w == "backup");
        if retention && (eq(1) || backup) {
            for _ in 0..if backup { 5 } else { 2 } {
                self.bump();
            }
            let quantity = self.quantity()?;
            return Ok(ClauseKind::Retention { backup, quantity });
        }
        if eq(1) || named_dim {
            return self.node_unbuilt("offers", from);
        }
        let atom = self.atom()?;
        let GrantArgs { args, slots } = self.grant_args()?;
        if !self.eat_kw("via") {
            return self.unexpected("`via`");
        }
        let via = self.selector_to(true)?;
        let attrs = self.key_vals()?;
        Ok(ClauseKind::Provides(Provides {
            atom,
            args,
            slots,
            via,
            attrs,
        }))
    }

    /// `never uses ATOM[, ATOM] [except via SEL | except ATOM[(ARGS)]] [at SEL] [because=..]`
    /// after `never uses` (capabilities.md 8.1, language-v2.md 3); a list expands into one
    /// clause per atom and takes no tail.
    // frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
    // frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
    fn never_uses(&mut self) -> PResult<ClauseKind> {
        let atom = self.atom()?;
        if self.at_p(Punct::Comma) {
            while self.eat_p(Punct::Comma) {
                let more = self.atom()?;
                self.extra.push(ClauseKind::Forbid(Box::new(Forbid {
                    atom: more,
                    except: None,
                    at: None,
                    attrs: Vec::new(),
                })));
            }
            return Ok(ClauseKind::Forbid(Box::new(Forbid {
                atom,
                except: None,
                at: None,
                attrs: Vec::new(),
            })));
        }
        let except = if self.eat_kw("except") {
            if self.eat_kw("via") {
                self.stop_at_at = true;
                let sel = self.selector_to(true);
                self.stop_at_at = false;
                Some(ForbidExcept::Via(sel?))
            } else {
                let atom = self.atom()?;
                let args = self.forbid_args()?;
                Some(ForbidExcept::Atom { atom, args })
            }
        } else {
            None
        };
        let at = if self.eat_kw("at") {
            Some(self.selector_to(true)?)
        } else {
            None
        };
        let attrs = self.key_vals()?;
        Ok(ClauseKind::Forbid(Box::new(Forbid {
            atom,
            except,
            at,
            attrs,
        })))
    }

    /// `callback PARAM bound ATOM {, ATOM} | none at SEL [because=..]` after `callback`
    /// (callback-bounds.md): the declared effect bound of a function-typed parameter.
    // frob:ticket 01MA47BVQD5JWEAD49N429W1R8
    fn callback(&mut self) -> PResult<ClauseKind> {
        let param = self.any_ident("a parameter name")?;
        self.expect_kw("bound")?;
        let mut atoms = Vec::new();
        if matches!(&self.peek().tok, Tok::Ident(n) if n == "none") {
            self.bump();
        } else {
            atoms.push(self.atom()?);
            while self.eat_p(Punct::Comma) {
                atoms.push(self.atom()?);
            }
        }
        if !self.at_kw("at") {
            return self.unexpected("`at SELECTOR` naming the function");
        }
        self.bump();
        let at = self.selector_to(true)?;
        let attrs = self.key_vals()?;
        Ok(ClauseKind::Callback(Callback {
            param,
            atoms,
            at,
            attrs,
        }))
    }

    /// `may ATOM[(ARGS)] [at SEL] [because=..]`; `via SEL` is parsed and refused as not built (L10).
    // frob:ticket 01M9NKGBG2X21KP398BXMK56X3
    // frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
    fn may(&mut self, from: usize) -> PResult<ClauseKind> {
        let atom = self.atom()?;
        let GrantArgs { args, slots } = self.grant_args()?;
        let at = if self.eat_kw("at") {
            Some(self.selector_to(true)?)
        } else {
            None
        };
        if self.at_kw("via") {
            self.bump();
            self.selector_to(true)?;
            self.key_vals()?;
            return Ok(self.unbuilt(from, "may via", "L10"));
        }
        let attrs = self.key_vals()?;
        Ok(ClauseKind::May(May {
            atom,
            args,
            slots,
            at,
            attrs,
        }))
    }
}

/// True for a rule token `[A-Z]+[0-9]+`.
pub fn is_rule_token(s: &str) -> bool {
    let letters = s.bytes().take_while(u8::is_ascii_uppercase).count();
    letters > 0 && letters < s.len() && s.bytes().skip(letters).all(|b| b.is_ascii_digit())
}

/// Position lookups over the registered targets, so binding a comment is a search, not a scan of
/// every target (a file of N comments and N targets must not cost N squared).
struct AttachIndex {
    /// Every `end` and `head_end`, ordered by position then registration order: `(anchor, id)`.
    anchors: Vec<(usize, usize)>,
    /// For each start offset the id of the outermost target (the last of equal ends) there.
    by_start: BTreeMap<usize, (usize, usize)>,
    /// For each closing `}` offset the first target it closes.
    by_close: BTreeMap<usize, usize>,
    /// Target indices by start ascending, outer before inner, earlier registration innermost.
    nesting: Vec<usize>,
}

impl AttachIndex {
    fn new(targets: &[Target]) -> Self {
        let mut anchors: Vec<(usize, usize, usize)> = Vec::with_capacity(targets.len() * 2);
        let mut by_start: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
        let mut by_close = BTreeMap::new();
        for (i, t) in targets.iter().enumerate() {
            anchors.push((t.end, i, t.id));
            anchors.push((t.head_end, i, t.id));
            let slot = by_start.entry(t.start).or_insert((t.end, t.id));
            if t.end >= slot.0 {
                *slot = (t.end, t.id);
            }
            if let Some(close) = t.close {
                by_close.entry(close).or_insert(t.id);
            }
        }
        anchors.sort_by_key(|&(anchor, i, _)| (anchor, i));
        let mut nesting: Vec<usize> = (0..targets.len()).collect();
        nesting.sort_by_key(|&i| {
            (
                targets[i].start,
                std::cmp::Reverse(targets[i].end),
                std::cmp::Reverse(i),
            )
        });
        Self {
            anchors: anchors.into_iter().map(|(a, _, id)| (a, id)).collect(),
            by_start,
            by_close,
            nesting,
        }
    }

    /// Rule 2 of grmb-spec 8.1: the item whose `;` or opening `{` ends closest before `c` on its
    /// line (the first registered when several end at the same place).
    fn trailing(&self, c: &Comment, src: &str) -> Option<usize> {
        let upto = self.anchors.partition_point(|&(a, _)| a <= c.span.start);
        let nearest = self.anchors.get(upto.checked_sub(1)?)?.0;
        let same_line = src
            .get(nearest..c.span.start)
            .is_some_and(|gap| !gap.contains('\n'));
        let first = self.anchors.partition_point(|&(a, _)| a < nearest);
        same_line.then(|| self.anchors[first].1)
    }

    /// Rules 1 and 3 of grmb-spec 8.1: the outermost item starting at the next token, or the
    /// item whose closing `}` is the next token.
    fn leading(&self, next: &Token) -> Option<usize> {
        let at = next.span.start;
        self.by_start.get(&at).map(|&(_, id)| id).or_else(|| {
            (next.tok == Tok::P(Punct::RBrace))
                .then(|| self.by_close.get(&at).copied())
                .flatten()
        })
    }
}

/// The innermost target around a comment: comments arrive in source order, so one stack of the
/// still-open targets answers every query (targets nest like the syntax tree they came from).
struct Enclosing<'a> {
    targets: &'a [Target],
    nesting: &'a [usize],
    next: usize,
    open: Vec<usize>,
}

impl<'a> Enclosing<'a> {
    fn new(targets: &'a [Target], nesting: &'a [usize]) -> Self {
        Self {
            targets,
            nesting,
            next: 0,
            open: Vec::new(),
        }
    }

    fn innermost(&mut self, c: &Comment) -> Option<usize> {
        while let Some(&i) = self.nesting.get(self.next) {
            if self.targets[i].start >= c.span.start {
                break;
            }
            self.open.push(i);
            self.next += 1;
        }
        while let Some(&i) = self.open.last() {
            if self.targets[i].end >= c.span.end {
                return Some(self.targets[i].id);
            }
            self.open.pop();
        }
        None
    }
}

/// Binds comments to targets by the rules of grmb-spec 8.1.
fn attach(targets: &[Target], toks: &[Token], comments: &[Comment], src: &str) -> Attachments {
    let mut out = Attachments::default();
    let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let index = AttachIndex::new(targets);
    let mut enclosing = Enclosing::new(targets, &index.nesting);
    for (ci, c) in comments.iter().enumerate() {
        let mut bound = if c.kind == CommentKind::Doc {
            None
        } else {
            index.trailing(c, src)
        };
        if bound.is_none() {
            let at = toks.partition_point(|t| t.span.start < c.span.end);
            bound = toks.get(at).and_then(|next| index.leading(next));
        }
        // Inside a statement: the innermost enclosing target.
        if bound.is_none() {
            bound = enclosing.innermost(c);
        }
        match bound {
            Some(id) => by.entry(id).or_default().push(ci),
            None => out.file.push(ci),
        }
    }
    out.by_target = by;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> ParsedFile {
        parse_file("t.grmb", src.as_bytes())
    }

    #[test]
    fn minimal_model_parses() {
        let f = parse("grimble = \"2\";\nmodule m;\nnode a : trusted { owns \"x/**\"; }\n");
        assert!(f.diags.is_empty(), "{:?}", f.diags);
        assert_eq!(f.items.len(), 1);
    }

    #[test]
    fn syntax_error_becomes_hole_and_parsing_continues() {
        let f = parse(
            "grimble = \"2\";\nmodule m;\nnode a : trusted { owns ; kind component; owns \"y\"; }\nnode b : trusted {}\n",
        );
        assert_eq!(f.holes, 1);
        let Item::Entity(e) = &f.items[0] else {
            panic!("entity");
        };
        assert_eq!(e.clauses.len(), 3);
        assert!(matches!(e.clauses[0].kind, ClauseKind::Hole(_)));
        assert_eq!(f.items.len(), 2);
    }

    #[test]
    fn pathological_nesting_does_not_overflow_the_stack() {
        let deep = format!("{}{}", "system a { ".repeat(5000), "}".repeat(5000));
        let f = parse(&format!("grimble = \"2\";\nmodule m;\n{deep}\n"));
        assert!(f.holes > 0);
        let lists = format!(
            "grimble = \"2\";\nmodule m;\nnode a : trusted {{ attr x = {}1{}; }}\n",
            "[".repeat(5000),
            "]".repeat(5000)
        );
        assert!(parse(&lists).holes > 0);
    }

    #[test]
    fn missing_header_refuses_the_file() {
        let f = parse("module m;\n");
        assert!(matches!(f.status, FileStatus::Refused(_)));
        assert_eq!(f.diags[0].rule, "MDL007");
    }

    #[test]
    fn bare_cr_and_bom_are_opaque() {
        assert!(matches!(
            parse_file("a", b"grimble = \"2\";\rmodule m;").status,
            FileStatus::Opaque("binary")
        ));
        assert!(matches!(
            parse_file("a", b"\xEF\xBB\xBFgrimble = \"2\";").status,
            FileStatus::Opaque("not-utf8")
        ));
    }

    #[test]
    fn comments_bind_by_rule() {
        let src = "// file\ngrimble = \"2\";\nmodule m;\n// lead\nnode a : trusted { // trail\n  // before clause\n  owns \"x\"; // after clause\n  // closer\n}\n";
        let f = parse(src);
        let Item::Entity(e) = &f.items[0] else {
            panic!("entity");
        };
        assert_eq!(f.attachments.file.len(), 1);
        let texts = |id| {
            f.attachments
                .of(id)
                .iter()
                .map(|&i| f.comments[i].text.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(texts(e.id), ["// lead", "// trail", "// closer"]);
        assert_eq!(
            texts(e.clauses[0].id),
            ["// before clause", "// after clause"]
        );
    }

    // frob:tests crates/grimble-model/src/parse.rs::parse_file
    #[test]
    fn a_comment_inside_a_statement_binds_to_the_innermost_clause() {
        let body = "  owns // c
 \"x\";
"
        .repeat(300);
        let src = format!(
            "grimble = \"2\";
module m;
node a : trusted {{
{body}}}
"
        );
        let f = parse(&src);
        let Item::Entity(e) = &f.items[0] else {
            panic!("entity");
        };
        assert_eq!(e.clauses.len(), 300);
        assert!(e.clauses.iter().all(|c| f.attachments.of(c.id).len() == 1));
        assert!(f.attachments.of(e.id).is_empty());
        assert!(f.attachments.file.is_empty());
    }

    // frob:tests crates/grimble-model/src/parse.rs::parse_file
    #[test]
    fn a_trailing_comment_binds_to_the_nearest_end_on_its_line_only() {
        let src = "grimble = \"2\";
module m;
node a : trusted {
  owns \"x\";
  // own line
}
";
        let f = parse(src);
        let Item::Entity(e) = &f.items[0] else {
            panic!("entity");
        };
        assert!(f.attachments.of(e.clauses[0].id).is_empty());
        assert_eq!(f.attachments.of(e.id).len(), 1);
    }
}
