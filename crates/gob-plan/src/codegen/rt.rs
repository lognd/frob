//! The shared runtime of every generated rule module: its error type and the embedded-plan runner.
//!
//! Keeping these here leaves each generated file with only its plan bytes and a one-line `run`.

// frob:ticket 01MADZH6318A3GJQQ393GVDBC9

use crate::exec::outcome::{Outcomes, outcomes};
use crate::exec::relations::Relations;
use crate::exec::{ExecError, Input};
use crate::plan::{Plan, PlanError};

/// Why a generated rule could not run.
#[derive(Debug)]
pub enum RunError {
    /// The embedded bytes are malformed.
    Plan(PlanError),
    /// The executor refused the plan.
    Exec(ExecError),
}

/// Loads the embedded plan `bytes` and runs it over `input`.
///
/// # Errors
/// A [`RunError`] when the bytes are malformed or the executor refuses the plan.
pub fn run_plan(
    bytes: &'static [u8],
    input: &Input<'_>,
    rels: &Relations,
) -> Result<Outcomes, RunError> {
    let plan = Plan::load_embedded(bytes).map_err(RunError::Plan)?;
    outcomes(&plan, input, rels).map_err(RunError::Exec)
}
