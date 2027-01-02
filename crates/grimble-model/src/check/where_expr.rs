//! The static checks of a `where` condition (comptime.md 2.4 and 4.5, slice CT4): DECL006 for a condition whose types do
//! not fit, DECL017 for a read of a key that a node may not have, DECL002 for a key no `declare attr` names, and MDL006
//! for a node that resolves to nothing.

// frob:ticket 01MBASPG0AG43JNHT831WKPCW3

use std::collections::BTreeSet;

use super::Checker;
use crate::ast::{AttrType, ClaimWhat, CmpOp, EntityKind, ExprKind, Ident, Value, WhereExpr};
use crate::load_time::Label;
use crate::span::Span;

/// What a term is, as far as the comparisons care.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ty {
    Bool,
    Int,
    Number,
    Str,
    Date,
    Unit(String),
    Node,
    /// A flag, a list or anything else with no comparison of its own.
    Other(String),
    /// A term that already raised a finding.
    Broken,
}

impl Ty {
    fn of(t: &AttrType) -> Self {
        match t {
            AttrType::Bool => Self::Bool,
            AttrType::Int => Self::Int,
            AttrType::Number => Self::Number,
            AttrType::Str | AttrType::OneOf(_) => Self::Str,
            AttrType::Date => Self::Date,
            AttrType::Unit(u, _) => Self::Unit(u.clone()),
            AttrType::Ref(_) => Self::Node,
            other => Self::Other(other.written()),
        }
    }

    fn of_value(v: &Value) -> Self {
        match v {
            Value::Str(_) => Self::Str,
            Value::Number(n) if n.contains('.') => Self::Number,
            Value::Number(_) => Self::Int,
            Value::Quantity(q) => Self::Unit(format!("[{}]", q.unit)),
            Value::Date(_) => Self::Date,
            Value::Ident(i) if i == "true" || i == "false" => Self::Bool,
            Value::Ident(_) => Self::Node,
            Value::List(_) => Self::Other("a list".to_owned()),
        }
    }

    fn name(&self) -> String {
        match self {
            Self::Bool => "bool".to_owned(),
            Self::Int => "int".to_owned(),
            Self::Number => "number".to_owned(),
            Self::Str => "str".to_owned(),
            Self::Date => "date".to_owned(),
            Self::Unit(u) => u.clone(),
            Self::Node => "a node".to_owned(),
            Self::Other(o) => o.clone(),
            Self::Broken => "unknown".to_owned(),
        }
    }

    /// `<` and `<=` are defined on numbers and quantities.
    fn ordered(&self) -> bool {
        matches!(
            self,
            Self::Int | Self::Number | Self::Unit(_) | Self::Broken
        )
    }

    /// Whether `=` can compare the two.
    fn comparable(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Broken, _)
            | (_, Self::Broken)
            | (Self::Int | Self::Number, Self::Int | Self::Number)
            | (Self::Unit(_), Self::Unit(_)) => true,
            (a, b) => a == b && !matches!(a, Self::Other(_)),
        }
    }
}

/// The `(key, variable)` reads a condition has proved.
type Facts = BTreeSet<(String, String)>;

/// What the condition of one claim is checked against.
struct Scope<'a> {
    file: usize,
    ctx: &'a [String],
    claim: &'a str,
    anchor: &'a str,
    /// The interfaces of the subject and the object (`None` when unbound).
    bound: [(&'a str, Option<&'a Ident>); 2],
}

