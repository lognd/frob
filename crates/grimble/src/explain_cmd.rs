//! `explain RULE`: the full rule page, offline, from pages embedded in the binary.

// frob:ticket 01M3ZX7ZD77ZW385N5B992NX3A

use gob_cli::clap::{ArgMatches, Command as ClapCommand};
use gob_cli::{CliError, Command, Context, ExplainData, Outcome, Page};

/// Every `grimble` rule page (`docs/reference/rules/<ID>.md`), embedded at build time.
static PAGES: &[Page] = gob_cli::rule_pages![
    "CAP002",
    "CAP005",
    "CAP006",
    "CAP007",
    "CAP009",
    "CLAIM004",
    "CLAIM005",
    "CLAIM006",
    "MDL000",
    "MDL011",
    "CLAIM001",
    "CAP001",
    "CLAIM003",
    "MDL001",
    "MDL010",
    "MDL012",
    "FLOW001",
    "CYCLE001",
    "MDL002",
    "SYS007",
    "LARGE001",
    "MDL005",
    "MDL013",
    "MDL004",
    "MDL016",
    "MDL006",
    "FLOW003",
    "VMOD001",
    "VMOD002",
    "MDL015",
    "PATH001",
    "MDL017",
    "FLOW002",
    "MDL008",
    "PATH002",
    "DEAD001",
    "MDL007",
    "MDL020",
    "SYS008",
    "SYS001",
    "MDL019",
    "MDL014",
    "MDL003",
    "SYS013",
    "SYS014",
    "FLOW012",
    "FLOW018",
    "FLOW006",
    "FLOW007",
    "FLOW008",
    "FLOW009",
    "MDL009",
    "SYS011",
    "PATH003",
    "MDL021",
    "SYS002",
    "SYS010",
    "SYS003",
    "SYS004",
    "SYS005",
    "TIME001",
    "TIME002",
    "PAIR001",
    "UNITY201",
    "UNITY202",
    "UNITY301",
    "UNITY302",
    "COH001",
    "COH002",
    "COH003",
    "DUP001",
    "DUP002",
    "DUP003",
    "DUP004",
    "DUP005",
    "DUP006",
    "ERR001",
    "ERR002",
    "ERR003",
    "RES001",
    "VIS001",
    "CI001",
    "CI002",
    "CI003",
    "CI004",
    "CI005",
    "CI006",
    "CI007",
    "CI008",
    "CI009",
    "CI010",
    "CI011",
    "CI012",
    "CI013",
    "CI014",
    "CI015",
    "CI016",
    "CI017",
    "DK001",
    "DK002",
    "DK003",
    "DK004",
    "PACK001",
    "PACK002",
    "PACK003",
    "PACK004",
    "PACK005",
    "PACK006",
    "PACK007",
    "PACK008",
    "LOG001",
    "LOG002",
    "MDL022",
    "MDL023",
    "MDL024",
    "MDL025",
    "MDL026",
    "MDL027",
    "MDL028",
    "MDL029",
    "MDL030",
    "MDL031",
    "MDL032",
    "MDL033",
    "MDL034",
    "MDL035",
    "PLAN016",
    "AMB001",
    "AMB003",
    "AMB005",
    "AMB007",
    "PLAN001",
    "PLAN002",
    "PLAN003",
    "PLAN004",
    "PLAN005",
    "PLAN006",
    "PLAN007",
    "PLAN008",
    "PLAN009",
    "PLAN010",
    "AMB004",
    "AMB008",
    "AMB009",
    "PLAN012",
    "PLAN013",
    "PLAN014",
    "PLAN015",
    "PLAN018",
    "PLAN020",
    "PLAN027",
    "PLAN041",
    "PLAN042",
    "PLAN044",
    "PLAN071",
    "PLAN072",
    "PLAN073",
    "PLAN074",
    "SYS015",
    "SYS016",
    "SYS017",
    "UNIT001",
    "UNIT002",
    "UNIT003",
    "UNIT004",
    "UNIT005",
    "UNIT006",
    "UNIT007",
    "UNIT008",
    "VET001",
    "VET002",
    "VET003",
    "VET004",
    "VET005",
    "VET006",
    "VET007",
    "VET008",
    "CAP004",
    "SYS012",
    "COH004",
    "TESTQ001",
    "TESTQ002",
    "TESTQ003",
    "TYPING004",
    "VMOD014",
    "VMOD018",
    "VMOD021",
    "WORK001",
    "WORK002",
    "WORK004",
];

