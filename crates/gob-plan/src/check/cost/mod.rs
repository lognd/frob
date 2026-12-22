//! The cost class of a rule (docs/design/shared/grl-v2/03-core.md section 4.2 and decision D8).
//!
//! [`cost_of`] builds the primal graph of a parsed rule (variables as vertices, an edge between
//! two variables that share an atom), bounds its width by a greedy elimination order and labels
//! the rule C0 to C4. The label is conservative: a rule is never reported cheaper than it is.
//! Nothing here rejects a rule; [`over_width_cap`] answers the pack policy question for a caller.

mod collect;
mod graph;

use crate::grl::ast::Rule;

/// The width a pack rule may not exceed without an explicit `allow_width`.
pub const PACK_WIDTH_CAP: usize = 4;

/// The five cost classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CostClass {
    /// One subject variable, no joins.
    C0,
    /// Joins only through containment or position: confined to one file or parent.
    C1,
    /// Acyclic joins.
    C2,
    /// Cyclic joins of width at most [`PACK_WIDTH_CAP`].
    C3,
    /// A closure, or width above [`PACK_WIDTH_CAP`].
    C4,
}

impl CostClass {
    /// The class as printed, such as `C2`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::C0 => "C0",
            Self::C1 => "C1",
            Self::C2 => "C2",
            Self::C3 => "C3",
            Self::C4 => "C4",
        }
    }
}

/// A rule's class with the numbers behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cost {
    /// The class.
    pub class: CostClass,
    /// Upper bound on the variables live at once; 0 for a rule with no variables.
    pub width: usize,
    /// How many `reaches` closures the rule holds.
    pub closures: usize,
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Every name `rule` binds with `find`, `for`, `some`, `no` or `count`.
pub(super) fn declared_names(rule: &Rule) -> std::collections::BTreeSet<String> {
    collect::collect(rule).declared
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The variables a binding's relations and filter mention (its own name included).
pub(super) fn mentions(b: &crate::grl::ast::Binding) -> std::collections::BTreeSet<String> {
    collect::mentions(b)
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Classify `rule`.
pub fn cost_of(rule: &Rule) -> Cost {
    let c = collect::collect(rule);
    let g = graph::primal(&c);
    let width = graph::width(&g);
    Cost {
        class: class_of(&c, &g, width),
        width,
        closures: c.closures,
    }
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The class from the collected atoms, the primal graph and its width.
fn class_of(c: &collect::Collected, g: &graph::Primal, width: usize) -> CostClass {
    if c.closures > 0 || width > PACK_WIDTH_CAP {
        CostClass::C4
    } else if c.declared.len() <= 1 {
        CostClass::C0
    } else if joins_are_local(c) {
        CostClass::C1
    } else if is_binary_forest(c, g) {
        CostClass::C2
    } else {
        CostClass::C3
    }
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Whether every atom that joins two variables is a containment or position relation.
fn joins_are_local(c: &collect::Collected) -> bool {
    c.atoms
        .iter()
        .all(|a| a.local || declared_in(c, a).count() < 2)
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// The declared variables of an atom.
fn declared_in<'a>(
    c: &'a collect::Collected,
    a: &'a collect::Atom,
) -> impl Iterator<Item = &'a String> {
    a.vars.iter().filter(|v| c.declared.contains(*v))
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// A forest whose atoms each join at most two variables (a larger atom is a hyperedge the pair
/// graph cannot vouch for, so it is left to C3).
fn is_binary_forest(c: &collect::Collected, g: &graph::Primal) -> bool {
    graph::is_forest(g) && c.atoms.iter().all(|a| declared_in(c, a).count() <= 2)
}

// frob:ticket 01MADZGYMN8ZWVKEMBYS4K8FAA
/// Whether `cost` breaks the pack width cap; `allow_width` is the pack's declared override.
pub fn over_width_cap(cost: &Cost, allow_width: Option<usize>) -> bool {
    cost.width > allow_width.unwrap_or(PACK_WIDTH_CAP).max(PACK_WIDTH_CAP)
}