impl Checker<'_> {
    // frob:ticket 01MBASPG0AG43JNHT831WKPCW3
    /// Checks the expression of a `where` claim and reports whether it is sound enough to lower.
    pub(super) fn where_expr_sound(
        &mut self,
        (file, ctx): (usize, &[String]),
        claim: &str,
        w: &ClaimWhat,
        anchor: &str,
    ) -> bool {
        let ClaimWhat::Where {
            subject,
            object,
            subject_iface,
            object_iface,
            expr: Some(expr),
            ..
        } = w
        else {
            return true;
        };
        self.expr_sound(
            (file, ctx),
            claim,
            [
                (&subject.text, subject_iface.as_ref()),
                (&object.text, object_iface.as_ref()),
            ],
            (expr, anchor),
        )
    }

    // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
    /// Checks a condition whose variables are bound as `bound` says (a one-variable family binds one and leaves the other
    /// empty), and reports whether it is sound enough to lower.
    pub(super) fn expr_sound(
        &mut self,
        (file, ctx): (usize, &[String]),
        claim: &str,
        bound: [(&str, Option<&Ident>); 2],
        (expr, anchor): (&WhereExpr, &str),
    ) -> bool {
        let scope = Scope {
            file,
            ctx,
            claim,
            anchor,
            bound,
        };
        let before = self.out.len();
        let ty = self.type_of(&scope, expr);
        if ty != Ty::Bool && ty != Ty::Broken {
            self.not_bool(&scope, expr, &ty);
        }
        self.guards(&scope, expr, &Facts::new());
        self.out.len() == before
    }

    /// DECL006: the whole condition is not a bool.
    fn not_bool(&mut self, sc: &Scope<'_>, e: &WhereExpr, ty: &Ty) {
        let says = format!(
            "claim `{}` has a `where` that is {}, not a bool",
            sc.claim,
            article(&ty.name())
        );
        let fix = format!("compare it: `{} = ...`", e.written());
        let err = self
            .load_error("DECL006", sc.file, e.span, &says)
            .map(|x| self.quote(x, sc.file, e.span))
            .map(|x| {
                x.with(Label::Wants, "a condition that is true or false")
                    .with(
                        Label::Got,
                        &format!("`{}` is {}", e.written(), article(&ty.name())),
                    )
                    .with(Label::Fix, &fix)
            });
        self.raise_load(err, sc.file, e.span, sc.anchor);
    }

    /// DECL006: an operator whose operands do not fit.
    fn mismatch(
        &mut self,
        sc: &Scope<'_>,
        at: Span,
        says: &str,
        (wants, got, fix): (&str, &str, &str),
    ) {
        let err = self
            .load_error("DECL006", sc.file, at, says)
            .map(|x| self.quote(x, sc.file, at))
            .map(|x| {
                x.with(Label::Wants, wants)
                    .with(Label::Got, got)
                    .with(Label::Fix, fix)
            });
        self.raise_load(err, sc.file, at, sc.anchor);
    }

    /// The type of `e`, raising DECL006, DECL002 and MDL006 on the way.
    fn type_of(&mut self, sc: &Scope<'_>, e: &WhereExpr) -> Ty {
        match &e.kind {
            ExprKind::Bool(_) | ExprKind::Has(..) | ExprKind::Is(..) => Ty::Bool,
            ExprKind::Lit(v) => Ty::of_value(v),
            ExprKind::Name(_) | ExprKind::Namespace(_) | ExprKind::Kind(_) => Ty::Str,
            ExprKind::Var(_) => Ty::Node,
            ExprKind::Ref(p) => {
                match self.resolve_kind(
                    (sc.file, sc.ctx),
                    p,
                    &[EntityKind::Node],
                    "MDL006",
                    sc.anchor,
                ) {
                    Some(_) => Ty::Node,
                    None => Ty::Broken,
                }
            }
            ExprKind::Attr(k, _) => {
                if let Some(d) = self.decls.get(&k.text) {
                    Ty::of(&d.ty)
                } else {
                    self.undeclared(sc.file, sc.claim, k, None, e.span, sc.anchor);
                    Ty::Broken
                }
            }
            ExprKind::Not(x) => {
                self.expect_bool(sc, x, "not");
                Ty::Bool
            }
            ExprKind::And(l, r) | ExprKind::Or(l, r) => {
                let op = if matches!(e.kind, ExprKind::And(..)) {
                    "and"
                } else {
                    "or"
                };
                self.expect_bool(sc, l, op);
                self.expect_bool(sc, r, op);
                Ty::Bool
            }
            ExprKind::Cmp(op, l, r) => {
                let (lt, rt) = (self.type_of(sc, l), self.type_of(sc, r));
                self.check_cmp(sc, e.span, *op, (&lt, &rt), (l, r));
                Ty::Bool
            }
            ExprKind::In(t, items) => {
                let tt = self.type_of(sc, t);
                for i in items {
                    let it = self.type_of(sc, i);
                    if !tt.comparable(&it) {
                        self.mismatch(
                            sc,
                            i.span,
                            &format!(
                                "claim `{}` tests {} against {} with `in`",
                                sc.claim,
                                article(&tt.name()),
                                article(&it.name())
                            ),
                            (
                                &format!("every item of the list to be {}", article(&tt.name())),
                                &format!("`{}` is {}", i.written(), article(&it.name())),
                                "write items of the type the left side has",
                            ),
                        );
                    }
                }
                Ty::Bool
            }
        }
    }

    /// `and`, `or` and `not` take bools.
    fn expect_bool(&mut self, sc: &Scope<'_>, e: &WhereExpr, op: &str) {
        let ty = self.type_of(sc, e);
        if ty != Ty::Bool && ty != Ty::Broken {
            self.mismatch(
                sc,
                e.span,
                &format!(
                    "claim `{}` gives `{op}` {}, not a bool",
                    sc.claim,
                    article(&ty.name())
                ),
                (
                    &format!("`{op}` to join conditions that are true or false"),
                    &format!("`{}` is {}", e.written(), article(&ty.name())),
                    &format!("compare it: `{} = ...`", e.written()),
                ),
            );
        }
    }

    fn check_cmp(
        &mut self,
        sc: &Scope<'_>,
        at: Span,
        op: CmpOp,
        (lt, rt): (&Ty, &Ty),
        (l, r): (&WhereExpr, &WhereExpr),
    ) {
        let shown = format!("{} {} {}", l.written(), op.text(), r.written());
        if matches!(op, CmpOp::Lt | CmpOp::Le) && !(lt.ordered() && rt.ordered()) {
            let bad = if lt.ordered() { (r, rt) } else { (l, lt) };
            self.mismatch(
                sc,
                at,
                &format!(
                    "claim `{}` orders {}, which has no order",
                    sc.claim,
                    article(&bad.1.name())
                ),
                (
                    &format!("`{}` on int, number or quantity terms", op.text()),
                    &format!("`{}` is {}", bad.0.written(), article(&bad.1.name())),
                    &format!("compare with `=` or `!=`, or order a number: `{shown}`"),
                ),
            );
        } else if matches!(op, CmpOp::Eq | CmpOp::Ne) && !lt.comparable(rt) {
            self.mismatch(
                sc,
                at,
                &format!(
                    "claim `{}` compares {} with {}",
                    sc.claim,
                    article(&lt.name()),
                    article(&rt.name())
                ),
                (
                    &format!("both sides of `{}` to have one type", op.text()),
                    &format!(
                        "`{}` is {} and `{}` is {}",
                        l.written(),
                        article(&lt.name()),
                        r.written(),
                        article(&rt.name())
                    ),
                    "compare terms of one type, or convert one side",
                ),
            );
        }
    }

    /// DECL017: reads of a key the node may not have, with `has` guards tracked through `and`, `or` and `not`. Returns the
    /// reads proved when the expression is true and when it is false.
    fn guards(&mut self, sc: &Scope<'_>, e: &WhereExpr, known: &Facts) -> (Facts, Facts) {
        let none = || (Facts::new(), Facts::new());
        match &e.kind {
            ExprKind::Has(k, v) => (
                Facts::from([(k.text.clone(), v.text.clone())]),
                Facts::new(),
            ),
            ExprKind::Not(x) => {
                let (t, f) = self.guards(sc, x, known);
                (f, t)
            }
            ExprKind::And(l, r) => {
                let (lt, lf) = self.guards(sc, l, known);
                let with: Facts = known.union(&lt).cloned().collect();
                let (rt, rf) = self.guards(sc, r, &with);
                (
                    lt.union(&rt).cloned().collect(),
                    lf.intersection(&rf).cloned().collect(),
                )
            }
            ExprKind::Or(l, r) => {
                let (lt, lf) = self.guards(sc, l, known);
                let with: Facts = known.union(&lf).cloned().collect();
                let (rt, rf) = self.guards(sc, r, &with);
                (
                    lt.intersection(&rt).cloned().collect(),
                    lf.union(&rf).cloned().collect(),
                )
            }
            ExprKind::Cmp(_, l, r) => {
                self.guards(sc, l, known);
                self.guards(sc, r, known);
                none()
            }
            ExprKind::In(t, items) => {
                self.guards(sc, t, known);
                for i in items {
                    self.guards(sc, i, known);
                }
                none()
            }
            ExprKind::Attr(k, v) => {
                if !known.contains(&(k.text.clone(), v.text.clone()))
                    && !self.guaranteed(sc, &k.text, &v.text)
                {
                    self.unguarded(sc, e, k, v);
                }
                none()
            }
            _ => none(),
        }
    }

    /// Whether the interface a variable is bound to declares `key` as a required member.
    fn guaranteed(&self, sc: &Scope<'_>, key: &str, var: &str) -> bool {
        let Some((_, Some(iface))) = sc.bound.iter().find(|(v, _)| *v == var) else {
            return false;
        };
        let mut names = self.ancestors(&iface.text);
        names.insert(iface.text.clone());
        names.iter().any(|n| {
            self.ifaces
                .get(n)
                .is_some_and(|i| i.members.iter().any(|m| m.key == key && !m.optional))
        })
    }

    fn unguarded(&mut self, sc: &Scope<'_>, e: &WhereExpr, k: &Ident, v: &Ident) {
        let bound = sc
            .bound
            .iter()
            .find(|(n, _)| *n == v.text)
            .and_then(|(_, i)| *i)
            .map(|i| i.text.clone());
        let says = format!(
            "claim `{}` reads `attr {}` of `{}`, which may have no `{}`",
            sc.claim, k.text, v.text, k.text
        );
        let got = bound.map_or_else(
            || {
                format!(
                    "`{}` is not bound to an interface, so any node can be it",
                    v.text
                )
            },
            |b| format!("`{b}` does not require `attr {}`", k.text),
        );
        let fix = format!(
            "guard the read: `has attr {} of {} and ...` before it",
            k.text, v.text
        );
        let err = self
            .load_error("DECL017", sc.file, e.span, &says)
            .map(|x| self.quote(x, sc.file, e.span))
            .map(|x| {
                x.with(Label::Wants, &format!("every node `{}` can be to have `attr {}`", v.text, k.text))
                    .with(Label::Got, &got)
                    .with(Label::Fix, &fix)
                    .with(
                        Label::Or,
                        &format!("make the member required: `{} {{ attr {}: TYPE; }}` on the bound interface", "interface I", k.text),
                    )
            });
        self.raise_load(err, sc.file, e.span, sc.anchor);
    }
}

/// `a bool`, `an int`: the type with its article.
fn article(name: &str) -> String {
    if name.starts_with("a ") || name.starts_with("an ") {
        return name.to_owned();
    }
    let vowel = name.starts_with(['a', 'e', 'i', 'o', 'u']);
    format!("{} {name}", if vowel { "an" } else { "a" })
}