/// Print the full page of one rule offline; an unknown id exits 2 with the closest ids.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "explain",
    next = "check",
    topic = "loop",
    example = "explain <rule>",
    product = "grimble",
    idempotent = true,
    read_only,
    exits(ok, usage, internal)
)]
pub struct Explain {
    rule: String,
    name: Option<String>,
}

/// `explain` arguments: a rule id, or `layers`, `links`, `flow NAME`, or `outage NODE`.
#[derive(Debug, Clone, gob_cli::clap::Args)]
#[command(about = None, long_about = None)]
struct Args {
    #[arg(
        value_name = "RULE",
        help = "The rule id to explain, for example TODO001; or `links`, `layers`, `flow NAME`, `outage NODE`"
    )]
    rule: String,
    #[arg(
        value_name = "NAME",
        help = "The flow or node to explain, after `flow` or `outage`"
    )]
    name: Option<String>,
}

impl Command for Explain {
    type Data = ExplainData;

    fn configure(cmd: ClapCommand) -> ClapCommand {
        gob_cli::augment::<Args>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<Args>(m)?;
        Ok(Self {
            rule: a.rule,
            name: a.name,
        })
    }

    // frob:ticket 01M973ME9BEGE8P0W25B44SJ9X
    fn run(&self, ctx: &Context) -> Outcome<ExplainData> {
        // `explain links` is a view of the repository, not a rule page (links.md 4.4).
        if self.rule.trim().eq_ignore_ascii_case("links") {
            let rows = crate::links_cmd::lines(&crate::workspace::locate_root(&ctx.cwd))?;
            let data = ExplainData {
                id: "links".to_owned(),
                page: rows.join("\n"),
            };
            return Ok(gob_cli::Payload::new(data).with_rendered(rows));
        }
        // `explain layers` and `explain flow NAME` are views of the declared flows (flows-v2.md 7).
        // frob:ticket 01MA59QQTQQE4TDBAMKQP3VV3M
        let word = self.rule.trim().to_ascii_lowercase();
        // `explain outage NODE`: what each scenario does when NODE is out (language-v2 L12).
        // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
        if word == "outage" {
            let name = self.name.as_deref().ok_or_else(|| {
                CliError::Usage("`explain outage` needs a node: `explain outage NODE`".to_owned())
            })?;
            let root = crate::workspace::locate_root(&ctx.cwd);
            let b = grimble_check::bind_repo(&root).map_err(crate::workspace::check_error)?;
            let tail = format!("/{name}");
            let rows: Vec<String> = b
                .outage
                .iter()
                .filter(|r| r.unit == format!("node/{name}") || r.unit.ends_with(&tail))
                .map(|r| format!("{}  {}  {}", r.scenario, r.status, r.text))
                .collect();
            let rows = if rows.is_empty() {
                vec![format!(
                    "no scenario crosses into `{name}`, or the model has no `survives` claim or `critical;` goal"
                )]
            } else {
                rows
            };
            let data = ExplainData {
                id: word,
                page: rows.join("\n"),
            };
            return Ok(gob_cli::Payload::new(data).with_rendered(rows));
        }
        if word == "layers" || word == "flow" {
            let files = grimble_check::read_repo_models(&crate::workspace::locate_root(&ctx.cwd))
                .map_err(crate::workspace::check_error)?;
            let rows = if word == "layers" {
                grimble_model::explain_view::layers(&files)
            } else {
                let name = self.name.as_deref().ok_or_else(|| {
                    CliError::Usage(
                        "`explain flow` needs a flow name: `explain flow NAME`".to_owned(),
                    )
                })?;
                grimble_model::explain_view::flow(&files, name).ok_or_else(|| {
                    CliError::Usage(format!("no flow named `{name}` in the model"))
                })?
            };
            let data = ExplainData {
                id: word,
                page: rows.join("\n"),
            };
            return Ok(gob_cli::Payload::new(data).with_rendered(rows));
        }
        // A GRL compile diagnostic is not a rule, but its `= explain:` line points here.
        if let Some((id, page)) = gob_plan::check::Code::page(&self.rule) {
            let rows = vec![page.trim_end_matches('\n').to_owned()];
            let data = ExplainData {
                id: id.to_owned(),
                page,
            };
            return Ok(gob_cli::Payload::new(data).with_rendered(rows));
        }
        match gob_cli::explain(ctx, PAGES, &self.rule) {
            Err(e) => match pack_page(&self.rule) {
                Some((id, page)) => {
                    let rows = vec![page.trim_end_matches('\n').to_owned()];
                    Ok(gob_cli::Payload::new(ExplainData { id, page }).with_rendered(rows))
                }
                None => Err(e),
            },
            ok => ok,
        }
    }
}

