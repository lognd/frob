//! Conditions of `where` claims (comptime.md 2.4, slice CT4): the canonical text of an expression, and the reference
//! evaluator that says, for one ordered pair of nodes, whether it holds, does not, or cannot be decided.
//!
//! Evaluation is total and reads only what a model carries (attrs, names, kinds, interfaces), never flows. `and` and
//! `or` look at the left side first, so `has attr K of A and attr K of A < 3` never reads a missing key.

// frob:ticket 01MBASPG0AG43JNHT831WKPCW3

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{
    Clause, ClauseKind, CmpOp, EntityKind, ExprKind, FnDecl, ParamTy, Value, WhereExpr,
};
use crate::model::Index;
use crate::text::value_text;
use crate::where_claim::{
    Carrier, Measure, clash_message, compare, implementers, measure_of, report,
};

/// Whether a pair satisfies a condition; `Err` is why it cannot be decided.
pub(crate) type Verdict = Result<bool, String>;

impl WhereExpr {
    /// The canonical spelling: one line, with parentheses only where the precedence needs them.
    #[must_use]
    pub fn written(&self) -> String {
        self.show(0)
    }

    /// The binding strength: `or` 1, `and` 2, `not` 3, a comparison 4, a sum 5, a product 6, a term 7.
    fn strength(&self) -> u8 {
        match &self.kind {
            ExprKind::Or(..) => 1,
            ExprKind::And(..) => 2,
            ExprKind::Not(..) => 3,
            ExprKind::Cmp(..) | ExprKind::In(..) | ExprKind::Has(..) | ExprKind::Is(..) => 4,
            ExprKind::Arith(op, ..) if op.is_product() => 6,
            ExprKind::Arith(..) => 5,
            _ => 7,
        }
    }

