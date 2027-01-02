//! The static check of arithmetic in a `where` condition (types-quartzite.md 4.3, slice QZ7): the type of `L op R`, with
//! UNIT006 for an absolute operand (`date + date`, `2 * date`), UNIT003 for a bare number in a sum with a quantity,
//! UNIT002, UNIT010 and UNIT011 for a sum whose sides differ in dimension, count bases or kind, and DECL006 for an
//! operand that is not a number, quantity or date. The `[[kind_op]]` table decides the kind of the result.

// frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY

use super::{Checker, Scope, Ty};
use crate::ast::{ArithOp, WhereExpr};
use crate::expr_arith::result_kind;
use crate::load_time::Label;
use crate::span::Span;
use crate::unit_expr::{glue, unbracket};
use crate::units::{Dimension, KindError, builtin};

impl Ty {
    /// The kind a term has: a date is an `instant`, a quantity has the declared kind or its unit's.
    fn kind(&self) -> Option<String> {
        match self {
            Self::Date => builtin().literal_kind("date").map(str::to_owned),
            Self::Unit(u, k) => k
                .clone()
                .or_else(|| builtin().unit_kind(unbracket(u)).map(str::to_owned)),
            _ => None,
        }
    }

    /// The dimension a term has, when it is known.
    fn dimension(&self) -> Option<Dimension> {
        match self {
            Self::Date => builtin().resolve("s").ok().map(|right| right.dim),
            Self::Unit(u, _) => builtin().resolve(u).ok().map(|right| right.dim),
            _ => None,
        }
    }

    fn is_scalar(&self) -> bool {
        matches!(self, Self::Int | Self::Number)
    }

    /// A quantity or a date.
    fn is_measured(&self) -> bool {
        matches!(self, Self::Unit(..) | Self::Date)
    }

    /// `the date`, `a duration`: the noun the messages use.
    fn noun(&self) -> String {
        match self {
            Self::Date => "date".to_owned(),
            other => other.kind().unwrap_or_else(|| other.name()),
        }
    }
}

/// `s` as `s`, `req/s` as `(req/s)`: a unit ready to sit next to `*` or `/`.
fn grouped(u: &str) -> String {
    let inner = unbracket(u);
    if inner.contains(['*', '/']) {
        format!("({inner})")
    } else {
        inner.to_owned()
    }
}

/// What the three parts of a unit finding say.
struct Finding<'a> {
    head: &'a str,
    wants: &'a str,
    got: &'a str,
    fix: &'a str,
}

