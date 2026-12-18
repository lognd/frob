//! Language v3 obligations (language-v3-exploration.md): an actor's `never uses`, a goal's `survives`
//! references, evidence written on scenario terminals, and the per-arm evidence an impl owns.
//!
//! Nothing here fires on a model that writes none of the v3 clauses, except that evidence on an impl
//! moves the arm obligation (PLAN006) from the scenarios that use the step to the impl.

// frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT

use std::collections::BTreeSet;

use grimble_model::plan_index::{ClauseFor, PlanClause, PlanNode};

use super::{Cx, Ob, covering_evidence};

/// The most includes followed from one scenario when collecting its paths.
const MAX_DEPTH: usize = 64;

/// True when `c` is written on an `end err(..)` terminal of the scenario `n`.
pub(super) fn on_err_leaf(n: &PlanNode, c: &PlanClause) -> bool {
    c.leaf.and_then(|i| n.leaves.get(i)).is_some_and(|l| !l.ok)
}

/// True when the scenario `n` writes evidence on a terminal: it uses the language v3 position.
fn writes_terminal_evidence(n: &PlanNode) -> bool {
    n.leaves.iter().any(|l| !l.evidence.is_empty())
        || n.planned_rows.iter().any(|c| c.leaf.is_some())
}

/// True when a clause of `n` is a `for STEP.VARIANT` pair: the impl writes per-arm evidence.
fn has_arm_clause(n: &PlanNode) -> bool {
    n.clauses
        .iter()
        .any(|c| c.realization_kind.is_none() && matches!(c.pair, Some(ClauseFor::Pair(_))))
}

/// The impls of `step` that write per-arm evidence, in anchor order.
fn arm_impls<'a>(cx: &Cx<'a>, step: &'a str) -> Vec<&'a PlanNode> {
    let mut v: Vec<&PlanNode> = cx
        .step_impls(step)
        .filter(|i| !i.whole_sorry && has_arm_clause(i))
        .collect();
    v.sort_by(|a, b| a.anchor.cmp(&b.anchor));
    v
}

/// True when an impl of `step` owns its arms (writes per-arm evidence), so no scenario owes them.
pub(super) fn arms_owned_by_impl(cx: &Cx<'_>, step: &str) -> bool {
    cx.step_impls(step)
        .any(|i| !i.whole_sorry && has_arm_clause(i))
}

/// PLAN006 for the arms of an impl that writes per-arm evidence: each outcome of its step owes one
/// resolving `verified_by` across the impls of the step, once.
pub(super) fn impl_arm_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    let Some(step) = n.impl_step.as_deref() else {
        return Vec::new();
    };
    let Some(sn) = cx.nodes.get(step) else {
        return Vec::new();
    };
    let owners = arm_impls(cx, step);
    // reported once, on the first impl of the step that writes arm evidence
    if owners.first().is_none_or(|f| f.anchor != n.anchor) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (variant, _) in &sn.outcomes {
        let ev: Vec<&str> = owners
            .iter()
            .flat_map(|i| covering_evidence(&i.clauses, step, variant))
            .collect();
        if ev.iter().any(|a| cx.ok_evidence(a, false)) {
            continue;
        }
        let mut ob = Ob::new(
            "PLAN006",
            "uncovered_impl_arm",
            n,
            format!(
                "outcome {}.{variant} has no covering `{variant} verified_by` on the impl of {}{}",
                sn.name,
                sn.name,
                super::why_not_counting(cx, &ev)
            ),
        );
        ob.undecided = ev.iter().any(|a| cx.ok_evidence(a, true));
        tracing::debug!(anchor = %n.anchor, step, variant = %variant, undecided = ob.undecided, "uncovered impl arm");
        out.push(ob);
    }
    out
}

/// The actor that starts `scenario`: the owner of the first step of its main chain, through includes.
fn trigger<'a>(cx: &Cx<'a>, scenario: &'a PlanNode) -> Option<&'a str> {
    let mut at = scenario;
    for _ in 0..MAX_DEPTH {
        let first = at.first.as_deref()?;
        let n = cx.nodes.get(first)?;
        match n.kind {
            "step" => return Some(n.owner.as_str()).filter(|o| o.starts_with("actor/")),
            "scenario" => at = n,
            _ => return None,
        }
    }
    None
}

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
/// Every step the paths of `scenario` use, through includes, and why its paths are not all known:
/// a chain of the closure ends in `sorry`, or an `include` of it names no scenario.
fn path_steps<'a>(
    cx: &Cx<'a>,
    scenario: &'a PlanNode,
) -> (BTreeSet<&'a str>, Option<&'static str>) {
    let mut steps = BTreeSet::new();
    let mut gap = None;
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut todo = vec![scenario];
    while let Some(s) = todo.pop() {
        if !seen.insert(s.anchor.as_str()) || seen.len() > MAX_DEPTH * MAX_DEPTH {
            continue;
        }
        if s.unknown_include {
            gap = Some("it includes a scenario that resolves to nothing");
        } else if gap.is_none() && (s.chain_sorry || s.whole_sorry) {
            gap = Some("a chain of it ends in sorry");
        }
        steps.extend(s.uses.iter().map(String::as_str));
        todo.extend(
            s.includes
                .iter()
                .filter_map(|i| cx.nodes.get(i.as_str()).copied()),
        );
    }
    (steps, gap)
}

