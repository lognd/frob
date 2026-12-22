//! Scope checks of a v2 rule, one that opens with `for` (docs/design/shared/grl-v2/04-surface-syntax.md
//! section 5): GRL021 a quantifier tied to nothing in scope, GRL022 `or` branches that introduce
//! different variables, GRL023 a variable used before it is introduced.

use std::collections::BTreeSet;

use super::cost::{declared_names, mentions};
use super::{Code, Diagnostic};
use crate::grl::ast::{
    Binding, ClauseKind, Cond, CondKind, Object, Rel, RelKind, Rule, Term, TermKind,
};

/// The names live at the point being walked, and what was found.
struct Scope {
    /// Every name the rule binds anywhere.
    all: BTreeSet<String>,
    /// The names introduced so far, innermost last.
    live: Vec<String>,
    out: Vec<Diagnostic>,
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The GRL021-GRL023 diagnostics of `rule`; a rule without a `for` clause is left to the v1 checks.
pub(super) fn check_rule(rule: &Rule) -> Vec<Diagnostic> {
    if !rule
        .clauses
        .iter()
        .any(|c| matches!(c.node, ClauseKind::For(_)))
    {
        return Vec::new();
    }
    let mut s = Scope {
        all: declared_names(rule),
        live: Vec::new(),
        out: Vec::new(),
    };
    for c in &rule.clauses {
        s.clause(&c.node);
    }
    s.out
}

impl Scope {
    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// One clause; defs, reports, notes and fixes name their own variables and are skipped.
    fn clause(&mut self, c: &ClauseKind) {
        match c {
            ClauseKind::Find(b) | ClauseKind::For(b) => self.introduce(b),
            ClauseKind::Quant { binding, .. } => {
                self.anchor(binding);
                self.introduce(binding);
            }
            ClauseKind::Where(x) | ClauseKind::Forbid(x) | ClauseKind::Require(x) => self.cond(x),
            ClauseKind::Unresolved(u) => self.cond(&u.when),
            ClauseKind::Report(r) => {
                if let Some(w) = &r.when {
                    self.cond(w);
                }
            }
            ClauseKind::Def(_) | ClauseKind::Note(_) | ClauseKind::Fix(_) => {}
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// Walk a binding with its name live and leave the name live (a clause-level binding).
    fn introduce(&mut self, b: &Binding) {
        self.live.push(b.name.text.clone());
        self.inside(b);
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A binding's relations and filter.
    fn inside(&mut self, b: &Binding) {
        for r in &b.rels {
            self.rel(r);
        }
        if let Some(f) = &b.filter {
            self.cond(f);
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A binding scoped to one condition or term.
    fn scoped(&mut self, b: &Binding) {
        self.live.push(b.name.text.clone());
        self.inside(b);
        self.live.pop();
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// GRL021: a quantified variable related to nothing in scope.
    fn anchor(&mut self, b: &Binding) {
        let anchored = mentions(b)
            .iter()
            .any(|m| *m != b.name.text && self.live.contains(m));
        if anchored || self.live.is_empty() {
            return;
        }
        let name = &b.name.text;
        self.out.push(
            Diagnostic::new(
                Code::Grl021,
                "this check is not tied to the thing you are looking at",
                b.span,
                format!("`{name}` is never related to anything in scope"),
            )
            .with_help(format!(
                "add a relation such as `{name}: ... inside {}`, or compare a field of `{name}` with one in scope; otherwise it ranges over everything",
                self.live[0]
            )),
        );
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// One condition.
    fn cond(&mut self, c: &Cond) {
        match &c.node {
            CondKind::Or(cs) => {
                self.same_variables(c, cs);
                for x in cs {
                    self.cond(x);
                }
            }
            CondKind::And(cs) | CondKind::Any(cs) => {
                for x in cs {
                    self.cond(x);
                }
            }
            CondKind::Not(x) => self.cond(x),
            CondKind::Quant { binding, .. } => {
                self.anchor(binding);
                self.scoped(binding);
            }
            CondKind::Rel { subject, rel } => {
                self.term(subject);
                self.rel(rel);
            }
            CondKind::DefCall(call) => {
                for a in &call.args {
                    self.term(a);
                }
            }
            _ => self.leaf_terms(c),
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// The terms of a comparison-like condition.
    fn leaf_terms(&mut self, c: &Cond) {
        match &c.node {
            CondKind::Cmp { lhs, rhs, .. }
            | CondKind::RegexMatch { lhs, rhs }
            | CondKind::GlobMatch { lhs, rhs }
            | CondKind::In { lhs, rhs } => {
                self.term(lhs);
                self.term(rhs);
            }
            CondKind::Is { subject, .. }
            | CondKind::IsSnippet { subject, .. }
            | CondKind::HasAttr { subject, .. }
            | CondKind::Exists(subject)
            | CondKind::Flag(subject) => self.term(subject),
            _ => {}
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// GRL022: every branch of an `or` introduces the same variables.
    fn same_variables(&mut self, or: &Cond, branches: &[Cond]) {
        let sets: Vec<BTreeSet<String>> = branches.iter().map(introduced).collect();
        let Some(first) = sets.first() else { return };
        let Some(odd) = sets.iter().position(|s| s != first) else {
            return;
        };
        let extra: Vec<&String> = first.symmetric_difference(&sets[odd]).collect();
        let names: Vec<String> = extra.iter().map(|n| format!("`{n}`")).collect();
        self.out.push(
            Diagnostic::new(
                Code::Grl022,
                "the two sides of `or` look at different things",
                branches[odd].span,
                format!("{} only on one side", names.join(", ")),
            )
            .with_secondary(or.span, "in this `or`")
            .with_help("every side of `or` must introduce the same variables; move the differing one out of the `or`, or use one `some n: A|B` over both kinds"),
        );
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A relation's object terms.
    fn rel(&mut self, rel: &Rel) {
        match &rel.node {
            RelKind::Containment { object, .. }
            | RelKind::InUnit { object }
            | RelKind::Position { object, .. }
            | RelKind::Verb { object, .. } => self.object(object),
            RelKind::Under { term } => self.term(term),
            RelKind::Reaches {
                target,
                within,
                avoiding,
                ..
            } => {
                self.object(target);
                if let Some(b) = avoiding {
                    self.object(b);
                }
                if let Some(w) = within {
                    self.term(w);
                }
            }
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// An object that is a term.
    fn object(&mut self, o: &Object) {
        if let Object::Term(t) = o {
            self.term(t);
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// GRL023 on a path root; the other terms recurse.
    fn term(&mut self, t: &Term) {
        match &t.node {
            TermKind::Path(p) => {
                let root = &p.segments[0];
                if self.all.contains(&root.text) && !self.live.contains(&root.text) {
                    self.not_yet(root);
                }
            }
            TermKind::Count(b) => self.scoped(b),
            TermKind::Call(c) => {
                for a in &c.args {
                    self.term(a);
                }
            }
            TermKind::Binary { lhs, rhs, .. } | TermKind::Range { lo: lhs, hi: rhs } => {
                self.term(lhs);
                self.term(rhs);
            }
            TermKind::Literal(_) | TermKind::Knob(_) => {}
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// The GRL023 diagnostic for `root`.
    fn not_yet(&mut self, root: &crate::grl::ast::Word) {
        let name = &root.text;
        self.out.push(
            Diagnostic::new(
                Code::Grl023,
                format!("`{name}` is used before it is introduced"),
                root.span,
                "not introduced here",
            )
            .with_help(format!(
                "introduce it first with `for {name}: Kind` or `some {name}: Kind where ...`, and use it only after that"
            )),
        );
    }
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The variables a branch of an `or` introduces.
fn introduced(c: &Cond) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    names(c, &mut out);
    out
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Collect the quantified names under `c`.
fn names(c: &Cond, out: &mut BTreeSet<String>) {
    match &c.node {
        CondKind::Or(cs) | CondKind::And(cs) | CondKind::Any(cs) => {
            for x in cs {
                names(x, out);
            }
        }
        CondKind::Not(x) => names(x, out),
        CondKind::Quant { binding, .. } => {
            out.insert(binding.name.text.clone());
        }
        _ => {}
    }
}
