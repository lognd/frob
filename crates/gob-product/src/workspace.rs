//! Workspace discovery, the no-config guard and the failure-to-refusal mapping.

use std::path::{Path, PathBuf};

use gob_check::CheckError;
use gob_cli::{CliError, Context, Refusal, RefusalClass};
use gob_config::{ConfigError, TableDescription, frob_tables};
use gob_trust::GuardError;

use crate::Product;

/// Stable refusal code for "no `<product>.toml` here".
pub const CODE_NO_CONFIG: &str = "E-NO-CONFIG";

/// Verbs that work without a config file (read-only or built in).
const NO_CONFIG_VERBS: &[&str] = &["doctor", "schema"];

/// The nearest ancestor of `cwd` holding `<product>.toml` or a `.git` entry, else `cwd`.
// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
pub fn locate_root(product: &str, cwd: &Path) -> PathBuf {
    let config = format!("{product}.toml");
    // grimble also reads the host `frob.toml` (config-consolidation.md 4.1).
    let host = (product == "grimble").then_some("frob.toml");
    let found = cwd.ancestors().find(|d| {
        d.join(&config).is_file()
            || host.is_some_and(|h| d.join(h).is_file())
            || d.join(".git").exists()
    });
    let root = found.unwrap_or(cwd).to_path_buf();
    tracing::debug!(root = ?root, "repository root located");
    root
}

// frob:ticket 01M9GMZSBJY7NGNZYQK0MCVGH4
/// Guard for [`gob_cli::Cli::with_guard`]: stop config-needing verbs when `<NAME>.toml` is absent.
///
/// # Errors
///
/// `E-NO-CONFIG` (exit 3, remedy: create the file) when `verb` needs config and none exists.
pub fn require_config<P: Product>(verb: &str, ctx: &Context) -> Result<(), CliError> {
    if NO_CONFIG_VERBS.contains(&verb) || P::NO_CONFIG_VERBS.contains(&verb) {
        tracing::debug!(verb, "verb needs no config file");
        return Ok(());
    }
    let root = P::locate_root(&ctx.cwd);
    if P::has_config(&root) {
        return Ok(());
    }
    tracing::info!(verb, root = ?root, "no config file; refusing");
    Err(Refusal::new(
        CODE_NO_CONFIG,
        RefusalClass::GuardNeedsAction,
        format!(
            "no {}.toml found at or above {}",
            P::NAME,
            gob_path::Shown::with_home(&ctx.cwd, None)
        ),
    )
    // Decision (~ZM895NQ): text; the remedy interpolates the product name into a file edit, not a command.
    .with_remedy(if P::NO_CONFIG_VERBS.contains(&"init") {
        format!(
            "run `{} init` at the project root to write {}.toml, then rerun",
            P::NAME,
            P::NAME
        )
    } else {
        format!("create {}.toml at the project root, then rerun", P::NAME)
    })
    .into())
}

// frob:ticket 01M4K8TMXWK93ZKAAFQE9W4M0D
/// Refuse with `E-STATE-TRACKED` when git tracks a state or cache file under `root`.
///
/// # Errors
///
/// `E-STATE-TRACKED` (exit 3, names every tracked file); an internal error when git cannot be run.
pub fn require_untracked_state(root: &Path) -> Result<(), CliError> {
    match gob_trust::check_state_untracked(root) {
        Ok(()) => {
            tracing::debug!(root = ?root, "no tracked state files");
            Ok(())
        }
        Err(GuardError::StateTracked { files }) => {
            tracing::warn!(count = files.len(), "refusing: state files are tracked");
            Err(Refusal::state_tracked(&files).into())
        }
        Err(e @ GuardError::Git(_)) => {
            tracing::error!(error = %e, "tracked-state guard could not run");
            Err(CliError::internal(e))
        }
    }
}

/// A config failure as a refusal naming the file to fix.
// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
pub fn config_refusal(product: &str, e: &ConfigError) -> CliError {
    if let ConfigError::OldFile { .. } = e {
        tracing::warn!("E-CONFIG-OLD-FILE: old-layout file present");
        return CliError::Usage(e.to_string());
    }
    Refusal::new("E-CONFIG", RefusalClass::GuardNeedsAction, e.to_string())
        // Decision (~ZM895NQ): text; "fix the file as described" is an edit, not a command.
        .with_remedy(format!("fix {product}.toml as described, then rerun"))
        .into()
}

// frob:ticket 01M963DJXYDHJ4TH1C596W3273
/// The `E-CHECK-ONLY` text; a rule-id-shaped name also learns why a project `.grl` rule is not selectable.
fn unknown_only_message(product: &str, name: &str) -> String {
    let base = format!("E-CHECK-ONLY: `{name}` is neither a rule family nor a rule id");
    // frob:ticket 01M9NKGFHJ3539E903XFYQJJ9G
    // A crunk id (TW001, COLOR001) given to grimble is not unknown, just not grimble's: the grimble
    // binary does not link crunk's rule set, so the hint names the sibling instead of checking ids.
    let shaped = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let id_like = shaped.len() < name.len()
        && !shaped.is_empty()
        && shaped.chars().all(|c| c.is_ascii_alphabetic());
    if product == "grimble" && id_like {
        format!(
            "{base}; if it is a crunk rule (design lints such as TW001), run it with `crunk check --only {name}`; if it is a project rule in rules/*.grl: `check` does not load project rules in this build, so they cannot be selected here. Run them with `grimble rule test` (examples) and `grimble rule check` (compile)"
        )
    } else {
        base
    }
}

/// Map a pipeline failure onto the exit table (docs/design/shared/cli-contract.md section 2).
pub fn check_error(product: &str, err: CheckError) -> CliError {
    match err {
        CheckError::UnknownFamily(name) => CliError::Usage(unknown_only_message(product, &name)),
        CheckError::Only(_) | CheckError::Base(_) => CliError::Usage(err.to_string()),
        CheckError::Config(e) => config_refusal(product, &e),
        other => CliError::internal(other),
    }
}

/// Every registered config table sorted by name (inventory order is link-dependent).
pub fn registered_tables() -> Vec<TableDescription> {
    let mut tables: Vec<TableDescription> = frob_tables().collect();
    tables.sort_by(|a, b| a.table.cmp(&b.table));
    tables
}
