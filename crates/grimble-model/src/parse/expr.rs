//! Parsing of the condition of a `where` claim (comptime.md 2.4, slice CT4):
//!
//! ```text
//! expr = and { "or" and }          and = not { "and" not }          not = "not" not | cmp
//! cmp  = sum [ ("<" | "<=" | "=" | "!=") sum | "in" "[" sum { "," sum } "]" ]
//! sum  = prod { ("+" | "-") prod }          prod = term { ("*" | "/") term }
//! term = "attr" K "of" V | "has" "attr" K "of" V | V "is" I | "name" "of" V | "namespace" "of" V | "kind" "of" V
//!      | V | NODE | CONSTANT | "true" | "false" | "(" expr ")"
//! ```

// frob:ticket 01MBASPG0AG43JNHT831WKPCW3

use crate::ast::{ArithOp, Atom, ClaimWhat, ExprKind, FamilyEnd, Ident, Quant, RefPath, WhereExpr};
use crate::lex::{Punct, Tok};

use super::{PResult, Parser, fail};

/// True for the one-capital-letter variables of a claim head.
fn is_variable(s: &str) -> bool {
    s.len() == 1 && s.bytes().all(|b| b.is_ascii_uppercase())
}

impl Parser<'_> {
    // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
    /// Whether a `depends on` claim is a fixed-end family: its subject is bound to an interface and its object is a
    /// node path, not a second variable, so `never A: I depends on lithos.io` has one variable.
    pub(super) fn is_fixed_end(object: &RefPath, bound: bool) -> bool {
        bound && !(object.segments.len() == 1 && is_variable(&object.segments[0]))
    }

    // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
    /// `uses ATOM [where EXPR]` after `never A: I`, with the cursor on `uses`.
    pub(super) fn family_uses(&mut self, var: &RefPath, iface: Ident) -> PResult<ClaimWhat> {
        self.bump();
        let atom: Atom = self.atom()?;
        if self.at_p(Punct::LParen) || self.at_kw("except") {
            return fail(
                self.peek().span,
                "here: after the atom of a family claim; wants: `where EXPR` or the end of the sentence; got: a narrowing of the atom (arguments or `except via`); fix: write the claim without it, or one `never NODE uses ATOM(...)` per node; see `grimble explain where`",
            );
        }
        self.family_tail(var, iface, FamilyEnd::Uses(atom))
    }

    // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
    /// The optional `where EXPR` of a one-variable family, then the claim.
    pub(super) fn family_tail(
        &mut self,
        var: &RefPath,
        iface: Ident,
        end: FamilyEnd,
    ) -> PResult<ClaimWhat> {
        let expr = if self.at_kw("where") {
            self.bump();
            Some(Box::new(self.where_expr()?))
        } else {
            None
        };
        Ok(ClaimWhat::Family {
            var: Ident {
                text: var.segments.join("."),
                raw: false,
                span: var.span,
            },
            iface,
            end,
            expr,
        })
    }

    /// A condition, with the cursor on its first token.
    // frob:ticket 01MBASPG0AG43JNHT831WKPCW3
    pub(super) fn where_expr(&mut self) -> PResult<WhereExpr> {
        let mut l = self.where_and()?;
        while self.at_kw("or") {
            self.bump();
            let r = self.where_and()?;
            l = join(l, r, ExprKind::Or);
        }
        Ok(l)
    }

    fn where_and(&mut self) -> PResult<WhereExpr> {
        let mut l = self.where_not()?;
        while self.at_kw("and") {
            self.bump();
            let r = self.where_not()?;
            l = join(l, r, ExprKind::And);
        }
        Ok(l)
    }

    fn where_not(&mut self) -> PResult<WhereExpr> {
        if self.at_kw("not") {
            let at = self.bump().span;
            let e = self.where_not()?;
            return Ok(WhereExpr {
                span: at.to(e.span),
                kind: ExprKind::Not(Box::new(e)),
            });
        }
        self.where_cmp_expr()
    }

    fn where_cmp_expr(&mut self) -> PResult<WhereExpr> {
        let l = self.where_sum()?;
        if matches!(
            self.peek().tok,
            Tok::P(Punct::Lt | Punct::Le | Punct::Eq | Punct::Ne | Punct::Gt | Punct::Ge)
        ) {
            let op = self.where_cmp()?;
            let r = self.where_sum()?;
            return Ok(WhereExpr {
                span: l.span.to(r.span),
                kind: ExprKind::Cmp(op, Box::new(l), Box::new(r)),
            });
        }
        if self.at_kw("in") {
            self.bump();
            if !self.at_p(Punct::LBracket) {
                return fail(
                    self.peek().span,
                    "`in` takes a list of values, `attr stage of A in [\"a\", \"b\"]`; a range after `in` is not built",
                );
            }
            self.bump();
            let mut items = Vec::new();
            while !self.at_p(Punct::RBracket) {
                items.push(self.where_sum()?);
                if !self.eat_p(Punct::Comma) {
                    break;
                }
            }
            let close = self.expect_p(Punct::RBracket)?;
            return Ok(WhereExpr {
                span: l.span.to(close.span),
                kind: ExprKind::In(Box::new(l), items),
            });
        }
        Ok(l)
    }

    // frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY
    /// `prod { (+ | -) prod }`, left to right.
    fn where_sum(&mut self) -> PResult<WhereExpr> {
        let mut l = self.where_prod()?;
        loop {
            let op = match self.peek().tok {
                Tok::P(Punct::Plus) => ArithOp::Add,
                Tok::P(Punct::Minus) => ArithOp::Sub,
                _ => return Ok(l),
            };
            self.bump();
            let r = self.where_prod()?;
            l = arith(op, l, r);
        }
    }

    // frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY
    /// `term { (* | /) term }`, left to right.
    fn where_prod(&mut self) -> PResult<WhereExpr> {
        let mut l = self.where_term_expr()?;
        loop {
            let op = match self.peek().tok {
                Tok::P(Punct::Star) => ArithOp::Mul,
                Tok::P(Punct::Slash) => ArithOp::Div,
                _ => return Ok(l),
            };
            self.bump();
            let r = self.where_term_expr()?;
            l = arith(op, l, r);
        }
    }

    // frob:ticket 01MBBB3WF18BFXKP3RH66E1038
    // frob:ticket 01MBASPG0AG43JNHT831WKPCW3
    fn where_term_expr(&mut self) -> PResult<WhereExpr> {
        let t = self.peek().clone();
        let at = t.span;
        let mk = |end: crate::span::Span, kind| WhereExpr {
            span: at.to(end),
            kind,
        };
        match &t.tok {
            Tok::P(Punct::Minus) => {
                self.bump();
                let e = self.where_term_expr()?;
                Ok(mk(e.span, ExprKind::Neg(Box::new(e))))
            }
            Tok::P(Punct::LParen) => {
                self.bump();
                let e = self.where_expr()?;
                self.expect_p(Punct::RParen)?;
                Ok(e)
            }
            Tok::Str(_) | Tok::Number(_) | Tok::Quantity { .. } | Tok::Date(_) => {
                let v = self.value()?;
                Ok(mk(v.span, ExprKind::Lit(v.value)))
            }
            Tok::Ident(w) => self.where_word(w, at),
            _ => self.unexpected("a value, `attr KEY of VAR`, or a condition"),
        }
    }

    /// A term that starts with a word.
    fn where_word(&mut self, w: &str, at: crate::span::Span) -> PResult<WhereExpr> {
        let next = self.peek_n(1).tok.clone();
        let mk = |end: crate::span::Span, kind| WhereExpr {
            span: at.to(end),
            kind,
        };
        match w {
            "true" | "false" => {
                self.bump();
                Ok(mk(at, ExprKind::Bool(w == "true")))
            }
            "attr" => {
                if !next.is_word() {
                    return Self::near_term("attr(A, KEY)", at);
                }
                self.bump();
                let k = self.any_ident("an attribute key")?;
                self.expect_kw("of")?;
                let v = self.any_ident("a variable")?;
                Ok(mk(v.span, ExprKind::Attr(k, v)))
            }
            "has" if matches!(&next, Tok::Ident(a) if a == "attr") => {
                self.bump();
                self.bump();
                let k = self.any_ident("an attribute key")?;
                self.expect_kw("of")?;
                let v = self.any_ident("a variable")?;
                Ok(mk(v.span, ExprKind::Has(k, v)))
            }
            "name" | "namespace" | "kind" if matches!(&next, Tok::Ident(a) if a == "of") => {
                self.bump();
                let v = self.of_variable_tail()?;
                let kind = match w {
                    "name" => ExprKind::Name(v.clone()),
                    "namespace" => ExprKind::Namespace(v.clone()),
                    _ => ExprKind::Kind(v.clone()),
                };
                Ok(mk(v.span, kind))
            }
            "some" | "no" if next.is_word() && self.peek_n(2).tok == Tok::P(Punct::Colon) => {
                self.quantifier(w == "some", at)
            }
            "some" | "no" | "count" if next.is_word() || next == Tok::P(Punct::LParen) => fail(
                at,
                format!(
                    "`{w}` (a quantifier over nodes) is not built in `where`; see comptime.md 2.4"
                ),
            ),
            _ if is_variable(w) || self.fn_params.iter().any(|p| p == w) => {
                if next == Tok::P(Punct::Dot) {
                    return Self::near_term("A.layer", at);
                }
                let v = self.any_ident("a variable")?;
                if self.at_kw("is") {
                    self.bump();
                    let i = self.name("an interface name")?;
                    return Ok(mk(i.span, ExprKind::Is(v, i)));
                }
                Ok(mk(v.span, ExprKind::Var(v)))
            }
            _ => {
                if next == Tok::P(Punct::LParen) {
                    return self.call(at);
                }
                let p = self.ref_path("a node name")?;
                Ok(mk(p.span, ExprKind::Ref(p)))
            }
        }
    }

    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    /// `some V: I where E` or `no V: I where E`, with the cursor on the word. `V` is a variable in `E`; `E` reaches as
    /// far as an expression does, so parentheses end it.
    fn quantifier(&mut self, some: bool, at: crate::span::Span) -> PResult<WhereExpr> {
        self.bump();
        let v = self.any_ident("a variable")?;
        self.expect_p(Punct::Colon)?;
        let i = self.name("an interface name")?;
        if !self.at_kw("where") {
            return self.unexpected("`where` and the condition each candidate must meet");
        }
        self.bump();
        self.fn_params.push(v.text.clone());
        let body = self.where_expr();
        self.fn_params.pop();
        let body = body?;
        Ok(WhereExpr {
            span: at.to(body.span),
            kind: ExprKind::Quant(
                if some { Quant::Some } else { Quant::No },
                v,
                i,
                Box::new(body),
            ),
        })
    }

    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    /// `NAME(ARG, ...)`: a call of a `fn`, with the cursor on the name.
    fn call(&mut self, at: crate::span::Span) -> PResult<WhereExpr> {
        let name = self.any_ident("a fn name")?;
        self.expect_p(Punct::LParen)?;
        let mut args = Vec::new();
        while !self.at_p(Punct::RParen) {
            args.push(self.where_expr()?);
            if !self.eat_p(Punct::Comma) {
                break;
            }
        }
        let close = self.expect_p(Punct::RParen)?;
        Ok(WhereExpr {
            span: at.to(close.span),
            kind: ExprKind::Call(name, args),
        })
    }

    /// `of VAR` after `name`, `namespace` or `kind`, with the cursor on `of`.
    fn of_variable_tail(&mut self) -> PResult<Ident> {
        self.expect_kw("of")?;
        let v = self.any_ident("a variable")?;
        if !is_variable(&v.text) && !self.fn_params.contains(&v.text) {
            return fail(
                v.span,
                format!(
                    "`{}` is not a variable: write one capital letter, for example `A`",
                    v.text
                ),
            );
        }
        Ok(v)
    }

    /// The near misses of a `where` term, refused with their fix line.
    fn near_term<T>(what: &str, span: crate::span::Span) -> PResult<T> {
        fail(
            span,
            format!(
                "`{what}` is not a `where` term; write `attr KEY of VAR`, for example `attr layer of A`; see `grimble explain where`"
            ),
        )
    }
}

/// `l OP r` over numbers, spanning both.
fn arith(op: ArithOp, l: WhereExpr, r: WhereExpr) -> WhereExpr {
    WhereExpr {
        span: l.span.to(r.span),
        kind: ExprKind::Arith(op, Box::new(l), Box::new(r)),
    }
}

/// `l OP r` spanning both.
fn join(
    l: WhereExpr,
    r: WhereExpr,
    make: fn(Box<WhereExpr>, Box<WhereExpr>) -> ExprKind,
) -> WhereExpr {
    WhereExpr {
        span: l.span.to(r.span),
        kind: make(Box::new(l), Box::new(r)),
    }
}
