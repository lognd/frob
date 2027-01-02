//! Parsing of `declare attr KEY: TYPE [in RANGE];` (comptime.md 2.4 and 3.2).

// frob:ticket 01MBAH824487KEMWJR9PFTD2RV

use crate::ast::{AttrRange, AttrType, DeclareAttr, RangeEnd};
use crate::lex::{Punct, Tok};
use crate::span::Span;

use super::{PResult, Parser, fail};

/// The type words, for the message of an unknown one.
const TYPE_WORDS: &str = "bool, int, number, str, date, flag, [UNIT], list<T>, node, contract, flow, claim or a set of strings";

impl Parser<'_> {
    /// `declare attr KEY: TYPE [in RANGE];` with the cursor on `declare`.
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    pub(super) fn declare_attr(&mut self) -> PResult<DeclareAttr> {
        let start = self.bump().span;
        if !self.at_kw("attr") {
            return fail(
                self.peek().span,
                "`declare` is followed by `attr`: write `declare attr KEY: TYPE;`",
            );
        }
        self.bump();
        let key = self.any_ident("an attribute key")?;
        self.expect_p(Punct::Colon)?;
        let ty = self.attr_type(true)?;
        let range = if self.at_kw("in") {
            let at = self.bump().span;
            Some(self.attr_range(&ty, at)?)
        } else {
            None
        };
        let semi = self.expect_p(Punct::Semi)?;
        let id = self.id();
        let span = start.to(semi.span);
        self.register(id, span.start, span.end, span.end, None);
        Ok(DeclareAttr {
            id,
            key,
            ty,
            range,
            span,
        })
    }

    /// One type; `top` is false inside `list<...>`, where a list or a string set is refused.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn attr_type(&mut self, top: bool) -> PResult<AttrType> {
        let t = self.peek().clone();
        match t.tok {
            Tok::Quantity { number, unit } if number.is_empty() => {
                self.bump();
                Ok(AttrType::Unit(unit))
            }
            Tok::Str(_) if top => {
                let mut set = Vec::new();
                loop {
                    let Tok::Str(s) = self.peek().tok.clone() else {
                        return self.unexpected("a quoted string");
                    };
                    self.bump();
                    set.push(s);
                    if !self.eat_p(Punct::Pipe) {
                        break;
                    }
                }
                Ok(AttrType::OneOf(set))
            }
            Tok::Ident(w) => {
                self.bump();
                match w.as_str() {
                    "bool" => Ok(AttrType::Bool),
                    "int" => Ok(AttrType::Int),
                    "number" => Ok(AttrType::Number),
                    "str" => Ok(AttrType::Str),
                    "date" => Ok(AttrType::Date),
                    "flag" if top => Ok(AttrType::Flag),
                    "node" => Ok(AttrType::Ref("node")),
                    "contract" => Ok(AttrType::Ref("contract")),
                    "flow" => Ok(AttrType::Ref("flow")),
                    "claim" => Ok(AttrType::Ref("claim")),
                    "list" if top => {
                        self.expect_p(Punct::Lt)?;
                        let inner = self.attr_type(false)?;
                        self.expect_p(Punct::Gt)?;
                        Ok(AttrType::List(Box::new(inner)))
                    }
                    "list" | "flag" => fail(
                        t.span,
                        format!(
                            "`{w}` cannot be a list element: a value list is flat and holds one plain type"
                        ),
                    ),
                    "key" => fail(
                        t.span,
                        "`key<T>` is a parameter type of a load-time `fn` and is not built yet (comptime.md CT6)",
                    ),
                    other => fail(
                        t.span,
                        format!("`{other}` is not a type; the types are {TYPE_WORDS}"),
                    ),
                }
            }
            _ => self.unexpected(&format!("a type ({TYPE_WORDS})")),
        }
    }

    /// `LO..=HI`, `LO..HI` (ints only), `..=HI` or `LO..`, checked against the declared type.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn attr_range(&mut self, ty: &AttrType, at: Span) -> PResult<AttrRange> {
        let kind = match ty {
            AttrType::Int => End::Int,
            AttrType::Number => End::Number,
            AttrType::Date => End::Date,
            AttrType::Unit(_) => End::Quantity,
            _ => {
                return fail(
                    at,
                    format!(
                        "a range needs an int, number, date or quantity type, not `{}`; a set of strings is written `\"a\" | \"b\"`",
                        ty.written()
                    ),
                );
            }
        };
        let (lo, closed) = if let Some(closed) = self.dots() {
            (None, closed)
        } else {
            let lo = self.range_end(kind)?;
            let Some(closed) = self.dots() else {
                return self.unexpected("`..=` or `..` after the lower end");
            };
            (Some(lo), closed)
        };
        let hi = if self.at_p(Punct::Semi) {
            None
        } else {
            Some(self.range_end(kind)?)
        };
        if lo.is_none() && (!closed || hi.is_none()) {
            return fail(at, "a range with no lower end is written `..=HI`");
        }
        if lo.is_some() && closed && hi.is_none() {
            return fail(
                self.peek().span,
                "`LO..=` needs an upper end; for no upper end write `LO..`",
            );
        }
        if !closed && hi.is_some() && !matches!(ty, AttrType::Int) {
            return fail(
                hi.as_ref().map_or(at, |h| h.span),
                "a half-open range `LO..HI` is for int only; write `LO..=HI` for a number, date or quantity",
            );
        }
        if let (Some(l), Some(h)) = (&lo, &hi)
            && empty(kind, l, h, closed)
        {
            return fail(
                l.span.to(h.span),
                format!(
                    "the range is empty: {} is not below {}",
                    l.written(),
                    h.written()
                ),
            );
        }
        Ok(AttrRange { lo, hi, closed })
    }

    /// Eats `..=` or `..` written without blanks; `Some(true)` for `..=`.
    fn dots(&mut self) -> Option<bool> {
        let a = self.peek().clone();
        let b = self.peek_n(1).clone();
        if a.tok != Tok::P(Punct::Dot) || b.tok != Tok::P(Punct::Dot) || a.span.end != b.span.start
        {
            return None;
        }
        let c = self.peek_n(2).clone();
        let closed = c.tok == Tok::P(Punct::Eq) && b.span.end == c.span.start;
        self.bump();
        self.bump();
        if closed {
            self.bump();
        }
        Some(closed)
    }

    /// One bound of the kind the declared type takes.
    fn range_end(&mut self, kind: End) -> PResult<RangeEnd> {
        let t = self.peek().clone();
        let (text, unit) = match (&t.tok, kind) {
            (Tok::Number(n), End::Int) if n.bytes().all(|b| b.is_ascii_digit()) => {
                (n.clone(), String::new())
            }
            (Tok::Number(n), End::Number) => (n.clone(), String::new()),
            (Tok::Date(d), End::Date) => (d.clone(), String::new()),
            (Tok::Quantity { number, unit }, End::Quantity) if !number.is_empty() => {
                (number.clone(), unit.clone())
            }
            (Tok::Number(_), End::Int) => {
                return fail(t.span, "an int range takes whole numbers");
            }
            (Tok::Number(n), End::Quantity) => {
                return fail(
                    t.span,
                    format!(
                        "a range on a quantity type carries its unit on each end, for example `{n}s`"
                    ),
                );
            }
            _ => return self.unexpected(kind.expected()),
        };
        self.bump();
        Ok(RangeEnd {
            text,
            unit,
            span: t.span,
        })
    }
}

/// What a range end must be, from the declared type.
#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Int,
    Number,
    Date,
    Quantity,
}

impl End {
    fn expected(self) -> &'static str {
        match self {
            Self::Int => "a whole number",
            Self::Number => "a number",
            Self::Date => "a date (YYYY-MM-DD)",
            Self::Quantity => "a quantity such as `5ms`",
        }
    }
}

/// True when `lo..hi` holds no value. Quantities are not compared here (their units may differ).
fn empty(kind: End, lo: &RangeEnd, hi: &RangeEnd, closed: bool) -> bool {
    let ord = match kind {
        End::Quantity => return false,
        End::Date => lo.text.cmp(&hi.text),
        End::Int | End::Number => match (lo.text.parse::<f64>(), hi.text.parse::<f64>()) {
            (Ok(a), Ok(b)) => a.total_cmp(&b),
            _ => return false,
        },
    };
    if closed { ord.is_gt() } else { ord.is_ge() }
}
