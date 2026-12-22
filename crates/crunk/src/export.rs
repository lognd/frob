//! `export css|tailwind|uss|csharp|figma`: print one token export, or write it to `--out`.
//!
//! A thin verb over [`crunk_tokens::export`]: it renders through the same code path as
//! `tokens --target` (see `tokens::preview`) and adds only `--out`. `export dtcg` is the
//! separate [`crate::dtcg::ExportDtcg`], which reads the stored interchange document.

// frob:ticket 01M5XCVMQBQWARH7HT8RYHA0KY

use std::path::{Component, Path, PathBuf};

use crunk_tokens::export::{ExportError, Target};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome};

use crate::PRODUCT;
use crate::tokens::{TokensData, export_error, preview, refusal};

/// `export` flags shared by every target.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ExportArgs {
    #[arg(long, value_name = "PATH", help = "Write here instead of printing")]
    out: Option<PathBuf>,
}

/// Resolve `--out` against `cwd` and refuse anything that leaves the project `root`: a `..`
/// component, an absolute path outside the root, or a path through (or ending at) a symbolic link.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
pub(crate) fn confined_out(
    root: &Path,
    cwd: &Path,
    out: &Path,
) -> Result<PathBuf, gob_cli::Refusal> {
    if out.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(out_escape("climbs with `..`"));
    }
    let path = if out.is_absolute() {
        out.to_path_buf()
    } else {
        cwd.join(out)
    };
    let rel = path
        .strip_prefix(root)
        .map_err(|_| out_escape("points outside the project"))?;
    crate::render::confine_rel(root, "--out", &gob_path::forward_slashes(rel))
        .map_err(|_| out_escape("passes through a symbolic link or leaves the project"))?;
    Ok(path)
}

/// The `E-OUT-ESCAPE` refusal for an `--out` path that `why` says leaves the project root.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn out_escape(why: &str) -> gob_cli::Refusal {
    refusal(
        "E-OUT-ESCAPE",
        &format!("--out {why}; it must stay inside the project root"),
    )
    .with_remedy("choose an --out path inside the project")
}

/// Render `target` from the project spec; print it, or write it to `out`.
fn run_target(target: Target, out: Option<&PathBuf>, ctx: &Context) -> Outcome<TokensData> {
    let root = gob_product::workspace::locate_root(PRODUCT, &ctx.cwd);
    let spec = crunk_spec::load_spec(&root).map_err(|e| {
        tracing::info!(error = %e, "export: spec did not load");
        refusal(
            "E-SPEC",
            &format!("crunk.toml is not a valid design spec: {e}"),
        )
        .with_remedy("fix crunk.toml as described, then rerun")
    })?;
    let payload = preview(&root, &spec, target)?;
    let Some(out) = out else {
        tracing::info!(%target, "export: printed");
        return Ok(payload);
    };
    let path = confined_out(&root, &ctx.cwd, out)?;
    if !ctx.dry_run {
        let text = payload.data.content.clone().unwrap_or_default();
        std::fs::write(&path, text).map_err(|source| {
            export_error(ExportError::Write {
                path: path.clone(),
                source,
            })
        })?;
        tracing::info!(%target, path = %path.to_string_lossy(), "export: written");
    }
    Ok(payload)
}

/// Implement [`Command`] for an export verb struct that holds only `out`.
macro_rules! export_command {
    ($ty:ident, $target:expr) => {
        impl Command for $ty {
            type Data = TokensData;

            fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
                gob_cli::augment::<ExportArgs>(cmd)
            }

            fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
                Ok(Self {
                    out: gob_cli::parse::<ExportArgs>(m)?.out,
                })
            }

            fn run(&self, ctx: &Context) -> Outcome<TokensData> {
                run_target($target, self.out.as_ref(), ctx)
            }
        }
    };
}

/// Print the CSS custom-property export, or write it to `--out`.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "export css",
    next = "check",
    topic = "menu",
    example = "export css --out tokens.css",
    product = "crunk",
    idempotent = true,
    dry_run,
    exits(ok, refused, usage, internal)
)]
pub struct ExportCss {
    out: Option<PathBuf>,
}
export_command!(ExportCss, Target::Css);

/// Print the Tailwind theme export, or write it to `--out`.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "export tailwind",
    next = "check",
    topic = "menu",
    example = "export tailwind --out tailwind.theme.js",
    product = "crunk",
    idempotent = true,
    dry_run,
    exits(ok, refused, usage, internal)
)]
pub struct ExportTailwind {
    out: Option<PathBuf>,
}
export_command!(ExportTailwind, Target::Tailwind);

/// Print the Unity USS variable sheet, or write it to `--out`.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "export uss",
    next = "check",
    topic = "menu",
    example = "export uss --out tokens.uss",
    product = "crunk",
    idempotent = true,
    dry_run,
    exits(ok, refused, usage, internal)
)]
pub struct ExportUss {
    out: Option<PathBuf>,
}
export_command!(ExportUss, Target::Uss);

/// Print the C# constants export, or write it to `--out`.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "export csharp",
    next = "check",
    topic = "menu",
    example = "export csharp --out Tokens.cs",
    product = "crunk",
    idempotent = true,
    dry_run,
    exits(ok, refused, usage, internal)
)]
pub struct ExportCsharp {
    out: Option<PathBuf>,
}
export_command!(ExportCsharp, Target::Csharp);

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// Print the Figma variables JSON export, or write it to `--out`.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "export figma",
    next = "check",
    topic = "menu",
    example = "export figma --out variables.json",
    product = "crunk",
    idempotent = true,
    dry_run,
    exits(ok, refused, usage, internal)
)]
pub struct ExportFigmaVariables {
    out: Option<PathBuf>,
}
export_command!(ExportFigmaVariables, Target::FigmaVariables);