impl Checker<'_> {
    // frob:ticket 01MBBB3WF18BFXKP3RH66E1038
    /// The type of `-E`: an int, a number or a quantity keeps its type; anything else is DECL006 (a date has no negative).
    pub(super) fn neg_type(&mut self, sc: &Scope<'_>, expr: &WhereExpr, t: &Ty) -> Ty {
        let crate::ast::ExprKind::Neg(inner) = &expr.kind else {
            return Ty::Broken;
        };
        if *t == Ty::Broken || t.is_scalar() || matches!(t, Ty::Unit(..)) {
            return t.clone();
        }
        let says = format!(
            "claim `{}` computes `{}`, and {} has no negative",
            sc.claim,
            expr.written(),
            super::article(&t.name())
        );
        self.mismatch(
            sc,
            expr.span,
            &says,
            (
                "an int, number or quantity after `-`",
                &format!("`{}` is {}", inner.written(), super::article(&t.name())),
                "negate a number or a quantity, or take the difference of two dates: `A - B`",
            ),
        );
        Ty::Broken
    }

    // frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY
    /// The type of `L op R`, raising the findings the operands earn (and `Ty::Broken` after one).
    pub(super) fn arith_type(
        &mut self,
        sc: &Scope<'_>,
        expr: &WhereExpr,
        op: ArithOp,
        (lt, rt): (&Ty, &Ty),
    ) -> Ty {
        let crate::ast::ExprKind::Arith(_, left, right) = &expr.kind else {
            return Ty::Broken;
        };
        if *lt == Ty::Broken || *rt == Ty::Broken {
            return Ty::Broken;
        }
        let shown = format!("{} {} {}", left.written(), op.symbol(), right.written());
        for (t, x) in [(lt, left), (rt, right)] {
            if !(t.is_scalar() || t.is_measured()) {
                let says = format!(
                    "claim `{}` computes `{shown}`, and {} is not a number",
                    sc.claim,
                    super::article(&t.name())
                );
                self.mismatch(
                    sc,
                    expr.span,
                    &says,
                    (
                        "an int, number, quantity or date on each side of the operator",
                        &format!("`{}` is {}", x.written(), super::article(&t.name())),
                        "compute on numbers and quantities, and compare the result",
                    ),
                );
                return Ty::Broken;
            }
        }
        let sum = matches!(op, ArithOp::Add | ArithOp::Sub);
        if sum && lt.is_scalar() != rt.is_scalar() {
            self.bare_number(sc, expr, (lt, rt), (left, right));
            return Ty::Broken;
        }
        let kind = match result_kind(op, (&lt.kind(), &rt.kind())) {
            Ok(k) => k,
            Err(KindError::Absolute(_)) => {
                self.absolute_operand(sc, expr, op, (lt, rt));
                return Ty::Broken;
            }
            Err(KindError::Mismatch(a, b)) => {
                let says = format!(
                    "claim `{}` computes `{shown}`, a sum of a {a} and a {b}",
                    sc.claim
                );
                let got = format!(
                    "`{}` is of kind `{a}` and `{}` of kind `{b}`",
                    left.written(),
                    right.written()
                );
                self.unit_finding(
                    sc,
                    ("UNIT011", expr.span),
                    &Finding {
                        head: &says,
                        wants: "both sides of a sum to be of one kind",
                        got: &got,
                        fix: "a kind keeps quantities of one dimension apart, so grimble never converts between kinds: add quantities of one kind",
                    },
                );
                return Ty::Broken;
            }
        };
        if sum && !self.same_dimension(sc, expr, (lt, rt), (left, right)) {
            return Ty::Broken;
        }
        Self::arith_result(op, kind, (lt, rt))
    }

    /// UNIT006: an absolute operand (a date) in a sum that has no table row, or in a product.
    // frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY
    fn absolute_operand(
        &mut self,
        sc: &Scope<'_>,
        expr: &WhereExpr,
        op: ArithOp,
        (lt, rt): (&Ty, &Ty),
    ) {
        let crate::ast::ExprKind::Arith(_, left, right) = &expr.kind else {
            return;
        };
        let (lw, rw) = (left.written(), right.written());
        let shown = format!("{lw} {} {rw}", op.symbol());
        let noun = if lt.kind() == rt.kind() || !lt.is_measured() {
            rt.noun()
        } else {
            lt.noun()
        };
        let both = lt.is_measured() && rt.is_measured();
        let (says, wants, fix) = match op {
            ArithOp::Add if both && lt.kind() == rt.kind() => (
                format!("`{shown}` adds two {noun}s; a {noun} is a point in time, and two points do not add"),
                format!("{noun} - {noun} is a duration; {noun} + duration is a {noun}; {noun} + {noun} has no meaning"),
                format!("{lw} - {rw}"),
            ),
            ArithOp::Add | ArithOp::Sub => (
                format!("`{shown}` mixes a {noun}, a point in time, with an amount the table has no row for"),
                format!("{noun} - {noun} is a duration; {noun} + duration is a {noun}; {noun} - duration is a {noun}"),
                "give the amount a duration unit, or take the difference of two dates".to_owned(),
            ),
            ArithOp::Mul | ArithOp::Div => (
                format!(
                    "`{shown}` {} a {noun}; a {noun} is a point in time, and a point has no product or quotient",
                    if op == ArithOp::Mul { "multiplies" } else { "divides" }
                ),
                "an amount, such as a duration or a size, in a product or quotient".to_owned(),
                "take the difference of two dates first (`date - date` is a duration), then scale that".to_owned(),
            ),
        };
        let got = format!(
            "`{lw}` is {}, `{rw}` is {}",
            super::article(&lt.noun()),
            super::article(&rt.noun())
        );
        self.unit_finding(
            sc,
            ("UNIT006", expr.span),
            &Finding {
                head: &says,
                wants: &wants,
                got: &got,
                fix: &fix,
            },
        );
    }

    /// UNIT003: a bare number added to or subtracted from a quantity.
    // frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY
    fn bare_number(
        &mut self,
        sc: &Scope<'_>,
        expr: &WhereExpr,
        (lt, rt): (&Ty, &Ty),
        (left, right): (&WhereExpr, &WhereExpr),
    ) {
        let (bare, with) = if lt.is_scalar() {
            (left, rt)
        } else {
            (right, lt)
        };
        let unit = match with {
            Ty::Unit(u, _) => u.clone(),
            _ => "[d]".to_owned(),
        };
        let fix = match &bare.kind {
            crate::ast::ExprKind::Lit(crate::ast::Value::Number(n)) => {
                format!("write the number with a unit: `{}`", glue(n, &unit))
            }
            _ => format!("give `{}` the unit {unit}", bare.written()),
        };
        let says = format!(
            "claim `{}` computes `{}`, a bare number with {}",
            sc.claim,
            expr.written(),
            super::article(&with.noun())
        );
        self.unit_finding(
            sc,
            ("UNIT003", expr.span),
            &Finding {
                head: &says,
                wants: "a quantity with a unit on both sides of `+` and `-`; a bare number is a scale factor, never a unit",
                got: &format!("`{}` has no unit", bare.written()),
                fix: &fix,
            },
        );
    }

    /// UNIT002 or UNIT010 when the two sides of a sum differ in dimension; true when they agree.
    // frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY
    fn same_dimension(
        &mut self,
        sc: &Scope<'_>,
        expr: &WhereExpr,
        (lt, rt): (&Ty, &Ty),
        (left, right): (&WhereExpr, &WhereExpr),
    ) -> bool {
        let (Some(a), Some(b)) = (lt.dimension(), rt.dimension()) else {
            return true;
        };
        if a == b {
            return true;
        }
        let table = builtin();
        let diff = table.count_difference(&a, &b);
        let (code, why) = match &diff {
            Some(d) => (
                "UNIT010",
                format!(
                    "{} are count bases, and grimble never assumes one count is another",
                    d.join(" and ")
                ),
            ),
            None => ("UNIT002", "a sum adds amounts of one dimension".to_owned()),
        };
        let says = format!(
            "claim `{}` computes `{}`, which adds {} and {}",
            sc.claim,
            expr.written(),
            table.class(&a),
            table.class(&b)
        );
        let got = format!(
            "`{}` is {} ({}), `{}` is {} ({}); {why}",
            left.written(),
            table.class(&a),
            table.describe(&a),
            right.written(),
            table.class(&b),
            table.describe(&b)
        );
        self.unit_finding(
            sc,
            (code, expr.span),
            &Finding {
                head: &says,
                wants: &format!(
                    "both sides of the sum in one dimension, {} ({})",
                    table.class(&a),
                    table.describe(&a)
                ),
                got: &got,
                fix: "write both sides in units of one dimension, or compare the two separately",
            },
        );
        false
    }

    /// The type a well-formed `L op R` has, given the kind the table gave it.
    fn arith_result(op: ArithOp, kind: Option<String>, (lt, rt): (&Ty, &Ty)) -> Ty {
        let instant = builtin().literal_kind("date").map(str::to_owned);
        if kind.is_some() && kind == instant {
            return Ty::Date;
        }
        match (lt, rt) {
            (a, b) if a.is_scalar() && b.is_scalar() => {
                if *a == Ty::Int && *b == Ty::Int && op != ArithOp::Div {
                    Ty::Int
                } else {
                    Ty::Number
                }
            }
            (a, b) if a.is_measured() && b.is_measured() => match op {
                ArithOp::Add | ArithOp::Sub => {
                    let unit = match (a, b) {
                        (Ty::Unit(u, _), _) | (_, Ty::Unit(u, _)) => u.clone(),
                        _ => "[s]".to_owned(),
                    };
                    Ty::Unit(unit, kind)
                }
                _ if a.dimension().is_some()
                    && a.dimension() == b.dimension()
                    && op == ArithOp::Div =>
                {
                    Ty::Number
                }
                _ => Ty::Unit(
                    format!(
                        "[{}{}{}]",
                        grouped(&Self::unit_of(a)),
                        op.symbol(),
                        grouped(&Self::unit_of(b))
                    ),
                    kind,
                ),
            },
            (q, _) if q.is_measured() => Ty::Unit(Self::unit_of(q), kind),
            (_, q) if op == ArithOp::Mul => Ty::Unit(Self::unit_of(q), kind),
            (_, q) => Ty::Unit(format!("[1/{}]", grouped(&Self::unit_of(q))), kind),
        }
    }

    fn unit_of(t: &Ty) -> String {
        match t {
            Ty::Unit(u, _) => u.clone(),
            _ => "[s]".to_owned(),
        }
    }

    /// One unit finding in here/wants/got/fix/see form.
    fn unit_finding(&mut self, sc: &Scope<'_>, (code, at): (&str, Span), s: &Finding<'_>) {
        let err = self
            .load_error(code, sc.file, at, s.head)
            .map(|x| self.quote(x, sc.file, at))
            .map(|x| {
                x.with(Label::Wants, s.wants)
                    .with(Label::Got, s.got)
                    .with(Label::Fix, s.fix)
            });
        self.raise_load(err, sc.file, at, sc.anchor);
    }
}
