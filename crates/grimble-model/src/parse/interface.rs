//! Parsing of `interface NAME [: SUPER {, SUPER}] { [optional] attr KEY: TYPE [in RANGE]; ... }`
//! (comptime.md 4.1).

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use crate::ast::{InterfaceDecl, InterfaceMember};
use crate::lex::Punct;

use super::{PResult, Parser, fail};

impl Parser<'_> {
    /// `interface NAME [: SUPERS] { members }` with the cursor on `interface`.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn interface_decl(&mut self) -> PResult<InterfaceDecl> {
        let start = self.bump().span;
        let name = self.any_ident("an interface name")?;
        let mut supers = Vec::new();
        if self.eat_p(Punct::Colon) {
            supers.push(self.any_ident("a super interface")?);
            while self.eat_p(Punct::Comma) {
                supers.push(self.any_ident("a super interface")?);
            }
        }
        self.expect_p(Punct::LBrace)?;
        let mut members = Vec::new();
        while !self.at_p(Punct::RBrace) && !self.at_eof() {
            members.push(self.interface_member()?);
        }
        let close = self.expect_p(Punct::RBrace)?;
        let id = self.id();
        let span = start.to(close.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(InterfaceDecl {
            id,
            name,
            supers,
            members,
            span,
        })
    }

    /// One member: `[optional] attr KEY: TYPE [in RANGE];`. A default (`= VALUE`) is refused (comptime.md D6).
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn interface_member(&mut self) -> PResult<InterfaceMember> {
        let start = self.peek().span;
        let optional = self.at_kw("optional");
        if optional {
            self.bump();
        }
        if !self.at_kw("attr") {
            return self.unexpected("`attr KEY: TYPE;` or `optional attr KEY: TYPE;`");
        }
        self.bump();
        let key = self.any_ident("an attribute key")?;
        self.expect_p(Punct::Colon)?;
        let (ty, repr) = self.attr_type_repr(true)?;
        let range = if self.at_kw("in") {
            let at = self.bump().span;
            Some(self.attr_range(&ty, at)?)
        } else {
            None
        };
        if self.at_p(Punct::Eq) {
            return fail(
                self.peek().span,
                "interfaces have no defaults (comptime.md D6): write `optional attr KEY: TYPE;` and read it under a `has` guard, and set the value in each node",
            );
        }
        let semi = self.expect_p(Punct::Semi)?;
        Ok(InterfaceMember {
            key,
            ty,
            range,
            repr,
            optional,
            span: start.to(semi.span),
        })
    }
}
