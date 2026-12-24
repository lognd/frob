//! The lease check of `frob refactor move/rename --apply`: a refactor writes files, so the worktree it runs in must hold a
//! live lease whose scope covers every path it moves or renames (docs/design/shared/refactoring.md, "refuse outside a lease").

// frob:ticket 01MAKA8ZH3PHQ28AT7H05E6Z64

use std::path::Path;

use gob_cli::{CliError, Context, Refusal, RefusalClass};
use gob_diagnostics::RemedyCommand;

/// A path a refactor writes, and whether it is a directory (then its contents count).
pub(crate) struct Written<'a> {
    pub(crate) path: &'a str,
    pub(crate) is_dir: bool,
}

/// True when `scope` covers `w`: a file by its own path, a directory by a file under it.
fn covered(scope: &[String], w: &Written<'_>) -> bool {
    let probe = if w.is_dir {
        format!("{}/x", w.path)
    } else {
        w.path.to_owned()
    };
    scope.iter().any(|entry| {
        frob_lease::overlap::ScopeMatcher::new(entry).is_ok_and(|m| m.is_match(&probe))
    })
}

/// The refusal naming `frob work <ticket> --here` as the way to hold a lease.
fn refuse(message: String, remedy: &str, next: RemedyCommand) -> CliError {
    Refusal::new(
        "E-REFACTOR-NOT-LEASED",
        RefusalClass::GuardNeedsAction,
        message,
    )
    .with_remedy(remedy)
    .with_command(next)
    .into()
}

/// Refuse `E-REFACTOR-NOT-LEASED` unless a live lease held in the worktree `root` covers every path of `written`.
// frob:ticket 01MAKA8ZH3PHQ28AT7H05E6Z64
pub(crate) fn require_lease(
    ctx: &Context,
    root: &Path,
    written: &[Written<'_>],
) -> Result<(), CliError> {
    let (store, _) = crate::ticket::open_lease_store(ctx)?;
    let here = gob_exec::canonical(root).unwrap_or_else(|_| root.to_path_buf());
    let held: Vec<frob_lease::Lease> = store
        .live_snapshot()?
        .into_iter()
        .filter(|l| {
            gob_exec::canonical(&l.holder.worktree).unwrap_or_else(|_| l.holder.worktree.clone())
                == here
        })
        .collect();
    tracing::debug!(held = held.len(), "refactor lease check");
    if held.is_empty() {
        return Err(refuse(
            format!(
                "--apply writes files, but no ticket is leased by {}; lease one first",
                gob_path::Shown::of(root)
            ),
            "run `frob work <ticket> --here` to lease a ticket for this checkout (or `frob work <ticket>` for its own worktree), then run the refactor again",
            RemedyCommand::new("frob", "work")
                .arg("<ticket>")
                .switch("here"),
        ));
    }
    let outside: Vec<&str> = written
        .iter()
        .filter(|w| !held.iter().any(|l| covered(&l.scope, w)))
        .map(|w| w.path)
        .collect();
    if outside.is_empty() {
        return Ok(());
    }
    Err(refuse(
        format!(
            "{} lie outside the scope of the lease held here ({})",
            outside.join(", "),
            held.iter()
                .map(|l| l.ticket.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        "widen the lease to cover those paths with `frob lease widen`, then run the refactor again",
        RemedyCommand::new("frob", "lease widen"),
    ))
}
