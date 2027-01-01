//! `docs plan NAME`: the slice table of `design/plan/NAME.grmb` as markdown (work-truth.md 2.3,
//! slice W5b). The table is derived from the plan file and the probes of `status --view plan`, so a
//! page block can be byte-compared with it. Read-only; it prints and writes nothing.

// frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP

use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use grimble_model::work_plan::{PLAN_DIR, WorkItem};
use schemars::JsonSchema;
use serde::Serialize;

use crate::plan_view;
use crate::workspace::locate_root;

/// Print the slice table of one plan file (`design/plan/NAME.grmb`) as markdown.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "docs plan",
    next = "status --view plan",
    topic = "vmodel",
    example = "docs plan language-v2",
    product = "grimble",
    idempotent = true,
    exits(ok, usage, internal)
)]
pub struct DocsPlan {
    name: String,
}

/// `DocsPlan` arguments.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct DocsPlanArgs {
    #[arg(help = "The plan file stem: `language-v2` reads design/plan/language-v2.grmb")]
    name: String,
}

/// Output of `docs plan`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DocsPlanData {
    /// The plan file read.
    pub file: String,
    /// The markdown table, one line per entry.
    pub table: Vec<String>,
}

impl Command for DocsPlan {
    type Data = DocsPlanData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<DocsPlanArgs>(cmd)
    }

    fn from_matches(matches: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<DocsPlanArgs>(matches)?;
        Ok(Self { name: a.name })
    }

    // frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
    fn run(&self, ctx: &Context) -> Outcome<DocsPlanData> {
        let root = locate_root(&ctx.cwd);
        let (file, table) = plan_table(&root, &self.name)?;
        tracing::info!(file, rows = table.len(), "plan table rendered");
        Ok(Payload::new(DocsPlanData {
            file,
            table: table.clone(),
        })
        .with_rendered(table))
    }
}

/// The plan file path and the markdown table of `design/plan/NAME.grmb` under `root`: the one
/// rendering `docs plan` prints and a `<!-- gen:plan NAME -->` page block is compared with.
///
/// # Errors
/// The plan tree cannot be read, or `name` is no plan file with items.
// frob:ticket 01MB94STEKHW92XV9WKRNA6DT2
pub fn plan_table(root: &std::path::Path, name: &str) -> Result<(String, Vec<String>), CliError> {
    let items = plan_view::load_items(root)?;
    let (file, mine) = of_plan(&items, name)?;
    let view = plan_view::data(&mine, &plan_view::binary_has);
    Ok((file, plan_view::markdown(&view)))
}

/// The plan file path and its items; a name no plan file has is a usage error listing the plans
/// that exist, so the caller is never handed an empty table for a typo.
// frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
fn of_plan(items: &[WorkItem], name: &str) -> Result<(String, Vec<WorkItem>), CliError> {
    let file = format!("{PLAN_DIR}{name}.grmb");
    let mine: Vec<WorkItem> = items.iter().filter(|i| i.file == file).cloned().collect();
    if mine.is_empty() {
        return Err(CliError::Usage(format!(
            "no deliverables in {file}; plan files with items: {}. Run `grimble status --view plan` to see them",
            known_plans(items)
        )));
    }
    Ok((file, mine))
}

/// The plan file stems that hold at least one item, comma separated (`none` when there are none).
// frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
fn known_plans(items: &[WorkItem]) -> String {
    let mut stems: Vec<&str> = items
        .iter()
        .filter_map(|i| i.file.strip_prefix(PLAN_DIR))
        .map(|f| f.strip_suffix(".grmb").unwrap_or(f))
        .collect();
    stems.sort_unstable();
    stems.dedup();
    if stems.is_empty() {
        "none".to_owned()
    } else {
        stems.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(file: &str) -> WorkItem {
        WorkItem {
            file: file.to_owned(),
            ..WorkItem::default()
        }
    }

    // frob:tests crates/grimble/src/docs_plan.rs::of_plan
    // frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
    #[test]
    fn a_known_plan_yields_its_own_items_only() {
        let items = [item("design/plan/a.grmb"), item("design/plan/b.grmb")];
        let (file, mine) = of_plan(&items, "a").unwrap();
        assert_eq!((file.as_str(), mine.len()), ("design/plan/a.grmb", 1));
    }

    // frob:tests crates/grimble/src/docs_plan.rs::of_plan
    // frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
    #[test]
    fn an_unknown_plan_is_a_usage_error_naming_the_known_ones() {
        let items = [item("design/plan/b.grmb"), item("design/plan/a.grmb")];
        let Err(CliError::Usage(msg)) = of_plan(&items, "zz") else {
            panic!("expected a usage error");
        };
        assert!(msg.contains("plan files with items: a, b"), "{msg}");
    }

    // frob:tests crates/grimble/src/docs_plan.rs::known_plans
    // frob:ticket 01MB8Z5H4EK1HEBHN8RMAJCCNP
    #[test]
    fn no_plan_files_reads_none() {
        assert_eq!(known_plans(&[]), "none");
    }
}