    fn show(&self, outer: u8) -> String {
        let me = self.strength();
        let text = match &self.kind {
            ExprKind::Or(l, r) => format!("{} or {}", l.show(1), r.show(2)),
            ExprKind::And(l, r) => format!("{} and {}", l.show(2), r.show(3)),
            ExprKind::Not(e) => format!("not {}", e.show(3)),
            ExprKind::Cmp(op, l, r) => format!("{} {} {}", l.show(5), op.text(), r.show(5)),
            ExprKind::Arith(op, l, r) => {
                let own = if op.is_product() { 6 } else { 5 };
                format!("{} {} {}", l.show(own), op.symbol(), r.show(own + 1))
            }
            ExprKind::In(t, items) => format!(
                "{} in [{}]",
                t.show(5),
                items
                    .iter()
                    .map(|i| i.show(5))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            ExprKind::Has(k, v) => format!("has attr {} of {}", k.text, v.text),
            ExprKind::Is(v, i) => format!("{} is {}", v.text, i.text),
            ExprKind::Attr(k, v) => format!("attr {} of {}", k.text, v.text),
            ExprKind::Name(v) => format!("name of {}", v.text),
            ExprKind::Namespace(v) => format!("namespace of {}", v.text),
            ExprKind::Kind(v) => format!("kind of {}", v.text),
            ExprKind::Var(v) => v.text.clone(),
            ExprKind::Ref(p) => p.written(),
            ExprKind::Lit(v) => value_text(v),
            ExprKind::Bool(b) => b.to_string(),
            ExprKind::Call(n, args) => format!(
                "{}({})",
                n.text,
                args.iter()
                    .map(|a| a.show(0))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        };
        if me < outer {
            format!("({text})")
        } else {
            text
        }
    }

    /// Calls `f` on this expression and every expression inside it, outside in.
    pub fn visit<'a>(&'a self, f: &mut impl FnMut(&'a WhereExpr)) {
        f(self);
        match &self.kind {
            ExprKind::Or(l, r)
            | ExprKind::And(l, r)
            | ExprKind::Cmp(_, l, r)
            | ExprKind::Arith(_, l, r) => {
                l.visit(f);
                r.visit(f);
            }
            ExprKind::Not(e) => e.visit(f),
            ExprKind::In(t, items) => {
                t.visit(f);
                for i in items {
                    i.visit(f);
                }
            }
            ExprKind::Call(_, args) => {
                for a in args {
                    a.visit(f);
                }
            }
            _ => {}
        }
    }

    /// The claim variables the expression names.
    #[must_use]
    pub fn variables(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        self.visit(&mut |e| match &e.kind {
            ExprKind::Has(_, v)
            | ExprKind::Is(v, _)
            | ExprKind::Attr(_, v)
            | ExprKind::Name(v)
            | ExprKind::Namespace(v)
            | ExprKind::Kind(v)
            | ExprKind::Var(v) => {
                out.insert(v.text.clone());
            }
            _ => {}
        });
        out
    }

    /// The variables whose `attr` the expression reads (a `has` test reads nothing).
    #[must_use]
    pub fn read_variables(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        self.visit(&mut |e| {
            if let ExprKind::Attr(_, v) = &e.kind {
                out.insert(v.text.clone());
            }
        });
        out
    }

    /// The attr keys the expression reads or tests, sorted.
    #[must_use]
    pub fn keys(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        self.visit(&mut |e| {
            if let ExprKind::Has(k, _) | ExprKind::Attr(k, _) = &e.kind {
                out.insert(k.text.clone());
            }
        });
        out
    }
}

/// What a `fn` parameter stands for during one call.
#[derive(Clone)]
enum Bound {
    /// A node, by full name.
    Node(String),
    /// The name of an attr key.
    Key(String),
    /// A value.
    Val(Carrier),
}

/// What the reference evaluator needs: each node's clauses, the implementers of the interfaces named by `is`, and the
/// node each written path names.
pub(crate) struct Eval<'i> {
    fns: BTreeMap<String, &'i FnDecl>,
    frames: RefCell<Vec<BTreeMap<String, Bound>>>,
    nodes: BTreeMap<String, Vec<&'i Clause>>,
    implements: BTreeMap<String, BTreeSet<String>>,
    refs: BTreeMap<String, String>,
    subject: String,
    object: String,
}

impl<'i> Eval<'i> {
    // frob:ticket 01MBASPG0AG43JNHT831WKPCW3
    /// Reads the model once for `expr`, written in scope `ctx` with the variables `subject` and `object`.
    pub(crate) fn new(
        idx: &'i Index<'_>,
        ctx: &[String],
        (subject, object): (&str, &str),
        expr: &WhereExpr,
    ) -> Self {
        let mut nodes: BTreeMap<String, Vec<&'i Clause>> = BTreeMap::new();
        for rec in idx.entities.iter().chain(idx.extensions.iter()) {
            if rec.entity.kind == EntityKind::Node {
                nodes
                    .entry(rec.full.clone())
                    .or_default()
                    .extend(rec.entity.clauses.iter());
            }
        }
        let mut implements = BTreeMap::new();
        let mut refs = BTreeMap::new();
        let fns = crate::func::fn_table(idx.root);
        let mut scan = |e: &WhereExpr| {
            e.visit(&mut |e| match &e.kind {
                ExprKind::Is(_, i) => {
                    implements
                        .entry(i.text.clone())
                        .or_insert_with(|| implementers(idx, &i.text));
                }
                ExprKind::Ref(p) => {
                    if let Some(r) = idx.resolve(ctx, p)
                        && idx.kind(r.rec) == EntityKind::Node
                    {
                        refs.insert(p.written(), idx.entities[r.rec].full.clone());
                    }
                }
                _ => {}
            });
        };
        scan(expr);
        for f in fns.values() {
            scan(&f.body);
        }
        Self {
            fns,
            frames: RefCell::new(Vec::new()),
            nodes,
            implements,
            refs,
            subject: subject.to_owned(),
            object: object.to_owned(),
        }
    }

