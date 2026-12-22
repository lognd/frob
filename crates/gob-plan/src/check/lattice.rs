//! GRL026 and the lattice sorts (docs/design/shared/grl-v2/03-core.md section 3.3).
//!
//! A `lattice name { a < b < c }` header declares a finite chain. The order is the only way to
//! compare two members; `join` is the higher of two and `meet` the lower, so the pack never
//! supplies a join and monotonicity holds by construction.

use std::collections::BTreeMap;

use super::{Code, Diagnostic};
use crate::grl::ast::{HeaderKind, Lattice, Rule, Word};

/// A declared lattice sort: members from the bottom to the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatticeSort {
    /// The sort name.
    pub name: String,
    /// The members, lowest first.
    pub members: Vec<String>,
}

impl LatticeSort {
    /// The sort a declaration writes; it is not validated here (see [`check_rule`]).
    pub fn from_decl(decl: &Lattice) -> Self {
        Self {
            name: decl.name.text.clone(),
            members: decl.members.iter().map(|m| m.text.clone()).collect(),
        }
    }

    /// The position of `member` from the bottom, or `None` when it is not a member.
    pub fn rank(&self, member: &str) -> Option<usize> {
        self.members.iter().position(|m| m == member)
    }

    /// The lowest member.
    pub fn bottom(&self) -> Option<&str> {
        self.members.first().map(String::as_str)
    }

    /// The highest member.
    pub fn top(&self) -> Option<&str> {
        self.members.last().map(String::as_str)
    }

    /// `a <= b`, or `None` when either is not a member.
    pub fn leq(&self, a: &str, b: &str) -> Option<bool> {
        Some(self.rank(a)? <= self.rank(b)?)
    }

    /// The least upper bound of `a` and `b`.
    pub fn join(&self, a: &str, b: &str) -> Option<&str> {
        let at = self.rank(a)?.max(self.rank(b)?);
        self.members.get(at).map(String::as_str)
    }

    /// The greatest lower bound of `a` and `b`.
    pub fn meet(&self, a: &str, b: &str) -> Option<&str> {
        let at = self.rank(a)?.min(self.rank(b)?);
        self.members.get(at).map(String::as_str)
    }
}

// frob:ticket 01MADZGZTK6ZQRERW096ZBD4Y8
/// The lattice sorts `rule` declares, in source order.
pub fn sorts_of(rule: &Rule) -> Vec<LatticeSort> {
    rule.headers
        .iter()
        .filter_map(|h| match &h.node {
            HeaderKind::Lattice(l) => Some(LatticeSort::from_decl(l)),
            _ => None,
        })
        .collect()
}

// frob:ticket 01MADZGZTK6ZQRERW096ZBD4Y8
/// GRL026 for every lattice declaration of `rule` that is not a lattice or reuses a name.
pub(super) fn check_rule(rule: &Rule) -> Vec<Diagnostic> {
    let mut seen: BTreeMap<&str, &Word> = BTreeMap::new();
    let mut out = Vec::new();
    for h in &rule.headers {
        let HeaderKind::Lattice(l) = &h.node else {
            continue;
        };
        out.extend(name_reuse(l, seen.insert(&l.name.text, &l.name)));
        out.extend(too_small(l));
        out.extend(repeated_member(l));
    }
    out
}

fn name_reuse(l: &Lattice, earlier: Option<&Word>) -> Option<Diagnostic> {
    let first = earlier?;
    Some(
        Diagnostic::new(
            Code::Grl026,
            format!("the lattice `{}` is declared twice", l.name.text),
            l.name.span,
            "declared again here",
        )
        .with_secondary(first.span, "first declared here")
        .with_help("rename one of them, or delete the second"),
    )
}

fn too_small(l: &Lattice) -> Option<Diagnostic> {
    if l.members.len() >= 2 {
        return None;
    }
    Some(
        Diagnostic::new(
            Code::Grl026,
            format!("the lattice `{}` has fewer than two members", l.name.text),
            l.name.span,
            "needs a bottom and a top",
        )
        .with_help("write at least two members, lowest first: `lattice label { public < secret }`"),
    )
}

fn repeated_member(l: &Lattice) -> Option<Diagnostic> {
    let mut seen: BTreeMap<&str, &Word> = BTreeMap::new();
    for m in &l.members {
        if let Some(first) = seen.insert(&m.text, m) {
            return Some(
                Diagnostic::new(
                    Code::Grl026,
                    format!(
                        "`{}` appears twice in the lattice `{}`, so the order is not a chain",
                        m.text, l.name.text
                    ),
                    m.span,
                    "repeated member",
                )
                .with_secondary(first.span, "first written here")
                .with_help("a member has one place in the order; delete the repeat"),
            );
        }
    }
    None
}
