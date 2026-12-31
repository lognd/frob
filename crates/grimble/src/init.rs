//! `init`: materialize `grimble.toml`, ignore `.grimble/` and seed an empty model; safe to repeat.

use std::path::Path;

use gob_cli::{CliError, Command, Context, Outcome, Payload};
use gob_config::materialize;
use gob_path::Shown;
use schemars::JsonSchema;
use serde::Serialize;

use crate::workspace::{check_error, config_refusal, locate_root, registered_tables};

/// The model file `init` seeds when the repository has no model.
pub const MODEL_PATH: &str = "design/model.grmb";
/// The seed text: the version header and the root's `module` declaration (grmb-spec 2.1, 3.1).
pub const MODEL_SEED: &str = "grimble = \"2\";\nmodule model;\n";
/// Lines that already ignore the state directory.
const IGNORE_FORMS: [&str; 4] = [".grimble/", ".grimble", "/.grimble/", "/.grimble"];

/// Write grimble.toml knobs, ignore `.grimble/` and seed `design/model.grmb`; safe to repeat.
#[derive(Debug, Clone, Copy, Default, gob_cli::Command)]
#[command(
    verb = "init",
    next = "check",
    topic = "first",
    example = "init",
    product = "grimble",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct Init;

/// One file step of init.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Step {
    /// What the step touches.
    pub target: String,
    /// True when the step changed something.
    pub changed: bool,
}

/// What materializing `grimble.toml` did.
#[derive(Debug, Serialize, JsonSchema)]
pub struct ConfigStep {
    /// The config file.
    pub path: String,
    /// Full dotted keys added.
    pub added: Vec<String>,
    /// True when the file did not exist and was created.
    pub created: bool,
}

/// Output of `init`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct InitData {
    /// Repository root initialized.
    pub root: String,
    /// The materialized config file.
    pub config: ConfigStep,
    /// The seeded model file (unchanged when any model already exists).
    pub model: Step,
    /// The `.gitignore` entry.
    pub gitignore: Step,
    /// Advice that is not a change (for example a missing CODEOWNERS for the control plane).
    pub recommendations: Vec<String>,
}

fn internal(what: &str, path: &Path, e: &std::io::Error) -> CliError {
    CliError::internal(format!("cannot {what} {}: {e}", Shown::of(path)))
}

/// Write the model seed to `path` when `due`.
fn seed_model(path: &Path, due: bool) -> Result<(), CliError> {
    if !due {
        return Ok(());
    }
    gob_fs::ensure_parent(path).map_err(|e| internal("create directory for", path, &e))?;
    std::fs::write(path, MODEL_SEED).map_err(|e| internal("write", path, &e))?;
    tracing::info!(path = %Shown::of(path), "model seeded");
    Ok(())
}

/// The hint for a repository whose model files exist but not at [`MODEL_PATH`], else `None`.
// frob:ticket 01M9ME7ESPYB7AY5NM236RE9JW
fn skipped_seed_hint(models: &[String], seeded_path_exists: bool) -> Option<String> {
    if models.is_empty() || seeded_path_exists {
        return None;
    }
    let names = models;
    Some(format!(
        "{MODEL_PATH} was not seeded because the repository already has {}; list the root model in `models` in grimble.toml",
        names.join(", ")
    ))
}

/// Seed `design/model.grmb` unless the repository already has a model file.
// frob:ticket 01M9ME7ESPYB7AY5NM236RE9JW
fn ensure_model(root: &Path) -> Result<(Step, Option<String>), CliError> {
    let models = grimble_check::survey(root).map_err(check_error)?.models;
    let path = root.join(MODEL_PATH);
    let changed = models.is_empty() && !path.exists();
    seed_model(&path, changed)?;
    let hint = skipped_seed_hint(&models, path.exists());
    let step = Step {
        target: MODEL_PATH.to_owned(),
        changed,
    };
    Ok((step, hint))
}

/// Append the `.grimble/` entry to `existing` and write it to `path` when `due`.
fn ignore_state_dir(path: &Path, existing: String, due: bool) -> Result<(), CliError> {
    if !due {
        return Ok(());
    }
    let mut text = existing;
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(".grimble/\n");
    std::fs::write(path, text).map_err(|e| internal("write", path, &e))?;
    tracing::info!(path = %Shown::of(path), "state directory ignored");
    Ok(())
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The text of the ignore file at `path`; empty when it does not exist.
fn read_ignore_file(path: &Path) -> Result<String, CliError> {
    match gob_fs::read_regular_capped(path, gob_fs::MAX_CONFIG_BYTES) {
        Ok(t) => Ok(t.unwrap_or_default()),
        Err(e) => Err(internal("read", path, &e)),
    }
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Ensure `.grimble/` is ignored; returns whether the file changed.
fn ensure_gitignore(root: &Path) -> Result<Step, CliError> {
    let path = root.join(".gitignore");
    let existing = read_ignore_file(&path)?;
    let present = existing.lines().any(|l| IGNORE_FORMS.contains(&l.trim()));
    ignore_state_dir(&path, existing, !present)?;
    Ok(Step {
        target: ".gitignore".to_owned(),
        changed: !present,
    })
}

impl Command for Init {
    type Data = InitData;

    fn from_matches(_matches: &gob_cli::clap::ArgMatches) -> Result<Self, CliError> {
        Ok(Self)
    }

    // frob:ticket 01M9G9P530PR541JRDDVYDMR4D
    // frob:ticket 01M9ME7ESPYB7AY5NM236RE9JW
    fn run(&self, ctx: &Context) -> Outcome<InitData> {
        let root = locate_root(&ctx.cwd);
        let descs = registered_tables();
        let refs: Vec<&gob_config::TableDescription> = descs.iter().collect();
        let report = materialize(&root, crate::PRODUCT, &refs).map_err(|e| config_refusal(&e))?;
        let config = ConfigStep {
            path: Shown::of(&report.path).to_string(),
            added: report.added,
            created: report.created,
        };
        let (model, seed_hint) = ensure_model(&root)?;
        let gitignore = ensure_gitignore(&root)?;
        let recommendations: Vec<String> = seed_hint
            .into_iter()
            .chain(crate::config_diff::codeowners_recommendation(&root))
            .collect();
        let already = config.added.is_empty() && !model.changed && !gitignore.changed;
        tracing::info!(already, "init finished");
        // The text view prints `recommendations` with the rest of the data, so they are not
        // also raised as warnings (that printed each one twice).
        Ok(Payload::new(InitData {
            root: Shown::of(&root).to_string(),
            config,
            model,
            gitignore,
            recommendations,
        })
        .with_already(already)
        .with_next(next_after_init()))
    }
}

/// The command after `init`: the tutorial that teaches adding nodes and edges to the seeded model.
// frob:ticket 01MA5Z0WFEMYX937XAFRG2SHT6
pub(crate) fn next_after_init() -> gob_diagnostics::RemedyCommand {
    gob_diagnostics::RemedyCommand::new(crate::PRODUCT, "tutorial").arg("connect")
}
