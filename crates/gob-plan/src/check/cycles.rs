//! GRL024: derived relations that read each other through a negation (docs/design/shared/grl-v2/03-core.md
//! section 4.4). Nodes are the rule's `def`s plus the rule itself (its `forbid`/`require`/`where`
//! clauses read defs); a read is negative under `not`, `no`, `count` and `require`.

use std::collections::BTreeSet;

use gob_text::Span;

use super::strata::{Edge, negative_cycle};
use super::{Code, Diagnostic};
use crate::grl::ast::{
    Binding, Call, ClauseKind, Cond, CondKind, Object, Quant, Rel, RelKind, Rule, Term, TermKind,
};

/// One read with the call that makes it.
struct Read {
    edge: Edge,
    span: Span,
}

/// Walks one body, noting every read of a def.
struct Reads<'r> {
    defs: &'r BTreeSet<&'r str>,
    from: String,
    out: Vec<Read>,
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The GRL024 diagnostic of `rule`: a negative cycle among its defs, if any.
pub(super) fn check_rule(rule: &Rule) -> Vec<Diagnostic> {
    let reads = reads_of(rule);
    let edges: Vec<Edge> = reads.iter().map(|r| r.edge.clone()).collect();
    let Some(cycle) = negative_cycle(&edges) else {
        return Vec::new();
    };
    let span_of = |e: &Edge| reads.iter().find(|r| r.edge == *e).map(|r| r.span);
    let Some(first) = cycle.first().and_then(span_of) else {
        return Vec::new();
    };
    let mut d = Diagnostic::new(
        Code::Grl024,
        "these helpers read each other through a negation",
        first,
        "this read needs the helper below it to be finished",
    )
    .with_note(describe(&cycle))
    .with_help("break the cycle, or merge the helpers into one");
    for e in cycle.iter().skip(1).filter_map(span_of) {
        d = d.with_secondary(e, "part of the cycle");
    }
    vec![d]
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// `a -> b (negated) -> a`.
fn describe(cycle: &[Edge]) -> String {
    let mut steps = Vec::new();
    for e in cycle {
        let sign = if e.negative { " (negated)" } else { "" };
        steps.push(format!("`{}` reads `{}`{sign}", e.from, e.to));
    }
    steps.join("; ")
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Every read of a def by a def or by the rule's own clauses.
fn reads_of(rule: &Rule) -> Vec<Read> {
    let defs: BTreeSet<&str> = rule
        .clauses
        .iter()
        .filter_map(|c| match &c.node {
            ClauseKind::Def(d) => Some(d.name.text.as_str()),
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    for c in &rule.clauses {
        let (from, cond, neg) = match &c.node {
            ClauseKind::Def(d) => (d.name.text.clone(), Some(&d.body), false),
            ClauseKind::Where(x) | ClauseKind::Forbid(x) => (rule.id.text.clone(), Some(x), false),
            ClauseKind::Require(x) => (rule.id.text.clone(), Some(x), true),
            _ => (rule.id.text.clone(), None, false),
        };
        let mut w = Reads {
            defs: &defs,
            from,
            out: Vec::new(),
        };
        if let Some(x) = cond {
            w.cond(x, neg);
        }
        if let Some(b) = clause_binding(&c.node) {
            w.binding(b.0, b.1);
        }
        out.extend(w.out);
    }
    out
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The binding of a clause and whether it reads negatively.
fn clause_binding(c: &ClauseKind) -> Option<(&Binding, bool)> {
    match c {
        ClauseKind::Find(b) | ClauseKind::For(b) => Some((b, false)),
        ClauseKind::Quant { quant, binding } => Some((binding, *quant == Quant::No)),
        _ => None,
    }
}

impl Reads<'_> {
    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A call of a def is a read.
    fn call(&mut self, call: &Call, neg: bool) {
        if self.defs.contains(call.name.text.as_str()) {
            self.out.push(Read {
                edge: Edge {
                    from: self.from.clone(),
                    to: call.name.text.clone(),
                    negative: neg,
                },
                span: call.span,
            });
        }
        for a in &call.args {
            self.term(a, neg);
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A binding's relations and filter.
    fn binding(&mut self, b: &Binding, neg: bool) {
        for r in &b.rels {
            self.rel(r, neg);
        }
        if let Some(f) = &b.filter {
            self.cond(f, neg);
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// One condition.
    fn cond(&mut self, c: &Cond, neg: bool) {
        match &c.node {
            CondKind::Or(cs) | CondKind::And(cs) | CondKind::Any(cs) => {
                for x in cs {
                    self.cond(x, neg);
                }
            }
            CondKind::Not(x) => self.cond(x, true),
            CondKind::Quant { quant, binding } => {
                self.binding(binding, neg || *quant == Quant::No);
            }
            CondKind::Rel { subject, rel } => {
                self.term(subject, neg);
                self.rel(rel, neg);
            }
            CondKind::DefCall(call) => self.call(call, neg),
            _ => self.leaf_terms(c, neg),
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// The terms of a comparison-like condition.
    fn leaf_terms(&mut self, c: &Cond, neg: bool) {
        match &c.node {
            CondKind::Cmp { lhs, rhs, .. }
            | CondKind::RegexMatch { lhs, rhs }
            | CondKind::GlobMatch { lhs, rhs }
            | CondKind::In { lhs, rhs } => {
                self.term(lhs, neg);
                self.term(rhs, neg);
            }
            CondKind::Is { subject, .. }
            | CondKind::IsSnippet { subject, .. }
            | CondKind::HasAttr { subject, .. }
            | CondKind::Exists(subject)
            | CondKind::Flag(subject) => self.term(subject, neg),
            _ => {}
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A relation's object terms.
    fn rel(&mut self, rel: &Rel, neg: bool) {
        match &rel.node {
            RelKind::Containment { object, .. }
            | RelKind::InUnit { object }
            | RelKind::Position { object, .. }
            | RelKind::Verb { object, .. } => self.object(object, neg),
            RelKind::Under { term } => self.term(term, neg),
            RelKind::Reaches {
                target,
                within,
                avoiding,
                ..
            } => {
                self.object(target, neg);
                if let Some(b) = avoiding {
                    self.object(b, neg);
                }
                if let Some(w) = within {
                    self.term(w, neg);
                }
            }
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// An object that is a term.
    fn object(&mut self, o: &Object, neg: bool) {
        if let Object::Term(t) = o {
            self.term(t, neg);
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A term; a `count` is an aggregate, so what it reads is read negatively.
    fn term(&mut self, t: &Term, neg: bool) {
        match &t.node {
            TermKind::Count(b) => self.binding(b, true),
            TermKind::Call(c) => self.call(c, neg),
            TermKind::Binary { lhs, rhs, .. } | TermKind::Range { lo: lhs, hi: rhs } => {
                self.term(lhs, neg);
                self.term(rhs, neg);
            }
            TermKind::Path(_) | TermKind::Literal(_) | TermKind::Knob(_) => {}
        }
    }
}