// frob:ticket 01M97F90HN7C3Q5ASMZ3J46NWC
/// The page of a pack rule (grimble-websec, grimble-sysdesign): its `explain` text, read from the
/// embedded GRL source under a heading of the id and slug. A pack rule has no generated page.
fn pack_page(rule: &str) -> Option<(String, String)> {
    let id = rule.trim().to_ascii_uppercase();
    let (slug, text) = gob_packs::page::rule_page(&grimble_check::websec_pack::RULES, &id)
        .or_else(|| gob_packs::page::rule_page(&gob_packs::sysdesign::RULES, &id))?;
    let page = format!("# {id}: {slug}\n\n{text}\n");
    Some((id, page))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble/src/explain_cmd.rs::PAGES
    #[test]
    fn explain_resolves_ci_dk_and_pack_rules_through_the_registry() {
        for id in ["CI001", "DK001", "PACK001"] {
            assert!(
                PAGES.iter().any(|(page, _)| *page == id),
                "{id} must have an embedded page"
            );
        }
    }

    // frob:ticket 01M973ME9BEGE8P0W25B44SJ9X
    // frob:tests crates/grimble/src/explain_cmd.rs::Explain.run
    #[test]
    fn explain_answers_every_grl_code_the_diagnostics_point_at() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cli = crate::cli();
        for code in gob_plan::check::Code::ALL {
            let id = code.as_str();
            let (exit, out, err) =
                gob_cli::run_for_test(&cli, &["explain", id, "--text"], dir.path());
            assert_eq!(exit, 0, "{id}: {out}{err}");
            assert!(out.contains("## Remedy"), "{id}: {out}");
        }
    }

    // frob:tests crates/grimble/src/explain_cmd.rs::pack_page
    #[test]
    fn explain_prints_the_page_of_a_pack_rule_and_still_refuses_an_unknown_id() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cli = crate::cli();
        for id in ["SEC101", "sec101", "STORE101"] {
            let (exit, out, err) =
                gob_cli::run_for_test(&cli, &["explain", id, "--text"], dir.path());
            assert_eq!(exit, 0, "{id}: {out}{err}");
            assert!(out.contains("## Remedy"), "{id}: {out}");
        }
        let (exit, _, _) =
            gob_cli::run_for_test(&cli, &["explain", "NOPE999", "--text"], dir.path());
        assert_eq!(exit, 2);
    }

    // frob:tests crates/grimble/src/explain_cmd.rs::PAGES
    #[test]
    fn the_table_covers_every_generated_page_of_the_product() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("workspace root")
            .join("docs/reference/rules");
        let mut on_disk = Vec::new();
        for entry in std::fs::read_dir(&dir).expect("rules dir") {
            let path = entry.expect("entry").path();
            let text = std::fs::read_to_string(&path).expect("page");
            if text.contains("| product | grimble |") {
                let rel = gob_path::RelPath::from_host(&dir, &path).expect("under rules dir");
                on_disk.push(rel.as_str().trim_end_matches(".md").to_owned());
            }
        }
        on_disk.sort();
        let mut embedded: Vec<&str> = PAGES.iter().map(|(id, _)| *id).collect();
        embedded.sort_unstable();
        assert_eq!(
            on_disk, embedded,
            "regenerate the page list of explain_cmd.rs"
        );
    }
}
