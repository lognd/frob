//! Parsing of `fn NAME(p: T, ...) -> T = EXPR;` (comptime.md 2.4, slice CT6).

// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC

use crate::ast::{FnDecl, FnParam, ParamTy};
use crate::lex::{Punct, Tok};

use super::{PResult, Parser, fail};

/// The words a parameter type can start with that are not an interface name.
const TYPE_WORDS: &[&str] = &[
    "bool", "int", "number", "str", "date", "list", "node", "contract", "flow", "claim",
];

impl Parser<'_> {
    /// `fn NAME(PARAMS) -> TYPE = EXPR;` with the cursor on `fn`.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    pub(super) fn fn_decl(&mut self) -> PResult<FnDecl> {
        let start = self.bump().span;
        let name = self.any_ident("a fn name")?;
        self.expect_p(Punct::LParen)?;
        let mut params: Vec<FnParam> = Vec::new();
        while !self.at_p(Punct::RParen) {
            let pname = self.any_ident("a parameter name")?;
            self.expect_p(Punct::Colon)?;
            let ty = self.param_type()?;
            let span = pname.span.to(self.toks[self.pos.saturating_sub(1)].span);
            params.push(FnParam {
                name: pname,
                ty,
                span,
            });
            if !self.eat_p(Punct::Comma) {
                break;
            }
        }
        self.expect_p(Punct::RParen)?;
        if !self.at_p(Punct::Arrow) {
            return fail(
                self.peek().span,
                "a fn states its result type: `fn NAME(p: T) -> T = EXPR;`",
            );
        }
        self.bump();
        let (ret, _) = self.attr_type_repr(true)?;
        self.expect_p(Punct::Eq)?;
        self.fn_params = params.iter().map(|p| p.name.text.clone()).collect();
        let body = self.where_expr();
        self.fn_params.clear();
        let body = body?;
        let semi = self.expect_p(Punct::Semi)?;
        let id = self.id();
        let span = start.to(semi.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(FnDecl {
            id,
            name,
            params,
            ret,
            body,
            span,
        })
    }

    /// A parameter type: a value type, `key<T>`, or an interface name.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn param_type(&mut self) -> PResult<ParamTy> {
        let t = self.peek().clone();
        match &t.tok {
            Tok::Ident(w) if w == "key" && self.peek_n(1).tok == Tok::P(Punct::Lt) => {
                self.bump();
                self.bump();
                let (inner, _) = self.attr_type_repr(false)?;
                self.expect_p(Punct::Gt)?;
                Ok(ParamTy::Key(inner))
            }
            Tok::Ident(w) if !TYPE_WORDS.contains(&w.as_str()) => {
                let i = self.any_ident("an interface name")?;
                Ok(ParamTy::Iface(i))
            }
            _ => {
                let (ty, _) = self.attr_type_repr(true)?;
                Ok(ParamTy::Type(ty))
            }
        }
    }
}
