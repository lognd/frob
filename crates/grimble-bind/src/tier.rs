//! The tier of an obligation and its kind slots (evidence-strength.md 5): what VMOD021 reads.
//!
//! An obligation is **normal** (one kind of counting evidence) or **critical** (two distinct kinds). A planning owner
//! is critical when it writes `critical;`, or inherits it: a `requirements`-level owner (a goal under an actor) passes it
//! to the owners directly under it (the goals that refine it and the scenarios that realize it), and any other owner
//! passes it only to owners of its own reach level (a goal to the goals nested under it, a scenario to its arms, an impl
//! to its waypoints' outcome-map entries). It never descends to every impl. Derived critical: every boundary, and the
//! `idempotent` obligation of an impl whose step a `retry` repeats and whose reach may change state.
//!
//! Slots: each distinct kind among the counting items fills one slot; more items of one kind never add strength. A cited
//! test whose verdict is undecided, or a May match, may fill a slot it does not surely fill, so a shortfall it could close
//! is Unresolved, never a pass and never an Error.

// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ

use std::collections::{BTreeMap, BTreeSet};

use grimble_model::plan_index::PlanNode;

use crate::assertions::Kind;
use crate::evidence::Counts;
use crate::plan::is_actor_goal;
use crate::relation::ClauseResult;
use crate::runner::{RunnerItem, RunnerKind};

/// The rule id.
pub(crate) const RULE: &str = "VMOD021";

/// How many distinct kinds a critical obligation needs.
const CRITICAL_KINDS: usize = 2;

/// Every critical planning owner, by anchor, with why it is critical.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
pub(crate) fn critical_owners(nodes: &BTreeMap<&str, &PlanNode>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for n in nodes.values() {
        let why = if n.critical {
            Some("marked critical".to_owned())
        } else {
            inherited(nodes, n)
        };
        if let Some(why) = why {
            tracing::debug!(anchor = %n.anchor, %why, "critical owner");
            out.insert(n.anchor.clone(), why);
        }
    }
    out
}

/// Why `n` inherits `critical` from an owner above it, if it does.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn inherited(nodes: &BTreeMap<&str, &PlanNode>, n: &PlanNode) -> Option<String> {
    match n.kind {
        "goal" => goal_inherited(nodes, n),
        "scenario" => scenario_inherited(nodes, n),
        _ => None,
    }
}

/// A goal below an actor goal inherits from any marked goal above it: the actor goal passes it to the goal directly
/// under it, and that goal passes it on to the goals nested under it (one reach level).
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn goal_inherited(nodes: &BTreeMap<&str, &PlanNode>, n: &PlanNode) -> Option<String> {
    let mut at = n.parent.as_deref();
    while let Some(anchor) = at {
        let p = nodes.get(anchor).filter(|p| p.kind == "goal")?;
        if p.critical {
            return Some(format!("under goal {}, marked critical", p.name));
        }
        at = p.parent.as_deref();
    }
    None
}

/// A scenario inherits from a marked goal under an actor that it realizes; a goal of any other level passes nothing
/// to a scenario, which sits at another reach level.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn scenario_inherited(nodes: &BTreeMap<&str, &PlanNode>, n: &PlanNode) -> Option<String> {
    n.realizes
        .iter()
        .filter_map(|g| nodes.get(g.as_str()))
        .find(|g| g.critical && is_actor_goal(g))
        .map(|g| format!("realizes goal {}, marked critical", g.name))
}

/// Whether one cited test counts for the obligation at hand: `Some(true)`, `Some(false)`, or `None` when undecided.
pub(crate) type Judge<'j> = &'j dyn Fn(&ClauseResult, &str) -> Option<bool>;

/// Whether a differential runner's oracle is independent of what it compares: `Some(true)` fills the `differential`
/// slot, `Some(false)` reads the runner as `test`, `None` is undecided (it may fill the slot).
pub(crate) type RunnerJudge<'j> = &'j dyn Fn(&RunnerItem) -> Option<bool>;

/// The counting verdict a test carries (evidence-strength.md 4): the default [`Judge`].
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
pub(crate) fn by_verdict(r: &ClauseResult, test: &str) -> Option<bool> {
    match r.verdicts.get(test) {
        Some(Counts::Yes) => Some(true),
        Some(Counts::No(_)) => Some(false),
        Some(Counts::Unknown(_)) | None => None,
    }
}

/// The kind slots of one obligation's evidence.
#[derive(Debug, Default)]
pub(crate) struct Slots {
    /// The distinct kinds the counting items surely fill.
    pub kinds: BTreeSet<Kind>,
    /// True when an undecided item or a May or hidden match could fill a slot not yet filled.
    pub open: bool,
    /// Each cited item with its kind and, when it does not count, why.
    pub items: Vec<String>,
}

