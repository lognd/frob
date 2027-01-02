//! Load-time `fn` items (comptime.md 2.4 and 6, slice CT6): the table of declared functions, the definition check of
//! every body against its signature (R3), DECL012 for a parameter named as a node, and DECL007 for functions that call
//! each other. The checks of a call live in `call.rs`.

// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{EntityKind, ExprKind, FnDecl, Ident, ParamTy, WhereExpr};
use crate::load_time::{Label, LoadTimeError};
use crate::span::Span;

use super::Checker;
use super::where_expr::{Facts, Scope, Ty, article};

/// One collected `fn`.
#[derive(Clone, Debug)]
pub(super) struct FnInfo {
    pub file: usize,
    pub decl: FnDecl,
    /// True when the fn raised an error, or calls one that did: a claim that calls it is not checked.
    pub broken: bool,
}

/// The functions of a model by name.
pub(super) type FnTable = BTreeMap<String, FnInfo>;

/// The names the body of `f` calls, with the span of each call, in source order.
fn calls_of(f: &FnDecl) -> Vec<(String, Span)> {
    let mut out = Vec::new();
    f.body.visit(&mut |e| {
        if let ExprKind::Call(n, _) = &e.kind {
            out.push((n.text.clone(), e.span));
        }
    });
    out
}

// frob:ticket 01MBBB3WF18BFXKP3RH66E1038
/// `e` with every mention of the name `from` written `to`.
// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
pub(super) fn rename(e: &mut WhereExpr, from: &str, to: &str) {
    let fix = |i: &mut Ident| {
        if i.text == from {
            to.clone_into(&mut i.text);
        }
    };
    match &mut e.kind {
        ExprKind::Or(l, r)
        | ExprKind::And(l, r)
        | ExprKind::Cmp(_, l, r)
        | ExprKind::Arith(_, l, r) => {
            rename(l, from, to);
            rename(r, from, to);
        }
        ExprKind::Not(x) | ExprKind::Neg(x) => rename(x, from, to),
        ExprKind::Quant(_, v, _, body) => {
            fix(v);
            rename(body, from, to);
        }
        ExprKind::In(t, items) => {
            rename(t, from, to);
            for i in items {
                rename(i, from, to);
            }
        }
        ExprKind::Call(_, args) => {
            for a in args {
                rename(a, from, to);
            }
        }
        ExprKind::Has(k, v) | ExprKind::Attr(k, v) => {
            fix(k);
            fix(v);
        }
        ExprKind::Is(v, _)
        | ExprKind::Name(v)
        | ExprKind::Namespace(v)
        | ExprKind::Kind(v)
        | ExprKind::Var(v) => fix(v),
        ExprKind::Ref(_) | ExprKind::Lit(_) | ExprKind::Bool(_) => {}
    }
}

