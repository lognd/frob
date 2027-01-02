//! Parsing of `fail "message {TERM}" when EXPR;` (comptime.md 2.4, slice CT7): the message is cut at its `{...}`
//! interpolations, each read as a term once the condition has said which names it binds.

// frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W

use crate::ast::{FailDecl, MsgPart, WhereExpr};
use crate::lex::{Punct, Tok, lex};
use crate::span::Span;

use super::{PResult, Parser, fail};

/// The words an author tries for the same job, each refused with the rewrite.
pub(super) const NEAR_MISSES: &[&str] = &["assert", "static_assert", "require", "ensure"];

impl Parser<'_> {
    /// `fail "MESSAGE" when EXPR;` with the cursor on `fail`.
    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    pub(super) fn fail_decl(&mut self) -> PResult<FailDecl> {
        let start = self.bump().span;
        let msg = self.string_joined("a message string")?;
        if !self.at_kw("when") {
            return fail(
                self.peek().span,
                "a fail rule says when it fires: `fail \"message\" when CONDITION;`",
            );
        }
        self.bump();
        let cond = self.where_expr()?;
        let semi = self.expect_p(Punct::Semi)?;
        let names: Vec<String> = cond
            .witnesses()
            .iter()
            .map(|(v, _)| v.text.clone())
            .collect();
        let message = self.message_parts(&msg.value, msg.span, &names)?;
        let id = self.id();
        let span = start.to(semi.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(FailDecl {
            id,
            message,
            message_span: msg.span,
            cond,
            span,
        })
    }

    /// A `assert`, `require` or `ensure` item: refused with the rewrite as a `fail`.
    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    pub(super) fn assert_near_miss<T>(word: &str, at: Span) -> PResult<T> {
        fail(
            at,
            format!(
                "`{word}` is not a grimble word; a model states the bad state: `fail \"message\" when CONDITION;`, so `{word} C else \"m\"` is `fail \"m\" when not C;`; see `grimble explain EVAL003`"
            ),
        )
    }

    /// The pieces of a message: text, with `{{` and `}}` for a brace, and `{TERM}` for a value.
    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    fn message_parts(&mut self, text: &str, span: Span, names: &[String]) -> PResult<Vec<MsgPart>> {
        let mut parts = Vec::new();
        let mut run = String::new();
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '{' if chars.peek() == Some(&'{') => {
                    chars.next();
                    run.push('{');
                }
                '}' if chars.peek() == Some(&'}') => {
                    chars.next();
                    run.push('}');
                }
                '}' => {
                    return fail(
                        span,
                        "a lone `}` in a message: write `}}` for a brace, or `{TERM}` for a value",
                    );
                }
                '{' => {
                    let mut inner = String::new();
                    let mut closed = false;
                    for d in chars.by_ref() {
                        if d == '}' {
                            closed = true;
                            break;
                        }
                        inner.push(d);
                    }
                    if !closed {
                        return fail(
                            span,
                            "a `{` in a message is never closed: write `{{` for a brace, or `{TERM}` for a value",
                        );
                    }
                    if !run.is_empty() {
                        parts.push(MsgPart::Text(std::mem::take(&mut run)));
                    }
                    parts.push(MsgPart::Expr(self.interpolation(&inner, span, names)?));
                }
                _ => run.push(c),
            }
        }
        if !run.is_empty() {
            parts.push(MsgPart::Text(run));
        }
        Ok(parts)
    }

    /// One `{TERM}`: lexed alone and read as an expression whose names are `names`; every token sits at `span`.
    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    fn interpolation(&mut self, inner: &str, span: Span, names: &[String]) -> PResult<WhereExpr> {
        let lexed = lex(inner);
        if !lexed.diags.is_empty() || lexed.tokens.iter().any(|t| t.tok == Tok::Bad) {
            return fail(
                span,
                format!(
                    "`{{{inner}}}` in a message is not a term: write `{{attr KEY of VAR}}` or `{{VAR}}`"
                ),
            );
        }
        let toks = lexed
            .tokens
            .into_iter()
            .map(|mut t| {
                t.span = span;
                t
            })
            .collect();
        let saved = (
            std::mem::replace(&mut self.toks, toks),
            std::mem::replace(&mut self.pos, 0),
            std::mem::replace(&mut self.fn_params, names.to_vec()),
        );
        let r = self.where_expr().and_then(|e| {
            if self.peek().tok == Tok::Eof {
                Ok(e)
            } else {
                self.unexpected("the end of the `{...}` term")
            }
        });
        (self.toks, self.pos, self.fn_params) = saved;
        r
    }
}
