//! First-run teaching: a verb that needs `frob.toml` in a repository without one says what to run.
// frob:ticket 01M40FXV09GYGBH9YZZANDZXZ4
//!
//! The text is built once by [`teaching_message`] so broader first-run teaching can reuse it.

use gob_path::Shown;
use std::path::Path;

use gob_cli::{CliError, Context, Refusal, RefusalClass};
use gob_diagnostics::RemedyCommand;

use crate::workspace::Located;

/// Stable refusal code for "no frob.toml here".
pub const CODE_NO_CONFIG: &str = "E-NO-CONFIG";

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
/// The registry entry of [`CODE_NO_CONFIG`]: `frob explain E-NO-CONFIG` prints it, and the refusal's
/// command is built from its `next`.
pub const NO_CONFIG: gob_cli::ErrorDoc = gob_cli::ErrorDoc {
    code: CODE_NO_CONFIG,
    product: Some(crate::PRODUCT),
    summary: "A verb that reads frob.toml ran in a repository without one; outside a git work tree the refusal names `git init` first.",
    next: "init",
    topic: "first",
};

gob_cli::error_docs!(NO_CONFIG);

/// Verbs that work without a `frob.toml` (they create it, read nothing from it, or are read-only).
const NO_CONFIG_VERBS: &[&str] = &[
    // frob:ticket 01MA5Z129ZF2BHS4ZK0YDMQKKC
    // A harness runs the hooks in every session; without frob.toml they answer, never refuse.
    "agent hook",
    "doctor",
    "explain",
    "init",
    "next",
    "schema",
    "tutorial",
    "config show",
    // frob:ticket 01MA5Z1DK2PDBBW8N6V8HG2J2F
    // `config sync` only adds knobs to an existing frob.toml; creating one is `frob init`, so it refuses here.
    "ledger merge-driver",
    "update",
];

/// The two-sentence intro, the one command, and what `frob init` writes (docs/design/shared/cli-contract.md section 1.4).
pub fn teaching_message() -> String {
    [
        "frob is the enforcement layer for this repository: a git-tracked ticket queue, an obligation graph and gates that keep code, tests and docs in step.",
        "This repository has no frob.toml, so run `frob init` to set it up; it will write:",
        "  - frob.toml with every enforcement knob materialized at its default",
        "  - a .gitignore entry for .frob/",
        "  - .gitattributes and the frob merge driver for the ticket ledger",
        "For a read-only look first, run `frob doctor`.",
    ]
    .join("\n")
}

/// The refusal for a verb that needs config, given whether `cwd` is inside a git work tree.
pub fn no_config_refusal(in_repo: bool) -> Refusal {
    if in_repo {
        Refusal::new(
            CODE_NO_CONFIG,
            RefusalClass::GuardNeedsAction,
            teaching_message(),
        )
        .with_command(NO_CONFIG.command(crate::PRODUCT))
    } else {
        Refusal::new(
            CODE_NO_CONFIG,
            RefusalClass::GuardNeedsAction,
            "frob is the enforcement layer for a git repository (tickets, obligation graph, gates), and this directory is not inside one.\nRun frob inside a git work tree, or run `git init` here first and then `frob init`.\nFor a read-only look, run `frob doctor`.",
        )
        .with_command(RemedyCommand::new("git", "init"))
    }
}

/// Guard for [`gob_cli::Cli::with_guard`]: stop config-needing verbs when `frob.toml` is absent.
///
/// # Errors
///
/// `E-NO-CONFIG` (exit 3, remedy `frob init` or `git init`) when `verb` needs config and none exists.
pub fn require_config(verb: &str, ctx: &Context) -> Result<(), CliError> {
    if NO_CONFIG_VERBS.contains(&verb) {
        tracing::debug!(verb, "verb needs no frob.toml");
        return Ok(());
    }
    check_dir(verb, &ctx.cwd)
}

/// Refuse when the repository containing `cwd` has no `frob.toml` (or `cwd` is not in one).
fn check_dir(verb: &str, cwd: &Path) -> Result<(), CliError> {
    let located = Located::discover(cwd);
    let in_repo = located.require_repo().is_ok();
    if in_repo && located.root.join("frob.toml").is_file() {
        return Ok(());
    }
    tracing::info!(verb, in_repo, root = %Shown::of(&located.root), "no frob.toml; teaching instead of running");
    Err(no_config_refusal(in_repo).into())
}

#[cfg(test)]
mod teaching_tests {
    use super::*;

    // frob:tests crates/frob/src/first_run.rs::teaching_message
    #[test]
    fn the_teaching_message_names_init_and_doctor() {
        let m = teaching_message();
        assert!(m.contains("frob init"));
        assert!(m.contains("frob doctor"));
        assert!(m.is_ascii());
    }
}