impl Checker<'_> {
    /// Collects every `fn` into the table (a name declared a second time is DECL014), then checks every definition.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    pub(super) fn collect_fns(&mut self) {
        let root = self.root;
        let mut found = Vec::new();
        for (fi, f) in root.files.iter().enumerate() {
            crate::func::collect(&f.parsed.items, fi, &mut found);
        }
        for (file, f) in found {
            if let Some(first) = self.fns.get(&f.name.text).cloned() {
                self.fn_twice(file, f, &first);
                continue;
            }
            self.fns.insert(
                f.name.text.clone(),
                FnInfo {
                    file,
                    decl: f.clone(),
                    broken: false,
                },
            );
        }
        let names: Vec<String> = self.fns.keys().cloned().collect();
        for name in &names {
            let info = self.fns[name].clone();
            let before = self.out.len();
            self.check_fn(&info);
            if self.out.len() > before {
                self.mark_broken(name);
            }
        }
        self.fn_cycles();
        loop {
            let broken: BTreeSet<String> = self
                .fns
                .iter()
                .filter(|(_, i)| i.broken)
                .map(|(n, _)| n.clone())
                .collect();
            let spread: Vec<String> = self
                .fns
                .iter()
                .filter(|(n, i)| {
                    !broken.contains(*n)
                        && calls_of(&i.decl).iter().any(|(c, _)| broken.contains(c))
                })
                .map(|(n, _)| n.clone())
                .collect();
            if spread.is_empty() {
                break;
            }
            for n in &spread {
                self.mark_broken(n);
            }
        }
    }

    fn mark_broken(&mut self, name: &str) {
        if let Some(i) = self.fns.get_mut(name) {
            i.broken = true;
        }
    }

    /// True when `expr` calls a fn that raised an error: the claim is blocked, not judged (D18).
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    pub(super) fn calls_broken_fn(&self, expr: &WhereExpr) -> bool {
        let mut blocked = false;
        expr.visit(&mut |e| {
            if let ExprKind::Call(n, _) = &e.kind
                && self.fns.get(&n.text).is_some_and(|i| i.broken)
            {
                blocked = true;
            }
        });
        blocked
    }

    /// DECL014: a second fn of one name.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn fn_twice(&mut self, file: usize, f: &FnDecl, first: &FnInfo) {
        let at = self.at(first.file, first.decl.span);
        let e = self
            .load_error(
                "DECL014",
                file,
                f.name.span,
                &format!("fn `{}` is declared twice", f.name.text),
            )
            .map(|e| self.quote(e, file, f.name.span))
            .map(|e| {
                e.with(Label::First, &format!("{at}: {}", first.decl.signature()))
                    .with(
                        Label::Why,
                        "a call names one fn, so `NAME(...)` always means the same body",
                    )
                    .with(Label::Fix, "rename one of them, or delete the copy")
            });
        self.raise_load(e, file, f.name.span, &format!("fn/{}", f.name.text));
    }

    /// The definition check: parameters, then the body against the declared result, once, whether or not anything calls it.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn check_fn(&mut self, info: &FnInfo) {
        let (f, file) = (&info.decl, info.file);
        let anchor = format!("fn/{}", f.name.text);
        let what = format!("fn `{}`", f.name.text);
        for p in &f.params {
            if let ParamTy::Iface(i) = &p.ty
                && !self.ifaces.contains_key(&i.text)
            {
                let says = format!(
                    "parameter `{}` of {what} names `{}`, which is not an interface",
                    p.name.text, i.text
                );
                self.unknown_interface(file, i, &says, &anchor);
            }
            self.shadow_check(info, &p.name, &anchor);
        }
        let bound = f
            .params
            .iter()
            .map(|p| {
                (
                    p.name.text.as_str(),
                    match &p.ty {
                        ParamTy::Iface(i) => Some(i),
                        _ => None,
                    },
                )
            })
            .collect();
        let sc = Scope {
            file,
            ctx: &[],
            claim: &what,
            what: what.clone(),
            anchor: &anchor,
            bound,
            params: &f.params,
        };
        let ty = self.type_of(&sc, &f.body);
        let want = Ty::of(&f.ret);
        if ty != Ty::Broken && !want.comparable(&ty) {
            let says = format!(
                "{what} is declared to give {}, but its body is {}",
                article(&want.name()),
                article(&ty.name())
            );
            self.mismatch(
                &sc,
                f.body.span,
                &says,
                (
                    &format!(
                        "a body that is {}, as `-> {}` says",
                        article(&want.name()),
                        f.ret.written()
                    ),
                    &format!("`{}` is {}", f.body.written(), article(&ty.name())),
                    &format!("change the result type: `-> {}`, or the body", ty.name()),
                ),
            );
        }
        self.guards(&sc, &f.body, &Facts::new());
    }

    // frob:ticket 01MBBB3WF18BFXKP3RH66E1038
    /// The full name of a node that `name` is, or the last segment of.
    pub(super) fn node_named(&self, name: &str) -> Option<String> {
        self.idx
            .entities
            .iter()
            .filter(|r| r.entity.kind == EntityKind::Node)
            .map(|r| r.full.clone())
            .find(|full| full == name || full.rsplit('.').next() == Some(name))
    }

    // frob:ticket 01MBBB3WF18BFXKP3RH66E1038
    /// A short name that no node ends with and `used` lacks, for a renamed parameter or variable.
    pub(super) fn fresh_name(&self, used: &BTreeSet<&str>) -> &'static str {
        ["n", "m", "x", "p", "q"]
            .into_iter()
            .find(|c| {
                !used.contains(c)
                    && !self
                        .idx
                        .entities
                        .iter()
                        .any(|r| r.full.rsplit('.').next() == Some(c))
            })
            .unwrap_or("v")
    }

    // frob:ticket 01MBBB3WF18BFXKP3RH66E1038
    /// DECL012: a parameter with the name of a node.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn shadow_check(&mut self, info: &FnInfo, param: &Ident, anchor: &str) {
        let f = &info.decl;
        let Some(node) = self.node_named(&param.text) else {
            return;
        };
        let used: BTreeSet<&str> = f.params.iter().map(|p| p.name.text.as_str()).collect();
        let fresh = self.fresh_name(&used);
        let mut renamed = f.clone();
        for p in &mut renamed.params {
            if p.name.text == param.text {
                fresh.clone_into(&mut p.name.text);
            }
        }
        rename(&mut renamed.body, &param.text, fresh);
        let keys = f.body.keys();
        let read = keys.iter().next().map_or_else(
            || "a read".to_owned(),
            |k| format!("`attr {k} of {}`", param.text),
        );
        let e = self
            .load_error(
                "DECL012",
                info.file,
                param.span,
                &format!(
                    "parameter `{}` has the same name as node `{node}`, so {read} is ambiguous",
                    param.text
                ),
            )
            .map(|e| self.quote(e, info.file, param.span))
            .map(|e| {
                e.with(
                    Label::Fix,
                    &format!("rename the parameter: `{}`", renamed.written()),
                )
            });
        self.raise_load(e, info.file, param.span, anchor);
    }

    /// DECL007: every cycle of calls, once, at its least-named fn.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn fn_cycles(&mut self) {
        let graph: BTreeMap<String, Vec<(String, Span)>> = self
            .fns
            .iter()
            .map(|(n, i)| {
                let calls = calls_of(&i.decl)
                    .into_iter()
                    .filter(|(c, _)| self.fns.contains_key(c))
                    .collect();
                (n.clone(), calls)
            })
            .collect();
        let mut cycles: BTreeSet<Vec<String>> = BTreeSet::new();
        for name in graph.keys() {
            walk(&graph, name, &mut vec![name.clone()], &mut cycles);
        }
        for cycle in cycles {
            for n in &cycle {
                self.mark_broken(n);
            }
            self.cycle_of_fns(&graph, &cycle);
        }
    }

    /// The error of one cycle of fns.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    fn cycle_of_fns(&mut self, graph: &BTreeMap<String, Vec<(String, Span)>>, cycle: &[String]) {
        let call_to = |from: &str, to: &str| {
            graph[from]
                .iter()
                .find(|(c, _)| c == to)
                .map(|(_, s)| *s)
                .unwrap_or_default()
        };
        let first = &cycle[0];
        let second = cycle.get(1).unwrap_or(first);
        let info = self.fns[first].clone();
        let at = call_to(first, second);
        let says = match cycle.len() {
            1 => format!(
                "fn `{first}` calls itself; a load-time fn may not call itself, directly or through others"
            ),
            2 => format!(
                "fn `{first}` and fn `{second}` call each other; a load-time fn may not call itself, directly or through others"
            ),
            _ => format!(
                "fns {} call each other in a ring ({} -> {first}); a load-time fn may not call itself, directly or through others",
                cycle
                    .iter()
                    .map(|n| format!("`{n}`"))
                    .collect::<Vec<_>>()
                    .join(", "),
                cycle.join(" -> ")
            ),
        };
        let mut e = self
            .load_error("DECL007", info.file, at, &says)
            .map(|x| self.quote(x, info.file, at));
        if cycle.len() > 1 {
            let next = cycle.get(2).unwrap_or(first);
            let other = self.fns[second].clone();
            let span = call_to(second, next);
            let (line, col) = self.place(other.file, span.start);
            let len = self.root.files[other.file]
                .parsed
                .text
                .get(span.start..span.end.max(span.start))
                .map_or(0, |s| s.chars().count());
            let text = &self.root.files[other.file].parsed.text;
            e = e.map(|x: LoadTimeError| x.quoting(Label::And, text, line, (col, len)));
        }
        let fix = match cycle.len() {
            1 => {
                "remove the marked call: write the needed condition out in full instead of calling back"
            }
            2 => {
                "remove one of the two marked calls: write the needed condition out in full instead of calling back"
            }
            _ => {
                "remove one of the marked calls: write the needed condition out in full instead of calling back"
            }
        };
        let e = e.map(|x| {
            x.with(
                Label::Why,
                "a fn that calls itself could run forever, and every load-time fn must finish",
            )
            .with(Label::Fix, fix)
        });
        self.raise_load(e, info.file, at, &format!("fn/{first}"));
    }
}

/// Walks the calls of `at` (path so far in `stack`), recording each cycle once, rotated to its least name.
// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
fn walk(
    graph: &BTreeMap<String, Vec<(String, Span)>>,
    at: &str,
    stack: &mut Vec<String>,
    out: &mut BTreeSet<Vec<String>>,
) {
    for (callee, _) in &graph[at] {
        if let Some(pos) = stack.iter().position(|n| n == callee) {
            let mut cycle = stack[pos..].to_vec();
            let least = (0..cycle.len())
                .min_by_key(|k| cycle[*k].clone())
                .unwrap_or(0);
            cycle.rotate_left(least);
            out.insert(cycle);
        } else {
            stack.push(callee.clone());
            walk(graph, callee, stack, out);
            stack.pop();
        }
    }
}
