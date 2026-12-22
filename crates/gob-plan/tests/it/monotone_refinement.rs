//! Parity corpus tier T5 (`docs/design/shared/grl-v2/06-parity.md`, GRL v2 slice S10): learning a fact
//! may only move a binding's outcome toward a decision. Over seeded generated worlds, every May edge is
//! refined to Must and to absent, and no binding may flip: Fire stays Fire, Clean stays Clean, and only
//! Unresolved may become either. The wrappers `certainly` and `possibly` are the documented exception
//! (grl-spec.md 7.0.4) and are shown to be caught by the same check.

// frob:ticket 01MADZH38CVSBJXGPXVFR662YD

use crate::model_gen::{Rng, World, generate, refine, relations, rounds, seed};
use crate::support::PlanBuilder;

use gob_ir::Truth;
use gob_plan::exec::Input;
use gob_plan::exec::outcome::{Kind, outcomes};
use gob_plan::plan::{Certainty, Plan, Polarity, Quant};

/// What one function came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Clean,
    Unresolved,
    Fire,
}

/// The outcome of every function of `world` under `plan`.
// frob:ticket 01MADZH38CVSBJXGPXVFR662YD
fn cells(plan: &Plan, world: &World) -> Vec<Cell> {
    let input = Input {
        model: &world.model,
        source: None,
    };
    let out = outcomes(plan, &input, &relations(world)).expect("plan runs");
    world
        .fns
        .iter()
        .map(|f| {
            out.findings
                .iter()
                .find(|x| x.subject == Some(*f))
                .map_or(Cell::Clean, |x| match x.kind {
                    Kind::Fire => Cell::Fire,
                    Kind::Unresolved => Cell::Unresolved,
                })
        })
        .collect()
}

/// Whether learning moved `before` to `after` legally: only Unresolved may change.
// frob:ticket 01MADZH38CVSBJXGPXVFR662YD
fn refines(before: &[Cell], after: &[Cell]) -> bool {
    before
        .iter()
        .zip(after)
        .all(|(b, a)| *b == Cell::Unresolved || b == a)
}

/// `find f: function` with a `some t: function where t <verb> f` clause, in `pol`.
fn some_plan(pol: Polarity, verb: &str, cert: Certainty) -> Plan {
    let mut b = PlanBuilder::new("MONO001", pol);
    let f = b.find("function");
    b.end_subjects();
    let q = b.quant(Quant::Some, "function", |b, t| b.verb(t, verb, f, cert));
    b.clause(q);
    b.report(None, f, "hit");
    b.build()
}

/// `find f: function`, `no t: function where t <verb> f`.
fn no_plan(pol: Polarity, verb: &str) -> Plan {
    let mut b = PlanBuilder::new("MONO002", pol);
    let f = b.find("function");
    b.end_subjects();
    let q = b.quant(Quant::No, "function", |b, t| {
        b.verb(t, verb, f, Certainty::Default)
    });
    b.clause(q);
    b.report(None, f, "hit");
    b.build()
}

/// `find f: function`, called and not tested (two clauses).
fn called_untested(pol: Polarity) -> Plan {
    let mut b = PlanBuilder::new("MONO003", pol);
    let f = b.find("function");
    b.end_subjects();
    let some = b.quant(Quant::Some, "function", |b, t| {
        b.verb(t, "calls", f, Certainty::Default)
    });
    b.clause(some);
    let none = b.quant(Quant::No, "function", |b, t| {
        b.verb(t, "tests", f, Certainty::Default)
    });
    b.clause(none);
    b.report(None, f, "hit");
    b.build()
}

/// The monotone plans: no `certainly` or `possibly`.
fn monotone_plans() -> Vec<(&'static str, Plan)> {
    vec![
        (
            "P+ some calls",
            some_plan(Polarity::Pplus, "calls", Certainty::Default),
        ),
        (
            "P- some tests",
            some_plan(Polarity::Pminus, "tests", Certainty::Default),
        ),
        ("P+ no tests", no_plan(Polarity::Pplus, "tests")),
        ("P- no calls", no_plan(Polarity::Pminus, "calls")),
        ("P+ called, untested", called_untested(Polarity::Pplus)),
        ("P- called, untested", called_untested(Polarity::Pminus)),
    ]
}

/// The first illegal move learning one May edge of `world` causes under `plan`, as a description.
// frob:ticket 01MADZH38CVSBJXGPXVFR662YD
fn first_flip(plan: &Plan, world: &World) -> Option<String> {
    let before = cells(plan, world);
    for (at, e) in world.edges.iter().enumerate() {
        if e.truth != Truth::Unknown {
            continue;
        }
        for to in [Truth::Yes, Truth::No] {
            let after = cells(plan, &refine(world, at, to));
            if !refines(&before, &after) {
                return Some(format!(
                    "learning {e:?} is {to:?} moved {before:?} to {after:?}; edges {:?}",
                    world.edges
                ));
            }
        }
    }
    None
}

// frob:tests crates/gob-plan/src/exec/outcome/mod.rs::outcomes
#[test]
fn generated_worlds_are_reproducible_from_the_seed() {
    let edges = |s| {
        let mut r = Rng::new(s);
        (0..10).map(|_| generate(&mut r).edges).collect::<Vec<_>>()
    };
    assert_eq!(edges(3), edges(3));
    assert_ne!(edges(3), edges(4));
}

// frob:tests crates/gob-plan/src/exec/outcome/mod.rs::outcomes
#[test]
fn learning_a_may_edge_never_flips_a_decided_binding_in_any_monotone_plan() {
    let seed = seed();
    let mut rng = Rng::new(seed);
    let plans = monotone_plans();
    let (mut refined, mut moved) = (0_usize, 0_usize);
    for round in 0..rounds() {
        let world = generate(&mut rng);
        for (name, plan) in &plans {
            if let Some(why) = first_flip(plan, &world) {
                panic!("{name}: {why} (seed {seed} round {round})");
            }
        }
        let may = world
            .edges
            .iter()
            .filter(|e| e.truth == Truth::Unknown)
            .count();
        refined += may;
        moved += usize::from(may > 0);
    }
    assert!(
        refined > 0 && moved > 0,
        "no May edge was generated, so nothing was refined (seed {seed})"
    );
}

// frob:tests crates/gob-plan/src/exec/outcome/mod.rs::outcomes
#[test]
fn the_property_has_teeth_certainly_turns_unresolved_into_clean_then_fire() {
    let plan = some_plan(Polarity::Pplus, "calls", Certainty::Certainly);
    let mut rng = Rng::new(seed());
    let caught = (0..rounds())
        .map(|_| generate(&mut rng))
        .any(|w| first_flip(&plan, &w).is_some());
    assert!(
        caught,
        "a non-monotone plan must be flagged by the refinement check"
    );
}

// frob:tests crates/gob-plan/src/exec/outcome/mod.rs::outcomes
#[test]
fn only_unresolved_may_move_and_a_flip_is_rejected() {
    use Cell::{Clean, Fire, Unresolved};
    assert!(refines(&[Unresolved, Fire, Clean], &[Fire, Fire, Clean]));
    assert!(refines(&[Unresolved], &[Clean]));
    assert!(!refines(&[Fire], &[Clean]));
    assert!(!refines(&[Clean], &[Fire]));
    assert!(!refines(&[Fire], &[Unresolved]));
}