/// The slots `clauses` fill, each cited test judged by `judge`; a non-stub case path is one `test`
/// item, or with runners declared one item per runner that runs its cases: `differential` when `runner` says its
/// oracle is independent, else `test` (undecided: `test` now, and the `differential` slot is still open).
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
// frob:ticket 01MB805GEJA5Q9KJHRAQXVKSHA
pub(crate) fn slots(clauses: &[&ClauseResult], judge: Judge<'_>, runner: RunnerJudge<'_>) -> Slots {
    let mut s = Slots::default();
    let mut maybe: BTreeSet<Kind> = BTreeSet::new();
    for r in clauses {
        if r.case_ok {
            if r.case_runners.is_empty() {
                s.kinds.insert(Kind::Test);
                s.items.push(format!("{} (test, case)", r.clause.anchor));
            }
            for run in &r.case_runners {
                let kind = runner_kind(run, runner, &mut s, &mut maybe);
                s.items.push(format!(
                    "{} ({}, runner of {} cases)",
                    run.unit,
                    kind.word(),
                    run.cases.len()
                ));
            }
        }
        s.open |= !r.hidden.is_empty() || r.may() > 0;
        for h in r.test_hits() {
            let kind = r.kinds.get(&h.symref).copied().unwrap_or(Kind::Test);
            let verdict = judge(r, &h.symref);
            s.items.push(item_line(&h.symref, kind, verdict, r));
            match verdict {
                Some(true) => {
                    s.kinds.insert(kind);
                }
                Some(false) => {}
                None => {
                    maybe.insert(kind);
                }
            }
        }
    }
    s.open |= maybe.iter().any(|k| !s.kinds.contains(k));
    s.items.sort();
    s.items.dedup();
    s
}

/// The kind one runner fills, recorded in `s`: `differential` only for a checked oracle that is independent.
// frob:ticket 01MB805GEJA5Q9KJHRAQXVKSHA
fn runner_kind(
    run: &RunnerItem,
    runner: RunnerJudge<'_>,
    s: &mut Slots,
    maybe: &mut BTreeSet<Kind>,
) -> Kind {
    let verdict = if run.kind == RunnerKind::Differential {
        runner(run)
    } else {
        Some(false)
    };
    match verdict {
        Some(true) => {
            s.kinds.insert(Kind::Differential);
            Kind::Differential
        }
        Some(false) => {
            s.kinds.insert(Kind::Test);
            Kind::Test
        }
        None => {
            s.kinds.insert(Kind::Test);
            maybe.insert(Kind::Differential);
            Kind::Test
        }
    }
}

/// One item as the VMOD021 message lists it.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn item_line(test: &str, kind: Kind, counts: Option<bool>, r: &ClauseResult) -> String {
    let k = kind.word();
    match counts {
        Some(true) => format!("{test} ({k})"),
        Some(false) => {
            let why = r
                .verdicts
                .get(test)
                .and_then(Counts::why)
                .unwrap_or("it fails the check for this obligation");
            format!("{test} ({k}; does not count: {why})")
        }
        None => format!("{test} ({k}; undecided)"),
    }
}

/// VMOD021's detail for `subject` when a critical obligation has counting evidence of fewer than two kinds, and
/// whether it is undecided; `None` when nothing counts (PLAN005, PLAN006 or AMB008 is the finding) or two kinds do.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
pub(crate) fn shortfall(subject: &str, why: &str, s: &Slots) -> Option<(String, bool)> {
    if s.kinds.is_empty() || s.kinds.len() >= CRITICAL_KINDS {
        return None;
    }
    let has: Vec<&str> = s.kinds.iter().map(|k| k.word()).collect();
    let detail = format!(
        "{subject} is critical ({why}): needs {CRITICAL_KINDS} distinct kinds of counting evidence (test, property, static, differential); has {} of {CRITICAL_KINDS}: {}; items: {}",
        s.kinds.len(),
        has.join(", "),
        s.items.join(", ")
    );
    Some((detail, s.open))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slots_of(kinds: &[Kind], open: bool) -> Slots {
        Slots {
            kinds: kinds.iter().copied().collect(),
            open,
            items: vec!["t.py::a (test)".to_owned()],
        }
    }

    // frob:tests crates/grimble-bind/src/tier.rs::shortfall
    #[test]
    fn one_kind_falls_short_and_two_kinds_or_none_do_not() {
        let one = shortfall("impl x", "marked critical", &slots_of(&[Kind::Test], false));
        let (detail, undecided) = one.expect("one kind is short");
        assert!(detail.contains("has 1 of 2: test"), "{detail}");
        assert!(!undecided);
        assert!(shortfall("x", "w", &slots_of(&[Kind::Test, Kind::Property], false)).is_none());
        assert!(
            shortfall("x", "w", &slots_of(&[], true)).is_none(),
            "nothing counting is another rule's finding"
        );
    }

    // frob:tests crates/grimble-bind/src/tier.rs::shortfall
    #[test]
    fn an_open_slot_is_undecided_never_a_pass() {
        let (_, undecided) =
            shortfall("x", "w", &slots_of(&[Kind::Test], true)).expect("still short");
        assert!(undecided);
    }
}
