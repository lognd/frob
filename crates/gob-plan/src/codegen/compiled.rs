//! A plan compiled to an evaluation strategy by its cost class (grl-v2 06-parity.md section 7).
//!
//! C0 and C1 rules run as a prefiltered per-subject loop, C2 rules as a hash-join plan, and
//! everything else stays on the interpreter. The strategy names the executor path that already
//! implements it: the prefilter ([`outcomes_prefiltered`]) skips a file lacking a subject kind,
//! the scheduler tests one subject at a time with the cheapest tests first, and the equality-join
//! index buckets a quantifier's domain once. Compiling therefore changes no answer: [`Compiled::run`]
//! is the plan's outcomes, and the tests hold every strategy to that.

// frob:ticket 01MADZH6318A3GJQQ393GVDBC9

use super::class::{RuleClass, classify};
use crate::exec::outcome::outcomes;
use crate::exec::prefilter::{Filtered, outcomes_prefiltered};
use crate::exec::relations::Relations;
use crate::exec::{ExecError, Input};
use crate::plan::Plan;

/// How a compiled plan evaluates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    /// C0 and C1: skip files without the subject kind, then one subject at a time.
    PerSubjectLoop,
    /// C2: join through the equality index.
    HashJoin,
    /// C3 and C4: the plain interpreter, no prefilter.
    Interpreted,
}

impl Strategy {
    /// The strategy a class compiles to.
    #[must_use]
    pub fn of(class: RuleClass) -> Strategy {
        match class {
            RuleClass::C0 | RuleClass::C1 => Strategy::PerSubjectLoop,
            RuleClass::C2 => Strategy::HashJoin,
            RuleClass::C3 | RuleClass::C4 => Strategy::Interpreted,
        }
    }
}

/// A plan with its class and strategy fixed once, run over many files.
#[derive(Debug, Clone)]
pub struct Compiled {
    plan: Plan,
    class: RuleClass,
    strategy: Strategy,
}

impl Compiled {
    /// Compiles `plan`: classifies it and picks its strategy.
    #[must_use]
    pub fn new(plan: Plan) -> Self {
        let class = classify(&plan);
        tracing::debug!(rule = plan.rule(), class = class.name(), "plan compiled");
        Compiled {
            strategy: Strategy::of(class),
            class,
            plan,
        }
    }

    /// The plan's class.
    #[must_use]
    pub fn class(&self) -> RuleClass {
        self.class
    }

    /// The strategy the plan runs with.
    #[must_use]
    pub fn strategy(&self) -> Strategy {
        self.strategy
    }

    /// The plan that was compiled.
    #[must_use]
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// Runs the plan over one file by its strategy.
    ///
    /// # Errors
    /// As [`outcomes`].
    pub fn run(&self, input: &Input<'_>, rels: &Relations) -> Result<Filtered, ExecError> {
        match self.strategy {
            Strategy::PerSubjectLoop | Strategy::HashJoin => {
                outcomes_prefiltered(&self.plan, input, rels)
            }
            Strategy::Interpreted => outcomes(&self.plan, input, rels).map(Filtered::Ran),
        }
    }
}