    /// The full name a variable stands for: a parameter of the `fn` being called, else a member of the pair `(x, y)`.
    fn node(&self, var: &str, (x, y): (&str, &str)) -> String {
        if let Some(frame) = self.frames.borrow().last() {
            return match frame.get(var) {
                Some(Bound::Node(n)) => n.clone(),
                _ => String::new(),
            };
        }
        if var == self.subject {
            x.to_owned()
        } else if var == self.object {
            y.to_owned()
        } else {
            String::new()
        }
    }

    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    /// The attr key a written key stands for: the key a `key<T>` parameter was called with, else the key itself.
    fn key(&self, written: &str) -> String {
        if let Some(Bound::Key(k)) = self.frames.borrow().last().and_then(|f| f.get(written)) {
            return k.clone();
        }
        written.to_owned()
    }

    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    /// Binds the arguments of a call of `name` to its parameters, in the caller's frame.
    fn bind(
        &self,
        f: &FnDecl,
        args: &[WhereExpr],
        pair: (&str, &str),
    ) -> Result<BTreeMap<String, Bound>, String> {
        let mut frame = BTreeMap::new();
        for (p, a) in f.params.iter().zip(args) {
            let b = match (&p.ty, &a.kind) {
                (ParamTy::Key(_), ExprKind::Ref(path)) => Bound::Key(path.written()),
                (ParamTy::Key(_), ExprKind::Var(v)) => Bound::Key(self.key(&v.text)),
                (
                    ParamTy::Iface(_) | ParamTy::Type(crate::ast::AttrType::Ref(_)),
                    ExprKind::Var(v),
                ) => Bound::Node(self.node(&v.text, pair)),
                (
                    ParamTy::Iface(_) | ParamTy::Type(crate::ast::AttrType::Ref(_)),
                    ExprKind::Ref(path),
                ) => Bound::Node(
                    self.refs
                        .get(&path.written())
                        .cloned()
                        .unwrap_or_else(|| path.written()),
                ),
                _ => Bound::Val(self.value(a, pair)?),
            };
            frame.insert(p.name.text.clone(), b);
        }
        Ok(frame)
    }

    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    /// Runs `body` of the fn `name` in a frame of its own; a call of an unknown fn cannot be decided.
    fn call<T>(
        &self,
        (name, args): (&str, &[WhereExpr]),
        pair: (&str, &str),
        run: impl FnOnce(&Self, &WhereExpr) -> Result<T, String>,
    ) -> Result<T, String> {
        let Some(f) = self.fns.get(name).copied() else {
            return Err(format!("attr-undecided: fn `{name}` is not declared"));
        };
        let frame = self.bind(f, args, pair)?;
        self.frames.borrow_mut().push(frame);
        let out = run(self, &f.body);
        self.frames.borrow_mut().pop();
        out
    }

    /// The value of `attr key` on `full`: `Some(None)` for a flag, `None` when the node does not set it.
    #[allow(clippy::option_option)] // absent, a flag, or a value: three states
    fn attr(&self, full: &str, key: &str) -> Option<Option<&'i Value>> {
        let key = &self.key(key);
        self.nodes.get(full)?.iter().find_map(|c| match &c.kind {
            ClauseKind::Attr { key: k, value } if k.text == *key => {
                Some(value.as_ref().map(|v| &v.value))
            }
            _ => None,
        })
    }

    fn carrier(full: &str, printed: String, measure: Measure) -> Carrier {
        Carrier {
            full: full.to_owned(),
            printed,
            number: None,
            measure,
        }
    }

    fn text_of(full: &str, s: &str) -> Carrier {
        Self::carrier(full, value_text(&Value::Str(s.to_owned())), Measure::Other)
    }

    /// The value of a term as a carrier, or why it is missing.
    fn value(&self, e: &WhereExpr, pair: (&str, &str)) -> Result<Carrier, String> {
        let written = e.written();
        Ok(match &e.kind {
            ExprKind::Attr(k, v) => {
                let full = self.node(&v.text, pair);
                let key = self.key(&k.text);
                match self.attr(&full, &k.text) {
                    Some(Some(val)) => Self::carrier(&full, value_text(val), measure_of(val)),
                    Some(None) => Self::carrier(&full, String::new(), Measure::Other),
                    None => return Err(missing(&full, &key, &v.text)),
                }
            }
            ExprKind::Name(v) => {
                let full = self.node(&v.text, pair);
                Self::text_of(&written, full.rsplit('.').next().unwrap_or(&full))
            }
            ExprKind::Namespace(v) => {
                let full = self.node(&v.text, pair);
                Self::text_of(&written, full.rsplit_once('.').map_or("", |(ns, _)| ns))
            }
            ExprKind::Kind(v) => {
                let full = self.node(&v.text, pair);
                let kind = self
                    .nodes
                    .get(&full)
                    .and_then(|cs| {
                        cs.iter().find_map(|c| match &c.kind {
                            ClauseKind::Kind(k) => Some(k.text.clone()),
                            _ => None,
                        })
                    })
                    .unwrap_or_default();
                Self::text_of(&written, &kind)
            }
            ExprKind::Var(v) => {
                if let Some(Bound::Val(c)) =
                    self.frames.borrow().last().and_then(|f| f.get(&v.text))
                {
                    return Ok(c.clone());
                }
                let full = self.node(&v.text, pair);
                Self::carrier(&written, full, Measure::Other)
            }
            ExprKind::Call(name, args) => {
                return self.call((&name.text, args), pair, |s, body| s.value(body, pair));
            }
            ExprKind::Ref(p) => {
                let full = self
                    .refs
                    .get(&p.written())
                    .cloned()
                    .unwrap_or_else(|| p.written());
                Self::carrier(&written, full, Measure::Other)
            }
            ExprKind::Lit(val) => Self::carrier(&written, value_text(val), measure_of(val)),
            ExprKind::Arith(op, l, r) => crate::expr_arith::evaluate(
                *op,
                (&self.value(l, pair)?, &self.value(r, pair)?),
                &written,
            )?,
            _ => {
                let b = self.holds(e, pair)?;
                Self::carrier(&written, b.to_string(), Measure::Other)
            }
        })
    }

