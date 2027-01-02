//! `fail` rules (comptime.md 2.4 and 7, slice CT7): the definition check of each rule (its condition is a bool, its
//! message terms type-check and name only the witnesses the condition binds), then EVAL003 for a rule whose condition
//! holds. The first witness, in sorted order of full name, is the one the message names, so the text does not depend on
//! the order of files.

// frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W

use crate::ast::{FailDecl, MsgPart, WhereExpr};
use crate::expr::Eval;
use crate::load_time::Label;

use super::Checker;
use super::where_expr::{Facts, Scope, Ty};

impl Checker<'_> {
    /// Checks and evaluates every `fail` rule of the model, files in path order, rules in source order.
    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    pub(super) fn fail_rules(&mut self) {
        let root = self.root;
        let mut found = Vec::new();
        for (fi, f) in root.files.iter().enumerate() {
            crate::func::collect_fails(&f.parsed.items, fi, &mut Vec::new(), &mut found);
        }
        for (file, ctx, f) in found {
            self.fail_rule(file, &ctx, f);
        }
    }

    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    fn fail_rule(&mut self, file: usize, ctx: &[String], f: &FailDecl) {
        let anchor = crate::func::fail_anchor(f);
        let what = "a `fail` rule".to_owned();
        let bound = f
            .cond
            .witnesses()
            .into_iter()
            .map(|(v, i)| (v.text.as_str(), Some(i)))
            .collect();
        let sc = Scope {
            file,
            ctx,
            claim: "fail rule",
            what,
            anchor: &anchor,
            bound,
            params: &[],
        };
        let terms: Vec<&WhereExpr> = f
            .message
            .iter()
            .filter_map(|p| match p {
                MsgPart::Expr(e) => Some(e),
                MsgPart::Text(_) => None,
            })
            .collect();
        if self.calls_broken_fn(&f.cond) || terms.iter().any(|t| self.calls_broken_fn(t)) {
            return;
        }
        let before = self.out.len();
        let ty = self.type_of(&sc, &f.cond);
        if ty != Ty::Bool && ty != Ty::Broken {
            self.not_bool(&sc, &f.cond, &ty);
        }
        let (holds, _) = self.guards(&sc, &f.cond, &Facts::new());
        for t in &terms {
            self.type_of(&sc, t);
            self.guards(&sc, t, &holds);
        }
        if self.out.len() == before {
            self.evaluate_fail(file, ctx, f, &anchor);
        }
    }

    /// EVAL003 when the condition holds (fail-closed: also when it cannot be decided).
    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    fn evaluate_fail(&mut self, file: usize, ctx: &[String], f: &FailDecl, anchor: &str) {
        let mut exprs: Vec<&WhereExpr> = vec![&f.cond];
        exprs.extend(f.message.iter().filter_map(|p| match p {
            MsgPart::Expr(e) => Some(e),
            MsgPart::Text(_) => None,
        }));
        let at = self.at(file, f.span);
        let (verdict, bound, text) = {
            let ev = Eval::reading(&self.idx, ctx, ("", ""), &exprs);
            let verdict = ev.holds(&f.cond, ("", ""));
            if verdict == Ok(false) {
                return;
            }
            let bound = ev.witness(&f.cond, ("", ""));
            let text = ev.text(&f.message);
            ev.clear();
            (verdict, bound, text)
        };
        let (says, wheres, fix) = if let Err(why) = verdict {
            (
                format!("fail rule could not be decided: {why}"),
                String::new(),
                format!("make the condition decidable, or delete the `fail` rule ({at})"),
            )
        } else {
            let says = format!(
                "fail rule says: {}",
                crate::text::value_text(&crate::ast::Value::Str(
                    text.unwrap_or_else(|why| format!("(message not printable: {why})"))
                ))
            );
            let places: Vec<String> = bound
                .iter()
                .map(|(v, full)| {
                    let place = self.declared_at(full);
                    format!("{v} = {full}{place}")
                })
                .collect();
            let fix = bound.first().map_or_else(
                    || {
                        format!(
                            "change the model so the condition no longer holds, or, if the rule is wrong, edit the `fail` rule ({at})"
                        )
                    },
                    |(_, full)| {
                        let place = self.declared_at(full);
                        format!(
                            "change {full}{place} so the condition no longer holds, or, if the rule is wrong, edit the `fail` rule ({at})"
                        )
                    },
                );
            (says, places.join(", "), fix)
        };
        let err = self
            .load_error("EVAL003", file, f.span, &says)
            .map(|x| self.quote(x, file, f.span))
            .map(|x| {
                let x = if wheres.is_empty() {
                    x
                } else {
                    x.with(Label::Where, &wheres)
                };
                x.with(
                    Label::Note,
                    "the quoted message is the model author's own (a `fail` rule), not grimble's",
                )
                .with(Label::Fix, &fix)
            });
        self.raise_load(err, file, f.span, anchor);
    }

    /// ` (file:line:col)` where the node `full` is declared, or nothing.
    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    fn declared_at(&mut self, full: &str) -> String {
        let found = self
            .idx
            .entities
            .iter()
            .find(|r| r.full == full)
            .map(|r| (r.file, r.entity.span));
        found.map_or_else(String::new, |(file, span)| {
            format!(" ({})", self.at(file, span))
        })
    }
}
