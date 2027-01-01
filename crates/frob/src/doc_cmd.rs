//! `frob doc remap`: rewrite every reference to a moved doc anchor using `docs/MOVED.toml`.
//!
//! The map is validated against HEAD first; a row whose target is not a heading of the new file
//! refuses (exit 3) naming the row and writes nothing. `tickets/` and `notes/` are never touched.

// frob:ticket 01M4H0WXVXJ18DX9SVX6EHT0AD

use crate::pretty::PrettyExt;
use gob_path::Shown;

use frob_doc::{MOVED_PATH, MovedMap, RemapError, RowProblem};
use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use schemars::JsonSchema;
use serde::Serialize;

use crate::workspace::Located;

/// The most bytes read from `docs/MOVED.toml`.
const MAX_MAP_BYTES: u64 = 1024 * 1024;

/// Output of `frob doc remap`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DocRemapData {
    /// Rows in the map.
    pub rows: usize,
    /// Repo-relative files whose references changed.
    pub files: Vec<String>,
    /// Whether the files were written (false under `--dry-run`).
    pub written: bool,
}

/// The flags of `doc remap`: none beyond the global ones.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct Args {}

/// Rewrite markdown links, `frob:doc` targets, `.grmb` refs and prose citations to the anchors named in `docs/MOVED.toml`.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "doc remap",
    next = "check",
    topic = "menu",
    example = "doc remap --dry-run",
    product = "frob",
    idempotent = true,
    dry_run = true,
    exits(ok, refused, usage, internal)
)]
pub struct DocRemap;

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// The refusal for a failed plan, naming each offending row; I/O and git failures are internal errors.
fn refuse(e: &RemapError) -> CliError {
    match e {
        RemapError::Git(_) | RemapError::Io(_) => CliError::internal(e.to_string()),
        RemapError::Refused(_) | RemapError::NoMap | RemapError::Moved(_) => guard_refusal(e),
    }
}

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// One `path row "key" = "value": reason` clause per offending row, joined by `; `.
fn named_rows(rows: &[RowProblem]) -> String {
    let named: Vec<String> = rows
        .iter()
        .map(|r| {
            format!(
                "{MOVED_PATH} row \"{}\" = \"{}\": {}",
                r.key, r.value, r.reason
            )
        })
        .collect();
    named.join("; ")
}

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// The guard refusal for a plan the map or its rows made unusable.
fn guard_refusal(e: &RemapError) -> CliError {
    let (code, message, remedy) = match e {
        RemapError::Refused(rows) => (
            "E-DOC-REMAP-ROW",
            named_rows(rows),
            "fix the row in docs/MOVED.toml so its target is a heading at HEAD",
        ),
        RemapError::NoMap => (
            "E-DOC-REMAP-NO-MAP",
            e.to_string(),
            "create docs/MOVED.toml with a [moved] table",
        ),
        RemapError::Moved(_) | RemapError::Git(_) | RemapError::Io(_) => (
            "E-DOC-REMAP-MAP",
            e.to_string(),
            "fix docs/MOVED.toml (it must parse and every row must settle)",
        ),
    };
    tracing::info!(code, "doc remap refused");
    Refusal::new(code, RefusalClass::GuardNeedsAction, message)
        .with_remedy(remedy)
        .into()
}

/// Refuse to write through a link a checkout planted at a rewritten path.
// frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
fn refuse_irregular(path: &str, blocked: bool) -> Result<(), CliError> {
    if blocked {
        return Err(CliError::internal(format!(
            "doc remap refuses to rewrite `{path}`: it is not a regular file"
        )));
    }
    Ok(())
}

impl Command for DocRemap {
    type Data = DocRemapData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<Args>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        gob_cli::parse::<Args>(m)?;
        Ok(Self)
    }

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    fn run(&self, ctx: &Context) -> Outcome<DocRemapData> {
        let (repo, root) = Located::discover(&ctx.cwd).into_repo()?;
        let path = root.join(MOVED_PATH);
        let text = gob_fs::read_regular_capped(&path, MAX_MAP_BYTES)
            .ok()
            .flatten()
            .ok_or_else(|| refuse(&RemapError::NoMap))?;
        let map = MovedMap::parse(&text).map_err(|e| refuse(&RemapError::Moved(e)))?;
        let plan = frob_doc::remap(&repo, &root, &map).map_err(|e| refuse(&e))?;
        if !ctx.dry_run {
            for change in &plan.changes {
                let target = root.join(&change.path);
                let blocked = std::fs::symlink_metadata(&target).is_ok_and(|m| !m.is_file());
                refuse_irregular(&change.path, blocked)?;
                gob_fs::write_atomic(&target, change.new_text.as_bytes())
                    .map_err(CliError::internal)?;
                tracing::info!(path = %Shown::of(&target), "doc remap wrote file");
            }
        }
        let files: Vec<String> = plan.changes.iter().map(|c| c.path.clone()).collect();
        let verb = if ctx.dry_run {
            "would rewrite"
        } else {
            "rewrote"
        };
        let mut rows = vec![format!(
            "{verb} {} file(s) from {} map row(s)",
            files.len(),
            plan.rows
        )];
        rows.extend(files.iter().map(|f| format!("  {f}")));
        Ok(Payload::new(DocRemapData {
            rows: plan.rows,
            files,
            written: !ctx.dry_run,
        })
        .with_pretty(rows))
    }
}

#[cfg(test)]
mod split_helper_tests {
    use super::*;

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/doc_cmd.rs::refuse_irregular
    #[test]
    fn a_blocked_path_is_refused_naming_it() {
        let err = refuse_irregular("docs/a.md", true).unwrap_err();
        assert!(err.to_string().contains("docs/a.md"));
    }

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/doc_cmd.rs::refuse_irregular
    #[test]
    fn a_regular_path_is_not_refused() {
        assert!(refuse_irregular("docs/a.md", false).is_ok());
    }
}