    // frob:ticket 01MBASPG0AG43JNHT831WKPCW3
    /// Whether `e` holds for the pair `(x, y)` (subject, object): true, false, or why it cannot be decided.
    pub(crate) fn holds(&self, e: &WhereExpr, pair: (&str, &str)) -> Verdict {
        match &e.kind {
            ExprKind::Bool(b) => Ok(*b),
            ExprKind::Not(inner) => self.holds(inner, pair).map(|b| !b),
            ExprKind::And(l, r) => self.connect(false, (l, r), pair),
            ExprKind::Or(l, r) => self.connect(true, (l, r), pair),
            ExprKind::Has(k, v) => Ok(self.attr(&self.node(&v.text, pair), &k.text).is_some()),
            ExprKind::Is(v, i) => Ok(self
                .implements
                .get(&i.text)
                .is_some_and(|s| s.contains(&self.node(&v.text, pair)))),
            ExprKind::Call(name, args) => {
                self.call((&name.text, args), pair, |s, body| s.holds(body, pair))
            }
            ExprKind::Cmp(op, l, r) => {
                let (lc, rc) = (self.value(l, pair)?, self.value(r, pair)?);
                compare(*op, &lc, &rc)
                    .map_err(|c| clash_message((&key_of(l, r), op.text()), (&lc, &rc), &c))
            }
            ExprKind::In(t, items) => {
                let tc = self.value(t, pair)?;
                let mut why = None;
                for i in items {
                    let ic = self.value(i, pair)?;
                    match compare(CmpOp::Eq, &tc, &ic) {
                        Ok(true) => return Ok(true),
                        Ok(false) => {}
                        Err(c) => {
                            why.get_or_insert(clash_message((&key_of(t, i), "in"), (&tc, &ic), &c));
                        }
                    }
                }
                why.map_or(Ok(false), Err)
            }
            ExprKind::Attr(..) | ExprKind::Lit(_) | ExprKind::Var(_) => {
                let c = self.value(e, pair)?;
                Ok(c.printed == "true")
            }
            _ => Err(report(
                "attr-undecided: the `where` is not a condition",
                &format!("`{}`", e.written()),
                (
                    "a condition that is true or false",
                    "a value",
                    "compare it, for example `attr K of A = V`",
                ),
            )),
        }
    }

    /// `and` (false) or `or` (true): the left side decides first; an undecidable side is hidden by a deciding one.
    fn connect(&self, or: bool, (l, r): (&WhereExpr, &WhereExpr), pair: (&str, &str)) -> Verdict {
        let left = self.holds(l, pair);
        if left == Ok(or) {
            return Ok(or);
        }
        let right = self.holds(r, pair);
        match (left, right) {
            (_, Ok(b)) if b == or => Ok(or),
            (Err(m), _) | (_, Err(m)) => Err(m),
            _ => Ok(!or),
        }
    }
}

/// The attr key a comparison talks about, for its message: the first `attr` term, else `value`.
fn key_of(l: &WhereExpr, r: &WhereExpr) -> String {
    [l, r]
        .into_iter()
        .find_map(|t| match &t.kind {
            ExprKind::Attr(k, _) => Some(k.text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "value".to_owned())
}

/// The reason of a read of a key a node does not set.
fn missing(full: &str, key: &str, var: &str) -> String {
    report(
        &format!(
            "attr-undecided: `{full}` does not set `attr {key}`, so the condition cannot be decided"
        ),
        &format!("`attr {key} of {var}` read on `{full}`, which has none"),
        (
            "`attr KEY` set on the node",
            "no value",
            &format!(
                "set `attr {key}` on {full}, or guard the read: `has attr {key} of {var} and ...`"
            ),
        ),
    )
}