/// PLAN071 for each scenario an actor triggers whose paths contain a step the actor `never uses`;
/// PLAN073 for a reference naming no step.
pub(super) fn never_uses_obs(cx: &Cx<'_>, actor: &PlanNode) -> Vec<Ob> {
    let mut out = Vec::new();
    let bad_refs: BTreeSet<&String> = actor.never_uses_unresolved.iter().collect();
    for bad in bad_refs {
        out.push(Ob::new(
            "PLAN073",
            "unresolved_ref",
            actor,
            format!("`never uses {bad}` of {} names no step", actor.name),
        ));
    }
    let triggered: Vec<&PlanNode> = cx
        .nodes
        .values()
        .copied()
        .filter(|s| s.kind == "scenario" && trigger(cx, s) == Some(actor.anchor.as_str()))
        .collect();
    let forbidden: BTreeSet<&String> = actor.never_uses.iter().collect();
    for step in forbidden {
        let label = step.strip_prefix("step/").unwrap_or(step);
        for s in &triggered {
            let (steps, gap) = path_steps(cx, s);
            if steps.contains(step.as_str()) {
                out.push(Ob::new(
                    "PLAN071",
                    "never_uses_violated",
                    s,
                    format!(
                        "{} is triggered by {}, which never uses {label}, but a path of it contains the step",
                        s.name, actor.name
                    ),
                ));
            } else if let Some(gap) = gap {
                let mut ob = Ob::new(
                    "PLAN071",
                    "never_uses_violated",
                    s,
                    format!(
                        "{} is triggered by {}, which never uses {label}; {gap}, so its paths are not all known",
                        s.name, actor.name
                    ),
                );
                ob.undecided = true;
                out.push(ob);
            }
        }
    }
    out
}

/// PLAN073 for a `survives` reference of a goal that names no actor or node.
pub(super) fn survives_obs(goal: &PlanNode) -> Vec<Ob> {
    goal.survives_unresolved
        .iter()
        .map(|bad| {
            Ob::new(
                "PLAN073",
                "unresolved_ref",
                goal,
                format!("`survives {bad}` of {} names no actor or node", goal.name),
            )
        })
        .collect()
}

/// The own evidence of leaf `i` of `n`, resolving at lo (`hi` false) or possibly at hi.
fn leaf_has_evidence(cx: &Cx<'_>, n: &PlanNode, i: usize, hi: bool) -> bool {
    n.leaves[i].evidence.iter().any(|a| cx.ok_evidence(a, hi))
}

/// PLAN072 for a leaf of a scenario that writes terminal evidence and owes its own: every leaf of a
/// `critical` scenario, and every leaf when `[grimble] composition = false`. With composition on, a
/// failing leaf with no evidence is composed from the arms on it, whose unit evidence PLAN006 owes.
pub(super) fn leaf_obs(cx: &Cx<'_>, n: &PlanNode) -> Vec<Ob> {
    if n.whole_sorry || !writes_terminal_evidence(n) {
        return Vec::new();
    }
    let critical = cx.critical.contains_key(&n.anchor);
    let composition = cx.reach.is_none_or(|r| r.composition);
    if !critical && composition {
        return Vec::new();
    }
    // the first `end ok` leaf: PLAN005 owes it, so it is skipped here while PLAN005 fires
    let first_ok = n.leaves.iter().position(|l| l.ok);
    let counted = super::counts_own_evidence(n);
    let mut out = Vec::new();
    for (i, l) in n.leaves.iter().enumerate() {
        if leaf_has_evidence(cx, n, i, false) {
            continue;
        }
        if first_ok == Some(i) && !counted {
            continue;
        }
        if first_ok == Some(i) && super::scenario_level_evidence(n) {
            continue;
        }
        let why = if critical {
            "its scenario is critical, which needs evidence of the path itself"
        } else {
            "composition is off, so every path owes its own"
        };
        let mut ob = Ob::new(
            "PLAN072",
            "leaf_unverified",
            n,
            format!(
                "end {} of {} has no resolving verified_by on the terminal; {why}",
                l.terminal, n.name
            ),
        );
        ob.undecided = leaf_has_evidence(cx, n, i, true);
        out.push(ob);
    }
    out
}

// frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
/// PLAN074 (V3-C01) for an impl of a step owned by an actor that writes `channel KIND, ...;`: a
/// realization kind outside those channels. An actor with no `channel` clause is PLAN007's.
pub(super) fn channel_ob(cx: &Cx<'_>, i: &PlanNode) -> Option<Ob> {
    let step = i.impl_step.as_deref()?;
    let actor = cx.nodes.get(cx.nodes.get(step)?.owner.as_str())?;
    let channels = actor.channels.as_ref()?;
    let mut outside: Vec<&str> = i
        .clauses
        .iter()
        .filter_map(|c| c.realization_kind.as_deref())
        .filter(|k| !channels.iter().any(|c| c == k))
        .collect();
    outside.sort_unstable();
    outside.dedup();
    if outside.is_empty() {
        return None;
    }
    Some(Ob::new(
        "PLAN074",
        "",
        i,
        format!(
            "realization kind [{}] is outside the channels [{}] of {}",
            outside.join(", "),
            channels.join(", "),
            actor.name
        ),
    ))
}
