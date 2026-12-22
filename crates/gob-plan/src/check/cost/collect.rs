//! Collecting the atoms of a rule: which variables each part of the body mentions together
//! (docs/design/shared/grl-v2/03-core.md section 4.2, primal graph).

use std::collections::BTreeSet;

use crate::grl::ast::{
    Binding, Clause, ClauseKind, Cond, CondKind, Object, Rel, RelKind, Rule, Term, TermKind,
};

/// Variables mentioned together by one part of the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Atom {
    /// The variable names, bound or not (filtered against the declared set later).
    pub(super) vars: BTreeSet<String>,
    /// A containment or position relation: a join inside one file or one parent.
    pub(super) local: bool,
}

/// Everything the cost class needs from one rule body.
#[derive(Debug, Default)]
pub(super) struct Collected {
    /// Names introduced by `find`, `some`, `no` and `count`.
    pub(super) declared: BTreeSet<String>,
    /// Atoms in source order.
    pub(super) atoms: Vec<Atom>,
    /// How many `reaches` closures the rule holds.
    pub(super) closures: usize,
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Walk every clause of `rule`.
pub(super) fn collect(rule: &Rule) -> Collected {
    let mut c = Collected::default();
    for clause in &rule.clauses {
        c.clause(clause);
    }
    c
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Every variable a binding's relations and filter mention, its own name included.
pub(super) fn mentions(b: &Binding) -> BTreeSet<String> {
    let mut c = Collected::default();
    c.binding(b);
    c.atoms.into_iter().flat_map(|a| a.vars).collect()
}

impl Collected {
    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// Record one atom over `vars`.
    fn push(&mut self, vars: BTreeSet<String>, local: bool) {
        self.atoms.push(Atom { vars, local });
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// One clause; defs and fixes hold no joins of their own.
    // frob:ticket 01MADZGF0R19HXK50TC30DCPAM
    fn clause(&mut self, clause: &Clause) {
        match &clause.node {
            ClauseKind::Find(b) | ClauseKind::For(b) | ClauseKind::Quant { binding: b, .. } => {
                self.binding(b);
            }
            ClauseKind::Where(cond) | ClauseKind::Forbid(cond) | ClauseKind::Require(cond) => {
                self.cond(cond);
            }
            ClauseKind::Report(r) => {
                self.push(BTreeSet::from([r.target.text.clone()]), true);
                r.when.iter().for_each(|w| self.cond(w));
            }
            ClauseKind::Note(n) => self.push(BTreeSet::from([n.target.text.clone()]), true),
            ClauseKind::Unresolved(u) => self.cond(&u.when),
            ClauseKind::Def(_) | ClauseKind::Fix(_) => {}
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A binding declares its variable, relates it to its relation objects and filters it.
    fn binding(&mut self, b: &Binding) {
        let name = b.name.text.clone();
        self.declared.insert(name.clone());
        self.push(BTreeSet::from([name.clone()]), true);
        for rel in &b.rels {
            self.rel(BTreeSet::from([name.clone()]), rel);
        }
        b.filter.iter().for_each(|f| self.cond(f));
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// A relation joins its subject variables to its object's.
    fn rel(&mut self, mut vars: BTreeSet<String>, rel: &Rel) {
        let mut local = false;
        match &rel.node {
            RelKind::Containment { object, .. } | RelKind::Position { object, .. } => {
                local = true;
                vars.extend(self.object(object));
            }
            RelKind::InUnit { object } | RelKind::Verb { object, .. } => {
                vars.extend(self.object(object));
            }
            RelKind::Under { term } => vars.extend(self.term(term)),
            RelKind::Reaches {
                target,
                within,
                avoiding,
                ..
            } => {
                self.closures += 1;
                vars.extend(self.object(target));
                if let Some(b) = avoiding {
                    vars.extend(self.object(b));
                }
                if let Some(w) = within {
                    vars.extend(self.term(w));
                }
            }
        }
        self.push(vars, local);
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// Variables an object names; an anonymous shape names none.
    fn object(&mut self, object: &Object) -> BTreeSet<String> {
        match object {
            Object::Term(t) => self.term(t),
            Object::Shape(_) => BTreeSet::new(),
        }
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// Variables a term reads; a `count` binding is walked for its own atoms.
    fn term(&mut self, term: &Term) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        match &term.node {
            TermKind::Path(p) => out.extend(p.segments.first().map(|s| s.text.clone())),
            TermKind::Count(b) => self.binding(b),
            TermKind::Call(c) => c.args.iter().for_each(|a| out.extend(self.term(a))),
            TermKind::Binary { lhs, rhs, .. } | TermKind::Range { lo: lhs, hi: rhs } => {
                out.extend(self.term(lhs));
                out.extend(self.term(rhs));
            }
            TermKind::Literal(_) | TermKind::Knob(_) => {}
        }
        out
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// Two terms compared or matched: one atom over both.
    fn pair(&mut self, a: &Term, b: &Term) {
        let mut vars = self.term(a);
        vars.extend(self.term(b));
        self.push(vars, false);
    }

    // frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
    /// One condition.
    fn cond(&mut self, cond: &Cond) {
        match &cond.node {
            CondKind::Or(cs) | CondKind::And(cs) | CondKind::Any(cs) => {
                for c in cs {
                    self.cond(c);
                }
            }
            CondKind::Not(c) => self.cond(c),
            CondKind::Quant { binding, .. } => self.binding(binding),
            CondKind::Rel { subject, rel } => {
                let vars = self.term(subject);
                self.rel(vars, rel);
            }
            CondKind::Cmp { lhs, rhs, .. }
            | CondKind::RegexMatch { lhs, rhs }
            | CondKind::GlobMatch { lhs, rhs }
            | CondKind::In { lhs, rhs } => self.pair(lhs, rhs),
            CondKind::Is { subject, .. }
            | CondKind::IsSnippet { subject, .. }
            | CondKind::HasAttr { subject, .. }
            | CondKind::Exists(subject)
            | CondKind::Flag(subject) => {
                let vars = self.term(subject);
                self.push(vars, false);
            }
            CondKind::DefCall(call) => {
                let mut vars = BTreeSet::new();
                call.args.iter().for_each(|a| vars.extend(self.term(a)));
                self.push(vars, false);
            }
        }
    }
}
